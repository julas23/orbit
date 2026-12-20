//! What orbit-core and orbit-mcp agree on about an AI agent at the
//! desktop: the programs whose windows ask for a password, where the
//! agent never types (orbit-core holds its keys back; orbit-mcp also
//! refuses to write into them through the accessibility bus).

/// Programs whose windows ask for a password, by the name of the program
/// as `/proc/PID/exe` gives it.
const PROMPTS: &[&str] = &[
    "orbit-greet",
    "orbit-polkit",
    "orbit-prompter",
    "orbit-safe",
    "gcr-prompter",
    "gcr4-ssh-askpass",
    "ssh-askpass",
    "ksshaskpass",
    "polkit-gnome-authentication-agent-1",
    "polkit-kde-authentication-agent-1",
    "lxpolkit",
    "mate-polkit",
];

pub fn is_prompt(program: &str) -> bool {
    PROMPTS.contains(&program) || program.starts_with("pinentry")
}

/// The program of a process, as `/proc/PID/exe` names it (without the
/// " (deleted)" of one upgraded while it runs).
pub fn program(pid: u32) -> Option<String> {
    let exe = std::fs::read_link(format!("/proc/{pid}/exe")).ok()?;
    let name = exe.file_name()?.to_string_lossy().into_owned();
    Some(name.strip_suffix(" (deleted)").map(str::to_owned).unwrap_or(name))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn prompts() {
        assert!(is_prompt("orbit-polkit"));
        assert!(is_prompt("pinentry-gnome3"));
        assert!(!is_prompt("orbit-term"));
        assert!(!is_prompt("firefox-esr"));
    }

    #[test]
    fn this_program() {
        assert!(program(std::process::id()).is_some_and(|p| !p.is_empty()));
    }
}
