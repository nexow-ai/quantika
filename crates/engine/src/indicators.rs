//! Indicators that update in O(1) per bar, allocating only when made.

/// Simple moving average of the last `n` values.
pub struct Sma {
    window: Vec<f64>,
    next: usize,
    sum: f64,
    filled: bool,
}

impl Sma {
    pub fn new(n: usize) -> Sma {
        Sma {
            window: vec![0.0; n.max(1)],
            next: 0,
            sum: 0.0,
            filled: false,
        }
    }

    pub fn update(&mut self, value: f64) {
        self.sum += value - self.window[self.next];
        self.window[self.next] = value;
        self.next += 1;
        if self.next == self.window.len() {
            self.next = 0;
            self.filled = true;
        }
    }

    /// `None` until `n` values have come.
    pub fn value(&self) -> Option<f64> {
        self.filled.then_some(self.sum / self.window.len() as f64)
    }
}

/// Exponential moving average with smoothing 2 / (n + 1), seeded with the first value.
pub struct Ema {
    alpha: f64,
    value: Option<f64>,
}

impl Ema {
    pub fn new(n: usize) -> Ema {
        Ema {
            alpha: 2.0 / (n.max(1) as f64 + 1.0),
            value: None,
        }
    }

    pub fn update(&mut self, value: f64) {
        self.value = Some(match self.value {
            Some(last) => last + self.alpha * (value - last),
            None => value,
        });
    }

    pub fn value(&self) -> Option<f64> {
        self.value
    }
}

/// Ehlers' Super Smoother: a two-pole low-pass filter that passes cycles longer than `period`
/// bars and cuts shorter ones, with less lag than an average as smooth. Seeded with the first
/// value.
pub struct LowPass {
    c1: f64,
    c2: f64,
    c3: f64,
    last: f64,
    /// The last two values out, newest first.
    out: Option<[f64; 2]>,
}

impl LowPass {
    pub fn new(period: usize) -> LowPass {
        let angle = std::f64::consts::SQRT_2 * std::f64::consts::PI / period.max(1) as f64;
        let a = (-angle).exp();
        let (c2, c3) = (2.0 * a * angle.cos(), -a * a);
        LowPass {
            c1: 1.0 - c2 - c3,
            c2,
            c3,
            last: 0.0,
            out: None,
        }
    }

    pub fn update(&mut self, value: f64) {
        let ([one, two], last) = match self.out {
            Some(out) => (out, self.last),
            None => ([value; 2], value),
        };
        let next = self.c1 * (value + last) / 2.0 + self.c2 * one + self.c3 * two;
        (self.out, self.last) = (Some([next, one]), value);
    }

    pub fn value(&self) -> Option<f64> {
        self.out.map(|[newest, _]| newest)
    }
}

/// Wilder's relative strength index of the last `n` changes, from 0, every change a fall, to
/// 100, every one a rise: their averages, seeded with the first `n`'s and smoothed by 1 / `n`.
pub struct Rsi {
    n: f64,
    last: Option<f64>,
    /// The changes so far, until there are `n`, and the average rise and fall.
    seen: usize,
    rise: f64,
    fall: f64,
}

impl Rsi {
    pub fn new(n: usize) -> Rsi {
        Rsi {
            n: n.max(1) as f64,
            last: None,
            seen: 0,
            rise: 0.0,
            fall: 0.0,
        }
    }

    pub fn update(&mut self, value: f64) {
        let Some(last) = self.last.replace(value) else {
            return;
        };
        let (rise, fall) = ((value - last).max(0.0), (last - value).max(0.0));
        self.seen += 1;
        // An average of the first `n`, then smoothed.
        let weight = (self.seen as f64).min(self.n);
        self.rise += (rise - self.rise) / weight;
        self.fall += (fall - self.fall) / weight;
    }

    /// `None` until `n` changes have come; 50 if none of them was one.
    pub fn value(&self) -> Option<f64> {
        if (self.seen as f64) < self.n {
            return None;
        }
        Some(match self.rise + self.fall {
            0.0 => 50.0,
            moved => 100.0 * self.rise / moved,
        })
    }
}

/// How many standard deviations of the last `n` values the last of them is from their mean.
pub struct ZScore {
    window: Vec<f64>,
    next: usize,
    filled: bool,
    sum: f64,
    squares: f64,
}

impl ZScore {
    pub fn new(n: usize) -> ZScore {
        ZScore {
            window: vec![0.0; n.max(2)],
            next: 0,
            filled: false,
            sum: 0.0,
            squares: 0.0,
        }
    }

    pub fn update(&mut self, value: f64) {
        let old = self.window[self.next];
        // ponytail: running sums lose digits on prices far above their spread (a million and
        // cents); sum over the window in `value` if that's ever needed.
        self.sum += value - old;
        self.squares += value * value - old * old;
        self.window[self.next] = value;
        self.next = (self.next + 1) % self.window.len();
        self.filled |= self.next == 0;
    }

    /// `None` until `n` values have come, or while they're all the same.
    pub fn value(&self) -> Option<f64> {
        if !self.filled {
            return None;
        }
        let n = self.window.len() as f64;
        let mean = self.sum / n;
        let deviation = (self.squares / n - mean * mean).max(0.0).sqrt();
        let last = self.window[(self.next + self.window.len() - 1) % self.window.len()];
        (deviation > 1e-12 * mean.abs().max(1.0)).then_some((last - mean) / deviation)
    }
}

/// Wilder's average true range of the last `n` bars: how far a bar goes, gaps from the close
/// before it included, averaged like [`Rsi`]'s changes.
pub struct Atr {
    n: f64,
    close: Option<f64>,
    seen: usize,
    value: f64,
}

impl Atr {
    pub fn new(n: usize) -> Atr {
        Atr {
            n: n.max(1) as f64,
            close: None,
            seen: 0,
            value: 0.0,
        }
    }

    pub fn update(&mut self, high: f64, low: f64, close: f64) {
        let range = match self.close.replace(close) {
            Some(before) => high.max(before) - low.min(before),
            None => high - low,
        };
        self.seen += 1;
        self.value += (range - self.value) / (self.seen as f64).min(self.n);
    }

    /// `None` until `n` bars have come.
    pub fn value(&self) -> Option<f64> {
        ((self.seen as f64) >= self.n).then_some(self.value)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn sma_waits_for_its_window_then_slides() {
        let mut sma = Sma::new(3);
        sma.update(1.0);
        sma.update(2.0);
        assert_eq!(sma.value(), None);
        sma.update(3.0);
        assert_eq!(sma.value(), Some(2.0));
        sma.update(10.0);
        assert_eq!(sma.value(), Some(5.0));
    }

    #[test]
    fn ema_starts_at_the_first_value() {
        let mut ema = Ema::new(3);
        ema.update(10.0);
        assert_eq!(ema.value(), Some(10.0));
        ema.update(20.0);
        assert_eq!(ema.value(), Some(15.0));
    }

    #[test]
    fn sma_of_a_zero_window_is_the_last_value() {
        let mut sma = Sma::new(0);
        sma.update(4.0);
        assert_eq!(sma.value(), Some(4.0));
        sma.update(7.0);
        assert_eq!(sma.value(), Some(7.0));
    }

    #[test]
    fn ema_converges_to_a_constant_input() {
        let mut ema = Ema::new(10);
        ema.update(0.0);
        for _ in 0..500 {
            ema.update(50.0);
        }
        assert!((ema.value().unwrap() - 50.0).abs() < 1e-9);
    }

    #[test]
    fn rsi_averages_rises_against_falls_then_smooths() {
        let mut rsi = Rsi::new(2);
        for close in [1.0, 2.0] {
            rsi.update(close);
            assert_eq!(rsi.value(), None);
        }
        // Rises of 1 and 1: all rises.
        rsi.update(3.0);
        assert_eq!(rsi.value(), Some(100.0));
        // A fall of 1: rises (1 + 0) / 2, falls (0 + 1) / 2.
        rsi.update(2.0);
        assert_eq!(rsi.value(), Some(50.0));
        // Another: rises 0.25, falls 0.75.
        rsi.update(1.0);
        assert_eq!(rsi.value(), Some(25.0));
        let mut flat = Rsi::new(3);
        for _ in 0..5 {
            flat.update(7.0);
        }
        assert_eq!(flat.value(), Some(50.0));
    }

    #[test]
    fn z_score_is_the_last_value_s_distance_from_the_window_s_mean() {
        let mut z = ZScore::new(3);
        z.update(1.0);
        z.update(2.0);
        assert_eq!(z.value(), None);
        // Mean 2, deviation √(2/3).
        z.update(3.0);
        let expected = 1.0 / (2.0f64 / 3.0).sqrt();
        assert!((z.value().unwrap() - expected).abs() < 1e-12);
        z.update(4.0);
        assert!((z.value().unwrap() - expected).abs() < 1e-9);
        z.update(1.0);
        // 3, 4, 1: mean 8/3, deviation √(14/9).
        let expected = (1.0 - 8.0 / 3.0) / (14.0f64 / 9.0).sqrt();
        assert!((z.value().unwrap() - expected).abs() < 1e-9);
        for _ in 0..3 {
            z.update(5.0);
        }
        assert_eq!(z.value(), None, "no spread, no distance");
    }

    #[test]
    fn atr_counts_gaps_from_the_close_before() {
        let mut atr = Atr::new(2);
        atr.update(10.0, 8.0, 9.0);
        assert_eq!(atr.value(), None);
        atr.update(11.0, 9.0, 10.0);
        assert_eq!(atr.value(), Some(2.0));
        // A gap up: from the close before, 10, to the high, 15.
        atr.update(15.0, 12.0, 14.0);
        assert_eq!(atr.value(), Some(3.5));
    }

    #[test]
    fn low_pass_keeps_the_trend_and_cuts_the_wiggle() {
        let mut low = LowPass::new(10);
        assert_eq!(low.value(), None);
        low.update(7.0);
        assert_eq!(low.value(), Some(7.0));
        // A constant passes as it is.
        for _ in 0..10 {
            low.update(7.0);
        }
        assert!((low.value().unwrap() - 7.0).abs() < 1e-9);
        // 0, 10, 0, 10…: the shortest cycle there is, all cut, leaving its middle.
        for at in 0..400 {
            low.update(if at % 2 == 0 { 0.0 } else { 10.0 });
        }
        assert!(
            (low.value().unwrap() - 5.0).abs() < 1e-6,
            "{:?}",
            low.value()
        );
    }
}
