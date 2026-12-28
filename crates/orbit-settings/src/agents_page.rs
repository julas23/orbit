//! The AI agents page: whether an agent may use this desktop through
//! orbit-mcp and what of it (mcp.yaml, which orbit-mcp reads at every
//! action), and the agents that are told of it — by their own commands, in
//! their own configuration.

use std::{path::PathBuf, process::Command, rc::Rc};

use gtk::{gio, glib, prelude::*};
use orbit_app::i18n::tr;
use orbit_common::ConfigDir;
use serde_yaml_ng::{Mapping, Value};

/// The switches of mcp.yaml under `enabled`, all on when not said.
const LIMITS: [(&str, &str); 4] = [
    ("see", "settings-agents-see"),
    ("control", "settings-agents-control"),
    ("windows", "settings-agents-windows"),
    ("clipboard", "settings-agents-clipboard"),
];

/// For the agents that take a JSON file.
const JSON: &str = "{\n  \"mcpServers\": {\n    \"orbit\": { \"command\": \"orbit-mcp\" }\n  }\n}";

/// An agent that knows how to add an MCP server by itself.
struct Agent {
    name: &'static str,
    program: &'static str,
    add: &'static [&'static str],
    remove: &'static [&'static str],
    /// Whether its configuration, in this home, has the server.
    has: fn(&std::path::Path) -> bool,
}

const AGENTS: [Agent; 2] = [
    Agent {
        name: "Claude Code",
        program: "claude",
        add: &["mcp", "add", "--scope", "user", "orbit", "--", "orbit-mcp"],
        remove: &["mcp", "remove", "--scope", "user", "orbit"],
        has: |home| {
            std::fs::read_to_string(home.join(".claude.json"))
                .ok()
                .and_then(|t| serde_yaml_ng::from_str::<Value>(&t).ok())
                .is_some_and(|v| v.get("mcpServers").is_some_and(|m| m.get("orbit").is_some()))
        },
    },
    Agent {
        name: "Codex",
        program: "codex",
        add: &["mcp", "add", "orbit", "--", "orbit-mcp"],
        remove: &["mcp", "remove", "orbit"],
        has: |home| {
            std::fs::read_to_string(home.join(".codex/config.toml"))
                .is_ok_and(|t| t.lines().any(|l| l.trim() == "[mcp_servers.orbit]"))
        },
    },
];

/// A program of the PATH, or of `~/.local/bin`, which the session's PATH
/// may not have.
fn find(program: &str) -> Option<PathBuf> {
    glib::find_program_in_path(program).or_else(|| Some(glib::home_dir().join(".local/bin").join(program)).filter(|p| p.is_file()))
}

struct Page {
    dir: ConfigDir,
    agents: gtk::Box,
    message: gtk::Label,
}

impl Page {
    fn on(&self, key: &str) -> bool {
        std::fs::read_to_string(self.dir.path().join("mcp.yaml"))
            .ok()
            .and_then(|t| serde_yaml_ng::from_str::<Value>(&t).ok())
            .and_then(|v| v.get(key).and_then(Value::as_bool))
            .unwrap_or(true)
    }

    fn switch(self: &Rc<Self>, key: &'static str) -> gtk::Switch {
        let switch = gtk::Switch::builder().active(self.on(key)).valign(gtk::Align::Center).build();
        let page = self.clone();
        switch.connect_active_notify(move |s| {
            let mut block = Mapping::new();
            block.insert(key.into(), s.is_active().into());
            let text = serde_yaml_ng::to_string(&block).unwrap_or_default();
            let result = page.dir.save_app_keys("mcp", &[key], &text);
            crate::say(&page.message, &result.err().map(|e| e.to_string()).unwrap_or_default());
        });
        switch
    }

    fn fill_agents(self: &Rc<Self>) {
        while let Some(child) = self.agents.first_child() {
            self.agents.remove(&child);
        }
        let mut any = false;
        for agent in &AGENTS {
            let Some(program) = find(agent.program) else { continue };
            any = true;
            let there = (agent.has)(&glib::home_dir());
            let button = gtk::Button::with_label(&tr(if there { "settings-agents-disconnect" } else { "settings-agents-connect" }));
            if !there {
                button.add_css_class("suggested-action");
            }
            let page = self.clone();
            button.connect_clicked(move |b| {
                b.set_sensitive(false);
                let (page, program) = (page.clone(), program.clone());
                let args = if there { agent.remove } else { agent.add };
                glib::spawn_future_local(async move {
                    let result = gio::spawn_blocking(move || Command::new(program).args(args).current_dir(glib::home_dir()).output()).await;
                    let error = match result {
                        Ok(Ok(out)) if out.status.success() => String::new(),
                        Ok(Ok(out)) => String::from_utf8_lossy(&out.stderr).trim().to_owned(),
                        Ok(Err(e)) => e.to_string(),
                        Err(_) => agent.program.to_owned(),
                    };
                    crate::say(&page.message, &error);
                    page.fill_agents();
                });
            });
            let state = tr(if there { "settings-agents-connected" } else { "settings-agents-not-connected" });
            self.agents.append(&crate::row(&format!("{} · {state}", agent.name), &button));
        }
        if !any {
            self.agents.append(&dim(&tr("settings-agents-none")));
        }
    }
}

fn dim(text: &str) -> gtk::Label {
    gtk::Label::builder().label(text).xalign(0.0).wrap(true).css_classes(["dim"]).build()
}

pub fn page(dir: &ConfigDir) -> gtk::Widget {
    let page = Rc::new(Page {
        dir: dir.clone(),
        agents: gtk::Box::builder().orientation(gtk::Orientation::Vertical).spacing(10).build(),
        message: crate::message(),
    });
    let body = gtk::Box::builder().orientation(gtk::Orientation::Vertical).spacing(20).css_classes(["page"]).build();

    let use_it = crate::power_card(&tr("settings-agents-desktop"));
    use_it.append(&dim(&tr("settings-agents-tip")));
    if find("orbit-mcp").is_none() {
        use_it.append(&dim(&tr("settings-agents-missing")));
        body.append(&use_it);
    } else {
        let enabled = page.switch("enabled");
        use_it.append(&crate::row(&tr("settings-agents-enabled"), &enabled));
        let limits = gtk::Box::builder().orientation(gtk::Orientation::Vertical).spacing(10).build();
        for (key, label) in LIMITS {
            limits.append(&crate::row(&tr(label), &page.switch(key)));
        }
        enabled.bind_property("active", &limits, "sensitive").sync_create().build();
        use_it.append(&limits);
        use_it.append(&dim(&tr("settings-agents-stop")));
        body.append(&use_it);

        let agents = crate::power_card(&tr("settings-agents-list"));
        agents.append(&page.agents);
        page.fill_agents();
        body.append(&agents);

        let other = crate::power_card(&tr("settings-agents-other"));
        other.append(&dim(&tr("settings-agents-other-tip")));
        other.append(&gtk::Label::builder().label(JSON).xalign(0.0).selectable(true).css_classes(["monospace"]).build());
        let copy = gtk::Button::builder().label(tr("settings-agents-copy")).halign(gtk::Align::End).build();
        copy.connect_clicked(|b| b.clipboard().set_text(JSON));
        other.append(&copy);
        body.append(&other);
    }
    body.append(&page.message);
    gtk::ScrolledWindow::builder().child(&body).hscrollbar_policy(gtk::PolicyType::Automatic).build().upcast()
}
