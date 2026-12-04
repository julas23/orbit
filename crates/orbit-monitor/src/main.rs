//! Orbit-Monitor: what runs, by application, and what it uses
//! (docs/pending.md ★, "a system monitor").
//!
//! One row per application (`procs::application`): its icon and name, how
//! many processes, its processor and memory use, read again every two
//! seconds; opened, its processes one by one, each with a button to end
//! it. The bar sums the machine up (processor, memory, swap), searches
//! (Ctrl+F, by name or command line) and ends the application chosen
//! (Delete; asked once more first; with Shift, at once: SIGKILL). Only the
//! user's own processes, unless "All users" is on. Sorted by processor,
//! memory or name (the column headings).

mod procs;

use std::{
    cell::{Cell, RefCell},
    collections::HashMap,
    rc::Rc,
    time::Duration,
};

use gtk::{gdk, glib, prelude::*};
use orbit_app::i18n::{number, text, tr, tr_args};
use orbit_common::ConfigDir;
use procs::{App, Sampler};

/// How often everything is read again.
const EVERY: Duration = Duration::from_secs(2);

fn main() -> glib::ExitCode {
    orbit_app::run_app(orbit_app::App {
        name: "orbit-monitor",
        app_id: "io.github.julas23.Orbit.Monitor",
        css: include_str!("../../../data/monitor.css"),
        build,
        resident: false,
        windows: false,
        open: None,
    })
}

#[derive(Clone, Copy, PartialEq)]
enum Sort {
    Cpu,
    Memory,
    Name,
}

/// One application's row.
struct Row {
    row: gtk::ListBoxRow,
    name: gtk::Label,
    count: gtk::Label,
    cpu: gtk::Label,
    memory: gtk::Label,
    revealer: gtk::Revealer,
    processes: gtk::Box,
    app: RefCell<App>,
}

struct Monitor {
    list: gtk::ListBox,
    rows: RefCell<HashMap<i32, Rc<Row>>>,
    sampler: RefCell<Sampler>,
    machine: RefCell<procs::MachineSampler>,
    summary: gtk::Label,
    search: gtk::SearchEntry,
    all_users: gtk::ToggleButton,
    end: gtk::Button,
    sort: Cell<Sort>,
    /// The End button was pressed once: the next press ends.
    armed: Cell<Option<glib::SourceId>>,
    uid: u32,
    known: Known,
}

fn build(app: &gtk::Application, _dir: &ConfigDir) -> anyhow::Result<gtk::ApplicationWindow> {
    let window = gtk::ApplicationWindow::builder()
        .application(app)
        .title(tr("monitor-title"))
        .css_classes(["orbit-monitor"])
        .default_width(660)
        .default_height(720)
        .build();

    let summary = gtk::Label::builder().css_classes(["summary"]).hexpand(true).xalign(0.0).build();
    let search = gtk::SearchEntry::builder()
        .placeholder_text(tr("monitor-search"))
        .width_chars(18)
        .build();
    let all_users = gtk::ToggleButton::builder()
        .icon_name("system-users-symbolic")
        .tooltip_text(tr("monitor-all-users"))
        .build();
    let end = gtk::Button::builder()
        .label(tr("monitor-end"))
        .tooltip_text(tr("monitor-end-tip"))
        .css_classes(["end"])
        .sensitive(false)
        .build();
    let controls = gtk::WindowControls::builder()
        .side(gtk::PackType::End)
        .decoration_layout(":minimize,maximize,close")
        .build();
    let bar = gtk::Box::builder().spacing(10).css_classes(["bar"]).build();
    let title = gtk::Label::builder().label(tr("monitor-title")).css_classes(["name"]).build();
    for w in [
        title.upcast_ref::<gtk::Widget>(),
        summary.upcast_ref(),
        search.upcast_ref(),
        all_users.upcast_ref(),
        end.upcast_ref(),
        controls.upcast_ref(),
    ] {
        bar.append(w);
    }
    window.set_titlebar(Some(&gtk::WindowHandle::builder().child(&bar).build()));

    // The headings: a click sorts by the column.
    let heading = |id: &str, class: &str| {
        gtk::Button::builder()
            .label(tr(id))
            .css_classes(["flat", "heading", class])
            .build()
    };
    let by_name = heading("monitor-name", "col-name");
    let by_cpu = heading("monitor-cpu", "col-cpu");
    let by_memory = heading("monitor-memory", "col-memory");
    by_name.set_hexpand(true);
    by_name.child().and_downcast::<gtk::Label>().inspect(|l| l.set_xalign(0.0));
    let headings = gtk::Box::builder().css_classes(["headings"]).build();
    headings.append(&by_name);
    headings.append(&by_cpu);
    headings.append(&by_memory);

    let list = gtk::ListBox::builder()
        .selection_mode(gtk::SelectionMode::Single)
        .css_classes(["apps"])
        .build();
    let scrolled = gtk::ScrolledWindow::builder()
        .hscrollbar_policy(gtk::PolicyType::Never)
        .vexpand(true)
        .child(&list)
        .build();
    let layout = gtk::Box::builder().orientation(gtk::Orientation::Vertical).build();
    layout.append(&headings);
    layout.append(&scrolled);
    window.set_child(Some(&layout));

    // SAFETY: getuid has no memory effects.
    let uid = unsafe { libc::getuid() };
    let monitor = Rc::new(Monitor {
        list,
        rows: RefCell::default(),
        sampler: RefCell::default(),
        machine: RefCell::default(),
        summary,
        search,
        all_users,
        end,
        sort: Cell::new(Sort::Cpu),
        armed: Cell::new(None),
        uid,
        known: Known::new(),
    });
    monitor.connect(&window, [(&by_cpu, Sort::Cpu), (&by_memory, Sort::Memory), (&by_name, Sort::Name)]);
    monitor.refresh();
    let weak = Rc::downgrade(&monitor);
    glib::timeout_add_local(EVERY, move || {
        let Some(m) = weak.upgrade() else {
            return glib::ControlFlow::Break;
        };
        m.refresh();
        glib::ControlFlow::Continue
    });
    // The first reading has no processor use yet: the second comes soon.
    let weak = Rc::downgrade(&monitor);
    glib::timeout_add_local_once(Duration::from_millis(500), move || {
        if let Some(m) = weak.upgrade() {
            m.refresh();
        }
    });
    // Kept alive by the window.
    unsafe { window.set_data("monitor", monitor) };
    Ok(window)
}

impl Monitor {
    fn connect(self: &Rc<Self>, window: &gtk::ApplicationWindow, headings: [(&gtk::Button, Sort); 3]) {
        let weak = Rc::downgrade(self);
        self.list.set_sort_func(move |a, b| {
            let Some(m) = weak.upgrade() else { return gtk::Ordering::Equal };
            m.compare(a, b)
        });
        let weak = Rc::downgrade(self);
        self.list.set_filter_func(move |row| weak.upgrade().is_none_or(|m| m.shown(row)));
        for (button, sort) in headings {
            let weak = Rc::downgrade(self);
            button.connect_clicked(move |_| {
                if let Some(m) = weak.upgrade() {
                    m.sort.set(sort);
                    m.list.invalidate_sort();
                }
            });
        }
        let weak = Rc::downgrade(self);
        self.search.connect_search_changed(move |_| {
            if let Some(m) = weak.upgrade() {
                m.list.invalidate_filter();
            }
        });
        let weak = Rc::downgrade(self);
        self.all_users.connect_toggled(move |_| {
            if let Some(m) = weak.upgrade() {
                m.refresh();
            }
        });
        let weak = Rc::downgrade(self);
        self.list.connect_row_selected(move |_, row| {
            if let Some(m) = weak.upgrade() {
                m.disarm();
                m.end.set_sensitive(row.is_some());
            }
        });
        // A row activated (Enter, a double click): its processes shown.
        let weak = Rc::downgrade(self);
        self.list.connect_row_activated(move |_, row| {
            if let Some(m) = weak.upgrade()
                && let Some(r) = m.row_of(row)
            {
                r.revealer.set_reveal_child(!r.revealer.reveals_child());
                m.fill_processes(&r);
            }
        });
        let weak = Rc::downgrade(self);
        self.end.connect_clicked(move |_| {
            if let Some(m) = weak.upgrade() {
                let force = m
                    .end
                    .display()
                    .default_seat()
                    .and_then(|s| s.keyboard())
                    .is_some_and(|k| k.modifier_state().contains(gdk::ModifierType::SHIFT_MASK));
                m.end_selected(force);
            }
        });

        let keys = gtk::EventControllerKey::new();
        let weak = Rc::downgrade(self);
        keys.connect_key_pressed(move |_, key, _, state| {
            let Some(m) = weak.upgrade() else { return glib::Propagation::Proceed };
            match key {
                gdk::Key::Delete | gdk::Key::KP_Delete if !m.search.has_focus() => {
                    m.end_selected(state.contains(gdk::ModifierType::SHIFT_MASK));
                    glib::Propagation::Stop
                }
                gdk::Key::f if state.contains(gdk::ModifierType::CONTROL_MASK) => {
                    m.search.grab_focus();
                    glib::Propagation::Stop
                }
                gdk::Key::Escape if m.search.has_focus() => {
                    m.search.set_text("");
                    m.list.grab_focus();
                    glib::Propagation::Stop
                }
                _ => glib::Propagation::Proceed,
            }
        });
        window.add_controller(keys);
    }

    fn row_of(&self, row: &gtk::ListBoxRow) -> Option<Rc<Row>> {
        let key: i32 = row.widget_name().parse().ok()?;
        self.rows.borrow().get(&key).cloned()
    }

    fn compare(&self, a: &gtk::ListBoxRow, b: &gtk::ListBoxRow) -> gtk::Ordering {
        let (Some(a), Some(b)) = (self.row_of(a), self.row_of(b)) else {
            return gtk::Ordering::Equal;
        };
        let (a, b) = (a.app.borrow(), b.app.borrow());
        let order = match self.sort.get() {
            Sort::Cpu => b
                .total
                .cpu
                .total_cmp(&a.total.cpu)
                .then(b.total.memory.cmp(&a.total.memory)),
            Sort::Memory => b.total.memory.cmp(&a.total.memory),
            Sort::Name => a.name.to_lowercase().cmp(&b.name.to_lowercase()),
        };
        order.into()
    }

    fn shown(&self, row: &gtk::ListBoxRow) -> bool {
        let wanted = self.search.text().to_lowercase();
        if wanted.is_empty() {
            return true;
        }
        self.row_of(row).is_some_and(|r| {
            let app = r.app.borrow();
            app.name.to_lowercase().contains(&wanted)
                || app.processes.iter().any(|(p, _)| {
                    p.name.to_lowercase().contains(&wanted) || p.command.to_lowercase().contains(&wanted)
                })
        })
    }

    fn refresh(&self) {
        let uid = (!self.all_users.is_active()).then_some(self.uid);
        let apps = self.sampler.borrow_mut().sample(uid);
        let machine = self.machine.borrow_mut().sample();
        let mut summary = tr_args(
            "monitor-summary",
            &[
                ("cpu", number(machine.cpu.round())),
                ("used", text(procs::size(machine.memory_used))),
                ("total", text(procs::size(machine.memory_total))),
            ],
        );
        if machine.swap_used > 0 {
            summary.push_str(&tr_args("monitor-swap", &[("used", text(procs::size(machine.swap_used)))]));
        }
        self.summary.set_label(&summary);

        // The list asks the rows' order and filter as rows come and go:
        // the map is not borrowed while it does.
        let keys: Vec<i32> = apps.iter().map(|a| a.key).collect();
        let gone: Vec<Rc<Row>> = {
            let mut rows = self.rows.borrow_mut();
            let gone = rows.iter().filter(|(k, _)| !keys.contains(k)).map(|(_, r)| r.clone()).collect();
            rows.retain(|key, _| keys.contains(key));
            gone
        };
        for row in gone {
            self.list.remove(&row.row);
        }
        let mut added = Vec::new();
        for app in apps {
            let existing = self.rows.borrow().get(&app.key).cloned();
            let row = existing.unwrap_or_else(|| {
                let row = new_row(app.key, &app.name, &self.known);
                self.rows.borrow_mut().insert(app.key, row.clone());
                added.push(row.clone());
                row
            });
            let shown = self.known.name(&app.name);
            row.show(App { name: shown, ..app });
        }
        for row in added {
            self.list.append(&row.row);
        }
        for row in self.rows.borrow().values() {
            if row.revealer.reveals_child() {
                self.fill_processes(row);
            }
        }
        self.list.invalidate_sort();
        self.list.invalidate_filter();
    }

    /// The processes of `row`, one line each, with a button to end each.
    fn fill_processes(&self, row: &Rc<Row>) {
        while let Some(child) = row.processes.first_child() {
            row.processes.remove(&child);
        }
        if !row.revealer.reveals_child() {
            return;
        }
        for (process, usage) in &row.app.borrow().processes {
            let line = gtk::Box::builder().css_classes(["process"]).spacing(5).build();
            let what = if process.command.is_empty() { &process.name } else { &process.command };
            line.append(
                &gtk::Label::builder()
                    .label(format!("{}  {what}", process.pid))
                    .xalign(0.0)
                    .hexpand(true)
                    .ellipsize(gtk::pango::EllipsizeMode::End)
                    .tooltip_text(what.as_str())
                    .css_classes(["command"])
                    .build(),
            );
            line.append(&value_label(&format!("{:.0} %", usage.cpu), "col-cpu"));
            line.append(&value_label(&procs::size(usage.memory), "col-memory"));
            let end = gtk::Button::builder()
                .icon_name("window-close-symbolic")
                .tooltip_text(tr("monitor-end-process"))
                .css_classes(["flat", "end-process"])
                .build();
            let pid = process.pid;
            end.connect_clicked(move |_| {
                procs::end(&[pid], false);
            });
            line.append(&end);
            row.processes.append(&line);
        }
    }

    fn disarm(&self) {
        if let Some(id) = self.armed.take() {
            id.remove();
        }
        self.end.set_label(&tr("monitor-end"));
        self.end.remove_css_class("armed");
    }

    /// Ends the application chosen: the first press asks, the second ends.
    fn end_selected(self: &Rc<Self>, force: bool) {
        let Some(row) = self.list.selected_row().and_then(|r| self.row_of(&r)) else {
            return;
        };
        if self.armed.take().map(|id| id.remove()).is_none() {
            self.end
                .set_label(&tr_args("monitor-end-confirm", &[("name", text(row.app.borrow().name.clone()))]));
            self.end.add_css_class("armed");
            let weak = Rc::downgrade(self);
            let id = glib::timeout_add_local_once(Duration::from_secs(4), move || {
                if let Some(m) = weak.upgrade() {
                    m.armed.set(None);
                    m.disarm();
                }
            });
            self.armed.set(Some(id));
            return;
        }
        let app = row.app.borrow();
        let pids: Vec<i32> = app.processes.iter().map(|(p, _)| p.pid).collect();
        let ended = procs::end(&pids, force);
        log::info!("ended {} ({ended} of {} processes{})", app.name, pids.len(), if force { ", at once" } else { "" });
        drop(app);
        self.disarm();
        // Gone from the list at the next reading; sooner looks better.
        let weak = Rc::downgrade(self);
        glib::timeout_add_local_once(Duration::from_millis(400), move || {
            if let Some(m) = weak.upgrade() {
                m.refresh();
            }
        });
    }
}

impl Row {
    fn show(&self, app: App) {
        self.name.set_label(&app.name);
        self.count.set_label(&tr_args("monitor-processes", &[("count", number(app.processes.len() as f64))]));
        self.cpu.set_label(&format!("{:.0} %", app.total.cpu));
        self.memory.set_label(&procs::size(app.total.memory));
        let busy = app.total.cpu >= 50.0;
        if busy {
            self.cpu.add_css_class("busy");
        } else {
            self.cpu.remove_css_class("busy");
        }
        self.app.replace(app);
    }
}

fn value_label(value: &str, class: &str) -> gtk::Label {
    gtk::Label::builder().label(value).xalign(1.0).css_classes([class]).build()
}

fn new_row(key: i32, name: &str, known: &Known) -> Rc<Row> {
    let icon = gtk::Image::builder().pixel_size(24).build();
    match known.get(name) {
        Some((_, Some(gicon))) => orbit_app::set_gicon(&icon, gicon, 24),
        _ => icon.set_icon_name(Some(&icon_for(name))),
    }
    let name_label = gtk::Label::builder().xalign(0.0).css_classes(["app-name"]).build();
    let count = gtk::Label::builder().xalign(0.0).css_classes(["count"]).build();
    let names = gtk::Box::builder().orientation(gtk::Orientation::Vertical).hexpand(true).build();
    names.append(&name_label);
    names.append(&count);
    let cpu = value_label("", "col-cpu");
    let memory = value_label("", "col-memory");
    let line = gtk::Box::builder().spacing(10).css_classes(["app"]).build();
    line.append(&icon);
    line.append(&names);
    line.append(&cpu);
    line.append(&memory);
    let processes = gtk::Box::builder()
        .orientation(gtk::Orientation::Vertical)
        .css_classes(["processes"])
        .build();
    let revealer = gtk::Revealer::builder().child(&processes).build();
    let column = gtk::Box::builder().orientation(gtk::Orientation::Vertical).build();
    column.append(&line);
    column.append(&revealer);
    let row = gtk::ListBoxRow::builder().child(&column).name(key.to_string()).build();
    Rc::new(Row {
        row,
        name: name_label,
        count,
        cpu,
        memory,
        revealer,
        processes,
        app: RefCell::new(App {
            key,
            name: name.to_owned(),
            processes: Vec::new(),
            total: procs::Use::default(),
        }),
    })
}

/// The installed applications by their programs' names (lower case, a
/// `-bin` taken off): their own names and icons.
struct Known(HashMap<String, (String, Option<gtk::gio::Icon>)>);

impl Known {
    fn new() -> Self {
        let mut map = HashMap::new();
        for info in gtk::gio::AppInfo::all() {
            let exe = info.executable();
            let Some(exe) = exe.file_name().map(|e| e.to_string_lossy().to_lowercase()) else {
                continue;
            };
            if matches!(exe.as_str(), "sh" | "bash" | "env" | "flatpak" | "") {
                continue;
            }
            map.entry(exe)
                .or_insert_with(|| (info.display_name().to_string(), info.icon()));
        }
        Self(map)
    }

    fn get(&self, program: &str) -> Option<&(String, Option<gtk::gio::Icon>)> {
        let lower = program.to_lowercase();
        self.0
            .get(&lower)
            .or_else(|| self.0.get(lower.trim_end_matches("-bin")))
    }

    /// The name to show for `program`.
    fn name(&self, program: &str) -> String {
        self.get(program).map_or_else(|| program.to_owned(), |(name, _)| name.clone())
    }
}

/// The icon theme's icon for a program's name, else a generic one.
fn icon_for(name: &str) -> String {
    let Some(display) = gdk::Display::default() else {
        return "application-x-executable".into();
    };
    let theme = gtk::IconTheme::for_display(&display);
    let lower = name.to_lowercase();
    let short = lower.strip_prefix("orbit-").unwrap_or(&lower).to_owned();
    [
        lower.clone(),
        format!("io.github.julas23.Orbit.{}", capitalised(&short)),
        short,
    ]
    .into_iter()
    .find(|n| theme.has_icon(n))
    .unwrap_or_else(|| "application-x-executable".into())
}

fn capitalised(word: &str) -> String {
    let mut chars = word.chars();
    chars
        .next()
        .map(|c| c.to_uppercase().chain(chars).collect())
        .unwrap_or_default()
}
