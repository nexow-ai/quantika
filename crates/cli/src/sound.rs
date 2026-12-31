//! The microphone and the speaker on macOS and Windows, each as a program that writes or takes
//! 16-bit mono sound, as Linux's `parec` and `pacat` do: `quantika-cli sound hear`, which goes on
//! until nothing reads it, and `quantika-cli sound say`, which ends once it has played what it was
//! given.

/// Samples a second of what's heard, and of what's said.
pub const HEARD: u32 = 16_000;
pub const SAID: u32 = 24_000;

/// Sound at `from` samples a second turned into sound at `to`: between two samples where there are
/// to be more, and of those that become one, their average.
///
/// ponytail: no filter but that average. Speech is fine with it; music would want a real one.
struct Rate {
    from: u32,
    to: u32,
    phase: u32,
    last: f32,
    sum: f32,
    count: f32,
}

impl Rate {
    fn new(from: u32, to: u32) -> Rate {
        Rate {
            from,
            to,
            phase: 0,
            last: 0.0,
            sum: 0.0,
            count: 0.0,
        }
    }

    /// Takes the next `sample`, and gives `out` those it completes.
    fn push(&mut self, sample: f32, mut out: impl FnMut(f32)) {
        (self.sum, self.count) = (self.sum + sample, self.count + 1.0);
        self.phase += self.to;
        while self.phase >= self.from {
            self.phase -= self.from;
            let late = self.phase as f32 / self.to as f32;
            out(match self.to < self.from {
                true => self.sum / self.count,
                false => sample + (self.last - sample) * late,
            });
            (self.sum, self.count) = (0.0, 0.0);
        }
        self.last = sample;
    }
}

#[cfg(any(windows, target_os = "macos"))]
pub fn command(args: &[String]) -> Result<(), String> {
    match args.first().map(String::as_str) {
        Some("hear") => device::hear(),
        Some("say") => device::say(),
        _ => Err("usage: quantika-cli sound hear|say".into()),
    }
}

#[cfg(any(windows, target_os = "macos"))]
mod device {
    use std::io::{Read, Write};
    use std::sync::mpsc::{self, TryRecvError};
    use std::time::Duration;

    use cpal::traits::{DeviceTrait, HostTrait, StreamTrait};
    use cpal::{Error, ErrorKind};

    use super::{HEARD, Rate, SAID};

    /// What a stream's error is worth: nothing, if it goes on.
    fn ends(err: &Error) -> bool {
        use ErrorKind::{DeviceChanged, RealtimeDenied, Xrun};
        !matches!(err.kind(), DeviceChanged | RealtimeDenied | Xrun)
    }

    pub fn hear() -> Result<(), String> {
        let wrong = |err: Error| format!("the microphone: {err}");
        let microphone = cpal::default_host().default_input_device();
        let microphone = microphone.ok_or("there's no microphone")?;
        let config = microphone.default_input_config().map_err(wrong)?.config();
        let (tx, heard) = mpsc::channel::<Result<Vec<u8>, String>>();
        let failed = tx.clone();
        let mut rate = Rate::new(config.sample_rate, HEARD);
        let channels = usize::from(config.channels.max(1));
        let hears = move |data: &[f32], _: &_| {
            let mut pcm = Vec::with_capacity(data.len());
            for frame in data.chunks(channels) {
                let one = frame.iter().sum::<f32>() / frame.len() as f32;
                rate.push(one, |one| {
                    let one = (one.clamp(-1.0, 1.0) * f32::from(i16::MAX)) as i16;
                    pcm.extend(one.to_le_bytes());
                });
            }
            let _ = tx.send(Ok(pcm));
        };
        let fails = move |err: Error| {
            if ends(&err) {
                let _ = failed.send(Err(wrong(err)));
            }
        };
        let stream = microphone.build_input_stream(config, hears, fails, None);
        let stream = stream.map_err(wrong)?;
        stream.play().map_err(wrong)?;
        let mut out = std::io::stdout().lock();
        for pcm in heard {
            if out.write_all(&pcm?).and_then(|()| out.flush()).is_err() {
                break; // Nothing reads it any more.
            }
        }
        Ok(())
    }

    pub fn say() -> Result<(), String> {
        let wrong = |err: Error| format!("the speaker: {err}");
        let speaker = cpal::default_host().default_output_device();
        let speaker = speaker.ok_or("there's no speaker")?;
        let config = speaker.default_output_config().map_err(wrong)?.config();
        // A second of it may wait: whoever writes is held back then, as by a pipe.
        let (tx, waiting) = mpsc::sync_channel::<f32>(config.sample_rate as usize);
        let (over, ended) = mpsc::channel::<Result<(), String>>();
        let failed = over.clone();
        let channels = usize::from(config.channels.max(1));
        let says = move |data: &mut [f32], _: &_| {
            for frame in data.chunks_mut(channels) {
                let next = waiting.try_recv();
                if next == Err(TryRecvError::Disconnected) {
                    let _ = over.send(Ok(()));
                }
                frame.fill(next.unwrap_or(0.0));
            }
        };
        let fails = move |err: Error| {
            if ends(&err) {
                let _ = failed.send(Err(wrong(err)));
            }
        };
        let stream = speaker.build_output_stream(config, says, fails, None);
        let stream = stream.map_err(wrong)?;
        stream.play().map_err(wrong)?;
        std::thread::spawn(move || {
            let mut rate = Rate::new(SAID, config.sample_rate);
            let mut input = std::io::stdin().lock();
            let mut sample = [0; 2];
            let mut goes_on = true;
            while goes_on && input.read_exact(&mut sample).is_ok() {
                let one = f32::from(i16::from_le_bytes(sample)) / f32::from(i16::MAX);
                rate.push(one, |one| goes_on &= tx.send(one).is_ok());
            }
        });
        ended.recv().map_err(|err| err.to_string())??;
        std::thread::sleep(Duration::from_millis(200)); // The device has the last of it still.
        Ok(())
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    /// `seconds` of a tone of `pitch`, at `from` samples a second turned into `to`.
    fn tone(pitch: f32, from: u32, to: u32) -> Vec<f32> {
        let (mut rate, mut out) = (Rate::new(from, to), Vec::new());
        for at in 0..from {
            let angle = at as f32 / from as f32 * pitch * std::f32::consts::TAU;
            rate.push(angle.sin(), |one| out.push(one));
        }
        out
    }

    #[test]
    fn a_tone_keeps_its_length_its_pitch_and_its_loudness_at_another_rate() {
        for (from, to) in [
            (48_000, HEARD),
            (44_100, HEARD),
            (8_000, HEARD),
            (SAID, 48_000),
            (SAID, 44_100),
            (SAID, SAID),
        ] {
            let out = tone(440.0, from, to);
            assert_eq!(out.len(), to as usize, "{from} to {to}");
            let rises = out.windows(2).filter(|two| two[0] < 0.0 && two[1] >= 0.0);
            assert!((438..=441).contains(&rises.count()), "{from} to {to}");
            let loud = out.iter().fold(0f32, |most, one| most.max(one.abs()));
            assert!((0.95..=1.0).contains(&loud), "{from} to {to}: {loud}");
        }
    }
}
