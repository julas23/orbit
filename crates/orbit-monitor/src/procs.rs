//! What runs: read from /proc, without the window (testable).
//!
//! A process belongs to an *application*: the topmost of its ancestors
//! below the session (orbit-core, the user's systemd, init). A terminal's
//! shell and what runs in it are the terminal's; the browser's helpers are
//! the browser's. An ancestor that is only a shell starting one program
//! (`sh -c ghostty`) gives the program's name.

use std::{
    collections::HashMap,
    path::Path,
    time::Instant,
};

/// One process, as last read.
#[derive(Debug, Clone, PartialEq)]
pub struct Process {
    pub pid: i32,
    pub ppid: i32,
    pub uid: u32,
    pub name: String,
    /// The command line, spaces between the words.
    pub command: String,
    /// Processor time used so far, in clock ticks.
    pub ticks: u64,
    /// Resident memory, in bytes.
    pub memory: u64,
}

/// Processes whose children start applications: the session's roots.
const ROOTS: &[&str] = &["orbit-core", "systemd", "init", "orbit-session", "sway", "dbus-daemon", "kthreadd"];
const SHELLS: &[&str] = &["sh", "bash", "dash", "zsh", "fish"];

/// Every process now.
pub fn read_all() -> Vec<Process> {
    let Ok(dir) = std::fs::read_dir("/proc") else {
        return Vec::new();
    };
    dir.flatten()
        .filter_map(|e| e.file_name().to_str()?.parse::<i32>().ok())
        .filter_map(|pid| read(Path::new(&format!("/proc/{pid}")), pid))
        .collect()
}

fn read(dir: &Path, pid: i32) -> Option<Process> {
    let stat = std::fs::read_to_string(dir.join("stat")).ok()?;
    let (name, fields) = parse_stat(&stat)?;
    let status = std::fs::read_to_string(dir.join("status")).unwrap_or_default();
    let uid = status
        .lines()
        .find_map(|l| l.strip_prefix("Uid:"))
        .and_then(|l| l.split_whitespace().next()?.parse().ok())
        .unwrap_or(0);
    let command = std::fs::read(dir.join("cmdline"))
        .map(|bytes| {
            String::from_utf8_lossy(&bytes)
                .split('\0')
                .filter(|w| !w.is_empty())
                .collect::<Vec<_>>()
                .join(" ")
        })
        .unwrap_or_default();
    let field = |i: usize| fields.get(i).and_then(|f| f.parse::<u64>().ok()).unwrap_or(0);
    let name = full_name(name, &command);
    // After the name: state(0) ppid(1) … utime(11) stime(12) … rss(21).
    Some(Process {
        pid,
        ppid: field(1) as i32,
        uid,
        name,
        command,
        ticks: field(11) + field(12),
        memory: field(21) * page_size(),
    })
}

/// The name and the fields after it, of a `/proc/PID/stat` line (the
/// name, in parentheses, may hold spaces and parentheses).
pub fn parse_stat(stat: &str) -> Option<(String, Vec<&str>)> {
    let open = stat.find('(')?;
    let close = stat.rfind(')')?;
    let name = stat.get(open + 1..close)?.to_owned();
    Some((name, stat.get(close + 2..)?.split_whitespace().collect()))
}

/// The kernel keeps 15 characters of a name (`dbus-run-sessio`): the
/// command's first word, when it starts the same, says it whole.
pub fn full_name(name: String, command: &str) -> String {
    if name.len() < 15 {
        return name;
    }
    let first = command.split(' ').next().unwrap_or("");
    let base = first.rsplit('/').next().unwrap_or(first);
    if base.len() > name.len() && base.starts_with(&name) { base.to_owned() } else { name }
}

fn page_size() -> u64 {
    // SAFETY: sysconf has no memory effects.
    let size = unsafe { libc::sysconf(libc::_SC_PAGESIZE) };
    if size > 0 { size as u64 } else { 4096 }
}

pub fn ticks_per_second() -> f64 {
    // SAFETY: as above.
    let ticks = unsafe { libc::sysconf(libc::_SC_CLK_TCK) };
    if ticks > 0 { ticks as f64 } else { 100.0 }
}

/// The application `pid` belongs to: the pid of its topmost ancestor below
/// a root, and the name to show for it.
pub fn application(pid: i32, by_pid: &HashMap<i32, &Process>) -> (i32, String) {
    let mut at = pid;
    let mut seen = 0;
    while let Some(p) = by_pid.get(&at) {
        let parent = by_pid.get(&p.ppid);
        let parent_is_root = parent.is_none_or(|parent| ROOTS.contains(&parent.name.as_str()) || parent.pid <= 1);
        if parent_is_root || seen > 64 {
            break;
        }
        at = p.ppid;
        seen += 1;
    }
    let Some(top) = by_pid.get(&at) else {
        return (pid, String::new());
    };
    // `sh -c program`: the program's name.
    if SHELLS.contains(&top.name.as_str()) {
        let children: Vec<&&Process> = by_pid.values().filter(|p| p.ppid == top.pid).collect();
        if let [only] = children.as_slice() {
            return (top.pid, only.name.clone());
        }
    }
    (top.pid, top.name.clone())
}

/// The use of an application or a process, between two readings.
#[derive(Debug, Clone, Default, PartialEq)]
pub struct Use {
    /// Processor, in percent of one core (four busy cores: 400).
    pub cpu: f64,
    pub memory: u64,
}

/// Readings over time: the processor use comes from the ticks counted
/// between one and the next.
pub struct Sampler {
    last: HashMap<i32, u64>,
    when: Option<Instant>,
    ticks: f64,
}

/// An application with its processes.
#[derive(Debug, Clone)]
pub struct App {
    pub key: i32,
    pub name: String,
    pub processes: Vec<(Process, Use)>,
    pub total: Use,
}

impl Default for Sampler {
    fn default() -> Self {
        Self {
            last: HashMap::new(),
            when: None,
            ticks: ticks_per_second(),
        }
    }
}

impl Sampler {
    /// The applications now, of user `uid` (all users with `None`),
    /// busiest first.
    pub fn sample(&mut self, uid: Option<u32>) -> Vec<App> {
        let processes = read_all();
        let now = Instant::now();
        let seconds = self.when.map_or(0.0, |w| now.duration_since(w).as_secs_f64());
        self.when = Some(now);
        let by_pid: HashMap<i32, &Process> = processes.iter().map(|p| (p.pid, p)).collect();
        let mut apps: HashMap<i32, App> = HashMap::new();
        let mut last = HashMap::new();
        for p in &processes {
            last.insert(p.pid, p.ticks);
            if uid.is_some_and(|u| u != p.uid) {
                continue;
            }
            let cpu = match self.last.get(&p.pid) {
                Some(before) if seconds > 0.0 => p.ticks.saturating_sub(*before) as f64 / self.ticks / seconds * 100.0,
                _ => 0.0,
            };
            let usage = Use { cpu, memory: p.memory };
            let (key, name) = application(p.pid, &by_pid);
            let app = apps.entry(key).or_insert_with(|| App {
                key,
                name,
                processes: Vec::new(),
                total: Use::default(),
            });
            app.total.cpu += usage.cpu;
            app.total.memory += usage.memory;
            app.processes.push((p.clone(), usage));
        }
        self.last = last;
        let mut apps: Vec<App> = apps.into_values().filter(|a| !a.name.is_empty()).collect();
        for app in &mut apps {
            app.processes.sort_by(|a, b| b.1.cpu.total_cmp(&a.1.cpu).then(b.1.memory.cmp(&a.1.memory)));
        }
        apps
    }
}

/// The whole machine: processor busy (percent of all of it), memory used
/// and total, in bytes.
#[derive(Debug, Clone, Default)]
pub struct Machine {
    pub cpu: f64,
    pub memory_used: u64,
    pub memory_total: u64,
    pub swap_used: u64,
}

/// Follows /proc/stat's totals between readings.
#[derive(Default)]
pub struct MachineSampler {
    last: Option<(u64, u64)>,
}

impl MachineSampler {
    pub fn sample(&mut self) -> Machine {
        let mut machine = Machine::default();
        if let Some((busy, total)) = std::fs::read_to_string("/proc/stat").ok().and_then(|s| cpu_line(&s)) {
            if let Some((b0, t0)) = self.last
                && total > t0
            {
                machine.cpu = (busy - b0) as f64 / (total - t0) as f64 * 100.0;
            }
            self.last = Some((busy, total));
        }
        let info = std::fs::read_to_string("/proc/meminfo").unwrap_or_default();
        let kb = |key: &str| {
            info.lines()
                .find_map(|l| l.strip_prefix(key))
                .and_then(|l| l.trim().trim_end_matches("kB").trim().parse::<u64>().ok())
                .unwrap_or(0)
                * 1024
        };
        machine.memory_total = kb("MemTotal:");
        machine.memory_used = machine.memory_total.saturating_sub(kb("MemAvailable:"));
        machine.swap_used = kb("SwapTotal:").saturating_sub(kb("SwapFree:"));
        machine
    }
}

/// (busy, total) ticks of /proc/stat's first line.
pub fn cpu_line(stat: &str) -> Option<(u64, u64)> {
    let line = stat.lines().next()?.strip_prefix("cpu ")?;
    let v: Vec<u64> = line.split_whitespace().filter_map(|f| f.parse().ok()).collect();
    let total: u64 = v.iter().take(8).sum();
    // idle and iowait are not busy.
    let idle = v.get(3).copied().unwrap_or(0) + v.get(4).copied().unwrap_or(0);
    Some((total - idle, total))
}

/// Bytes for people: "512 MB", "1.4 GB".
pub fn size(bytes: u64) -> String {
    const MB: f64 = 1024.0 * 1024.0;
    let mb = bytes as f64 / MB;
    if mb >= 1024.0 {
        format!("{:.1} GB", mb / 1024.0)
    } else if mb >= 10.0 {
        format!("{mb:.0} MB")
    } else {
        format!("{mb:.1} MB")
    }
}

/// Ends `pids`: politely (SIGTERM) or at once (SIGKILL). How many went.
pub fn end(pids: &[i32], force: bool) -> usize {
    let signal = if force { libc::SIGKILL } else { libc::SIGTERM };
    pids.iter()
        // SAFETY: kill(2) has no memory effects.
        .filter(|&&pid| pid > 1 && unsafe { libc::kill(pid, signal) } == 0)
        .count()
}

#[cfg(test)]
mod tests {
    use super::*;

    fn p(pid: i32, ppid: i32, name: &str) -> Process {
        Process {
            pid,
            ppid,
            uid: 1000,
            name: name.into(),
            command: String::new(),
            ticks: 0,
            memory: 0,
        }
    }

    #[test]
    fn stat_with_odd_names() {
        let (name, fields) = parse_stat("42 (Web Content (x)) S 7 42 42 0").unwrap();
        assert_eq!(name, "Web Content (x)");
        assert_eq!(fields[0], "S");
        assert_eq!(fields[1], "7");
    }

    #[test]
    fn applications() {
        let all = [
            p(1, 0, "systemd"),
            p(10, 1, "orbit-core"),
            p(20, 10, "sh"),
            p(21, 20, "ghostty"),
            p(22, 21, "bash"),
            p(23, 22, "vim"),
            p(30, 10, "orbit-pathfinder"),
            p(31, 30, "WebKitWebProcess"),
            p(40, 1, "pipewire"),
        ];
        let by_pid: HashMap<i32, &Process> = all.iter().map(|p| (p.pid, p)).collect();
        assert_eq!(application(23, &by_pid), (20, "ghostty".into()), "a shell starting one program");
        assert_eq!(application(31, &by_pid), (30, "orbit-pathfinder".into()));
        assert_eq!(application(40, &by_pid), (40, "pipewire".into()));
    }

    #[test]
    fn whole_names() {
        assert_eq!(full_name("dbus-run-sessio".into(), "/usr/bin/dbus-run-session -- x"), "dbus-run-session");
        assert_eq!(full_name("Web Content".into(), "/usr/lib/firefox/firefox -contentproc"), "Web Content");
    }

    #[test]
    fn machine_cpu() {
        assert_eq!(cpu_line("cpu  10 0 10 70 10 0 0 0 0 0\ncpu0 1"), Some((20, 100)));
    }

    #[test]
    fn sizes() {
        assert_eq!(size(5 * 1024 * 1024), "5.0 MB");
        assert_eq!(size(300 * 1024 * 1024), "300 MB");
        assert_eq!(size(3 * 1024 * 1024 * 1024 / 2), "1.5 GB");
    }

    #[test]
    fn reads_itself() {
        let me = read_all().into_iter().find(|p| p.pid == std::process::id() as i32).unwrap();
        assert!(me.memory > 0);
    }
}
