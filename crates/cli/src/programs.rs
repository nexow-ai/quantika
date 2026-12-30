//! The programs that run on this computer, by their process ids.

use std::path::{Path, PathBuf};

use sysinfo::{Pid, Process, ProcessRefreshKind, ProcessesToUpdate, System, UpdateKind};

/// What `asks` says of process `pid`, or `None` once it has ended.
fn look<T>(pid: u32, what: ProcessRefreshKind, asks: impl FnOnce(&Process) -> T) -> Option<T> {
    let pid = Pid::from_u32(pid);
    let mut system = System::new();
    system.refresh_processes_specifics(ProcessesToUpdate::Some(&[pid]), false, what);
    system.process(pid).map(asks)
}

pub fn alive(pid: u32) -> bool {
    look(pid, ProcessRefreshKind::nothing(), |_| ()).is_some()
}

/// Whether process `pid` was started with `word` among its words.
pub fn started_with(pid: u32, word: &str) -> bool {
    let what = ProcessRefreshKind::nothing().with_cmd(UpdateKind::Always);
    let has = |of: &Process| {
        let mut words = of.cmd().iter();
        words.any(|one| one.to_string_lossy().contains(word))
    };
    look(pid, what, has).unwrap_or_default()
}

/// The folder process `pid` works in.
pub fn folder(pid: u32) -> Option<PathBuf> {
    let what = ProcessRefreshKind::nothing().with_cwd(UpdateKind::Always);
    look(pid, what, |of| of.cwd().map(Path::to_owned)).flatten()
}

/// Whether process `pid` is `from`, or was started by it however far down. A process whose parent
/// ended is taken by another, and isn't `from`'s any more. On Windows it goes on naming the one that
/// ended, whose number another may have since: that one started after it, so it's no parent.
pub fn descends(mut pid: u32, from: u32) -> bool {
    let mut born = u64::MAX;
    for _ in 0..256 {
        let born_and_parent = |of: &Process| (of.start_time(), of.parent());
        let Some((started, parent)) = look(pid, ProcessRefreshKind::nothing(), born_and_parent)
        else {
            return false;
        };
        if started > born {
            return false;
        }
        if pid == from {
            return true;
        }
        match parent {
            Some(parent) if pid > 1 => (pid, born) = (parent.as_u32(), started),
            _ => return false,
        }
    }
    false
}
