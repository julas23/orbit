//! What the user was looking at when they spoke (docs/improvements.md,
//! "Contexto visual/de janela"): the focused window, the working directory
//! of the program in it, and the text selected. Taken as the request goes
//! to the agent or the local voice, and told to it with the request, so
//! "what does this error mean" or "commit this" needs no more words.
//!
//! - **The window**: orbit-core's (sway's) tree, the focused node: its app
//!   id (an X window's class) and title.
//! - **The directory**: for a terminal, the working directory of the
//!   newest program under it (the shell, or what runs in it); for other
//!   programs their title says more, and none is given.
//! - **The selection**: the PRIMARY selection (`wl-paste --primary`), only
//!   when the request speaks of it ("o que está selecionado", "this
//!   selection", …): a password selected in a terminal does not go to the
//!   agent unasked. At most `SELECTION_MAX` characters.
//!
//! The kind of window chooses the voice's profile when it is `auto`
//! (`Profile`): a terminal or an editor, `programming`.

use std::{
    io::Read,
    path::PathBuf,
    process::{Command, Stdio},
    time::{Duration, Instant},
};

use serde_json::Value;

/// The most of the selection given.
const SELECTION_MAX: usize = 4000;
/// How long `wl-paste` may take.
const PASTE_WAIT: Duration = Duration::from_millis(800);

/// What a window is, by its app id.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Kind {
    Terminal,
    Editor,
    Files,
    Other,
}

const TERMINALS: &[&str] = &[
    "ghostty",
    "kitty",
    "alacritty",
    "foot",
    "wezterm",
    "konsole",
    "xterm",
    "terminal",
    "orbit.term",
    "tilix",
    "terminator",
];
const EDITORS: &[&str] = &[
    "orbit.edit",
    "code",
    "codium",
    "zed",
    "gedit",
    "texteditor",
    "kate",
    "neovide",
    "emacs",
    "jetbrains",
    "sublime",
];
const FILES: &[&str] = &["orbit.files", "nautilus", "thunar", "dolphin", "nemo", "pcmanfm"];

impl Kind {
    pub fn of(app: &str) -> Self {
        let app = app.to_lowercase();
        let any = |names: &[&str]| names.iter().any(|n| app.contains(n));
        if any(TERMINALS) {
            Kind::Terminal
        } else if any(EDITORS) {
            Kind::Editor
        } else if any(FILES) {
            Kind::Files
        } else {
            Kind::Other
        }
    }
}

#[derive(Debug, Clone, Default)]
pub struct Context {
    pub app: Option<String>,
    pub title: Option<String>,
    pub dir: Option<PathBuf>,
    pub selection: Option<String>,
}

impl Context {
    /// The context now; the selection only if `selection`.
    pub fn take(selection: bool) -> Self {
        let mut context = Self::default();
        if let Some(node) = focused() {
            let app = node["app_id"]
                .as_str()
                .filter(|a| !a.is_empty())
                .or_else(|| node["window_properties"]["class"].as_str())
                .map(str::to_owned);
            context.title = node["name"].as_str().filter(|t| !t.is_empty()).map(str::to_owned);
            let pid = node["pid"].as_u64().and_then(|p| u32::try_from(p).ok());
            if let (Some(app), Some(pid)) = (&app, pid)
                && Kind::of(app) == Kind::Terminal
            {
                context.dir = working_dir(pid);
            }
            context.app = app;
        }
        if selection {
            context.selection = primary();
        }
        context
    }

    pub fn kind(&self) -> Kind {
        self.app.as_deref().map_or(Kind::Other, Kind::of)
    }

    /// The context in words, for the agent: `None` when nothing is known.
    pub fn describe(&self) -> Option<String> {
        let mut parts = Vec::new();
        if let Some(app) = &self.app {
            match &self.title {
                Some(title) => parts.push(format!("the focused window is {app}, titled \"{title}\"")),
                None => parts.push(format!("the focused window is {app}")),
            }
        }
        if let Some(dir) = &self.dir {
            parts.push(format!("the terminal's working directory is {}", dir.display()));
        }
        if let Some(text) = &self.selection {
            parts.push(format!("the text the user has selected is:\n<<<\n{text}\n>>>"));
        }
        (!parts.is_empty()).then(|| format!("[Desktop context, when the request was said: {}.]", parts.join("; ")))
    }

    /// `request` with the context before it, when there is any.
    pub fn with(&self, request: &str) -> String {
        match self.describe() {
            Some(context) => format!("{context}\n\n{request}"),
            None => request.to_owned(),
        }
    }
}

/// Whether `request` speaks of what is selected (Portuguese or English).
pub fn mentions_selection(request: &str) -> bool {
    let r = request.to_lowercase();
    [
        "selecion", "seleção", "selecao", "marcado", "destacado", "grifado", "copiei", "select", "highlighted",
        "copied",
    ]
    .iter()
    .any(|w| r.contains(w))
}

/// The focused window's node in orbit-core's tree.
fn focused() -> Option<Value> {
    let mut conn = orbit_ipc::Connection::open().ok()?;
    let tree: Value = serde_json::from_slice(&conn.request(orbit_ipc::GET_TREE, "").ok()?).ok()?;
    find_focused(&tree).cloned()
}

fn find_focused(node: &Value) -> Option<&Value> {
    if node["focused"] == true && (node["app_id"].is_string() || node["window_properties"].is_object()) {
        return Some(node);
    }
    ["nodes", "floating_nodes"]
        .iter()
        .filter_map(|k| node[k].as_array())
        .flatten()
        .find_map(find_focused)
}

/// The working directory of the newest process under `pid` (a terminal's
/// shell, or what the shell runs), else `pid`'s own.
fn working_dir(pid: u32) -> Option<PathBuf> {
    let mut children: Vec<(u32, u32, u64)> = Vec::new(); // (pid, ppid, start)
    for entry in std::fs::read_dir("/proc").ok()?.flatten() {
        let Some(p) = entry.file_name().to_str().and_then(|n| n.parse::<u32>().ok()) else {
            continue;
        };
        let Ok(stat) = std::fs::read_to_string(format!("/proc/{p}/stat")) else {
            continue;
        };
        // After the command's closing parenthesis: state, ppid, … starttime (22nd).
        let Some(rest) = stat.rfind(')').map(|i| &stat[i + 2..]) else {
            continue;
        };
        let fields: Vec<&str> = rest.split_whitespace().collect();
        if let (Some(ppid), Some(start)) = (
            fields.get(1).and_then(|f| f.parse().ok()),
            fields.get(19).and_then(|f| f.parse().ok()),
        ) {
            children.push((p, ppid, start));
        }
    }
    let mut newest = (pid, 0u64);
    let mut queue = vec![pid];
    while let Some(parent) = queue.pop() {
        for &(child, ppid, start) in &children {
            if ppid == parent {
                if start >= newest.1 {
                    newest = (child, start);
                }
                queue.push(child);
            }
        }
    }
    std::fs::read_link(format!("/proc/{}/cwd", newest.0))
        .or_else(|_| std::fs::read_link(format!("/proc/{pid}/cwd")))
        .ok()
}

/// The PRIMARY selection's text, if any, cut to `SELECTION_MAX`.
fn primary() -> Option<String> {
    let mut child = Command::new("wl-paste")
        .args(["--primary", "--no-newline", "--type", "text/plain;charset=utf-8"])
        .stdin(Stdio::null())
        .stdout(Stdio::piped())
        .stderr(Stdio::null())
        .spawn()
        .ok()?;
    let start = Instant::now();
    loop {
        match child.try_wait() {
            Ok(Some(_)) => break,
            Ok(None) if start.elapsed() < PASTE_WAIT => std::thread::sleep(Duration::from_millis(20)),
            _ => {
                let _ = child.kill();
                let _ = child.wait();
                return None;
            }
        }
    }
    let mut text = String::new();
    child.stdout.take()?.read_to_string(&mut text).ok()?;
    let text = text.trim();
    if text.is_empty() {
        return None;
    }
    Some(match text.char_indices().nth(SELECTION_MAX) {
        Some((cut, _)) => format!("{}…", &text[..cut]),
        None => text.to_owned(),
    })
}

/// How the voice answers: plain and technical at a terminal or an editor,
/// explaining and confirming otherwise; `auto` by the focused window.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default, serde::Deserialize, serde::Serialize)]
#[serde(rename_all = "lowercase")]
pub enum Profile {
    #[default]
    Auto,
    Programming,
    Conversation,
}

impl Profile {
    pub fn parse(name: &str) -> Option<Self> {
        match name {
            "auto" => Some(Self::Auto),
            "programming" | "programacao" | "programação" => Some(Self::Programming),
            "conversation" | "conversa" => Some(Self::Conversation),
            _ => None,
        }
    }

    pub fn name(self) -> &'static str {
        match self {
            Self::Auto => "auto",
            Self::Programming => "programming",
            Self::Conversation => "conversation",
        }
    }

    /// `Auto` made one of the other two by `context`.
    pub fn resolve(self, context: &Context) -> Self {
        match self {
            Self::Auto if matches!(context.kind(), Kind::Terminal | Kind::Editor) => Self::Programming,
            Self::Auto => Self::Conversation,
            other => other,
        }
    }

    /// What the agent is told of it, after the spoken-answer rules.
    pub fn instructions(self) -> &'static str {
        match self {
            Self::Programming => {
                "The user is programming now (a terminal or an editor is in front of them): \
                 be terse and technical, give the exact name of a command, file or function when it helps, \
                 skip explanations they did not ask for, and act without restating the request."
            }
            Self::Conversation | Self::Auto => {
                "The user is in conversation mode: explain in plain words, summarise rather than list, \
                 and before doing anything that changes the computer say in one sentence what you will do."
            }
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use serde_json::json;

    #[test]
    fn kinds() {
        assert_eq!(Kind::of("com.mitchellh.ghostty"), Kind::Terminal);
        assert_eq!(Kind::of("io.github.julas23.Orbit.Edit"), Kind::Editor);
        assert_eq!(Kind::of("io.github.julas23.Orbit.Files"), Kind::Files);
        assert_eq!(Kind::of("firefox"), Kind::Other);
    }

    #[test]
    fn selection_words() {
        assert!(mentions_selection("o que significa o texto selecionado?"));
        assert!(mentions_selection("Explain this selection"));
        assert!(!mentions_selection("que horas são"));
    }

    #[test]
    fn focused_node() {
        let tree = json!({"nodes": [{"nodes": [
            {"focused": false, "app_id": "a"},
            {"focused": true, "app_id": "b", "name": "B"}
        ]}], "floating_nodes": []});
        assert_eq!(find_focused(&tree).unwrap()["app_id"], "b");
    }

    #[test]
    fn newest_child_dir() {
        let mut child = Command::new("sleep").arg("5").current_dir("/tmp").spawn().unwrap();
        let dir = working_dir(std::process::id());
        let _ = child.kill();
        let _ = child.wait();
        assert_eq!(dir, Some(PathBuf::from("/tmp")));
    }

    #[test]
    fn described() {
        let c = Context {
            app: Some("ghostty".into()),
            title: Some("~/src".into()),
            dir: Some("/home/u/src".into()),
            selection: None,
        };
        let text = c.with("commit this");
        assert!(text.starts_with("[Desktop context"));
        assert!(text.contains("/home/u/src"));
        assert!(text.ends_with("commit this"));
        assert_eq!(Context::default().with("hi"), "hi");
        assert_eq!(Profile::Auto.resolve(&c), Profile::Programming);
        assert_eq!(Profile::Auto.resolve(&Context::default()), Profile::Conversation);
    }
}

#[cfg(test)]
mod live {
    /// `cargo test -p orbit-aigent live_context -- --ignored --nocapture`,
    /// inside a session: the context now, without the selection.
    #[test]
    #[ignore]
    fn live_context() {
        let context = super::Context::take(false);
        println!("{context:?}\n{:?}", context.describe());
    }
}
