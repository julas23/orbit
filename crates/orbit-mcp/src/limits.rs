//! What the user lets an agent do, from `~/.config/orbit/mcp.yaml`
//! (Orbit-Settings' AI agents page). Read at every action, so a change
//! counts at once, for an agent already at work too.
//!
//!   enabled: true      the desktop for agents at all
//!   see: true          screenshots, the windows and what they hold
//!   control: true      the pointer, the keyboard, a window's elements
//!   windows: true      opening applications, arranging the windows
//!   clipboard: true    reading and setting the clipboard
//!
//! It guides an agent that comes through here. A program of the same user
//! can do what the user can, this file included: it is no wall against one.

use std::path::PathBuf;

use serde::Deserialize;

#[derive(Debug, Deserialize, PartialEq)]
#[serde(default, deny_unknown_fields)]
pub struct Limits {
    enabled: bool,
    see: bool,
    control: bool,
    windows: bool,
    clipboard: bool,
}

impl Default for Limits {
    fn default() -> Self {
        Self { enabled: true, see: true, control: true, windows: true, clipboard: true }
    }
}

fn file() -> Option<PathBuf> {
    let config = std::env::var_os("XDG_CONFIG_HOME").map(PathBuf::from).filter(|p| p.is_absolute());
    let config = config.or_else(|| Some(PathBuf::from(std::env::var_os("HOME")?).join(".config")))?;
    Some(config.join("orbit/mcp.yaml"))
}

/// Whether the user lets an agent use `tool`; why not, if not.
pub fn check(tool: &str) -> Result<(), String> {
    let Some(file) = file() else { return Ok(()) };
    match std::fs::read_to_string(&file) {
        Ok(text) => Limits::parse(&text)?.allow(tool),
        Err(err) if err.kind() == std::io::ErrorKind::NotFound => Ok(()),
        Err(err) => Err(format!("{}: {err}; nothing is allowed until it can be read", file.display())),
    }
}

impl Limits {
    /// A file with a mistake allows nothing: it may have meant to forbid.
    fn parse(text: &str) -> Result<Self, String> {
        if text.lines().all(|l| l.trim().is_empty() || l.trim_start().starts_with('#')) {
            return Ok(Self::default());
        }
        serde_yaml_ng::from_str(text).map_err(|e| format!("mcp.yaml: {e}; nothing is allowed until it is right"))
    }

    fn allow(&self, tool: &str) -> Result<(), String> {
        let (allowed, what) = match tool {
            _ if !self.enabled => (false, "use the desktop"),
            "desktop" | "screenshot" | "zoom" | "read_window" => (self.see, "see the screen"),
            "click" | "move" | "drag" | "scroll" | "type" | "key" | "act" => (self.control, "use the pointer and the keyboard"),
            "command" | "open" => (self.windows, "open applications or arrange the windows"),
            "clipboard" => (self.clipboard, "use the clipboard"),
            _ => (true, ""),
        };
        if allowed {
            return Ok(());
        }
        Err(format!(
            "The user does not let agents {what} (Orbit-Settings, AI agents). Do not look for another way: ask the user."
        ))
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn all_is_allowed_until_said_otherwise() {
        for text in ["", "# nothing\n", "enabled: true\n"] {
            let limits = Limits::parse(text).unwrap();
            for tool in ["screenshot", "click", "open", "clipboard", "wait"] {
                assert!(limits.allow(tool).is_ok(), "{tool}");
            }
        }
    }

    #[test]
    fn each_switch_holds_its_tools() {
        let limits = Limits::parse("control: false\nclipboard: false\n").unwrap();
        for (tool, ok) in [("zoom", true), ("open", true), ("type", false), ("act", false), ("clipboard", false)] {
            assert_eq!(limits.allow(tool).is_ok(), ok, "{tool}");
        }
        let off = Limits::parse("enabled: false\n").unwrap();
        assert!(off.allow("desktop").is_err() && off.allow("wait").is_err());
    }

    #[test]
    fn a_mistake_allows_nothing() {
        assert!(Limits::parse("enabled: maybe\n").is_err());
        assert!(Limits::parse("contrl: false\n").is_err());
    }
}
