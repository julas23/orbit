//! This machine's domain (Active Directory), for Orbit-Settings' Users and
//! groups page: what `orbit-domain` wrote of it, and the command itself,
//! run as root by `pkexec`. It comes in a package of its own, with SSSD.

use std::{
    io::Write,
    process::{Command, Stdio},
};

pub const COMMAND: &str = "/usr/sbin/orbit-domain";
const SHOWN: &str = "/etc/orbit/domain.yaml";

/// Who the domain lets into this machine.
#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct Rules {
    /// Only this group's people log in.
    pub allow: String,
    /// This group's people administer the machine; empty: none.
    pub admins: String,
    /// Days the last good password works with the domain away; 0: never.
    pub offline: u32,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Domain {
    pub name: String,
    pub rules: Rules,
}

pub fn installed() -> bool {
    std::path::Path::new(COMMAND).exists()
}

/// The domain this machine is in.
pub fn current() -> Option<Domain> {
    parse(&std::fs::read_to_string(SHOWN).ok()?)
}

fn parse(text: &str) -> Option<Domain> {
    let get = |key: &str| {
        text.lines()
            .find_map(|l| l.strip_prefix(key)?.strip_prefix(':'))
            .map(|v| v.trim().to_owned())
            .unwrap_or_default()
    };
    let name = get("domain");
    (!name.is_empty()).then(|| Domain {
        name,
        rules: Rules {
            allow: get("allow"),
            admins: get("admins"),
            offline: get("offline").parse().unwrap_or(0),
        },
    })
}

/// A name as `orbit-domain` takes it: a domain's, a group's, a person's.
pub fn valid_name(name: &str) -> bool {
    name.starts_with(|c: char| c.is_ascii_alphanumeric())
        && name.chars().all(|c| c.is_ascii_alphanumeric() || "._- ".contains(c))
}

/// A domain's name in full: `company.com`, not `COMPANY`.
pub fn valid_domain(name: &str) -> bool {
    valid_name(name) && name.contains('.') && !name.contains(' ') && !name.ends_with('.')
}

fn rules(rules: &Rules) -> Vec<String> {
    let mut out = vec!["--allow".to_owned(), rules.allow.clone()];
    if !rules.admins.is_empty() {
        out.extend(["--admins".to_owned(), rules.admins.clone()]);
    }
    if rules.offline > 0 {
        out.extend(["--offline".to_owned(), rules.offline.to_string()]);
    }
    out
}

/// Enters the domain, with the word of `user`, one of its administrators.
pub fn join(name: &str, user: &str, password: &str, r: &Rules) -> Result<String, String> {
    let mut args = vec!["join".to_owned(), name.to_owned(), "--user".to_owned(), user.to_owned()];
    args.extend(rules(r));
    run(&args, password)
}

/// Changes who the domain lets in.
pub fn set(r: &Rules) -> Result<String, String> {
    let mut args = vec!["set".to_owned()];
    args.extend(rules(r));
    run(&args, "")
}

/// Leaves it; with a `user` of the domain, its account there goes too.
pub fn leave(user: &str, password: &str) -> Result<String, String> {
    let mut args = vec!["leave".to_owned()];
    if !user.is_empty() {
        args.extend(["--user".to_owned(), user.to_owned()]);
    }
    run(&args, password)
}

/// The warnings it gave, or why it did not. The password goes by its
/// standard input: a command line is anyone's to read.
fn run(args: &[String], password: &str) -> Result<String, String> {
    let mut child = Command::new("pkexec")
        .arg(COMMAND)
        .args(args)
        .stdin(Stdio::piped())
        .stdout(Stdio::null())
        .stderr(Stdio::piped())
        .spawn()
        .map_err(|e| format!("pkexec: {e}"))?;
    if let Some(mut stdin) = child.stdin.take() {
        let _ = writeln!(stdin, "{password}");
    }
    let out = child.wait_with_output().map_err(|e| e.to_string())?;
    let said = String::from_utf8_lossy(&out.stderr);
    let lines: Vec<&str> = said.lines().filter_map(|l| l.strip_prefix("orbit-domain: ")).collect();
    match out.status.code() {
        Some(0) => Ok(lines
            .iter()
            .filter_map(|l| l.strip_prefix("warning: "))
            .collect::<Vec<_>>()
            .join("\n")),
        Some(126 | 127) => Err("not authorised".into()),
        _ => Err(lines.last().map_or_else(|| "orbit-domain failed".into(), |l| (*l).to_owned())),
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn reads_what_orbit_domain_wrote() {
        let d = parse("domain: ad.example.com\nallow: Orbit Users\nadmins: \noffline: 7\n").unwrap();
        assert_eq!(d.name, "ad.example.com");
        assert_eq!(d.rules.allow, "Orbit Users");
        assert_eq!((d.rules.admins.as_str(), d.rules.offline), ("", 7));
        assert_eq!(parse(""), None);
    }

    #[test]
    fn names() {
        assert!(valid_name("Orbit Users") && valid_domain("ad.example.com"));
        for bad in ["", "-x", "a;b", "a\"b", "a\nb"] {
            assert!(!valid_name(bad), "{bad:?}");
        }
        for bad in ["COMPANY", "a b.com", "a."] {
            assert!(!valid_domain(bad), "{bad:?}");
        }
    }

    #[test]
    fn only_what_is_on_is_asked() {
        let r = Rules { allow: "A".into(), ..Rules::default() };
        assert_eq!(rules(&r), ["--allow", "A"]);
        let r = Rules { allow: "A".into(), admins: "B".into(), offline: 3 };
        assert_eq!(rules(&r), ["--allow", "A", "--admins", "B", "--offline", "3"]);
    }
}
