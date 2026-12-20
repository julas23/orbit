//! What a window holds, read through its accessibility tree (AT-SPI, the
//! screen readers' bus), as the Chrome extension reads a page: each element
//! with its role, name, value and state, a reference to act on it by
//! (`click`, `focus`, `set_text`), and where it is on the last screenshot.
//! GTK (every Orbit application), Qt, Firefox and LibreOffice answer;
//! Chromium and Electron only with their accessibility on.
//!
//! The window is matched by its process and title: the application whose
//! connection belongs to the window's process, then its frame of that
//! title (else its active one).

use std::collections::HashMap;

use anyhow::{Context, anyhow, bail};
use zbus::{
    blocking::Connection,
    zvariant::{OwnedObjectPath, OwnedValue},
};

use crate::{desktop::Window, screen::View};

const ACCESSIBLE: &str = "org.a11y.atspi.Accessible";
const REGISTRY: &str = "org.a11y.atspi.Registry";
const ROOT: &str = "/org/a11y/atspi/accessible/root";

/// An element: its application's bus name and its object path.
pub type Node = (String, OwnedObjectPath);

// AT-SPI's states (atspi-constants.h), the ones worth saying.
const ACTIVE: u32 = 1;
const CHECKED: u32 = 4;
const EDITABLE: u32 = 7;
const ENABLED: u32 = 8;
const EXPANDED: u32 = 10;
const FOCUSABLE: u32 = 11;
const FOCUSED: u32 = 12;
const PRESSED: u32 = 20;
const SELECTED: u32 = 23;
const SENSITIVE: u32 = 24;
const SHOWING: u32 = 25;
const CHECKABLE: u32 = 41;
const READ_ONLY: u32 = 43;

/// The window-relative coordinates of `Component.GetExtents`.
const WINDOW_COORDS: u32 = 1;

/// Containers worth a line only with a name of their own.
const QUIET: &[&str] = &["generic", "group", "filler", "panel", "section", "grouping", "scroll pane", "viewport", "layered pane", "split pane", "redundant object", "unknown", "invalid"];

pub struct A11y {
    bus: Connection,
}

impl A11y {
    /// The accessibility bus, whose address the session bus gives.
    pub fn connect() -> anyhow::Result<Self> {
        let session = Connection::session().context("no session bus")?;
        let reply = session
            .call_method(Some("org.a11y.Bus"), "/org/a11y/bus", Some("org.a11y.Bus"), "GetAddress", &())
            .context("no accessibility bus (at-spi2-core is not running)")?;
        let address: String = reply.body().deserialize()?;
        let bus = zbus::blocking::connection::Builder::address(address.as_str())?
            .build()
            .context("connecting to the accessibility bus")?;
        Ok(Self { bus })
    }

    fn call<T>(&self, node: &Node, iface: &str, method: &str, body: &(impl serde::Serialize + zbus::zvariant::DynamicType)) -> anyhow::Result<T>
    where
        T: for<'d> zbus::zvariant::DynamicDeserialize<'d> + for<'d> serde::Deserialize<'d> + zbus::zvariant::Type,
    {
        let reply = self.bus.call_method(Some(node.0.as_str()), node.1.as_str(), Some(iface), method, body)?;
        Ok(reply.body().deserialize::<T>()?)
    }

    fn property(&self, node: &Node, iface: &str, name: &str) -> anyhow::Result<OwnedValue> {
        let reply = self.bus.call_method(
            Some(node.0.as_str()),
            node.1.as_str(),
            Some("org.freedesktop.DBus.Properties"),
            "Get",
            &(iface, name),
        )?;
        Ok(reply.body().deserialize::<OwnedValue>()?)
    }

    fn text_property(&self, node: &Node, iface: &str, name: &str) -> String {
        self.property(node, iface, name)
            .ok()
            .and_then(|v| String::try_from(v).ok())
            .unwrap_or_default()
    }

    fn children(&self, node: &Node) -> Vec<Node> {
        self.call::<Vec<(String, OwnedObjectPath)>>(node, ACCESSIBLE, "GetChildren", &())
            .unwrap_or_default()
    }

    fn states(&self, node: &Node) -> u64 {
        self.call::<Vec<u32>>(node, ACCESSIBLE, "GetState", &())
            .map(|v| u64::from(v.first().copied().unwrap_or(0)) | (u64::from(v.get(1).copied().unwrap_or(0)) << 32))
            .unwrap_or(0)
    }

    fn interfaces(&self, node: &Node) -> Vec<String> {
        self.call::<Vec<String>>(node, ACCESSIBLE, "GetInterfaces", &()).unwrap_or_default()
    }

    /// The frame of `window`: its application by process, then by title.
    pub fn frame(&self, window: &Window) -> anyhow::Result<Node> {
        let registry: Node = (REGISTRY.to_owned(), OwnedObjectPath::try_from(ROOT)?);
        let apps = self.children(&registry);
        let mut candidates = Vec::new();
        for app in &apps {
            let pid: Option<u32> = self
                .bus
                .call_method(
                    Some("org.freedesktop.DBus"),
                    "/org/freedesktop/DBus",
                    Some("org.freedesktop.DBus"),
                    "GetConnectionUnixProcessID",
                    &(app.0.as_str(),),
                )
                .ok()
                .and_then(|r| r.body().deserialize().ok());
            if window.pid.is_some() && pid == window.pid {
                candidates.insert(0, app.clone());
            } else {
                candidates.push(app.clone());
            }
        }
        let mine = window.pid.is_some() && !candidates.is_empty();
        for (i, app) in candidates.iter().enumerate() {
            let frames = self.children(app);
            if let Some(frame) = frames.iter().find(|f| self.text_property(f, ACCESSIBLE, "Name") == window.title) {
                return Ok(frame.clone());
            }
            // The window's own process, but no frame of that title: its
            // active one, else its only one.
            if i == 0 && mine {
                if let Some(frame) = frames.iter().find(|f| self.states(f) & (1 << ACTIVE) != 0) {
                    return Ok(frame.clone());
                }
                if frames.len() == 1 {
                    return Ok(frames[0].clone());
                }
            }
        }
        bail!(
            "{} ({}) is not on the accessibility bus: it answers no screen reader \
             (Chromium and Electron need --force-renderer-accessibility). Use a screenshot instead.",
            window.title,
            window.app
        )
    }

    /// The `read_window` tool: the tree of `frame`, one element a line,
    /// `limit` lines at most; the elements' references go into `refs`.
    pub fn read(&self, frame: &Node, window: &Window, view: &View, interactive: bool, limit: usize, refs: &mut Refs) -> String {
        refs.clear();
        let mut out = Vec::new();
        let mut visited = 0;
        self.walk(frame, 0, "", window, view, interactive, limit, refs, &mut out, &mut visited);
        if out.len() >= limit {
            out.push(format!("… (cut at {limit} elements: ask with a larger limit, or for the interactive ones)"));
        }
        out.join("\n")
    }

    #[allow(clippy::too_many_arguments)]
    fn walk(
        &self,
        node: &Node,
        depth: usize,
        parent: &str,
        window: &Window,
        view: &View,
        interactive: bool,
        limit: usize,
        refs: &mut Refs,
        out: &mut Vec<String>,
        visited: &mut usize,
    ) {
        *visited += 1;
        if out.len() >= limit || *visited > 5000 || depth > 60 {
            return;
        }
        let states = self.states(node);
        let has = |s: u32| states & (1 << s) != 0;
        if depth > 0 && !has(SHOWING) {
            return;
        }
        let role = self.call::<String>(node, ACCESSIBLE, "GetRoleName", &()).unwrap_or_default();
        let name = self.text_property(node, ACCESSIBLE, "Name");
        let interfaces = self.interfaces(node);
        let has_iface = |i: &str| interfaces.iter().any(|x| x == &format!("org.a11y.atspi.{i}"));
        let actionable = has_iface("Action") || has_iface("EditableText") || has(FOCUSABLE);
        let mut text = String::new();
        if has_iface("Text") && !matches!(role.as_str(), "label" | "push button" | "toggle button" | "menu item") {
            let count = self
                .property(node, "org.a11y.atspi.Text", "CharacterCount")
                .ok()
                .and_then(|v| i32::try_from(v).ok())
                .unwrap_or(0);
            if count > 0 {
                text = self
                    .call::<String>(node, "org.a11y.atspi.Text", "GetText", &(0i32, count.min(400)))
                    .unwrap_or_default();
                if count > 400 {
                    text += "…";
                }
            }
        }
        let value = has_iface("Value")
            .then(|| self.property(node, "org.a11y.atspi.Value", "CurrentValue").ok())
            .flatten()
            .and_then(|v| f64::try_from(v).ok());
        // A button's own label says its name again.
        let echo = role == "label" && !name.is_empty() && name == parent;
        let quiet = echo || QUIET.contains(&role.as_str()) && name.is_empty() && text.is_empty();
        let shown = depth == 0 || !quiet && (!interactive || actionable);
        let next = if shown {
            let id = refs.add(node.clone());
            let mut line = format!("{}[{id}] {role}", "  ".repeat(depth.min(20)));
            if !name.is_empty() {
                line += &format!(" {name:?}");
            }
            if !text.is_empty() && text != name {
                line += &format!(" text={:?}", text.replace('\n', "⏎"));
            }
            if let Some(v) = value {
                line += &format!(" value={v}");
            }
            let mut flags = Vec::new();
            for (state, word) in [
                (FOCUSED, "focused"),
                (SELECTED, "selected"),
                (PRESSED, "pressed"),
                (EXPANDED, "expanded"),
                (READ_ONLY, "read-only"),
            ] {
                if has(state) {
                    flags.push(word);
                }
            }
            // A toggle button says it by "pressed".
            if (has(CHECKABLE) || role.contains("check") || role.contains("radio")) && role != "toggle button" {
                flags.push(if has(CHECKED) { "checked" } else { "unchecked" });
            }
            if has(EDITABLE) && !has(READ_ONLY) {
                flags.push("editable");
            }
            if !(has(ENABLED) || has(SENSITIVE)) {
                flags.push("disabled");
            }
            if !flags.is_empty() {
                line += &format!(" ({})", flags.join(", "));
            }
            if depth > 0
                && let Ok((x, y, w, h)) = self.call::<(i32, i32, i32, i32)>(node, "org.a11y.atspi.Component", "GetExtents", &(WINDOW_COORDS,))
                && w > 0
                && h > 0
                && let Some((px, py)) = view.in_view(
                    window.rect.x + f64::from(x) + f64::from(w) / 2.0,
                    window.rect.y + f64::from(y) + f64::from(h) / 2.0,
                )
            {
                line += &format!(" @{px},{py}");
            }
            out.push(line);
            depth + 1
        } else {
            depth
        };
        for child in self.children(node) {
            self.walk(&child, next, &name, window, view, interactive, limit, refs, out, visited);
        }
    }

    /// `click` (its action), `focus`, or `set_text` on an element.
    pub fn act(&self, node: &Node, action: &str, text: Option<&str>) -> anyhow::Result<String> {
        match action {
            "click" | "press" | "activate" | "toggle" => {
                let actions: Vec<(String, String, String)> =
                    self.call(node, "org.a11y.atspi.Action", "GetActions", &()).context("it has no actions")?;
                let names: Vec<&str> = actions.iter().map(|a| a.0.as_str()).collect();
                let index = ["click", "press", "activate", "toggle", "jump", "open"]
                    .iter()
                    .find_map(|want| names.iter().position(|n| n == want))
                    .or_else(|| (!names.is_empty()).then_some(0))
                    .ok_or_else(|| anyhow!("it has no actions"))?;
                let done: bool = self.call(node, "org.a11y.atspi.Action", "DoAction", &(index as i32,))?;
                if !done {
                    bail!("it refused {:?}", names[index]);
                }
                Ok(format!("Did its {:?} action.", names[index]))
            }
            "focus" => {
                let done: bool = self.call(node, "org.a11y.atspi.Component", "GrabFocus", &())?;
                if !done {
                    bail!("it did not take the focus");
                }
                Ok("Focused it.".into())
            }
            "set_text" => {
                let text = text.ok_or_else(|| anyhow!("set_text needs text"))?;
                let done: bool = self.call(node, "org.a11y.atspi.EditableText", "SetTextContents", &(text,))?;
                if !done {
                    bail!("it did not take the text");
                }
                Ok("Set its text.".into())
            }
            other => bail!("not an action: {other} (click, focus or set_text)"),
        }
    }

    /// Whether an element is a password field.
    pub fn is_password(&self, node: &Node) -> bool {
        self.call::<String>(node, ACCESSIBLE, "GetRoleName", &()).is_ok_and(|r| r == "password text")
    }

    /// Where an element's middle is, in the layout.
    pub fn center(&self, node: &Node, window: &Window) -> anyhow::Result<(f64, f64)> {
        let (x, y, w, h): (i32, i32, i32, i32) =
            self.call(node, "org.a11y.atspi.Component", "GetExtents", &(WINDOW_COORDS,))?;
        if w <= 0 || h <= 0 {
            bail!("it has no place on the screen");
        }
        Ok((window.rect.x + f64::from(x) + f64::from(w) / 2.0, window.rect.y + f64::from(y) + f64::from(h) / 2.0))
    }
}

/// The references of the last `read_window`: `e12` → the element, and the
/// window it was read from.
#[derive(Default)]
pub struct Refs {
    nodes: HashMap<String, Node>,
    pub window: Option<i64>,
}

impl Refs {
    fn clear(&mut self) {
        self.nodes.clear();
    }

    fn add(&mut self, node: Node) -> String {
        let id = format!("e{}", self.nodes.len() + 1);
        self.nodes.insert(id.clone(), node);
        id
    }

    pub fn get(&self, id: &str) -> Option<&Node> {
        self.nodes.get(id)
    }
}
