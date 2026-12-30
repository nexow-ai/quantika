//! What each system does its own way: where Quantika's files go, folders and files only the user
//! opens, sockets between programs here, and programs started apart, alone or in this one's place.

use std::fs::{File, Metadata};
use std::io::{self, PipeReader, PipeWriter};
#[cfg(unix)]
pub use std::os::unix::net::{UnixListener, UnixStream};
use std::path::{Path, PathBuf};
use std::process::{Child, Command, Output, Stdio};
use std::sync::mpsc::{self, RecvTimeoutError};
use std::thread;
use std::time::Duration;

/// Windows has these sockets too, but Rust's library leaves them out there.
#[cfg(windows)]
pub use uds_windows::{UnixListener, UnixStream};

#[cfg(unix)]
pub use unix::{
    NOWHERE, apart, echo, link, me, mine, named, over_pipes, peer, private_file, private_folder,
    replace, shell, stop, tty,
};
#[cfg(windows)]
pub use windows::{
    NOWHERE, apart, echo, link, me, mine, named, over_pipes, peer, private_file, private_folder,
    replace, shell, stop, tty,
};

/// Quantika's settings: `$XDG_CONFIG_HOME/quantika`, else `~/.config/quantika`,
/// `~/Library/Application Support/Quantika` on macOS or `%APPDATA%\Quantika` on Windows.
pub fn settings() -> PathBuf {
    folder("XDG_CONFIG_HOME", ".config/quantika", "")
}

/// Quantika's own data: `$XDG_DATA_HOME/quantika`, else `~/.local/share/quantika`, or `data` in
/// the settings' folder on macOS and Windows.
pub fn data() -> PathBuf {
    folder("XDG_DATA_HOME", ".local/share/quantika", "data")
}

/// The folder in `var` if it's set, on any system, or else `linux` in the home folder, or `inside`
/// the one that macOS or Windows gives an app.
fn folder(var: &str, linux: &str, inside: &str) -> PathBuf {
    if let Some(base) = std::env::var_os(var).filter(|dir| !dir.is_empty()) {
        return PathBuf::from(base).join("quantika");
    }
    let home = std::env::home_dir().unwrap_or_else(|| PathBuf::from("."));
    let apps = match (cfg!(target_os = "macos"), std::env::var_os("APPDATA")) {
        (true, _) => home.join("Library/Application Support"),
        (_, Some(apps)) if cfg!(windows) => PathBuf::from(apps),
        _ if cfg!(windows) => home.join("AppData").join("Roaming"),
        _ => return home.join(linux),
    };
    match inside {
        "" => apps.join("Quantika"),
        inside => apps.join("Quantika").join(inside),
    }
}

/// `path` in full, with no links left in it, as `canonicalize`; but on Windows as people and most
/// programs write one, without the `\\?\` that would start it.
pub fn real(path: &Path) -> io::Result<PathBuf> {
    let full = path.canonicalize()?;
    let short = (full.to_str())
        .filter(|_| cfg!(windows))
        .and_then(|full| full.strip_prefix(r"\\?\"))
        .filter(|rest| rest.as_bytes().get(1) == Some(&b':'))
        .map(PathBuf::from);
    Ok(short.unwrap_or(full))
}

/// The first `program` in the folders `path` lists, as PATH does.
pub fn on_path(path: &std::ffi::OsStr, program: &str) -> Option<PathBuf> {
    let file = format!("{program}{}", std::env::consts::EXE_SUFFIX);
    (std::env::split_paths(path))
        .map(|dir| dir.join(&file))
        .find(|path| path.is_file())
}

/// Opens `what`, an address or a folder, with the program the system opens it with.
pub fn open(what: &str) -> io::Result<()> {
    let mut words = match (cfg!(windows), cfg!(target_os = "macos")) {
        // By no shell, which would read an address's `&` as its own.
        (true, _) => vec!["rundll32", "url.dll,FileProtocolHandler"],
        (_, true) => vec!["open"],
        _ => vec!["xdg-open"],
    };
    words.push(what);
    let mut command = Command::new(words[0]);
    command.args(&words[1..]).stdin(Stdio::null());
    let mut child = command
        .stdout(Stdio::null())
        .stderr(Stdio::null())
        .spawn()?;
    thread::spawn(move || child.wait()); // Not left a zombie.
    Ok(())
}

/// What `command` says, with no terminal to ask anything on, nor longer than `within` to say it:
/// then it's stopped, with all that it started.
pub fn alone(command: &mut Command, within: Duration) -> io::Result<Output> {
    #[cfg(unix)]
    unix::detach(command);
    #[cfg(windows)]
    windows::detach(command);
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

#[cfg(unix)]
mod unix {
    use std::os::fd::AsRawFd;
    use std::os::unix::fs::{DirBuilderExt, MetadataExt, OpenOptionsExt, PermissionsExt};
    use std::os::unix::process::CommandExt;

    use super::*;

    /// A file that keeps nothing.
    pub const NOWHERE: &str = "/dev/null";

    /// The words that run `script`.
    pub fn shell(script: &str) -> Vec<&str> {
        vec!["/bin/sh", "-c", script]
    }

    /// The number of the user this runs as.
    pub fn me() -> Option<u32> {
        // SAFETY: it only says who runs this.
        Some(unsafe { libc::getuid() })
    }

    /// Whether the file `of` tells of is this user's.
    pub fn mine(of: &Metadata) -> bool {
        Some(of.uid()) == me()
    }

    /// Starts `program`, a Chrome, with `args` and `--remote-debugging-pipe`, as `set` has it,
    /// and returns the pipes it's spoken to over. What it says as errors is piped too.
    pub fn over_pipes(
        program: &Path,
        args: &[String],
        set: impl FnOnce(&mut Command),
    ) -> io::Result<(Child, PipeWriter, PipeReader)> {
        let ((hears, input), (output, says)) = (io::pipe()?, io::pipe()?);
        // Chrome reads its descriptor 3 and writes to 4: this one's stdin and stdout.
        let script = r#"exec "$0" "$@" 3<&0 4>&1 </dev/null >/dev/null"#;
        let mut command = Command::new("/bin/sh");
        command.args(["-c", script]).arg(program).args(args);
        set(&mut command);
        let command = command.stdin(hears).stdout(says).stderr(Stdio::piped());
        Ok((command.spawn()?, input, output))
    }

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

/// The same on Windows, where what's in the user's own folders is already closed to the others.
#[cfg(windows)]
mod windows {
    use std::os::windows::io::{AsRawHandle, AsRawSocket};
    use std::os::windows::process::CommandExt;

    use windows_sys::Win32::Foundation::{HANDLE_FLAG_INHERIT, SetHandleInformation};
    use windows_sys::Win32::Networking::WinSock::{SIO_AF_UNIX_GETPEERPID, WSAIoctl};
    use windows_sys::Win32::System::Console::{
        ENABLE_ECHO_INPUT, GetConsoleMode, GetStdHandle, STD_INPUT_HANDLE, SetConsoleMode,
    };
    use windows_sys::Win32::System::Threading::{CREATE_NEW_PROCESS_GROUP, CREATE_NO_WINDOW};

    use super::*;

    pub const NOWHERE: &str = "NUL";

    pub fn shell(script: &str) -> Vec<&str> {
        vec!["cmd", "/D", "/C", script]
    }

    /// Users have no number there.
    pub fn me() -> Option<u32> {
        None
    }

    /// Only this user writes in the folders this is asked of.
    pub fn mine(_of: &Metadata) -> bool {
        true
    }

    pub fn over_pipes(
        program: &Path,
        args: &[String],
        set: impl FnOnce(&mut Command),
    ) -> io::Result<(Child, PipeWriter, PipeReader)> {
        let ((hears, input), (output, says)) = (io::pipe()?, io::pipe()?);
        let (hears_at, says_at) = (hears.as_raw_handle(), says.as_raw_handle());
        // ponytail: another program started in this moment would hold them too, and Chrome's end
        // would go unseen until it ends. A list of the handles each may have would stop that.
        for handle in [hears_at, says_at] {
            // SAFETY: the pipes are open, and only these marks of theirs change.
            let done =
                unsafe { SetHandleInformation(handle, HANDLE_FLAG_INHERIT, HANDLE_FLAG_INHERIT) };
            if done == 0 {
                return Err(io::Error::last_os_error());
            }
        }
        let (hears_at, says_at) = (hears_at as usize, says_at as usize);
        let mut command = Command::new(program);
        (command.args(args)).arg(format!("--remote-debugging-io-pipes={hears_at},{says_at}"));
        set(&mut command);
        let command = command.stdin(Stdio::null()).stdout(Stdio::null());
        let child = command.stderr(Stdio::piped()).spawn()?;
        drop((hears, says));
        Ok((child, input, output))
    }

    pub fn private_folder(dir: &Path) -> io::Result<()> {
        std::fs::create_dir_all(dir)
    }

    pub fn private_file(path: &Path) -> io::Result<File> {
        File::create(path)
    }

    /// Copies what the link `from` is to: links need rights here that most users don't have.
    pub fn link(from: &Path, to: &Path) -> io::Result<()> {
        std::fs::copy(from, to).map(drop)
    }

    pub fn apart(command: &mut Command) -> &mut Command {
        command.creation_flags(CREATE_NEW_PROCESS_GROUP | CREATE_NO_WINDOW)
    }

    pub fn detach(command: &mut Command) {
        apart(command);
    }

    pub fn stop(id: u32) {
        let mut kill = Command::new("taskkill");
        kill.args(["/T", "/F", "/PID", &id.to_string()]);
        let _ = kill.stdout(Stdio::null()).stderr(Stdio::null()).status();
    }

    /// Runs `command` and ends as it does: nothing here takes another's place.
    pub fn replace(command: &mut Command) -> io::Error {
        match command.status() {
            Ok(ended) => std::process::exit(ended.code().unwrap_or(1)),
            Err(err) => err,
        }
    }

    pub fn named<'a>(command: &'a mut Command, _name: &str) -> &'a mut Command {
        command
    }

    pub fn tty() -> (PathBuf, PathBuf) {
        ("CONOUT$".into(), "CONIN$".into())
    }

    pub fn echo(on: bool) -> io::Result<()> {
        let mut mode = 0;
        // SAFETY: the handle is this process's own, and `mode` is there to be written.
        let done = unsafe {
            let input = GetStdHandle(STD_INPUT_HANDLE);
            GetConsoleMode(input, &raw mut mode) != 0 && {
                let mode = match on {
                    true => mode | ENABLE_ECHO_INPUT,
                    false => mode & !ENABLE_ECHO_INPUT,
                };
                SetConsoleMode(input, mode) != 0
            }
        };
        done.then_some(()).ok_or_else(io::Error::last_os_error)
    }

    pub fn peer(stream: &UnixStream) -> Option<u32> {
        let (mut pid, mut len) = (0u32, 0u32);
        // SAFETY: the question writes one number, and `len`, how long it is.
        let done = unsafe {
            WSAIoctl(
                stream.as_raw_socket() as _,
                SIO_AF_UNIX_GETPEERPID,
                std::ptr::null(),
                0,
                (&raw mut pid).cast(),
                std::mem::size_of::<u32>() as u32,
                &raw mut len,
                std::ptr::null_mut(),
                None,
            )
        };
        (done == 0 && pid > 0).then_some(pid)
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
