//! What each system does its own way: where Quantika's files go, folders and files only the user
//! opens, sockets between programs here, and programs started apart, alone or in this one's place.

use std::fs::File;
use std::io;
pub use std::os::unix::net::{UnixListener, UnixStream};
use std::path::{Path, PathBuf};
use std::process::{Command, Output, Stdio};
use std::sync::mpsc::{self, RecvTimeoutError};
use std::thread;
use std::time::Duration;

pub use unix::{apart, echo, link, named, peer, private_file, private_folder, replace, stop, tty};

/// Quantika's settings: `$XDG_CONFIG_HOME/quantika`, else `~/.config/quantika`,
/// or `~/Library/Application Support/Quantika` on macOS.
pub fn settings() -> PathBuf {
    folder("XDG_CONFIG_HOME", ".config/quantika", "")
}

/// Quantika's own data: `$XDG_DATA_HOME/quantika`, else `~/.local/share/quantika`, or `data` in
/// the settings' folder on macOS.
pub fn data() -> PathBuf {
    folder("XDG_DATA_HOME", ".local/share/quantika", "data")
}

/// The folder in `var` if it's set, on any system, or else `linux` in the home folder, or `inside`
/// the one that macOS gives an app.
fn folder(var: &str, linux: &str, inside: &str) -> PathBuf {
    if let Some(base) = std::env::var_os(var).filter(|dir| !dir.is_empty()) {
        return PathBuf::from(base).join("quantika");
    }
    let home = std::env::home_dir().unwrap_or_else(|| PathBuf::from("."));
    if !cfg!(target_os = "macos") {
        return home.join(linux);
    }
    let apps = home.join("Library/Application Support");
    match inside {
        "" => apps.join("Quantika"),
        inside => apps.join("Quantika").join(inside),
    }
}

/// What `command` says, with no terminal to ask anything on, nor longer than `within` to say it:
/// then it's stopped, with all that it started.
pub fn alone(command: &mut Command, within: Duration) -> io::Result<Output> {
    unix::detach(command);
    let command = command.stdin(Stdio::null());
    let child = command.stdout(Stdio::piped()).stderr(Stdio::piped());
    let child = child.spawn()?;
    let id = child.id();
    let (done, ended) = mpsc::channel::<()>();
    let watch = thread::spawn(move || {
        if ended.recv_timeout(within) == Err(RecvTimeoutError::Timeout) {
            stop(id);
        }
    });
    let out = child.wait_with_output();
    drop(done);
    let _ = watch.join();
    out
}

mod unix {
    use std::os::fd::AsRawFd;
    use std::os::unix::fs::{DirBuilderExt, OpenOptionsExt, PermissionsExt};
    use std::os::unix::process::CommandExt;

    use super::*;

    /// Makes the folder `dir`, and those it's in, for the user alone, or takes it from the others.
    pub fn private_folder(dir: &Path) -> io::Result<()> {
        (std::fs::DirBuilder::new().recursive(true).mode(0o700)).create(dir)?;
        std::fs::set_permissions(dir, std::fs::Permissions::from_mode(0o700))
    }

    /// Opens the file `path`, empty, for the user alone.
    pub fn private_file(path: &Path) -> io::Result<File> {
        let mut options = File::options();
        options.write(true).create(true).truncate(true).mode(0o600);
        options.open(path)
    }

    /// Links `to` to `target`, as the link `from` is.
    pub fn link(from: &Path, to: &Path) -> io::Result<()> {
        std::os::unix::fs::symlink(std::fs::read_link(from)?, to)
    }

    /// Starts `command` out of this terminal's process group, so closing the terminal or Ctrl+C
    /// there leaves it be.
    pub fn apart(command: &mut Command) -> &mut Command {
        command.process_group(0)
    }

    /// Starts `command` with no terminal at all.
    pub fn detach(command: &mut Command) {
        // SAFETY: setsid may be called between a fork and what it runs, and touches no memory.
        unsafe {
            command.pre_exec(|| match libc::setsid() {
                -1 => Err(io::Error::last_os_error()),
                _ => Ok(()),
            });
        }
    }

    /// Asks the program `id`, started [`apart`], to end, with all that it started.
    pub fn stop(id: u32) {
        if let Ok(group) = i32::try_from(id)
            && group > 1
        {
            // SAFETY: it only sends a signal, to a group that isn't this one's.
            unsafe { libc::kill(-group, libc::SIGTERM) };
        }
    }

    /// Runs `command` in this process's place. Returns only if that fails.
    pub fn replace(command: &mut Command) -> io::Error {
        command.exec()
    }

    /// Has `command` think it was started as `name`.
    pub fn named<'a>(command: &'a mut Command, name: &str) -> &'a mut Command {
        command.arg0(name)
    }

    /// The terminal this runs in: where to write, and where to read.
    pub fn tty() -> (PathBuf, PathBuf) {
        ("/dev/tty".into(), "/dev/tty".into())
    }

    /// Whether the terminal shows what's typed.
    pub fn echo(on: bool) -> io::Result<()> {
        let word = if on { "echo" } else { "-echo" };
        let mut stty = Command::new("stty");
        stty.arg(word).stdin(Stdio::inherit()).status().map(drop)
    }

    /// The process on the other end of `stream`, as the kernel says: what it sends can't change
    /// it.
    pub fn peer(stream: &UnixStream) -> Option<u32> {
        /// What the kernel writes, and which question has it do so.
        #[cfg(target_os = "macos")]
        type Said = libc::pid_t;
        #[cfg(target_os = "macos")]
        const ASKS: (libc::c_int, libc::c_int) = (libc::SOL_LOCAL, libc::LOCAL_PEERPID);
        #[cfg(not(target_os = "macos"))]
        type Said = libc::ucred;
        #[cfg(not(target_os = "macos"))]
        const ASKS: (libc::c_int, libc::c_int) = (libc::SOL_SOCKET, libc::SO_PEERCRED);

        let mut said = std::mem::MaybeUninit::<Said>::zeroed();
        let mut len = std::mem::size_of::<Said>() as libc::socklen_t;
        // SAFETY: the question writes one `Said`, whose size `len` says, and one of zeros is
        // valid.
        let (done, said) = unsafe {
            let (fd, to) = (stream.as_raw_fd(), said.as_mut_ptr().cast());
            let done = libc::getsockopt(fd, ASKS.0, ASKS.1, to, &raw mut len);
            (done, said.assume_init())
        };
        #[cfg(not(target_os = "macos"))]
        let said = said.pid;
        (done == 0)
            .then(|| u32::try_from(said).ok())
            .flatten()
            .filter(|&pid| pid > 0)
    }
}

#[cfg(test)]
mod tests {
    use std::time::Instant;

    use super::*;

    #[test]
    fn a_socket_tells_who_is_on_the_other_end() {
        let path = std::env::temp_dir().join(format!("quantika-peer-{}", std::process::id()));
        let _ = std::fs::remove_file(&path);
        let listener = UnixListener::bind(&path).unwrap();
        let asks = UnixStream::connect(&path).unwrap();
        let (heard, _) = listener.accept().unwrap();
        assert_eq!(peer(&heard), Some(std::process::id()));
        assert_eq!(peer(&asks), Some(std::process::id()));
        std::fs::remove_file(&path).unwrap();
    }

    #[test]
    fn a_program_alone_is_heard_out_or_stopped() {
        let shell = |script: &str| match cfg!(windows) {
            true => {
                let mut cmd = Command::new("cmd");
                cmd.args(["/D", "/C", script]);
                cmd
            }
            false => {
                let mut sh = Command::new("sh");
                sh.args(["-c", script]);
                sh
            }
        };
        let out = alone(&mut shell("echo here"), Duration::from_secs(60)).unwrap();
        assert!(out.status.success() && out.stdout.starts_with(b"here"));

        let (start, waits) = (Instant::now(), ["sleep 60", "ping -n 60 127.0.0.1"]);
        let waits = waits[usize::from(cfg!(windows))];
        let out = alone(&mut shell(waits), Duration::from_millis(300)).unwrap();
        assert!(!out.status.success() && start.elapsed() < Duration::from_secs(30));
    }

    #[cfg(unix)]
    #[test]
    fn what_is_private_is_taken_from_the_others() {
        use std::os::unix::fs::PermissionsExt;
        let dir = std::env::temp_dir().join(format!("quantika-private-{}", std::process::id()));
        std::fs::create_dir_all(&dir).unwrap();
        std::fs::set_permissions(&dir, std::fs::Permissions::from_mode(0o755)).unwrap();
        private_folder(&dir).unwrap();
        drop(private_file(&dir.join("key")).unwrap());
        let mode = |path: &Path| std::fs::metadata(path).unwrap().permissions().mode() & 0o777;
        assert_eq!((mode(&dir), mode(&dir.join("key"))), (0o700, 0o600));
        std::fs::remove_dir_all(&dir).unwrap();
    }
}
