//! Which launchers' applications are open (docs/pending.md, Dock ★): a
//! dot under the launcher, and its click going to the window instead of
//! opening another (the menu's "Open" still opens one more).
//!
//! The windows come from orbit-core's tree (sway's IPC), read at start
//! and again at every `window` event, on a thread of their own. A window
//! is a launcher's when its app id (whole, or its last part:
//! `io.github.julas23.Orbit.Calc`, `calc`) or its X class is one of the
//! names the launcher goes by (`crate::keys`, its desktop file's id). A
//! click on an open application focuses its window, or, when it has the
//! focus already, the next of the same application (by age).
//!
//! Under another compositor there is no tree: no dots, and clicks launch.

use std::{cell::RefCell, rc::Rc, time::Duration};

use gtk::{glib, prelude::*};
use orbit_common::sway;
use serde_json::Value;

use crate::normalize;

/// An open window: its id in the tree, its names, whether it has the focus.
#[derive(Debug, Clone, PartialEq)]
pub struct Window {
    pub id: u64,
    pub names: Vec<String>,
    pub focused: bool,
}

#[derive(Default)]
pub struct Running {
    /// Each launcher's names and its dot.
    launchers: RefCell<Vec<(Vec<String>, gtk::Widget)>>,
    windows: RefCell<Vec<Window>>,
}

impl Running {
    pub fn new() -> Rc<Self> {
        let running = Rc::new(Self::default());
        if !sway::available() {
            return running;
        }
        let (tx, rx) = async_channel::unbounded::<Vec<Window>>();
        std::thread::Builder::new()
            .name("running".into())
            .spawn(move || follow(&tx))
            .map_err(|err| log::warn!("dock: following the windows: {err}"))
            .ok();
        let weak = Rc::downgrade(&running);
        glib::spawn_future_local(async move {
            while let Ok(windows) = rx.recv().await {
                let Some(running) = weak.upgrade() else { return };
                running.windows.replace(windows);
                running.show();
            }
        });
        running
    }

    /// Puts the dot on `overlay` (the launcher's icon), for the launcher
    /// known by `names`.
    pub fn mark(&self, overlay: &gtk::Overlay, names: Vec<String>) {
        let dot = gtk::Box::builder()
            .css_classes(["running"])
            .halign(gtk::Align::Center)
            .valign(gtk::Align::End)
            .visible(false)
            .build();
        dot.set_can_target(false);
        overlay.add_overlay(&dot);
        dot.set_visible(self.windows.borrow().iter().any(|w| belongs(w, &names)));
        self.launchers.borrow_mut().push((names, dot.upcast()));
    }

    fn show(&self) {
        let windows = self.windows.borrow();
        self.launchers.borrow_mut().retain(|(_, dot)| dot.parent().is_some());
        for (names, dot) in self.launchers.borrow().iter() {
            dot.set_visible(windows.iter().any(|w| belongs(w, names)));
        }
    }

    /// The window a click on the launcher known by `names` goes to, if
    /// its application is open.
    pub fn target(&self, names: &[String]) -> Option<u64> {
        let windows = self.windows.borrow();
        let mine: Vec<&Window> = windows.iter().filter(|w| belongs(w, names)).collect();
        next(&mine)
    }
}

/// Of an application's windows, oldest first: the one after the focused
/// one, or the first.
fn next(windows: &[&Window]) -> Option<u64> {
    let mut sorted: Vec<&&Window> = windows.iter().collect();
    sorted.sort_by_key(|w| w.id);
    let focused = sorted.iter().position(|w| w.focused);
    let at = focused.map_or(0, |i| (i + 1) % sorted.len().max(1));
    sorted.get(at).map(|w| w.id)
}

fn belongs(window: &Window, names: &[String]) -> bool {
    window.names.iter().any(|n| names.contains(n))
}

/// Focuses window `id` (another workspace, another monitor: it goes there).
pub fn focus(id: u64) {
    let command = format!("[con_id={id}] focus");
    if let Err(err) = sway::Connection::open().and_then(|mut c| c.request(sway::RUN_COMMAND, &command)) {
        log::warn!("dock: focusing a window: {err}");
    }
}

/// The windows now, then again at each change, until the dock is gone.
fn follow(tx: &async_channel::Sender<Vec<Window>>) {
    loop {
        let run = || -> std::io::Result<()> {
            let mut ask = sway::Connection::open()?;
            let mut events = sway::Connection::open()?;
            events.request(sway::SUBSCRIBE, r#"["window"]"#)?;
            loop {
                let tree: Value = serde_json::from_slice(&ask.request(sway::GET_TREE, "")?).unwrap_or_default();
                if tx.send_blocking(windows(&tree)).is_err() {
                    return Ok(());
                }
                events.receive()?;
            }
        };
        match run() {
            Ok(()) => return,
            Err(err) => {
                log::warn!("dock: the windows: {err}, again in 2 s");
                std::thread::sleep(Duration::from_secs(2));
            }
        }
    }
}

/// Every window in `tree` (tiled and floating, on every workspace).
pub fn windows(tree: &Value) -> Vec<Window> {
    let mut found = Vec::new();
    walk(tree, &mut found);
    found
}

fn walk(node: &Value, found: &mut Vec<Window>) {
    let app_id = node["app_id"].as_str().filter(|a| !a.is_empty());
    let class = node["window_properties"]["class"].as_str();
    let instance = node["window_properties"]["instance"].as_str();
    if app_id.is_some() || class.is_some() {
        let mut names = Vec::new();
        if let Some(app_id) = app_id {
            names.push(normalize(app_id));
            if let Some(last) = app_id.rsplit('.').next() {
                names.push(normalize(last));
            }
        }
        names.extend(class.into_iter().chain(instance).map(normalize));
        names.retain(|n| !n.is_empty());
        names.dedup();
        found.push(Window {
            id: node["id"].as_u64().unwrap_or(0),
            names,
            focused: node["focused"] == true,
        });
    }
    for key in ["nodes", "floating_nodes"] {
        for child in node[key].as_array().into_iter().flatten() {
            walk(child, found);
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use serde_json::json;

    fn w(id: u64, focused: bool) -> Window {
        Window {
            id,
            names: vec!["calc".into()],
            focused,
        }
    }

    #[test]
    fn windows_of_a_tree() {
        let tree = json!({"nodes": [{"nodes": [
            {"id": 4, "app_id": "io.github.julas23.Orbit.Calc", "focused": true},
            {"id": 5, "app_id": null, "window_properties": {"class": "Firefox", "instance": "Navigator"}},
        ], "floating_nodes": [{"id": 9, "app_id": "kitty"}]}]});
        let found = windows(&tree);
        assert_eq!(found.len(), 3);
        assert_eq!(found[0].names, vec!["iogithubjulas23orbitcalc", "calc"]);
        assert!(found[0].focused);
        assert_eq!(found[1].names, vec!["firefox", "navigator"]);
        assert_eq!(found[2].id, 9);
    }

    #[test]
    fn clicks_cycle() {
        assert_eq!(next(&[&w(7, false), &w(3, false)]), Some(3));
        assert_eq!(next(&[&w(3, true), &w(7, false)]), Some(7));
        assert_eq!(next(&[&w(3, false), &w(7, true)]), Some(3));
        assert_eq!(next(&[]), None);
    }
}
