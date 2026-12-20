//! What orbit-core says over its IPC: the monitors, the workspaces and the
//! windows, the commands it takes, and whether the agent may act
//! (`agent check`, orbit-core `agent.rs`).

use anyhow::Context;
use orbit_ipc as ipc;
use serde_json::Value;

/// A rectangle in global logical pixels (the layout's).
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Rect {
    pub x: f64,
    pub y: f64,
    pub w: f64,
    pub h: f64,
}

impl Rect {
    fn from_json(v: &Value) -> Self {
        let n = |k: &str| v[k].as_f64().unwrap_or(0.0);
        Self { x: n("x"), y: n("y"), w: n("width"), h: n("height") }
    }

    pub fn contains(&self, x: f64, y: f64) -> bool {
        x >= self.x && y >= self.y && x < self.x + self.w && y < self.y + self.h
    }

    pub fn center(&self) -> (f64, f64) {
        (self.x + self.w / 2.0, self.y + self.h / 2.0)
    }

    pub fn intersect(&self, other: &Rect) -> Option<Rect> {
        let x = self.x.max(other.x);
        let y = self.y.max(other.y);
        let right = (self.x + self.w).min(other.x + other.w);
        let bottom = (self.y + self.h).min(other.y + other.h);
        (right > x && bottom > y).then_some(Rect { x, y, w: right - x, h: bottom - y })
    }
}

pub struct Output {
    pub name: String,
    pub rect: Rect,
    pub scale: f64,
    pub focused: bool,
}

pub struct Window {
    /// The core's id, for `[con_id=N]` in commands.
    pub id: i64,
    pub app: String,
    pub title: String,
    pub pid: Option<u32>,
    pub rect: Rect,
    pub workspace: String,
    pub output: String,
    pub focused: bool,
    pub floating: bool,
    pub fullscreen: bool,
    pub visible: bool,
}

pub struct Workspace {
    pub name: String,
    pub output: String,
    pub focused: bool,
    pub visible: bool,
}

fn connect() -> anyhow::Result<ipc::Connection> {
    ipc::Connection::open_or_discover().context("orbit-core is not running for this user (no IPC socket found)")
}

fn query(kind: u32) -> anyhow::Result<Value> {
    let body = connect()?.request(kind, "")?;
    Ok(serde_json::from_slice(&body)?)
}

/// Runs a command (sway's syntax, Orbit's verbs); the core's error if it
/// refused.
pub fn command(text: &str) -> Result<(), String> {
    let body = connect()
        .and_then(|mut c| Ok(c.request(ipc::RUN_COMMAND, text)?))
        .map_err(|e| e.to_string())?;
    let reply: Value = serde_json::from_slice(&body).map_err(|e| e.to_string())?;
    let errors: Vec<String> = reply
        .as_array()
        .into_iter()
        .flatten()
        .filter(|r| r["success"].as_bool() != Some(true))
        .map(|r| r["error"].as_str().unwrap_or("refused").to_owned())
        .collect();
    if errors.is_empty() { Ok(()) } else { Err(errors.join("; ")) }
}

/// Whether the agent may act now (the keyboard too, when `keys`); the
/// reason when not. Marks it as acting, so the frame shows.
pub fn check(keys: bool) -> Result<(), String> {
    command(if keys { "agent check keys" } else { "agent check" }).map_err(|err| {
        if err.contains("nknown") || err.contains("nvalid") {
            "This orbit-core does not know the agent's commands: it is older than orbit-mcp. \
             The user should upgrade Orbit and restart the session."
                .to_owned()
        } else {
            err
        }
    })
}

pub fn outputs() -> anyhow::Result<Vec<Output>> {
    let list = query(ipc::GET_OUTPUTS)?;
    Ok(list
        .as_array()
        .into_iter()
        .flatten()
        .filter(|o| o["active"].as_bool() != Some(false))
        .map(|o| Output {
            name: o["name"].as_str().unwrap_or_default().to_owned(),
            rect: Rect::from_json(&o["rect"]),
            scale: o["scale"].as_f64().unwrap_or(1.0),
            focused: o["focused"].as_bool().unwrap_or(false),
        })
        .collect())
}

/// The windows and the workspaces, as the tree has them.
pub fn tree() -> anyhow::Result<(Vec<Window>, Vec<Workspace>)> {
    let root = query(ipc::GET_TREE)?;
    let mut windows = Vec::new();
    let mut workspaces = Vec::new();
    walk(&root, "", "", false, &mut windows, &mut workspaces);
    Ok((windows, workspaces))
}

fn walk(node: &Value, output: &str, workspace: &str, floating: bool, windows: &mut Vec<Window>, workspaces: &mut Vec<Workspace>) {
    let kind = node["type"].as_str().unwrap_or_default();
    let name = node["name"].as_str().unwrap_or_default();
    let (mut output, mut workspace) = (output.to_owned(), workspace.to_owned());
    match kind {
        "output" => output = name.to_owned(),
        "workspace" => {
            workspace = name.to_owned();
            if !name.starts_with("__") {
                workspaces.push(Workspace {
                    name: name.to_owned(),
                    output: output.clone(),
                    focused: node["focused"].as_bool().unwrap_or(false),
                    visible: node["visible"].as_bool().unwrap_or(false),
                });
            }
        }
        "con" | "floating_con" if node["pid"].is_number() || node["app_id"].is_string() => {
            let app = node["app_id"]
                .as_str()
                .filter(|a| !a.is_empty())
                .or_else(|| node["window_properties"]["class"].as_str())
                .unwrap_or_default();
            windows.push(Window {
                id: node["id"].as_i64().unwrap_or(0),
                app: app.to_owned(),
                title: name.to_owned(),
                pid: node["pid"].as_u64().and_then(|p| u32::try_from(p).ok()),
                rect: Rect::from_json(&node["rect"]),
                workspace: if workspace == "__i3_scratch" { "scratchpad".into() } else { workspace.clone() },
                output: output.clone(),
                focused: node["focused"].as_bool().unwrap_or(false),
                floating: floating || kind == "floating_con",
                fullscreen: node["fullscreen_mode"].as_u64().unwrap_or(0) > 0,
                visible: node["visible"].as_bool().unwrap_or(false),
            });
        }
        _ => {}
    }
    for child in node["nodes"].as_array().into_iter().flatten() {
        walk(child, &output, &workspace, floating, windows, workspaces);
    }
    for child in node["floating_nodes"].as_array().into_iter().flatten() {
        walk(child, &output, &workspace, true, windows, workspaces);
    }
}

pub fn window(id: i64) -> anyhow::Result<Window> {
    tree()?
        .0
        .into_iter()
        .find(|w| w.id == id)
        .with_context(|| format!("there is no window {id} (the `desktop` tool lists them)"))
}

pub fn focused_window() -> Option<Window> {
    tree().ok()?.0.into_iter().find(|w| w.focused)
}

/// The keyboard's active layout (0 for the first of `us,br`).
pub fn active_layout() -> u32 {
    query(ipc::GET_INPUTS)
        .ok()
        .and_then(|inputs| {
            inputs
                .as_array()?
                .iter()
                .find(|i| i["type"] == "keyboard")
                .and_then(|k| k["xkb_active_layout_index"].as_u64())
        })
        .and_then(|i| u32::try_from(i).ok())
        .unwrap_or(0)
}

/// One line about a window.
pub fn describe(w: &Window) -> String {
    let mut flags = Vec::new();
    if w.focused {
        flags.push("focused");
    }
    if w.floating {
        flags.push("floating");
    }
    if w.fullscreen {
        flags.push("fullscreen");
    }
    if !w.visible {
        flags.push("hidden");
    }
    format!(
        "{} {} — {:?}  workspace {}{}, {}×{} at {},{}{}",
        w.id,
        if w.app.is_empty() { "?" } else { &w.app },
        w.title,
        w.workspace,
        if w.output.is_empty() || w.output.starts_with("__") { String::new() } else { format!(" on {}", w.output) },
        w.rect.w,
        w.rect.h,
        w.rect.x,
        w.rect.y,
        if flags.is_empty() { String::new() } else { format!(" ({})", flags.join(", ")) }
    )
}

/// The `desktop` tool: monitors, workspaces, windows.
pub fn summary() -> anyhow::Result<String> {
    let outputs = outputs()?;
    let (windows, workspaces) = tree()?;
    let mut out = String::from("Monitors (global logical pixels):\n");
    for o in &outputs {
        out += &format!(
            "  {} {}×{} at {},{}, scale {}{}\n",
            o.name,
            o.rect.w,
            o.rect.h,
            o.rect.x,
            o.rect.y,
            o.scale,
            if o.focused { " (focused)" } else { "" }
        );
    }
    out += "Workspaces:";
    for w in &workspaces {
        out += &format!(
            " {}{}",
            w.name,
            match (w.focused, w.visible) {
                (true, _) => format!(" (focused, on {})", w.output),
                (false, true) => format!(" (shown on {})", w.output),
                _ => String::new(),
            }
        );
    }
    out += "\nWindows (id app — title):\n";
    if windows.is_empty() {
        out += "  none\n";
    }
    for w in &windows {
        out += &format!("  {}\n", describe(w));
    }
    Ok(out)
}

#[cfg(test)]
mod tests {
    use super::*;
    use serde_json::json;

    #[test]
    fn the_tree() {
        let root = json!({ "type": "root", "name": "root", "nodes": [
            { "type": "output", "name": "eDP-1", "nodes": [
                { "type": "workspace", "name": "1", "focused": false, "visible": true, "nodes": [
                    { "type": "con", "id": 7, "name": "Calculator", "app_id": "io.github.julas23.Orbit.Calc", "pid": 100,
                      "rect": { "x": 0, "y": 0, "width": 800, "height": 600 }, "focused": true, "visible": true }
                ], "floating_nodes": [
                    { "type": "floating_con", "id": 8, "name": "xterm", "app_id": null, "pid": 101,
                      "window_properties": { "class": "XTerm" }, "rect": { "x": 10, "y": 10, "width": 300, "height": 200 } }
                ] }
            ] }
        ] });
        let (mut windows, mut workspaces) = (Vec::new(), Vec::new());
        walk(&root, "", "", false, &mut windows, &mut workspaces);
        assert_eq!(workspaces.len(), 1);
        assert_eq!(windows.len(), 2);
        assert_eq!((windows[0].id, windows[0].output.as_str(), windows[0].focused), (7, "eDP-1", true));
        assert_eq!((windows[1].app.as_str(), windows[1].floating), ("XTerm", true));
        assert!(describe(&windows[0]).starts_with("7 io.github.julas23.Orbit.Calc — \"Calculator\"  workspace 1 on eDP-1"));
    }
}
