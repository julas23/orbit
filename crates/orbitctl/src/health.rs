//! `orbitctl health`: the session at a glance, for the daily debugging of
//! an alpha (docs/improvements.md, "Modo de diagnóstico rápido").
//!
//!   orbitctl health [--json]
//!
//! - **orbit-core**: reachable over its IPC, its version, monitors and
//!   workspaces.
//! - **Components**: every Orbit process (and what the session leans on:
//!   PipeWire, WirePlumber, the portals, XWayland, WebKit's processes)
//!   with how long it has run, its memory (PSS, what it alone costs) and
//!   its CPU now (over half a second) and on average since it started;
//!   the ones a session should have and does not, as missing.
//! - **Configuration**: each YAML of `~/.config/orbit` read (core.yaml by
//!   `orbit-core --check`, which knows its keys), the error and its line.
//! - **Recent problems**: the last warnings and errors of the logs Orbit
//!   writes in `~/.local/state/orbit`.
//!
//! Nothing here needs root or changes anything.

use std::{
    collections::BTreeMap,
    fs,
    os::unix::fs::MetadataExt,
    path::{Path, PathBuf},
    process::{Command, ExitCode},
    time::Duration,
};

use orbit_ipc::{Connection, GET_OUTPUTS, GET_VERSION, GET_WORKSPACES};
use serde_json::{Value, json};

/// Clock ticks per second of /proc's times: 100 on every architecture
/// Debian ships for (USER_HZ).
const TICKS: f64 = 100.0;

/// What a running Orbit session has; missing ones are said.
const EXPECTED: &[&str] = &[
    "orbit-core",
    "orbit-panel",
    "orbit-dock",
    "orbit-notify",
    "pipewire",
    "wireplumber",
];

/// Other programs worth showing beside Orbit's own.
const ALSO: &[&str] = &[
    "pipewire",
    "pipewire-pulse",
    "wireplumber",
    "xdg-desktop-portal",
    "xdg-desktop-por", // comm is cut at 15 characters
    "Xwayland",
    "WebKitWebProces",
    "WebKitNetworkPr",
    "gnome-keyring-d",
];

/// Lines of each log looked at, from its end.
const LOG_TAIL: usize = 4000;
/// Problems shown per log.
const LOG_SHOWN: usize = 5;

pub fn main(args: &[String]) -> ExitCode {
    let json = args.iter().any(|a| a == "--json");
    if args.iter().any(|a| a == "-h" || a == "--help") {
        println!("Usage: orbitctl health [--json]");
        return ExitCode::SUCCESS;
    }
    let report = json!({
        "core": core(),
        "components": components(),
        "config": config(),
        "problems": problems(),
    });
    if json {
        println!("{}", serde_json::to_string_pretty(&report).unwrap_or_default());
    } else {
        print_text(&report);
    }
    ExitCode::SUCCESS
}

// ------------------------------------------------------------------ core

fn core() -> Value {
    let mut conn = match Connection::open_or_discover() {
        Ok(c) => c,
        Err(err) => return json!({ "reachable": false, "error": err.to_string() }),
    };
    let ask = |conn: &mut Connection, kind| {
        conn.request(kind, "")
            .ok()
            .and_then(|r| serde_json::from_slice::<Value>(&r).ok())
    };
    let version = ask(&mut conn, GET_VERSION);
    let outputs = ask(&mut conn, GET_OUTPUTS).unwrap_or(Value::Null);
    let workspaces = ask(&mut conn, GET_WORKSPACES).unwrap_or(Value::Null);
    let outputs: Vec<Value> = outputs
        .as_array()
        .map(|list| {
            list.iter()
                .map(|o| {
                    let mode = &o["current_mode"];
                    json!({
                        "name": o["name"],
                        "active": o["active"],
                        "mode": format!(
                            "{}x{}@{:.0}",
                            mode["width"].as_i64().unwrap_or(0),
                            mode["height"].as_i64().unwrap_or(0),
                            mode["refresh"].as_f64().unwrap_or(0.0) / 1000.0
                        ),
                        "scale": o["scale"],
                    })
                })
                .collect()
        })
        .unwrap_or_default();
    json!({
        "reachable": true,
        "version": version.as_ref().and_then(|v| v["human_readable"].as_str()).unwrap_or("?"),
        "outputs": outputs,
        "workspaces": workspaces.as_array().map_or(0, Vec::len),
    })
}

// ------------------------------------------------------------ components

struct Proc {
    pid: u32,
    name: String,
    mine: bool,
    started: f64,
    ticks: f64,
    memory_kb: Option<u64>,
}

fn components() -> Value {
    let me = fs::metadata("/proc/self").map(|m| m.uid()).unwrap_or(u32::MAX);
    let uptime = fs::read_to_string("/proc/uptime")
        .ok()
        .and_then(|s| s.split_whitespace().next()?.parse::<f64>().ok())
        .unwrap_or(0.0);
    let first = scan(me);
    std::thread::sleep(Duration::from_millis(500));
    let second = scan(me);
    let mut out = Vec::new();
    for p in &second {
        let before = first.iter().find(|q| q.pid == p.pid).map_or(p.ticks, |q| q.ticks);
        let alive = (uptime - p.started).max(0.001);
        out.push(json!({
            "name": p.name,
            "pid": p.pid,
            "user": if p.mine { "me" } else { "other" },
            "running_s": alive.round(),
            "memory_kb": p.memory_kb,
            "cpu_now": ((p.ticks - before) / TICKS / 0.5 * 100.0 * 10.0).round() / 10.0,
            "cpu_average": (p.ticks / TICKS / alive * 100.0 * 10.0).round() / 10.0,
        }));
    }
    let missing: Vec<&str> = EXPECTED
        .iter()
        .copied()
        .filter(|name| !second.iter().any(|p| p.name == *name))
        .collect();
    json!({ "running": out, "missing": missing })
}

/// The Orbit processes, and the others of `ALSO` that are this user's.
fn scan(me: u32) -> Vec<Proc> {
    let mut found = Vec::new();
    let Ok(dir) = fs::read_dir("/proc") else {
        return found;
    };
    for entry in dir.flatten() {
        let Ok(pid) = entry.file_name().to_string_lossy().parse::<u32>() else {
            continue;
        };
        let base = entry.path();
        let Ok(name) = fs::read_to_string(base.join("comm")) else {
            continue;
        };
        let name = name.trim().to_string();
        let mine = fs::metadata(&base).map(|m| m.uid() == me).unwrap_or(false);
        let orbit = name.starts_with("orbit-") || name == "orbitctl";
        if name == "orbitctl" || !(orbit || (mine && ALSO.contains(&name.as_str()))) {
            continue;
        }
        let Some((started, ticks)) = stat_times(&base) else {
            continue;
        };
        found.push(Proc {
            pid,
            name: full_name(&base, name),
            mine,
            started,
            ticks,
            memory_kb: memory(&base),
        });
    }
    found.sort_by(|a, b| a.name.cmp(&b.name).then(a.pid.cmp(&b.pid)));
    found
}

/// The program's name past comm's 15 characters, from its command line.
fn full_name(base: &Path, comm: String) -> String {
    if comm.len() < 15 {
        return comm;
    }
    fs::read(base.join("cmdline"))
        .ok()
        .and_then(|raw| {
            let first = raw.split(|b| *b == 0).next()?.to_vec();
            let path = String::from_utf8(first).ok()?;
            Path::new(&path).file_name().map(|n| n.to_string_lossy().into_owned())
        })
        .filter(|n| n.starts_with(&comm))
        .unwrap_or(comm)
}

/// When the process started (seconds after boot) and the CPU it has used
/// (clock ticks), from /proc/PID/stat.
fn stat_times(base: &Path) -> Option<(f64, f64)> {
    let stat = fs::read_to_string(base.join("stat")).ok()?;
    // The name, in parentheses, may hold spaces: count after its end.
    let rest = &stat[stat.rfind(')')? + 2..];
    let fields: Vec<&str> = rest.split_whitespace().collect();
    // Fields 14 and 15 (utime, stime) and 22 (starttime), counted from 1
    // over the whole line; `rest` starts at field 3.
    let utime: f64 = fields.get(11)?.parse().ok()?;
    let stime: f64 = fields.get(12)?.parse().ok()?;
    let start: f64 = fields.get(19)?.parse().ok()?;
    Some((start / TICKS, utime + stime))
}

/// The memory the process alone accounts for (PSS), else its RSS; none
/// when it is another user's.
fn memory(base: &Path) -> Option<u64> {
    let field = |file: &str, key: &str| {
        fs::read_to_string(base.join(file)).ok().and_then(|text| {
            text.lines()
                .find(|l| l.starts_with(key))
                .and_then(|l| l.split_whitespace().nth(1)?.parse().ok())
        })
    };
    field("smaps_rollup", "Pss:").or_else(|| field("status", "VmRSS:"))
}

// ---------------------------------------------------------- configuration

fn config_dir() -> PathBuf {
    std::env::var_os("XDG_CONFIG_HOME")
        .map(PathBuf::from)
        .filter(|p| p.is_absolute())
        .unwrap_or_else(|| PathBuf::from(std::env::var_os("HOME").unwrap_or_default()).join(".config"))
        .join("orbit")
}

fn config() -> Value {
    let dir = config_dir();
    let mut files: Vec<PathBuf> = Vec::new();
    for sub in [dir.clone(), dir.join("modules")] {
        if let Ok(list) = fs::read_dir(&sub) {
            files.extend(
                list.flatten()
                    .map(|e| e.path())
                    .filter(|p| p.extension().is_some_and(|x| x == "yaml" || x == "yml")),
            );
        }
    }
    files.sort();
    let checked: Vec<Value> = files
        .iter()
        .map(|path| {
            let name = path.strip_prefix(&dir).unwrap_or(path).display().to_string();
            match check(path, &name) {
                Ok(()) => json!({ "file": name, "ok": true }),
                Err(err) => json!({ "file": name, "ok": false, "error": err }),
            }
        })
        .collect();
    json!({ "dir": dir.display().to_string(), "files": checked })
}

fn check(path: &Path, name: &str) -> Result<(), String> {
    if name == "core.yaml" {
        // The core knows its keys; a file it refuses would send it to the
        // defaults. An older core without --check: the YAML alone.
        if let Ok(out) = Command::new("orbit-core").arg("--check").arg(path).output()
            && (out.status.success() || !String::from_utf8_lossy(&out.stderr).contains("Usage"))
        {
            if out.status.success() {
                return Ok(());
            }
            let text = String::from_utf8_lossy(&out.stderr).trim().to_string();
            let text = if text.is_empty() {
                String::from_utf8_lossy(&out.stdout).trim().to_string()
            } else {
                text
            };
            return Err(text);
        }
    }
    let text = fs::read_to_string(path).map_err(|e| e.to_string())?;
    serde_yaml_ng::from_str::<serde_yaml_ng::Value>(&text)
        .map(|_| ())
        .map_err(|e| e.to_string())
}

// -------------------------------------------------------------- problems

fn problems() -> Value {
    let state = std::env::var_os("XDG_STATE_HOME")
        .map(PathBuf::from)
        .filter(|p| p.is_absolute())
        .unwrap_or_else(|| PathBuf::from(std::env::var_os("HOME").unwrap_or_default()).join(".local/state"))
        .join("orbit");
    let mut logs: BTreeMap<String, Vec<String>> = BTreeMap::new();
    let mut paths = vec![state.join("core/core.log")];
    if let Ok(list) = fs::read_dir(&state) {
        paths.extend(
            list.flatten()
                .map(|e| e.path())
                .filter(|p| p.extension().is_some_and(|x| x == "log")),
        );
    }
    for path in paths {
        let Ok(text) = fs::read_to_string(&path) else {
            continue;
        };
        let lines: Vec<&str> = text.lines().collect();
        let tail = &lines[lines.len().saturating_sub(LOG_TAIL)..];
        let bad: Vec<String> = tail.iter().filter(|l| is_problem(l)).map(|l| shorten(l)).collect();
        if !bad.is_empty() {
            let name = path.strip_prefix(&state).unwrap_or(&path).display().to_string();
            logs.insert(name, bad[bad.len().saturating_sub(LOG_SHOWN)..].to_vec());
        }
    }
    json!(logs)
}

/// A warning or an error, by the level tracing and env_logger write.
fn is_problem(line: &str) -> bool {
    [" WARN ", " ERROR ", "[WARN ", "[ERROR ", " WARN:", " ERROR:"]
        .iter()
        .any(|level| line.contains(level))
}

fn shorten(line: &str) -> String {
    const MAX: usize = 200;
    if line.chars().count() <= MAX {
        line.to_string()
    } else {
        format!("{}…", line.chars().take(MAX).collect::<String>())
    }
}

// ------------------------------------------------------------------ text

fn print_text(r: &Value) {
    let core = &r["core"];
    println!("orbit-core");
    if core["reachable"].as_bool() == Some(true) {
        println!(
            "  version {}, {} workspaces",
            text(&core["version"]),
            core["workspaces"]
        );
        for o in core["outputs"].as_array().into_iter().flatten() {
            println!(
                "  {:<12} {} ×{} {}",
                text(&o["name"]),
                text(&o["mode"]),
                o["scale"],
                if o["active"].as_bool() == Some(false) {
                    "(off)"
                } else {
                    ""
                }
            );
        }
    } else {
        println!("  not reachable: {}", text(&core["error"]));
    }

    println!("\ncomponents                      pid    running   memory  cpu now  avg");
    for p in r["components"]["running"].as_array().into_iter().flatten() {
        let memory = p["memory_kb"]
            .as_u64()
            .map_or("—".to_string(), |kb| format!("{:.0} MB", kb as f64 / 1024.0));
        println!(
            "  {:<28} {:>6} {:>9} {:>8} {:>7}% {:>4}%",
            text(&p["name"]),
            p["pid"],
            duration(p["running_s"].as_f64().unwrap_or(0.0)),
            memory,
            p["cpu_now"],
            p["cpu_average"],
        );
    }
    let missing: Vec<&str> = r["components"]["missing"]
        .as_array()
        .into_iter()
        .flatten()
        .filter_map(Value::as_str)
        .collect();
    if !missing.is_empty() {
        println!("  missing: {}", missing.join(", "));
    }

    println!("\nconfiguration ({})", text(&r["config"]["dir"]));
    let files = r["config"]["files"].as_array().cloned().unwrap_or_default();
    let bad: Vec<&Value> = files.iter().filter(|f| f["ok"].as_bool() != Some(true)).collect();
    if bad.is_empty() {
        println!("  {} files, all read", files.len());
    } else {
        for f in bad {
            println!("  {}: {}", text(&f["file"]), text(&f["error"]).replace('\n', "\n    "));
        }
    }

    println!("\nrecent problems");
    let problems = r["problems"].as_object().cloned().unwrap_or_default();
    if problems.is_empty() {
        println!("  none in the logs");
    }
    for (file, lines) in problems {
        println!("  {file}");
        for line in lines.as_array().into_iter().flatten() {
            println!("    {}", text(line));
        }
    }
}

fn text(v: &Value) -> String {
    v.as_str().map_or_else(|| v.to_string(), str::to_string)
}

fn duration(seconds: f64) -> String {
    let s = seconds as u64;
    match s {
        0..60 => format!("{s}s"),
        60..3600 => format!("{}m", s / 60),
        3600..86400 => format!("{}h{:02}m", s / 3600, s % 3600 / 60),
        _ => format!("{}d{:02}h", s / 86400, s % 86400 / 3600),
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn problems_by_level() {
        assert!(is_problem("2026-12-03T22:19:09Z  WARN orbit_core: x"));
        assert!(is_problem("[2026-12-03 ERROR orbit_aigent] y"));
        assert!(!is_problem("2026-12-03T22:19:09Z  INFO smithay: WARNING in text"));
    }

    #[test]
    fn durations() {
        assert_eq!(duration(5.0), "5s");
        assert_eq!(duration(125.0), "2m");
        assert_eq!(duration(3_700.0), "1h01m");
        assert_eq!(duration(90_000.0), "1d01h");
    }
}
