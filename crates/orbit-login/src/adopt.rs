//! The sessions an earlier run of the service opened. They live in
//! logind's scopes, so a stop, a crash or an upgrade of the service leaves
//! them running, each under its worker (`orbit-login --session USER VT
//! COMMAND`, `worker.rs`): found by that in /proc, with nothing written
//! down that could be out of date.

use std::{
    fs,
    os::{fd::FromRawFd, fd::OwnedFd, unix::fs::MetadataExt},
    path::Path,
    time::Duration,
};

/// A worker still running.
#[derive(Debug, PartialEq)]
pub struct Worker {
    pub pid: u32,
    pub user: String,
    pub vt: u32,
    pub command: String,
}

/// Every worker alive. Only root's processes running this very program
/// count: anyone can write any command line.
pub fn workers(exe: &Path) -> Vec<Worker> {
    let Ok(entries) = fs::read_dir("/proc") else {
        return Vec::new();
    };
    entries
        .flatten()
        .filter_map(|entry| {
            let pid = entry.file_name().to_str()?.parse().ok()?;
            let dir = entry.path();
            if entry.metadata().ok()?.uid() != 0 || !same_program(&fs::read_link(dir.join("exe")).ok()?, exe) {
                return None;
            }
            parse(pid, &fs::read(dir.join("cmdline")).ok()?)
        })
        .collect()
}

/// An upgrade replaced the file a running worker was started from.
fn same_program(running: &Path, exe: &Path) -> bool {
    let name = running.to_string_lossy();
    Path::new(name.strip_suffix(" (deleted)").unwrap_or(&name)) == exe
}

fn parse(pid: u32, cmdline: &[u8]) -> Option<Worker> {
    let text = std::str::from_utf8(cmdline).ok()?;
    let args: Vec<&str> = text.strip_suffix('\0')?.split('\0').collect();
    let [_, "--session", user, vt, command] = args[..] else {
        return None;
    };
    Some(Worker {
        pid,
        user: user.to_owned(),
        vt: vt.parse().ok()?,
        command: command.to_owned(),
    })
}

impl Worker {
    /// logind's id of its session.
    pub fn session_id(&self) -> Option<String> {
        scope(&fs::read_to_string(format!("/proc/{}/cgroup", self.pid)).ok()?)
    }

    /// What it runs: its only child.
    pub fn core(&self) -> Option<u32> {
        let pid = self.pid;
        fs::read_to_string(format!("/proc/{pid}/task/{pid}/children"))
            .ok()?
            .split_whitespace()
            .next()?
            .parse()
            .ok()
    }

    /// How long ago it started.
    pub fn age(&self) -> Option<Duration> {
        let stat = fs::read_to_string(format!("/proc/{}/stat", self.pid)).ok()?;
        // After the name, in parentheses, which may hold anything: the
        // state is the 3rd field, the start the 22nd.
        let start: f64 = stat.rsplit_once(')')?.1.split_whitespace().nth(19)?.parse().ok()?;
        let uptime: f64 = fs::read_to_string("/proc/uptime")
            .ok()?
            .split_whitespace()
            .next()?
            .parse()
            .ok()?;
        // Safety: no memory.
        let ticks = unsafe { libc::sysconf(libc::_SC_CLK_TCK) } as f64;
        Duration::try_from_secs_f64(uptime - start / ticks).ok()
    }

    /// A handle that tells when it ends (it is no child of this process).
    pub fn handle(&self) -> std::io::Result<OwnedFd> {
        // Safety: a new descriptor, or -1.
        let fd = unsafe { libc::syscall(libc::SYS_pidfd_open, self.pid, 0) };
        if fd < 0 {
            return Err(std::io::Error::last_os_error());
        }
        // Safety: just opened, no one else's.
        Ok(unsafe { OwnedFd::from_raw_fd(fd as i32) })
    }
}

/// `…/session-3.scope` of a cgroup file: `3`.
fn scope(cgroup: &str) -> Option<String> {
    let unit = cgroup.lines().find_map(|l| l.rsplit_once('/'))?.1;
    Some(unit.strip_prefix("session-")?.strip_suffix(".scope")?.to_owned())
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn workers_by_their_command_line() {
        let worker = parse(7, b"/usr/bin/orbit-login\0--session\0ana\x001\0orbit-core --locked\0");
        assert_eq!(
            worker,
            Some(Worker {
                pid: 7,
                user: "ana".into(),
                vt: 1,
                command: "orbit-core --locked".into()
            })
        );
        assert_eq!(parse(7, b"/usr/bin/orbit-login\0"), None);
        assert_eq!(parse(7, b"/usr/bin/orbit-login\0--check\0ana\0"), None);
        assert_eq!(parse(7, b""), None);
    }

    #[test]
    fn the_program_after_an_upgrade() {
        let exe = Path::new("/usr/bin/orbit-login");
        assert!(same_program(exe, exe));
        assert!(same_program(Path::new("/usr/bin/orbit-login (deleted)"), exe));
        assert!(!same_program(Path::new("/home/ana/orbit-login"), exe));
    }

    #[test]
    fn the_session_of_a_scope() {
        assert_eq!(
            scope("0::/user.slice/user-1000.slice/session-3.scope\n").as_deref(),
            Some("3")
        );
        assert_eq!(scope("0::/system.slice/orbit-login.service\n"), None);
    }

    #[test]
    fn this_process_has_an_age() {
        let me = Worker {
            pid: std::process::id(),
            user: String::new(),
            vt: 0,
            command: String::new(),
        };
        assert!(me.age().is_some_and(|age| age < Duration::from_secs(3600)));
        assert!(me.handle().is_ok());
    }
}
