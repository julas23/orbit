//! The window: the sidebar of services in groups on the left (Wavebox's
//! layout), the page of the service shown on the right under a thin bar
//! (back, forward, reload, title, open outside).
//!
//! Groups fold away; a folded group shows the sum of its unread counts.
//! A right click on a service offers reload, mute, open outside, clear its
//! data and remove; "+" at the bottom adds one. Ctrl+1…9 picks a service,
//! Ctrl+Tab cycles the ones loaded, Ctrl+R reloads, Alt+←/→ go back and
//! forward, Ctrl+plus/minus/0 zoom, F12 opens the web inspector.
//!
//! As a browser (`browse`, `library`): Ctrl+F finds in the page, Ctrl+P
//! prints, Ctrl+D bookmarks, Ctrl+H the history, Ctrl+Shift+O the
//! bookmarks, Ctrl+K anything by name (a service, a tab, a bookmark, a
//! page visited), Ctrl+Shift+T the tab closed last, Ctrl+J the downloads,
//! F9 reader mode, F11 fullscreen, Ctrl+Shift+B the page alone (focus),
//! Ctrl+Shift+S a second page beside it, Ctrl+Shift+N a private window.
//! The address bar suggests pages from the bookmarks and the history.

use std::{
    cell::{Cell, RefCell},
    collections::HashMap,
    path::PathBuf,
    rc::Rc,
};

use gtk::{gdk, gio, glib, prelude::*};
use orbit_app::i18n::{text, tr, tr_args};
use orbit_common::ConfigDir;
use webkit6::prelude::*;

use crate::{
    browse::{self, Downloads, FindBar, Item, Suggestions},
    config::{self, Config},
    service::{Env, Service},
    state::State,
};

/// The built-in browser's start page and search, when the file names none.
const DEFAULT_HOME: &str = "https://www.google.com/";
const DEFAULT_SEARCH: &str = "https://www.google.com/search?q=";
/// The browser's key: its storage, icon and zoom.
const BROWSER_ID: &str = "orbit-browser";
/// Where the unread total goes out to the dock (see `announce`).
const LAUNCHER_PATH: &str = "/io/github/julas23/Orbit/Pathfinder/LauncherEntry";
const DOCK_NAME: &str = "io.github.julas23.Orbit.Dock";

/// A group in the sidebar: its unread badge, its services and the revealer
/// that folds it.
type GroupRow = (gtk::Label, Vec<Rc<Service>>, gtk::Revealer);

/// What a shortcut does, given the window and the action's parameter.
type Shortcut = Box<dyn Fn(&Rc<Window>, Option<&glib::Variant>)>;

pub struct Window {
    window: gtk::ApplicationWindow,
    env: Rc<Env>,
    cfg_path: PathBuf,
    cfg: RefCell<Config>,
    /// The customers the Orbit-Gate gives this person (never saved).
    customers: RefCell<Vec<(String, String)>>,
    /// In sidebar order.
    services: RefCell<Vec<Rc<Service>>>,
    groups_box: gtk::Box,
    /// Each group's unread badge, its services and whether it is folded.
    groups: RefCell<Vec<GroupRow>>,
    stack: gtk::Stack,
    /// The address bar: the page's address; what is typed opens in the
    /// browser.
    address: gtk::Entry,
    /// The address bar holds what the user is typing (or was emptied for
    /// it): the page's address does not overwrite it.
    editing: std::cell::Cell<bool>,
    /// The address bar's text is being set by the program, not typed.
    setting_address: std::cell::Cell<bool>,
    /// The built-in browser, at the top of the sidebar.
    browser: Rc<Service>,
    /// The browser's tabs, over the address bar while the browser shows.
    tabbar: gtk::Box,
    tabs_box: gtk::Box,
    /// "+", right after the last tab.
    new_tab: gtk::Button,
    /// The new tab whose page may not take the keys yet (see `guard_tab`).
    guard: RefCell<Option<(webkit6::WebView, gtk::EventControllerFocus, gtk::GestureClick)>>,
    back: gtk::Button,
    forward: gtk::Button,
    current: RefCell<Option<Rc<Service>>>,
    state: RefCell<State>,
    vault: Rc<crate::passwords::Vault>,
    key_button: gtk::Button,
    /// The unread total last sent to the dock.
    announced: std::cell::Cell<u32>,
    findbar: Rc<FindBar>,
    suggestions: RefCell<Option<Rc<Suggestions>>>,
    star: gtk::Button,
    sidebar: gtk::Box,
    bar: gtk::Box,
    /// The page shown and, when split, a second one beside it.
    split: gtk::Paned,
    side: RefCell<Option<(gtk::Box, webkit6::WebView)>>,
    focus_mode: Cell<bool>,
}

impl Window {
    pub fn new(app: &gtk::Application, dir: &ConfigDir) -> anyhow::Result<Rc<Self>> {
        let cfg: Config = dir.app("pathfinder")?;
        let base = |root: PathBuf| root.join("orbit").join("pathfinder");
        let downloads = Downloads::new();
        let env = Rc::new(Env {
            app: app.clone(),
            data: data_dir(&base(glib::user_data_dir())),
            cache: base(cache_root()),
            user_agent: cfg.user_agent.clone(),
            external_browser: cfg.external_browser.clone(),
            profiles: RefCell::new(HashMap::new()),
            notify_origins: RefCell::new(HashMap::new()),
            gate_said: RefCell::new(None),
            changed: RefCell::new(None),
            page_changed: RefCell::new(None),
            watching: RefCell::new(None),
            tabs_changed: RefCell::new(None),
            recipes: crate::recipe::Index::load(),
            shield: {
                let lists = cfg
                    .blocklists
                    .clone()
                    .unwrap_or_else(|| crate::shield::DEFAULT_LISTS.iter().map(|s| s.to_string()).collect());
                (!lists.is_empty()).then(|| crate::shield::Shield::new(&base(cache_root()), lists))
            },
            library: crate::library::Library::load(data_dir(&base(glib::user_data_dir())), cfg.history),
            downloads: downloads.clone(),
        });

        let window = gtk::ApplicationWindow::builder()
            .application(app)
            .title(tr("pathfinder-title"))
            .default_width(1400)
            .default_height(900)
            .css_classes(["orbit-pathfinder"])
            .build();

        let groups_box = gtk::Box::builder()
            .orientation(gtk::Orientation::Vertical)
            .css_classes(["groups"])
            .build();
        let scroller = gtk::ScrolledWindow::builder()
            .child(&groups_box)
            .hscrollbar_policy(gtk::PolicyType::Never)
            .vexpand(true)
            .hexpand(false)
            .build();
        let add = gtk::Button::builder()
            .icon_name("list-add-symbolic")
            .tooltip_text(tr("pathfinder-add"))
            .css_classes(["flat", "footer-button"])
            .build();
        let menu = gtk::MenuButton::builder()
            .icon_name("emblem-system-symbolic")
            .tooltip_text(tr("pathfinder-menu"))
            .css_classes(["flat", "footer-button"])
            .direction(gtk::ArrowType::Right)
            .build();
        // A fixed width: the group names inside would otherwise widen it.
        let sidebar = gtk::Box::builder()
            .orientation(gtk::Orientation::Vertical)
            .css_classes(["sidebar"])
            .hexpand(false)
            .width_request(40)
            .build();
        // "+" over the gear, one under the other: the sidebar stays narrow.
        let footer = gtk::Box::builder()
            .orientation(gtk::Orientation::Vertical)
            .css_classes(["footer"])
            .build();
        footer.append(&add);
        footer.append(&menu);
        // The browser, always there above the services.
        let top = gtk::Box::builder()
            .orientation(gtk::Orientation::Vertical)
            .css_classes(["group-services", "browser-slot"])
            .build();
        sidebar.append(&top);
        sidebar.append(&gtk::Separator::builder().css_classes(["group-separator"]).build());
        sidebar.append(&scroller);
        sidebar.append(&footer);

        let button = |icon: &str, tip: &str| {
            gtk::Button::builder()
                .icon_name(icon)
                .tooltip_text(tr(tip))
                .css_classes(["flat"])
                .build()
        };
        let back = button("go-previous-symbolic", "pathfinder-back");
        let forward = button("go-next-symbolic", "pathfinder-forward");
        let reload = button("view-refresh-symbolic", "pathfinder-reload");
        let outside = button("send-to-symbolic", "pathfinder-open-external");
        let key_button = button("changes-prevent-symbolic", "pathfinder-fill");
        let home = button("go-home-symbolic", "pathfinder-home");
        let star = button("non-starred-symbolic", "pathfinder-bookmark");
        let address = gtk::Entry::builder()
            .hexpand(true)
            .placeholder_text(tr("pathfinder-address-hint"))
            .input_purpose(gtk::InputPurpose::Url)
            .css_classes(["address"])
            .build();
        let bar = gtk::Box::builder().spacing(5).css_classes(["bar"]).build();
        for w in [
            home.upcast_ref::<gtk::Widget>(),
            back.upcast_ref(),
            forward.upcast_ref(),
            reload.upcast_ref(),
            address.upcast_ref(),
            star.upcast_ref(),
            downloads.button.upcast_ref(),
            key_button.upcast_ref(),
            outside.upcast_ref(),
        ] {
            bar.append(w);
        }
        let findbar = FindBar::new();

        let stack = gtk::Stack::builder().hexpand(true).vexpand(true).build();
        let empty = gtk::Label::builder()
            .label(tr("pathfinder-empty"))
            .css_classes(["empty"])
            .build();
        stack.add_named(&empty, Some("empty"));

        let tabs_box = gtk::Box::builder().spacing(2).css_classes(["tabs"]).build();
        let tabs_scroll = gtk::ScrolledWindow::builder()
            .child(&tabs_box)
            .vscrollbar_policy(gtk::PolicyType::Never)
            .hexpand(true)
            .propagate_natural_height(true)
            .build();
        let new_tab = gtk::Button::builder()
            .icon_name("list-add-symbolic")
            .tooltip_text(tr("pathfinder-new-tab"))
            .css_classes(["flat", "new-tab"])
            .focus_on_click(false)
            .valign(gtk::Align::Center)
            .build();
        let tabbar = gtk::Box::builder().css_classes(["tabbar"]).visible(false).build();
        tabbar.append(&tabs_scroll);
        let page = gtk::Box::builder().orientation(gtk::Orientation::Vertical).build();
        page.append(&tabbar);
        page.append(&bar);
        page.append(&findbar.widget);
        let split = gtk::Paned::builder()
            .start_child(&stack)
            .resize_start_child(true)
            .shrink_start_child(false)
            .vexpand(true)
            .build();
        page.append(&split);
        let root = gtk::Box::new(gtk::Orientation::Horizontal, 0);
        root.append(&sidebar);
        root.append(&page);
        window.set_child(Some(&root));

        let state = State::load();
        let browser = {
            let mut cfg_b =
                config::Service::new(&tr("pathfinder-browser"), cfg.home.as_deref().unwrap_or(DEFAULT_HOME));
            cfg_b.id = Some(BROWSER_ID.into());
            cfg_b.icon = Some("web-browser-symbolic".into());
            cfg_b.browser = true;
            // Any site opens here: none may notify by just asking.
            cfg_b.notifications = false;
            let zoom = state.zoom.get(BROWSER_ID).copied().unwrap_or(1.0);
            Service::new(cfg_b, &env, zoom)
        };
        top.append(&browser.button);
        let this = Rc::new(Self {
            window,
            env,
            cfg_path: config::path(dir),
            cfg: RefCell::new(cfg),
            customers: RefCell::default(),
            services: RefCell::new(Vec::new()),
            groups_box,
            groups: RefCell::new(Vec::new()),
            stack,
            address,
            editing: std::cell::Cell::new(false),
            setting_address: std::cell::Cell::new(false),
            browser,
            tabbar,
            tabs_box,
            new_tab: new_tab.clone(),
            guard: RefCell::new(None),
            back,
            forward,
            current: RefCell::new(None),
            state: RefCell::new(state),
            vault: Rc::new(crate::passwords::Vault::default()),
            key_button,
            announced: std::cell::Cell::new(0),
            findbar,
            suggestions: RefCell::default(),
            star: star.clone(),
            sidebar: sidebar.clone(),
            bar: bar.clone(),
            split,
            side: RefCell::default(),
            focus_mode: Cell::new(false),
        });
        star.connect_clicked(glib::clone!(
            #[weak]
            this,
            move |_| this.toggle_bookmark()
        ));
        {
            let weak = Rc::downgrade(&this);
            let suggestions = Suggestions::new(&this.address, move |url| {
                if let Some(w) = weak.upgrade() {
                    w.go_to(url);
                }
            });
            *this.suggestions.borrow_mut() = Some(suggestions);
        }
        this.window.connect_close_request(glib::clone!(
            #[weak]
            this,
            #[upgrade_or]
            glib::Propagation::Proceed,
            move |_| {
                this.env.library.save();
                glib::Propagation::Proceed
            }
        ));

        {
            let weak = Rc::downgrade(&this);
            *this.env.changed.borrow_mut() = Some(Box::new(move |()| {
                if let Some(w) = weak.upgrade() {
                    w.update_counts();
                }
            }));
            let weak = Rc::downgrade(&this);
            *this.env.gate_said.borrow_mut() = Some(Box::new(move |customers| {
                let Some(w) = weak.upgrade() else { return };
                if *w.customers.borrow() != customers {
                    *w.customers.borrow_mut() = customers;
                    // After the page's message is dealt with: this may
                    // drop the very page that sent it.
                    glib::idle_add_local_once(move || w.rebuild());
                }
            }));
            let weak = Rc::downgrade(&this);
            *this.env.watching.borrow_mut() = Some(Box::new(move |service| {
                weak.upgrade().is_some_and(|w| {
                    w.window.is_active()
                        && w.window.is_visible()
                        && w.current.borrow().as_ref().is_some_and(|c| c.key == service.key)
                })
            }));
            let weak = Rc::downgrade(&this);
            *this.env.page_changed.borrow_mut() = Some(Box::new(move |service| {
                if let Some(w) = weak.upgrade()
                    && w.current.borrow().as_ref().is_some_and(|c| c.key == service.key)
                {
                    w.update_bar();
                }
            }));
        }
        this.wire(&this.browser.clone());
        {
            let state = this.state.borrow();
            this.browser.set_restore(state.tabs.clone(), state.tab);
        }
        new_tab.connect_clicked(glib::clone!(
            #[weak]
            this,
            move |_| this.new_tab()
        ));
        let weak = Rc::downgrade(&this);
        *this.env.tabs_changed.borrow_mut() = Some(Box::new(move |service| {
            if let Some(w) = weak.upgrade()
                && service.key == w.browser.key
            {
                w.sync_tabs();
            }
        }));
        home.connect_clicked(glib::clone!(
            #[weak]
            this,
            move |_| this.go_home()
        ));
        this.address.connect_activate(glib::clone!(
            #[weak]
            this,
            move |e| {
                let picked = this.suggestions.borrow().as_ref().and_then(|s| {
                    let p = s.picked();
                    s.hide();
                    p
                });
                this.go_to(&picked.unwrap_or_else(|| e.text().to_string()));
            }
        ));
        {
            // Editing: the page's address waits; leaving puts it back.
            let focus = gtk::EventControllerFocus::new();
            // "Leave" alone also fires when the focus goes from the entry to
            // the text inside it; this is the focus leaving the bar.
            focus.connect_contains_focus_notify(glib::clone!(
                #[weak]
                this,
                move |focus| {
                    // A guarded new tab taking the focus is not the user leaving:
                    // the guard hands it back (see `guard_tab`).
                    if !focus.contains_focus() && this.guard.borrow().is_none() {
                        this.editing.set(false);
                        this.update_bar();
                    }
                    if !focus.contains_focus()
                        && let Some(s) = this.suggestions.borrow().as_ref()
                    {
                        s.hide();
                    }
                }
            ));
            this.address.add_controller(focus);
            // Typing makes it the user's text until Enter, Esc or leaving it.
            this.address.connect_changed(glib::clone!(
                #[weak]
                this,
                move |e| {
                    if !this.setting_address.get() {
                        this.editing.set(true);
                        let found = this.env.library.suggest(&e.text(), 8);
                        if let Some(s) = this.suggestions.borrow().as_ref() {
                            s.show(found, e.width());
                        }
                    }
                }
            ));
            let keys = gtk::EventControllerKey::new();
            keys.connect_key_pressed(glib::clone!(
                #[weak]
                this,
                #[upgrade_or]
                glib::Propagation::Proceed,
                move |_, key, _, _| {
                    if let Some(s) = this.suggestions.borrow().as_ref()
                        && s.shown()
                    {
                        match key {
                            gdk::Key::Down => {
                                s.step(1);
                                return glib::Propagation::Stop;
                            }
                            gdk::Key::Up => {
                                s.step(-1);
                                return glib::Propagation::Stop;
                            }
                            gdk::Key::Escape => {
                                s.hide();
                                return glib::Propagation::Stop;
                            }
                            _ => {}
                        }
                    }
                    if key != gdk::Key::Escape {
                        return glib::Propagation::Proceed;
                    }
                    this.editing.set(false);
                    this.update_bar();
                    this.unguard_tab();
                    this.with_view(|v| {
                        v.grab_focus();
                    });
                    glib::Propagation::Stop
                }
            ));
            this.address.add_controller(keys);
        }
        this.back.connect_clicked(glib::clone!(
            #[weak]
            this,
            move |_| this.with_view(|v| v.go_back())
        ));
        this.forward.connect_clicked(glib::clone!(
            #[weak]
            this,
            move |_| this.with_view(|v| v.go_forward())
        ));
        reload.connect_clicked(glib::clone!(
            #[weak]
            this,
            move |_| this.with_view(|v| v.reload())
        ));
        outside.connect_clicked(glib::clone!(
            #[weak]
            this,
            move |_| {
                if let Some(uri) = this.current_view().and_then(|v| v.uri()) {
                    this.env.open_external(&uri);
                }
            }
        ));
        add.connect_clicked(glib::clone!(
            #[weak]
            this,
            move |b| this.add_menu(b.upcast_ref())
        ));
        this.key_button.connect_clicked(glib::clone!(
            #[weak]
            this,
            move |_| this.fill_login()
        ));
        menu.set_popover(Some(&this.settings_menu()));
        this.install_keys(app);
        this.keep_logins();
        this.install_actions(app);

        this.rebuild();
        // Services always active load too, so their counts arrive — one
        // after the other, after the one shown: all at once, they fought
        // the page being looked at for the processor and the network.
        let waiting: Vec<Rc<Service>> = this
            .services
            .borrow()
            .iter()
            .filter(|s| s.cfg.borrow().always_active)
            .cloned()
            .collect();
        for (n, service) in waiting.into_iter().enumerate() {
            let weak = Rc::downgrade(&this);
            glib::timeout_add_local_once(std::time::Duration::from_millis(1500 * (n as u64 + 1)), move || {
                if let Some(w) = weak.upgrade()
                    && !service.is_loaded()
                {
                    w.attach(&service);
                }
            });
        }
        this.watch_hibernation();
        // A dock started (or restarted) after us hears the count again —
        // once it is listening: it takes its name before building itself.
        if let Some(conn) = app.dbus_connection() {
            let weak = Rc::downgrade(&this);
            gio::bus_watch_name_on_connection(
                &conn,
                DOCK_NAME,
                gio::BusNameWatcherFlags::NONE,
                move |_, _, _| {
                    let weak = weak.clone();
                    glib::timeout_add_local_once(std::time::Duration::from_secs(2), move || {
                        if let Some(w) = weak.upgrade() {
                            w.announce(w.announced.get());
                        }
                    });
                },
                |_, _| {},
            );
        }
        let last = this.state.borrow().last.clone();
        let first = {
            let services = this.services.borrow();
            last.and_then(|k| services.iter().find(|s| s.key == k).cloned())
                .or_else(|| services.first().cloned())
        };
        if let Some(service) = first {
            this.select(&service);
        }
        Ok(this)
    }

    pub fn window(&self) -> &gtk::ApplicationWindow {
        &self.window
    }

    fn current_view(&self) -> Option<webkit6::WebView> {
        self.current.borrow().as_ref().and_then(|s| s.view())
    }

    fn with_view(&self, f: impl FnOnce(&webkit6::WebView)) {
        if let Some(view) = self.current_view() {
            f(&view);
        }
    }

    /// Builds the sidebar from the config, keeping the services (and their
    /// loaded pages) that are still there.
    fn rebuild(self: &Rc<Self>) {
        while let Some(child) = self.groups_box.first_child() {
            self.groups_box.remove(&child);
        }
        let old: HashMap<String, Rc<Service>> = self
            .services
            .borrow_mut()
            .drain(..)
            .map(|s| (s.key.clone(), s))
            .collect();
        let mut kept = HashMap::new();
        let mut groups = Vec::new();
        let mut cfg = self.cfg.borrow().clone();
        // The gate's group over the user's own; not in the file.
        let gate = cfg.gate.clone();
        if let Some(gate) = &gate {
            let group = config::gate_group(gate, &tr("pathfinder-customers"), &self.customers.borrow());
            cfg.groups.insert(0, group);
        }
        // The browser first (Ctrl+1), whatever the file holds.
        kept.insert(self.browser.key.clone(), self.browser.clone());
        self.services.borrow_mut().push(self.browser.clone());
        // Who may notify, by profile — read when a profile's first page
        // starts.
        {
            let mut origins = self.env.notify_origins.borrow_mut();
            origins.clear();
            for s in cfg.groups.iter().flat_map(|g| &g.services).filter(|s| s.notifications) {
                origins.entry(s.profile()).or_default().push(s.url.clone());
            }
        }
        let mut seps = 0;
        for (index, group) in cfg.groups.iter().enumerate() {
            let collapsed = group
                .name
                .as_ref()
                .is_some_and(|n| self.state.borrow().collapsed.contains(n));
            let badge = gtk::Label::builder()
                .css_classes(["badge", "group-badge"])
                .visible(false)
                .build();
            let list = gtk::Box::builder()
                .orientation(gtk::Orientation::Vertical)
                .css_classes(["group-services"])
                .build();
            let revealer = gtk::Revealer::builder()
                .child(&list)
                .reveal_child(!collapsed)
                .transition_type(gtk::RevealerTransitionType::SlideDown)
                .build();
            // The same count `flatten` makes: a slot per heading or line.
            let from_gate = gate.is_some() && index == 0;
            let separator = |widget: &gtk::Widget, this: &Rc<Self>, n: usize| {
                if from_gate {
                    return;
                }
                this.draggable(widget, format!("sep:{n}"));
                this.separator_menu(widget, n);
            };
            match &group.name {
                // A named group: a heading that folds it.
                Some(name) => {
                    let header = self.group_header(name, collapsed, &badge, &revealer);
                    separator(header.upcast_ref(), self, seps);
                    seps += usize::from(!from_gate);
                    self.groups_box.append(&header);
                }
                // Otherwise just a line between it and the one above, in a
                // slot tall enough to grab.
                None if index > usize::from(gate.is_some()) => {
                    let line = gtk::Separator::builder()
                        .css_classes(["group-separator"])
                        .hexpand(true)
                        .valign(gtk::Align::Center)
                        .build();
                    let slot = gtk::Box::builder().css_classes(["separator-slot"]).build();
                    slot.append(&line);
                    separator(slot.upcast_ref(), self, seps);
                    seps += 1;
                    self.groups_box.append(&slot);
                }
                None => {}
            }
            let mut members = Vec::new();
            for cfg in &group.services {
                let key = cfg.key();
                let service = match old.get(&key) {
                    Some(s) => {
                        let icon_changed = s.cfg.borrow().icon != cfg.icon;
                        *s.cfg.borrow_mut() = cfg.clone();
                        s.button.set_tooltip_text(Some(&cfg.name));
                        if icon_changed {
                            // A cleared or new icon: the copy kept for the old one goes.
                            let _ = std::fs::remove_file(self.env.icon_file(&key));
                            s.apply_icon();
                        }
                        s.clone()
                    }
                    None => {
                        let zoom = self.state.borrow().zoom.get(&key).copied().unwrap_or(1.0);
                        let s = Service::new(cfg.clone(), &self.env, zoom);
                        self.wire(&s);
                        s
                    }
                };
                if let Some(parent) = service.button.parent().and_downcast::<gtk::Box>() {
                    parent.remove(&service.button);
                }
                list.append(&service.button);
                kept.insert(key, service.clone());
                members.push(service.clone());
                self.services.borrow_mut().push(service);
            }
            self.groups_box.append(&revealer);
            groups.push((badge, members, revealer));
        }
        *self.groups.borrow_mut() = groups;
        // Services gone from the config: their pages go too.
        for (key, service) in old {
            if !kept.contains_key(&key) {
                for view in service.views() {
                    self.stack.remove(&view);
                }
                service.drop_view();
                if self.current.borrow().as_ref().is_some_and(|c| c.key == key) {
                    *self.current.borrow_mut() = None;
                }
            }
        }
        if self.current.borrow().is_none() {
            match self.services.borrow().first().cloned() {
                Some(first) => self.select(&first),
                None => self.stack.set_visible_child_name("empty"),
            }
        }
        self.update_counts();
    }

    /// The heading of a named group: arrow, name and — folded — the sum of
    /// its unread counts. A click folds or unfolds it.
    fn group_header(
        self: &Rc<Self>,
        group: &str,
        collapsed: bool,
        badge: &gtk::Label,
        revealer: &gtk::Revealer,
    ) -> gtk::Button {
        let name = gtk::Label::builder()
            .label(group)
            .ellipsize(gtk::pango::EllipsizeMode::End)
            .max_width_chars(8)
            .hexpand(true)
            .xalign(0.0)
            .build();
        let arrow = gtk::Image::from_icon_name(if collapsed {
            "pan-end-symbolic"
        } else {
            "pan-down-symbolic"
        });
        let head = gtk::Box::builder().spacing(2).build();
        head.append(&arrow);
        head.append(&name);
        head.append(badge);
        let header = gtk::Button::builder()
            .child(&head)
            .tooltip_text(group)
            .css_classes(["flat", "group-header"])
            .build();
        let group = group.to_owned();
        header.connect_clicked(glib::clone!(
            #[weak(rename_to = this)]
            self,
            #[weak]
            revealer,
            move |_| {
                let open = !revealer.reveals_child();
                revealer.set_reveal_child(open);
                arrow.set_icon_name(Some(if open { "pan-down-symbolic" } else { "pan-end-symbolic" }));
                {
                    let mut state = this.state.borrow_mut();
                    state.collapsed.retain(|g| *g != group);
                    if !open {
                        state.collapsed.push(group.clone());
                    }
                    state.save();
                }
                this.update_counts();
            }
        ));
        header
    }

    /// Clicks on a service's button.
    fn wire(self: &Rc<Self>, service: &Rc<Service>) {
        let weak = Rc::downgrade(service);
        service.button.connect_clicked(glib::clone!(
            #[weak(rename_to = this)]
            self,
            #[strong]
            weak,
            move |_| {
                if let Some(s) = weak.upgrade() {
                    this.select(&s);
                }
            }
        ));
        if service.cfg.borrow().browser || service.cfg.borrow().gate {
            // Fixed in place, nothing to edit or remove.
            return;
        }
        let click = gtk::GestureClick::builder().button(gdk::BUTTON_SECONDARY).build();
        click.connect_pressed(glib::clone!(
            #[weak(rename_to = this)]
            self,
            #[strong]
            weak,
            move |_, _, _, _| {
                if let Some(s) = weak.upgrade() {
                    this.context_menu(&s);
                }
            }
        ));
        service.button.add_controller(click);
        let middle = gtk::GestureClick::builder().button(gdk::BUTTON_MIDDLE).build();
        middle.connect_pressed(move |_, _, _, _| {
            if let Some(s) = weak.upgrade() {
                s.reload();
            }
        });
        service.button.add_controller(middle);
        self.draggable(service.button.upcast_ref(), format!("svc:{}", service.key));
    }

    /// Makes the service's page and puts it in the stack.
    fn attach(&self, service: &Rc<Service>) -> webkit6::WebView {
        let view = service.ensure_view();
        for v in service.views() {
            if v.parent().is_none() {
                self.stack.add_child(&v);
            }
        }
        view
    }

    fn select(self: &Rc<Self>, service: &Rc<Service>) {
        self.unguard_tab();
        if let Some(old) = self.current.borrow().as_ref() {
            old.button.remove_css_class("active");
            old.touch();
        }
        service.touch();
        let view = self.attach(service);
        self.stack.set_visible_child(&view);
        service.button.add_css_class("active");
        *self.current.borrow_mut() = Some(service.clone());
        self.tabbar.set_visible(service.key == self.browser.key);
        if service.key == self.browser.key {
            self.sync_tabs();
        }
        view.grab_focus();
        self.update_bar();
        let mut state = self.state.borrow_mut();
        if state.last.as_deref() != Some(&service.key) {
            state.last = Some(service.key.clone());
            state.save();
        }
    }

    /// Once a minute, the services unused for `hibernate_after` minutes are
    /// unloaded (see `Service::can_hibernate`); the one shown never is.
    fn watch_hibernation(self: &Rc<Self>) {
        let weak = Rc::downgrade(self);
        glib::timeout_add_seconds_local(60, move || {
            let Some(this) = weak.upgrade() else {
                return glib::ControlFlow::Break;
            };
            let minutes = this.cfg.borrow().hibernate_after;
            if minutes > 0 {
                let current = this.current.borrow().as_ref().map(|c| c.key.clone());
                let idle: Vec<Rc<Service>> = this
                    .services
                    .borrow()
                    .iter()
                    .filter(|s| Some(&s.key) != current.as_ref() && s.can_hibernate(minutes))
                    .cloned()
                    .collect();
                for service in idle {
                    this.hibernate(&service);
                }
            }
            glib::ControlFlow::Continue
        });
    }

    fn hibernate(&self, service: &Service) {
        log::info!("hibernating {}", service.key);
        for view in service.views() {
            self.stack.remove(&view);
        }
        service.hibernate();
    }

    fn update_bar(&self) {
        let Some(view) = self.current_view() else {
            if !self.editing.get() {
                self.set_address("");
            }
            return;
        };
        if !self.editing.get() {
            self.set_address(view.uri().as_deref().unwrap_or_default());
        }
        self.address.set_tooltip_text(view.title().as_deref());
        self.back.set_sensitive(view.can_go_back());
        self.forward.set_sensitive(view.can_go_forward());
        let marked = view.uri().is_some_and(|u| self.env.library.is_bookmarked(&u));
        self.star.set_icon_name(if marked {
            "starred-symbolic"
        } else {
            "non-starred-symbolic"
        });
        self.findbar.set_view(Some(&view));
    }

    /// Group badges (on folded groups) and the window title.
    fn update_counts(&self) {
        let mut total = 0;
        for (badge, members, revealer) in self.groups.borrow().iter() {
            let sum: u32 = members.iter().map(|s| s.unread()).sum();
            total += sum;
            badge.set_label(&if sum > 99 { "99+".to_owned() } else { sum.to_string() });
            badge.set_visible(sum > 0 && !revealer.reveals_child());
        }
        let title = tr("pathfinder-title");
        self.window
            .set_title(Some(&if total > 0 { format!("({total}) {title}") } else { title }));
        if total != self.announced.get() {
            self.announce(total);
        }
    }

    /// The unread total on the dock's launcher: Unity's `LauncherEntry`
    /// signal, which docks (Orbit-Dock among them) read.
    fn announce(&self, total: u32) {
        self.announced.set(total);
        let Some(conn) = self.env.app.dbus_connection() else {
            return;
        };
        let app_id = self.env.app.application_id().unwrap_or_default();
        let props = glib::VariantDict::new(None);
        props.insert("count", total as i64);
        props.insert("count-visible", total > 0);
        let args =
            glib::Variant::tuple_from_iter([format!("application://{app_id}.desktop").to_variant(), props.end()]);
        if let Err(err) = conn.emit_signal(
            None,
            LAUNCHER_PATH,
            "com.canonical.Unity.LauncherEntry",
            "Update",
            Some(&args),
        ) {
            log::debug!("launcher count: {err}");
        }
    }

    fn context_menu(self: &Rc<Self>, service: &Rc<Service>) {
        let popover = gtk::Popover::builder()
            .has_arrow(false)
            .position(gtk::PositionType::Right)
            .build();
        popover.set_parent(&service.button);
        let list = gtk::Box::builder()
            .orientation(gtk::Orientation::Vertical)
            .css_classes(["menu-list"])
            .build();
        let item = |label: String, f: Box<dyn Fn()>| {
            let b = gtk::Button::builder()
                .label(label)
                .css_classes(["flat", "menu-item"])
                .build();
            if let Some(l) = b.child().and_downcast::<gtk::Label>() {
                l.set_xalign(0.0);
            }
            let p = popover.clone();
            b.connect_clicked(move |_| {
                p.popdown();
                f();
            });
            list.append(&b);
        };
        let s = service.clone();
        item(tr("pathfinder-reload"), Box::new(move || s.reload()));
        // Unloaded now; the one shown is not (its page would vanish).
        let shown = self.current.borrow().as_ref().is_some_and(|c| c.key == service.key);
        if service.is_loaded() && !shown {
            let (s, this) = (service.clone(), self.clone());
            item(tr("pathfinder-hibernate"), Box::new(move || this.hibernate(&s)));
        }
        let (key, this) = (service.key.clone(), self.clone());
        item(
            tr("pathfinder-edit"),
            Box::new(move || this.service_dialog(Some(key.clone()))),
        );
        let (key, this) = (service.key.clone(), self.clone());
        item(
            tr("pathfinder-move-up"),
            Box::new(move || this.move_service(&key, true)),
        );
        let (key, this) = (service.key.clone(), self.clone());
        item(
            tr("pathfinder-move-down"),
            Box::new(move || this.move_service(&key, false)),
        );
        let (key, this) = (service.key.clone(), self.clone());
        item(
            tr("pathfinder-separator-below"),
            Box::new(move || {
                this.edit_slots(|slots| {
                    if let Some(i) = slots
                        .iter()
                        .position(|s| matches!(s, Slot::Service(c) if c.key() == key))
                    {
                        slots.insert(i + 1, Slot::Separator(None));
                    }
                })
            }),
        );
        let muted = service.cfg.borrow().muted;
        let (s, this) = (service.clone(), self.clone());
        item(
            tr(if muted { "pathfinder-unmute" } else { "pathfinder-mute" }),
            Box::new(move || {
                s.set_muted(!muted);
                this.store_service(&s);
            }),
        );
        let (s, this) = (service.clone(), self.clone());
        item(
            tr("pathfinder-open-external"),
            Box::new(move || {
                let uri = s
                    .view()
                    .and_then(|v| v.uri())
                    .map(|u| u.to_string())
                    .unwrap_or_else(|| s.cfg.borrow().url.clone());
                this.env.open_external(&uri);
            }),
        );
        let (s, this) = (service.clone(), self.clone());
        item(
            tr("pathfinder-clear"),
            Box::new(move || {
                let s = s.clone();
                let sharing: Vec<String> = this
                    .services
                    .borrow()
                    .iter()
                    .filter(|o| o.profile() == s.profile() && o.key != s.key)
                    .map(|o| o.name())
                    .collect();
                let message = if sharing.is_empty() {
                    tr_args("pathfinder-clear-confirm", &[("name", text(s.name()))])
                } else {
                    tr_args(
                        "pathfinder-clear-confirm-shared",
                        &[("name", text(s.name())), ("others", text(sharing.join(", ")))],
                    )
                };
                this.confirm(&message, &tr("pathfinder-clear"), move || s.clear_data());
            }),
        );
        let (s, this) = (service.clone(), self.clone());
        item(
            tr("pathfinder-remove"),
            Box::new(move || {
                let (s2, this2) = (s.clone(), this.clone());
                this.confirm(
                    &tr_args("pathfinder-remove-confirm", &[("name", text(s.name()))]),
                    &tr("pathfinder-remove"),
                    move || this2.remove(&s2),
                );
            }),
        );
        popover.set_child(Some(&list));
        popover.connect_closed(|p| {
            let p = p.clone();
            glib::idle_add_local_once(move || p.unparent());
        });
        popover.popup();
    }

    fn confirm(&self, message: &str, action: &str, f: impl FnOnce() + 'static) {
        let dialog = gtk::AlertDialog::builder()
            .message(message)
            .buttons([tr("pathfinder-cancel"), action.to_owned()])
            .cancel_button(0)
            .default_button(0)
            .modal(true)
            .build();
        dialog.choose(Some(&self.window), gio::Cancellable::NONE, move |r| {
            if r == Ok(1) {
                f();
            }
        });
    }

    /// Writes a service's changed settings (mute) back to the config.
    fn store_service(&self, service: &Service) {
        let new = service.cfg.borrow().clone();
        let mut cfg = self.cfg.borrow_mut();
        for group in &mut cfg.groups {
            for s in &mut group.services {
                if s.key() == service.key {
                    *s = new.clone();
                }
            }
        }
        self.save(&cfg);
    }

    fn save(&self, cfg: &Config) {
        if let Err(err) = config::save(&self.cfg_path, cfg) {
            log::warn!("{}: {err:#}", self.cfg_path.display());
        }
    }

    fn remove(self: &Rc<Self>, service: &Rc<Service>) {
        {
            let mut cfg = self.cfg.borrow_mut();
            for group in &mut cfg.groups {
                group.services.retain(|s| s.key() != service.key);
            }
            self.save(&cfg);
        }
        self.rebuild();
    }

    /// "+" (`editing` = None) or "Edit…" on a service: name, address, group,
    /// a profile to share a login with, and the two choices that matter at
    /// once.
    fn service_dialog(self: &Rc<Self>, editing: Option<String>) {
        let old: Option<(usize, config::Service)> = editing.as_ref().and_then(|key| {
            self.cfg
                .borrow()
                .groups
                .iter()
                .enumerate()
                .find_map(|(gi, g)| g.services.iter().find(|s| s.key() == *key).map(|s| (gi, s.clone())))
        });
        let name = gtk::Entry::builder().hexpand(true).build();
        let url = gtk::Entry::builder().placeholder_text("https://").build();
        // Groups by name, or by their first service when unnamed; then "new".
        let mut choices: Vec<String> = self
            .cfg
            .borrow()
            .groups
            .iter()
            .enumerate()
            .map(|(i, g)| {
                g.name.clone().unwrap_or_else(|| match g.services.first() {
                    Some(first) => tr_args(
                        "pathfinder-group-n",
                        &[("n", text((i + 1).to_string())), ("first", text(first.name.clone()))],
                    ),
                    None => tr_args("pathfinder-group-empty", &[("n", text((i + 1).to_string()))]),
                })
            })
            .collect();
        let existing = choices.len() as u32;
        choices.push(tr("pathfinder-new-group"));
        let group = gtk::DropDown::from_strings(&choices.iter().map(String::as_str).collect::<Vec<_>>());
        let profile = gtk::Entry::builder()
            .placeholder_text(tr("pathfinder-profile-hint"))
            .build();
        let icon = gtk::Entry::builder()
            .placeholder_text(tr("pathfinder-icon-hint"))
            .build();
        let always = gtk::CheckButton::with_label(&tr("pathfinder-always-active"));
        let media = gtk::CheckButton::with_label(&tr("pathfinder-media"));
        if let Some((gi, s)) = &old {
            name.set_text(&s.name);
            url.set_text(&s.url);
            group.set_selected(*gi as u32);
            profile.set_text(s.profile.as_deref().unwrap_or_default());
            icon.set_text(s.icon.as_deref().unwrap_or_default());
            always.set_active(s.always_active);
            media.set_active(s.media);
        }
        let button = if old.is_some() {
            "pathfinder-save"
        } else {
            "pathfinder-add-button"
        };
        let go = gtk::Button::builder()
            .label(tr(button))
            .css_classes(["suggested-action"])
            .halign(gtk::Align::End)
            .build();
        let grid = gtk::Grid::builder()
            .row_spacing(10)
            .column_spacing(10)
            .css_classes(["dialog-box"])
            .build();
        for (row, (label, widget)) in [
            ("pathfinder-name", name.upcast_ref::<gtk::Widget>()),
            ("pathfinder-url", url.upcast_ref()),
            ("pathfinder-group", group.upcast_ref()),
            ("pathfinder-profile", profile.upcast_ref()),
            ("pathfinder-icon", icon.upcast_ref()),
        ]
        .into_iter()
        .enumerate()
        {
            grid.attach(
                &gtk::Label::builder().label(tr(label)).xalign(1.0).build(),
                0,
                row as i32,
                1,
                1,
            );
            grid.attach(widget, 1, row as i32, 1, 1);
        }
        grid.attach(&always, 1, 5, 1, 1);
        grid.attach(&media, 1, 6, 1, 1);
        grid.attach(&go, 1, 7, 1, 1);
        let title = if old.is_some() {
            "pathfinder-edit"
        } else {
            "pathfinder-add"
        };
        let dialog = gtk::Window::builder()
            .transient_for(&self.window)
            .modal(true)
            .title(tr(title))
            .resizable(false)
            .default_width(420)
            .css_classes(["orbit-pathfinder-dialog"])
            .child(&grid)
            .build();
        crate::ui::close_on_escape(dialog.upcast_ref());
        let run = Rc::new(glib::clone!(
            #[weak(rename_to = this)]
            self,
            #[weak]
            dialog,
            #[weak]
            name,
            #[weak]
            url,
            #[weak]
            group,
            #[weak]
            profile,
            #[weak]
            icon,
            #[weak]
            always,
            #[weak]
            media,
            move || {
                let mut address = url.text().trim().to_owned();
                if address.is_empty() {
                    url.grab_focus();
                    return;
                }
                if !address.contains("://") {
                    address = format!("https://{address}");
                }
                let mut label = name.text().trim().to_owned();
                if label.is_empty() {
                    label = crate::privacy::host(&address).unwrap_or_else(|| address.clone());
                }
                // Editing keeps what the dialog does not show (domains, proxy…).
                let mut service = old
                    .as_ref()
                    .map(|(_, s)| s.clone())
                    .unwrap_or_else(|| config::Service::new(&label, &address));
                let old_key = old.as_ref().map(|(_, s)| s.key());
                let old_profile = old.as_ref().map(|(_, s)| s.profile());
                service.name = label;
                service.url = address;
                service.always_active = always.is_active();
                service.media = media.is_active();
                service.profile = Some(profile.text().trim().to_owned()).filter(|p| !p.is_empty());
                service.icon = Some(icon.text().trim().to_owned()).filter(|i| !i.is_empty());
                match &old_key {
                    // A new name must not move the service to new storage
                    // (its login) or lose its icon and zoom: it keeps its key.
                    Some(key) if service.key() != *key => service.id = Some(key.clone()),
                    Some(_) => {}
                    // Two of the same name get storage of their own.
                    None => {
                        let taken: Vec<String> = this.services.borrow().iter().map(|s| s.key.clone()).collect();
                        if taken.contains(&service.key()) {
                            let base = service.key();
                            let free = (2..)
                                .map(|n| format!("{base}-{n}"))
                                .find(|k| !taken.contains(k))
                                .expect("free key");
                            service.id = Some(free);
                        }
                    }
                }
                let key = service.key();
                let new_url = service.url.clone();
                let profile_changed = old_profile.is_some_and(|p| p != service.profile());
                {
                    let mut cfg = this.cfg.borrow_mut();
                    let chosen = group.selected();
                    let same_group = old.as_ref().is_some_and(|(gi, _)| *gi as u32 == chosen);
                    let replaced = same_group
                        && cfg
                            .groups
                            .iter_mut()
                            .flat_map(|g| g.services.iter_mut())
                            .find(|s| Some(s.key()) == old_key)
                            .map(|s| *s = service.clone())
                            .is_some();
                    if !replaced {
                        if let Some(k) = &old_key {
                            for g in &mut cfg.groups {
                                g.services.retain(|s| s.key() != *k);
                            }
                        }
                        match cfg.groups.get_mut(chosen as usize).filter(|_| chosen < existing) {
                            Some(g) => g.services.push(service),
                            None => cfg.groups.push(config::Group {
                                name: None,
                                services: vec![service],
                            }),
                        }
                    }
                    this.save(&cfg);
                }
                // A loaded page in another profile's storage is made again.
                if profile_changed {
                    let loaded = this.services.borrow().iter().find(|s| s.key == key).cloned();
                    if let Some(s) = loaded {
                        if let Some(view) = s.view() {
                            this.stack.remove(&view);
                        }
                        s.drop_view();
                    }
                }
                this.rebuild();
                let service = this.services.borrow().iter().find(|s| s.key == key).cloned();
                if let Some(s) = service {
                    if let Some(view) = s.view()
                        && old_key.is_some()
                        && view
                            .uri()
                            .is_none_or(|u| crate::privacy::host(&u) != crate::privacy::host(&new_url))
                    {
                        view.load_uri(&new_url);
                    }
                    this.select(&s);
                }
                dialog.close();
            }
        ));
        {
            let run = run.clone();
            go.connect_clicked(move |_| run());
        }
        for entry in [&name, &url, &profile, &icon] {
            let run = run.clone();
            entry.connect_activate(move |_| run());
        }
        dialog.present();
        name.grab_focus();
    }

    /// "+": a service, or a separator (at the end of the sidebar, to drag
    /// where it goes).
    fn add_menu(self: &Rc<Self>, anchor: &gtk::Widget) {
        let popover = gtk::Popover::builder()
            .has_arrow(false)
            .position(gtk::PositionType::Right)
            .build();
        popover.set_parent(anchor);
        let list = gtk::Box::builder()
            .orientation(gtk::Orientation::Vertical)
            .css_classes(["menu-list"])
            .build();
        for (label, separator) in [("pathfinder-add-service", false), ("pathfinder-add-separator", true)] {
            let item = gtk::Button::builder()
                .label(tr(label))
                .css_classes(["flat", "menu-item"])
                .build();
            if let Some(l) = item.child().and_downcast::<gtk::Label>() {
                l.set_xalign(0.0);
            }
            let (this, p) = (self.clone(), popover.clone());
            item.connect_clicked(move |_| {
                p.popdown();
                if separator {
                    let this = this.clone();
                    glib::idle_add_local_once(move || this.edit_slots(|slots| slots.push(Slot::Separator(None))));
                } else {
                    this.service_dialog(None);
                }
            });
            list.append(&item);
        }
        popover.set_child(Some(&list));
        popover.connect_closed(|p| {
            let p = p.clone();
            glib::idle_add_local_once(move || p.unparent());
        });
        popover.popup();
    }

    /// Lets `widget` be dragged (as `id`, "svc:<key>" or "sep:<n>") and
    /// take drops: what lands on its upper half goes before it, on its
    /// lower half after it.
    fn draggable(self: &Rc<Self>, widget: &gtk::Widget, id: String) {
        let source = gtk::DragSource::builder().actions(gdk::DragAction::MOVE).build();
        let value = id.clone();
        source.connect_prepare(move |_, _, _| Some(gdk::ContentProvider::for_value(&value.to_value())));
        source.connect_drag_begin(|source, _| {
            if let Some(widget) = source.widget() {
                let paintable = gtk::WidgetPaintable::new(Some(&widget));
                source.set_icon(Some(&paintable), widget.width() / 2, widget.height() / 2);
            }
        });
        widget.add_controller(source);

        let target = gtk::DropTarget::new(glib::Type::STRING, gdk::DragAction::MOVE);
        let mark = |w: &gtk::Widget, y: f64| {
            let after = y > w.height() as f64 / 2.0;
            w.remove_css_class(if after { "drop-before" } else { "drop-after" });
            w.add_css_class(if after { "drop-after" } else { "drop-before" });
        };
        target.connect_enter(move |t, _, y| {
            if let Some(w) = t.widget() {
                mark(&w, y);
            }
            gdk::DragAction::MOVE
        });
        target.connect_motion(move |t, _, y| {
            if let Some(w) = t.widget() {
                mark(&w, y);
            }
            gdk::DragAction::MOVE
        });
        target.connect_leave(|t| {
            if let Some(w) = t.widget() {
                w.remove_css_class("drop-before");
                w.remove_css_class("drop-after");
            }
        });
        let weak = Rc::downgrade(self);
        target.connect_drop(move |t, value, _, y| {
            let Some(w) = t.widget() else { return false };
            w.remove_css_class("drop-before");
            w.remove_css_class("drop-after");
            let (Some(this), Ok(from)) = (weak.upgrade(), value.get::<String>()) else {
                return false;
            };
            if from == id {
                return false;
            }
            let after = y > w.height() as f64 / 2.0;
            let (from, to) = (from.clone(), id.clone());
            // After the drop finishes: the rebuild removes the widgets.
            glib::idle_add_local_once(move || {
                this.edit_slots(|slots| {
                    let find = |slots: &[Slot], id: &str| slots.iter().position(|s| s.id(slots) == id);
                    let Some(i) = find(slots, &from) else { return };
                    let ids: Vec<String> = slots.iter().map(|s| s.id(slots)).collect();
                    let moving = slots.remove(i);
                    // The target, found by the id it had before the move.
                    let Some(j) = ids.iter().position(|x| *x == to) else {
                        slots.insert(i, moving);
                        return;
                    };
                    let j = if j > i { j - 1 } else { j };
                    slots.insert(if after { j + 1 } else { j }, moving);
                })
            });
            true
        });
        widget.add_controller(target);
    }

    /// A right click on a separator: remove it (its group joins the one
    /// above).
    fn separator_menu(self: &Rc<Self>, widget: &gtk::Widget, n: usize) {
        let click = gtk::GestureClick::builder().button(gdk::BUTTON_SECONDARY).build();
        let weak = Rc::downgrade(self);
        let anchor = widget.clone();
        click.connect_pressed(move |_, _, _, _| {
            let Some(this) = weak.upgrade() else { return };
            let popover = gtk::Popover::builder()
                .has_arrow(false)
                .position(gtk::PositionType::Right)
                .build();
            popover.set_parent(&anchor);
            let remove = gtk::Button::builder()
                .label(tr("pathfinder-separator-remove"))
                .css_classes(["flat", "menu-item"])
                .build();
            let p = popover.clone();
            remove.connect_clicked(move |_| {
                p.popdown();
                let this = this.clone();
                glib::idle_add_local_once(move || {
                    this.edit_slots(|slots| {
                        let mut seen = 0;
                        slots.retain(|s| match s {
                            Slot::Separator(_) => {
                                seen += 1;
                                seen - 1 != n
                            }
                            Slot::Service(_) => true,
                        });
                    })
                });
            });
            popover.set_child(Some(&remove));
            popover.connect_closed(|p| {
                let p = p.clone();
                glib::idle_add_local_once(move || p.unparent());
            });
            popover.popup();
        });
        widget.add_controller(click);
    }

    /// Changes the sidebar as a flat list of services and separators, then
    /// saves it as groups again and rebuilds.
    fn edit_slots(self: &Rc<Self>, f: impl FnOnce(&mut Vec<Slot>)) {
        {
            let mut cfg = self.cfg.borrow_mut();
            let mut slots = flatten(&cfg.groups);
            f(&mut slots);
            cfg.groups = regroup(slots);
            self.save(&cfg);
        }
        self.rebuild();
    }

    /// Moves a service one place up or down; past the edge of its group, into
    /// the next group.
    fn move_service(self: &Rc<Self>, key: &str, up: bool) {
        {
            let mut cfg = self.cfg.borrow_mut();
            let Some((gi, si)) = cfg
                .groups
                .iter()
                .enumerate()
                .find_map(|(gi, g)| g.services.iter().position(|s| s.key() == key).map(|si| (gi, si)))
            else {
                return;
            };
            let len = cfg.groups[gi].services.len();
            match (up, si) {
                (true, 0) if gi > 0 => {
                    let s = cfg.groups[gi].services.remove(0);
                    cfg.groups[gi - 1].services.push(s);
                }
                (true, 0) => return,
                (true, _) => cfg.groups[gi].services.swap(si, si - 1),
                (false, _) if si + 1 < len => cfg.groups[gi].services.swap(si, si + 1),
                (false, _) if gi + 1 < cfg.groups.len() => {
                    let s = cfg.groups[gi].services.remove(si);
                    cfg.groups[gi + 1].services.insert(0, s);
                }
                (false, _) => return,
            }
            self.save(&cfg);
        }
        self.rebuild();
    }

    fn settings_menu(self: &Rc<Self>) -> gtk::Popover {
        let popover = gtk::Popover::builder().has_arrow(false).build();
        let list = gtk::Box::builder()
            .orientation(gtk::Orientation::Vertical)
            .css_classes(["menu-list"])
            .build();
        let edit = gtk::Button::builder()
            .label(tr("pathfinder-edit-config"))
            .css_classes(["flat", "menu-item"])
            .build();
        let reload = gtk::Button::builder()
            .label(tr("pathfinder-reload-config"))
            .css_classes(["flat", "menu-item"])
            .build();
        let import = gtk::Button::builder()
            .label(tr("pathfinder-import-title"))
            .css_classes(["flat", "menu-item"])
            .build();
        let entry = |label: &str, f: fn(&Rc<Window>)| {
            let b = gtk::Button::builder()
                .label(tr(label))
                .css_classes(["flat", "menu-item"])
                .build();
            let weak = Rc::downgrade(self);
            let p = popover.downgrade();
            b.connect_clicked(move |_| {
                if let Some(p) = p.upgrade() {
                    p.popdown();
                }
                if let Some(w) = weak.upgrade() {
                    f(&w);
                }
            });
            b
        };
        let browse_items = [
            entry("pathfinder-history", |w| w.history()),
            entry("pathfinder-bookmarks", |w| w.bookmarks()),
            entry("pathfinder-private-window", |w| w.private_window(None)),
            entry("pathfinder-translate", |w| w.translate()),
            entry("pathfinder-clear-history", |w| {
                let weak = Rc::downgrade(w);
                w.confirm(
                    &tr("pathfinder-clear-history-question"),
                    &tr("pathfinder-clear-history"),
                    move || {
                        if let Some(w) = weak.upgrade() {
                            w.env.library.clear_history();
                        }
                    },
                );
            }),
        ];
        for item in browse_items.iter() {
            if let Some(label) = item.child().and_downcast::<gtk::Label>() {
                label.set_xalign(0.0);
            }
            list.append(item);
        }
        list.append(&gtk::Separator::new(gtk::Orientation::Horizontal));
        for item in [&edit, &reload, &import] {
            if let Some(label) = item.child().and_downcast::<gtk::Label>() {
                label.set_xalign(0.0);
            }
            list.append(item);
        }
        import.connect_clicked(glib::clone!(
            #[weak(rename_to = this)]
            self,
            #[weak]
            popover,
            move |_| {
                popover.popdown();
                this.vault.import_dialog(this.window.upcast_ref());
            }
        ));
        popover.set_child(Some(&list));
        edit.connect_clicked(glib::clone!(
            #[weak(rename_to = this)]
            self,
            #[weak]
            popover,
            move |_| {
                popover.popdown();
                if !this.cfg_path.exists() {
                    this.save(&this.cfg.borrow());
                }
                let uri = gio::File::for_path(&this.cfg_path).uri();
                if let Err(err) = gio::AppInfo::launch_default_for_uri(&uri, None::<&gio::AppLaunchContext>) {
                    log::warn!("{uri}: {err}");
                }
            }
        ));
        reload.connect_clicked(glib::clone!(
            #[weak(rename_to = this)]
            self,
            #[weak]
            popover,
            move |_| {
                popover.popdown();
                this.reload_config();
            }
        ));
        popover
    }

    fn reload_config(self: &Rc<Self>) {
        let text = std::fs::read_to_string(&self.cfg_path).unwrap_or_default();
        match serde_yaml_ng::from_str::<Config>(&text) {
            Ok(cfg) => {
                *self.cfg.borrow_mut() = cfg;
                self.rebuild();
            }
            Err(err) => log::warn!("{}: {err}", self.cfg_path.display()),
        }
    }

    fn install_actions(self: &Rc<Self>, app: &gtk::Application) {
        // A notification clicked: its service, in front.
        let action = gio::SimpleAction::new("service", Some(glib::VariantTy::STRING));
        action.connect_activate(glib::clone!(
            #[weak(rename_to = this)]
            self,
            move |_, param| {
                let Some(key) = param.and_then(|p| p.get::<String>()) else {
                    return;
                };
                let service = this.services.borrow().iter().find(|s| s.key == key).cloned();
                if let Some(s) = service {
                    this.select(&s);
                    s.notification_clicked();
                }
                this.window.present();
            }
        ));
        app.add_action(&action);
    }

    /// The shortcuts, as window actions with application accelerators:
    /// GTK runs those before the key reaches the page, which a key
    /// controller on the window does not see while a page has the focus.
    fn install_keys(self: &Rc<Self>, app: &gtk::Application) {
        let add = |name: &str, param: Option<&glib::VariantTy>, f: Shortcut| {
            let action = gio::SimpleAction::new(name, param);
            let weak = Rc::downgrade(self);
            action.connect_activate(move |_, p| {
                if let Some(this) = weak.upgrade() {
                    f(&this, p);
                }
            });
            self.window.add_action(&action);
        };
        add(
            "pick",
            Some(glib::VariantTy::INT32),
            Box::new(|this, p| {
                let n = p.and_then(|p| p.get::<i32>()).unwrap_or(1).max(1) as usize - 1;
                let s = this.services.borrow().get(n).cloned();
                if let Some(s) = s {
                    this.select(&s);
                }
            }),
        );
        add("next", None, Box::new(|this, _| this.cycle(1)));
        add("previous", None, Box::new(|this, _| this.cycle(-1)));
        add("reload", None, Box::new(|this, _| this.with_view(|v| v.reload())));
        add(
            "reload-hard",
            None,
            Box::new(|this, _| this.with_view(|v| v.reload_bypass_cache())),
        );
        add("back", None, Box::new(|this, _| this.with_view(|v| v.go_back())));
        add("forward", None, Box::new(|this, _| this.with_view(|v| v.go_forward())));
        add("zoom-in", None, Box::new(|this, _| this.zoom(Some(0.1))));
        add("zoom-out", None, Box::new(|this, _| this.zoom(Some(-0.1))));
        add("zoom-reset", None, Box::new(|this, _| this.zoom(None)));
        add("fill", None, Box::new(|this, _| this.fill_login()));
        add(
            "address",
            None,
            Box::new(|this, _| {
                this.address.grab_focus();
                this.address.select_region(0, -1);
            }),
        );
        add("home", None, Box::new(|this, _| this.go_home()));
        add("new-tab", None, Box::new(|this, _| this.new_tab()));
        add(
            "close-tab",
            None,
            Box::new(|this, _| {
                if this.browsing() {
                    let i = this.browser.active_tab();
                    this.close_tab(i);
                }
            }),
        );
        add("next-tab", None, Box::new(|this, _| this.step_tab(1)));
        add(
            "find",
            None,
            Box::new(|this, _| {
                if let Some(v) = this.current_view() {
                    this.findbar.show(&v);
                }
            }),
        );
        add(
            "print",
            None,
            Box::new(|this, _| {
                if let Some(v) = this.current_view() {
                    webkit6::PrintOperation::new(&v).run_dialog(Some(&this.window));
                }
            }),
        );
        add("bookmark", None, Box::new(|this, _| this.toggle_bookmark()));
        add("history", None, Box::new(|this, _| this.history()));
        add("bookmarks", None, Box::new(|this, _| this.bookmarks()));
        add("anything", None, Box::new(|this, _| this.anything()));
        add("reopen-tab", None, Box::new(|this, _| this.reopen_tab()));
        add("downloads", None, Box::new(|this, _| this.env.downloads.button.popup()));
        add("reader", None, Box::new(|this, _| this.reader()));
        add(
            "fullscreen",
            None,
            Box::new(|this, _| {
                if this.window.is_fullscreen() {
                    this.window.unfullscreen();
                } else {
                    this.window.fullscreen();
                }
            }),
        );
        add("focus-mode", None, Box::new(|this, _| this.toggle_focus_mode()));
        add("split", None, Box::new(|this, _| this.toggle_split()));
        add("private", None, Box::new(|this, _| this.private_window(None)));
        add("translate", None, Box::new(|this, _| this.translate()));
        add("previous-tab", None, Box::new(|this, _| this.step_tab(-1)));
        add(
            "inspect",
            None,
            Box::new(|this, _| {
                this.with_view(|v| {
                    if let Some(i) = v.inspector() {
                        i.show();
                    }
                })
            }),
        );
        for n in 1..=9 {
            app.set_accels_for_action(&format!("win.pick({n})"), &[&format!("<Control>{n}")]);
        }
        for (action, keys) in [
            ("win.next", &["<Control>Tab"][..]),
            ("win.previous", &["<Control><Shift>Tab", "<Control>ISO_Left_Tab"]),
            ("win.reload", &["<Control>r", "F5"]),
            ("win.reload-hard", &["<Control><Shift>r", "<Shift>F5"]),
            ("win.back", &["<Alt>Left"]),
            ("win.forward", &["<Alt>Right"]),
            ("win.zoom-in", &["<Control>plus", "<Control>equal", "<Control>KP_Add"]),
            ("win.zoom-out", &["<Control>minus", "<Control>KP_Subtract"]),
            ("win.zoom-reset", &["<Control>0", "<Control>KP_0"]),
            ("win.inspect", &["F12"]),
            ("win.fill", &["<Control><Shift>l"]),
            ("win.address", &["<Control>l", "F6"]),
            ("win.home", &["<Alt>Home"]),
            ("win.new-tab", &["<Control>t"]),
            ("win.close-tab", &["<Control>w"]),
            ("win.next-tab", &["<Control>Page_Down"]),
            ("win.previous-tab", &["<Control>Page_Up"]),
            ("win.find", &["<Control>f"]),
            ("win.print", &["<Control>p"]),
            ("win.bookmark", &["<Control>d"]),
            ("win.history", &["<Control>h"]),
            ("win.bookmarks", &["<Control><Shift>o"]),
            ("win.anything", &["<Control>k"]),
            ("win.reopen-tab", &["<Control><Shift>t"]),
            ("win.downloads", &["<Control>j"]),
            ("win.reader", &["F9"]),
            ("win.fullscreen", &["F11"]),
            ("win.focus-mode", &["<Control><Shift>b"]),
            ("win.split", &["<Control><Shift>s"]),
            ("win.private", &["<Control><Shift>n"]),
        ] {
            app.set_accels_for_action(action, keys);
        }
    }

    // ------------------------------------------------------- browsing

    /// Ctrl+D: the page shown bookmarked, or no longer.
    fn toggle_bookmark(&self) {
        let Some(view) = self.current_view() else { return };
        let Some(url) = view.uri() else { return };
        self.env
            .library
            .toggle_bookmark(&url, view.title().as_deref().unwrap_or(""));
        self.update_bar();
    }

    /// Opens `url` in the browser: a new tab, shown.
    fn open_in_browser(self: &Rc<Self>, url: &str) {
        let browser = self.browser.clone();
        browser.new_tab(url, true);
        self.select(&browser);
    }

    fn visit_item(self: &Rc<Self>, url: &str, title: &str, icon: &'static str) -> Item {
        let weak = Rc::downgrade(self);
        let u = url.to_string();
        Item::new(
            if title.is_empty() {
                url.to_string()
            } else {
                title.to_string()
            },
            url.to_string(),
            icon,
            move || {
                if let Some(w) = weak.upgrade() {
                    w.open_in_browser(&u);
                }
            },
        )
    }

    /// Ctrl+H: the pages visited, newest first; Delete forgets one.
    fn history(self: &Rc<Self>) {
        let weak = Rc::downgrade(self);
        let query: browse::Query = Rc::new(move |text: &str| {
            let Some(w) = weak.upgrade() else { return Vec::new() };
            let text = text.to_lowercase();
            w.env
                .library
                .history()
                .into_iter()
                .filter(|v| {
                    text.is_empty() || v.url.to_lowercase().contains(&text) || v.title.to_lowercase().contains(&text)
                })
                .take(200)
                .map(|v| {
                    let mut item = w.visit_item(&v.url, &v.title, "document-open-recent-symbolic");
                    let lib = w.env.library.clone();
                    let url = v.url.clone();
                    item.delete = Some(Rc::new(move || lib.forget(&url)));
                    item
                })
                .collect()
        });
        browse::choose(self.window.upcast_ref(), &tr("pathfinder-history"), query);
    }

    /// Ctrl+Shift+O: the bookmarks; Delete takes one away.
    fn bookmarks(self: &Rc<Self>) {
        let weak = Rc::downgrade(self);
        let query: browse::Query = Rc::new(move |text: &str| {
            let Some(w) = weak.upgrade() else { return Vec::new() };
            let text = text.to_lowercase();
            w.env
                .library
                .bookmarks()
                .into_iter()
                .filter(|b| {
                    text.is_empty() || b.url.to_lowercase().contains(&text) || b.title.to_lowercase().contains(&text)
                })
                .map(|b| {
                    let mut item = w.visit_item(&b.url, &b.title, "starred-symbolic");
                    let lib = w.env.library.clone();
                    let url = b.url.clone();
                    let weak = Rc::downgrade(&w);
                    item.delete = Some(Rc::new(move || {
                        lib.remove_bookmark(&url);
                        if let Some(w) = weak.upgrade() {
                            w.update_bar();
                        }
                    }));
                    item
                })
                .collect()
        });
        browse::choose(self.window.upcast_ref(), &tr("pathfinder-bookmarks"), query);
    }

    /// Ctrl+K: a service, a tab of the browser, a bookmark, a page of the
    /// history — or, failing those, what was typed, searched.
    fn anything(self: &Rc<Self>) {
        let weak = Rc::downgrade(self);
        let query: browse::Query = Rc::new(move |typed: &str| {
            let Some(w) = weak.upgrade() else { return Vec::new() };
            let lower = typed.trim().to_lowercase();
            let mut items = Vec::new();
            let services: Vec<Rc<Service>> = w.services.borrow().clone();
            for s in std::iter::once(w.browser.clone()).chain(services) {
                let name = s.name();
                if lower.is_empty() || name.to_lowercase().contains(&lower) {
                    let weak = Rc::downgrade(&w);
                    let s2 = s.clone();
                    items.push(Item::new(name, String::new(), "view-grid-symbolic", move || {
                        if let Some(w) = weak.upgrade() {
                            w.select(&s2);
                        }
                    }));
                }
            }
            for (i, view) in w.browser.views().iter().enumerate() {
                let title = view.title().map(|t| t.to_string()).unwrap_or_default();
                let url = view.uri().map(|u| u.to_string()).unwrap_or_default();
                if lower.is_empty() || title.to_lowercase().contains(&lower) || url.to_lowercase().contains(&lower) {
                    let weak = Rc::downgrade(&w);
                    items.push(Item::new(title, url, "tab-new-symbolic", move || {
                        if let Some(w) = weak.upgrade() {
                            let b = w.browser.clone();
                            w.select(&b);
                            b.show_tab(i);
                        }
                    }));
                }
            }
            if !lower.is_empty() {
                for (url, title) in w.env.library.suggest(&lower, 12) {
                    items.push(w.visit_item(&url, &title, "document-open-recent-symbolic"));
                }
                let weak = Rc::downgrade(&w);
                let typed = typed.trim().to_string();
                items.push(Item::new(
                    tr_args("pathfinder-search-for", &[("text", text(typed.clone()))]),
                    String::new(),
                    "system-search-symbolic",
                    move || {
                        if let Some(w) = weak.upgrade() {
                            w.go_to(&typed);
                        }
                    },
                ));
            }
            items
        });
        browse::choose(self.window.upcast_ref(), &tr("pathfinder-anything"), query);
    }

    /// Ctrl+Shift+T: the tab closed last, open again.
    fn reopen_tab(self: &Rc<Self>) {
        if let Some(url) = self.env.library.reopen() {
            self.open_in_browser(&url);
        }
    }

    /// F9: the article alone, in clear type; again, the page as it was.
    fn reader(&self) {
        let Some(view) = self.current_view() else { return };
        view.evaluate_javascript(
            &format!("(function() {{ {} }})()", browse::READER),
            None,
            Some("orbit-reader"),
            gio::Cancellable::NONE,
            |result| {
                if let Err(err) = result {
                    log::warn!("reader: {err}");
                }
            },
        );
    }

    /// Ctrl+Shift+B: the page alone — no sidebar, no bars — and back.
    fn toggle_focus_mode(&self) {
        let on = !self.focus_mode.get();
        self.focus_mode.set(on);
        self.sidebar.set_visible(!on);
        self.bar.set_visible(!on);
        let browsing = self
            .current
            .borrow()
            .as_ref()
            .is_some_and(|c| c.key == self.browser.key);
        self.tabbar.set_visible(!on && browsing);
    }

    /// Ctrl+Shift+S: the page shown, open a second time beside it (on the
    /// same storage), each going its own way; again, back to one.
    fn toggle_split(self: &Rc<Self>) {
        if let Some((holder, view)) = self.side.borrow_mut().take() {
            self.split.set_end_child(None::<&gtk::Widget>);
            view.try_close();
            drop(holder);
            return;
        }
        let Some(current) = self.current.borrow().clone() else {
            return;
        };
        let url = current
            .view()
            .and_then(|v| v.uri())
            .map(|u| u.to_string())
            .unwrap_or_else(|| self.cfg.borrow().home.clone().unwrap_or_else(|| DEFAULT_HOME.into()));
        let view = current.side_view(&url);
        let title = gtk::Label::builder()
            .xalign(0.0)
            .hexpand(true)
            .ellipsize(gtk::pango::EllipsizeMode::End)
            .css_classes(["side-title"])
            .build();
        let back = gtk::Button::builder()
            .icon_name("go-previous-symbolic")
            .css_classes(["flat"])
            .tooltip_text(tr("pathfinder-back"))
            .build();
        let close = gtk::Button::builder()
            .icon_name("window-close-symbolic")
            .css_classes(["flat"])
            .tooltip_text(tr("pathfinder-split-close"))
            .build();
        let head = gtk::Box::builder().spacing(5).css_classes(["side-bar"]).build();
        head.append(&back);
        head.append(&title);
        head.append(&close);
        let holder = gtk::Box::builder()
            .orientation(gtk::Orientation::Vertical)
            .width_request(320)
            .build();
        holder.append(&head);
        holder.append(&view);
        {
            let title = title.clone();
            view.connect_title_notify(move |v| title.set_label(v.title().as_deref().unwrap_or("")));
        }
        {
            let v = view.clone();
            back.connect_clicked(move |_| v.go_back());
        }
        close.connect_clicked(glib::clone!(
            #[weak(rename_to = this)]
            self,
            move |_| this.toggle_split()
        ));
        self.split.set_end_child(Some(&holder));
        let width = self.split.width();
        self.split.set_position(if width > 0 { width / 2 } else { 700 });
        *self.side.borrow_mut() = Some((holder, view));
    }

    /// Ctrl+Shift+N: a private window, on `url` or empty.
    fn private_window(&self, url: Option<&str>) {
        let search = self
            .cfg
            .borrow()
            .search
            .clone()
            .unwrap_or_else(|| DEFAULT_SEARCH.into());
        browse::private_window(&self.env.app, url.unwrap_or(""), search);
    }

    /// The page shown, translated by the service `translate:` names.
    fn translate(self: &Rc<Self>) {
        let Some(template) = self.cfg.borrow().translate.clone() else {
            let dialog = gtk::AlertDialog::builder()
                .modal(true)
                .message(tr("pathfinder-translate-none"))
                .detail(tr("pathfinder-translate-none-detail"))
                .build();
            dialog.show(Some(&self.window));
            return;
        };
        let Some(url) = self.current_view().and_then(|v| v.uri()) else {
            return;
        };
        let lang = glib::language_names()
            .first()
            .map(|l| l.split(['_', '.', '@']).next().unwrap_or("en").to_string())
            .filter(|l| l != "C" && l != "POSIX")
            .unwrap_or_else(|| "en".into());
        let encoded = glib::Uri::escape_string(&url, None, false);
        let target = template.replace("{url}", &encoded).replace("{lang}", &lang);
        self.open_in_browser(&target);
    }

    /// Opens what was typed in the address bar — an address, or a search —
    /// in the browser, which comes forward.
    fn go_to(self: &Rc<Self>, text: &str) {
        let search = self
            .cfg
            .borrow()
            .search
            .clone()
            .unwrap_or_else(|| DEFAULT_SEARCH.into());
        let url = crate::privacy::typed(text, &search);
        if url.is_empty() {
            return;
        }
        self.editing.set(false);
        let browser = self.browser.clone();
        // In the browser, the tab shown goes there; from a service, a new
        // tab, so the browser's own tab is left as it was.
        if self.browsing() {
            browser.open(&url);
        } else {
            browser.new_tab(&url, true);
        }
        self.select(&browser);
        // Off it goes: the page takes the keys from here on.
        self.unguard_tab();
        if let Some(view) = browser.view() {
            view.grab_focus();
        }
    }

    /// A link handed over by another program: a new tab in the browser.
    pub fn open_link(self: &Rc<Self>, uri: &str) {
        let url = crate::privacy::typed(uri, DEFAULT_SEARCH);
        if url.is_empty() {
            return;
        }
        let browser = self.browser.clone();
        browser.new_tab(&url, true);
        self.select(&browser);
    }

    /// "+" (Ctrl+T): a new tab on the start page, the address bar ready to
    /// type into.
    fn new_tab(self: &Rc<Self>) {
        let home = self.cfg.borrow().home.clone().unwrap_or_else(|| DEFAULT_HOME.into());
        let browser = self.browser.clone();
        browser.new_tab(&home, true);
        self.select(&browser);
        // Empty and waiting for what is typed: the start page loading does
        // not fill it, nor take the keys (Google's page focuses its own search
        // box) — the page gets the focus only when clicked, or after Enter.
        self.set_address("");
        self.editing.set(true);
        if let Some(view) = browser.view() {
            self.guard_tab(&view);
        }
        // After the click that got here is done with (the strip it came
        // from is made again).
        let address = self.address.clone();
        glib::idle_add_local_once(move || {
            address.grab_focus();
        });
    }

    /// Keeps the keys in the address bar while a new tab's page loads: a
    /// page that focuses itself (Google's search box) gives them back, until
    /// it is clicked or Enter is pressed.
    fn guard_tab(self: &Rc<Self>, view: &webkit6::WebView) {
        self.unguard_tab();
        let focus = gtk::EventControllerFocus::new();
        let address = self.address.clone();
        focus.connect_contains_focus_notify(move |focus| {
            if focus.contains_focus() {
                let address = address.clone();
                glib::idle_add_local_once(move || {
                    address.grab_focus();
                });
            }
        });
        let click = gtk::GestureClick::new();
        click.set_propagation_phase(gtk::PropagationPhase::Capture);
        let weak = Rc::downgrade(self);
        click.connect_pressed(move |gesture, _, _, _| {
            // Removed after this click is done with: a controller taken off
            // while it handles an event brings GTK down.
            if let Some(this) = weak.upgrade() {
                glib::idle_add_local_once(move || this.unguard_tab());
            }
            if let Some(view) = gesture.widget() {
                view.grab_focus();
            }
        });
        view.add_controller(focus.clone());
        view.add_controller(click.clone());
        *self.guard.borrow_mut() = Some((view.clone(), focus, click));
    }

    fn unguard_tab(&self) {
        let guard = self.guard.borrow_mut().take();
        if let Some((view, focus, click)) = guard {
            view.remove_controller(&focus);
            view.remove_controller(&click);
            // The keys went elsewhere meanwhile: the bar shows the address.
            let in_bar = gtk::prelude::GtkWindowExt::focus(&self.window).is_some_and(|f| f.is_ancestor(&self.address));
            if !in_bar {
                self.editing.set(false);
                self.update_bar();
            }
        }
    }

    /// Sets the address bar's text as the program (not as typing).
    fn set_address(&self, text: &str) {
        if self.address.text() != text {
            self.setting_address.set(true);
            self.address.set_text(text);
            self.setting_address.set(false);
        }
    }

    /// Closes the browser's tab `index` (Ctrl+W: the one shown).
    fn close_tab(self: &Rc<Self>, index: usize) {
        if let Some(url) = self.browser.views().get(index).and_then(|v| v.uri()) {
            self.env.library.closed(&url);
        }
        if let Some(view) = self.browser.close_tab(index) {
            self.stack.remove(&view);
        }
    }

    /// The tab strip, made again from the browser's tabs; the tab shown
    /// goes to the front when the browser is what is shown.
    fn sync_tabs(self: &Rc<Self>) {
        let browser = self.browser.clone();
        for v in browser.views() {
            if v.parent().is_none() {
                self.stack.add_child(&v);
            }
        }
        if self.browsing()
            && let Some(view) = browser.view()
        {
            self.stack.set_visible_child(&view);
            self.update_bar();
        }
        while let Some(child) = self.tabs_box.first_child() {
            self.tabs_box.remove(&child);
        }
        let active = browser.active_tab();
        for (i, view) in browser.views().iter().enumerate() {
            let icon = gtk::Image::builder().pixel_size(16).build();
            match view.favicon() {
                Some(texture) => icon.set_from_gicon(&texture),
                None => icon.set_icon_name(Some("web-browser-symbolic")),
            }
            let title = view
                .title()
                .filter(|t| !t.is_empty())
                .map(|t| t.to_string())
                .or_else(|| view.uri().map(|u| u.to_string()))
                .unwrap_or_else(|| tr("pathfinder-new-tab"));
            let label = gtk::Label::builder()
                .label(&title)
                .ellipsize(gtk::pango::EllipsizeMode::End)
                .max_width_chars(18)
                .width_chars(18)
                .xalign(0.0)
                .build();
            let close = gtk::Button::builder()
                .icon_name("window-close-symbolic")
                .css_classes(["flat", "tab-close"])
                .tooltip_text(tr("pathfinder-close-tab"))
                .build();
            // A box, not a button: a button inside a button (the ×) would
            // never get its click.
            let tab = gtk::Box::builder()
                .spacing(5)
                .tooltip_text(&title)
                .css_classes(["tab"])
                .build();
            tab.append(&icon);
            tab.append(&label);
            tab.append(&close);
            if i == active {
                tab.add_css_class("active");
            }
            let pick = gtk::GestureClick::builder().button(gdk::BUTTON_PRIMARY).build();
            let weak = Rc::downgrade(self);
            pick.connect_released(move |_, _, _, _| {
                if let Some(w) = weak.upgrade() {
                    w.unguard_tab();
                    w.browser.show_tab(i);
                }
            });
            tab.add_controller(pick);
            let weak = Rc::downgrade(self);
            close.connect_clicked(move |_| {
                if let Some(w) = weak.upgrade() {
                    glib::idle_add_local_once(move || w.close_tab(i));
                }
            });
            // A middle click closes it, as in every browser.
            let middle = gtk::GestureClick::builder().button(gdk::BUTTON_MIDDLE).build();
            let weak = Rc::downgrade(self);
            middle.connect_released(move |_, _, _, _| {
                if let Some(w) = weak.upgrade() {
                    glib::idle_add_local_once(move || w.close_tab(i));
                }
            });
            tab.add_controller(middle);
            self.tabs_box.append(&tab);
        }
        self.tabs_box.append(&self.new_tab);
    }

    /// Whether the browser is what is shown.
    fn browsing(&self) -> bool {
        self.current
            .borrow()
            .as_ref()
            .is_some_and(|c| c.key == self.browser.key)
    }

    /// The browser's tabs, kept for the next run.
    fn save_tabs(&self) {
        let mut state = self.state.borrow_mut();
        state.tabs = self.browser.tab_urls();
        state.tab = self.browser.active_tab().min(state.tabs.len().saturating_sub(1));
        state.save();
    }

    /// Home: the browser, on its start page.
    fn go_home(self: &Rc<Self>) {
        let home = self.cfg.borrow().home.clone().unwrap_or_else(|| DEFAULT_HOME.into());
        let browser = self.browser.clone();
        browser.open(&home);
        self.select(&browser);
    }

    /// Fills the page's login form from Bitwarden.
    fn fill_login(&self) {
        if let Some(view) = self.current_view() {
            self.vault
                .fill(self.window.upcast_ref(), &view, self.key_button.upcast_ref());
        }
    }

    /// Session cookies are written when the window closes (which waits for
    /// them, a second at most) and every few minutes meanwhile.
    fn keep_logins(self: &Rc<Self>) {
        let weak = Rc::downgrade(self);
        glib::timeout_add_local(crate::cookies::SAVE_EVERY, move || {
            let Some(this) = weak.upgrade() else {
                return glib::ControlFlow::Break;
            };
            this.save_cookies(|| {});
            this.save_tabs();
            glib::ControlFlow::Continue
        });
        let saved = Rc::new(std::cell::Cell::new(false));
        self.window.connect_close_request(glib::clone!(
            #[weak(rename_to = this)]
            self,
            #[upgrade_or]
            glib::Propagation::Proceed,
            move |window| {
                if saved.get() {
                    return glib::Propagation::Proceed;
                }
                this.save_tabs();
                let finish = {
                    let (saved, window) = (saved.clone(), window.clone());
                    move || {
                        if !saved.replace(true) {
                            window.close();
                        }
                    }
                };
                let finish = Rc::new(finish);
                let f = finish.clone();
                this.save_cookies(move || f());
                // A cookie store that never answers must not keep the window.
                glib::timeout_add_local_once(std::time::Duration::from_secs(1), move || finish());
                glib::Propagation::Stop
            }
        ));
    }

    /// Writes every loaded service's session cookies, then calls `done`.
    fn save_cookies(&self, done: impl FnOnce() + 'static) {
        // One per profile: services sharing a profile share its cookies.
        let mut seen = std::collections::HashSet::new();
        let loaded: Vec<Rc<Service>> = self
            .services
            .borrow()
            .iter()
            .filter(|s| s.is_loaded() && seen.insert(s.profile()))
            .cloned()
            .collect();
        if loaded.is_empty() {
            done();
            return;
        }
        let left = Rc::new(std::cell::Cell::new(loaded.len()));
        let done = Rc::new(std::cell::Cell::new(Some(Box::new(done) as Box<dyn FnOnce()>)));
        for service in loaded {
            let (left, done) = (left.clone(), done.clone());
            service.save_cookies(move || {
                left.set(left.get() - 1);
                if left.get() == 0
                    && let Some(done) = done.take()
                {
                    done();
                }
            });
        }
    }

    /// The next (or previous) tab of the browser, when it shows.
    fn step_tab(self: &Rc<Self>, step: isize) {
        if !self.browsing() {
            return;
        }
        let n = self.browser.views().len() as isize;
        if n > 1 {
            let next = (self.browser.active_tab() as isize + step).rem_euclid(n) as usize;
            self.browser.show_tab(next);
        }
    }

    /// The next (or previous) service already loaded.
    fn cycle(self: &Rc<Self>, step: isize) {
        let services: Vec<Rc<Service>> = self
            .services
            .borrow()
            .iter()
            .filter(|s| s.is_loaded())
            .cloned()
            .collect();
        if services.is_empty() {
            return;
        }
        let at = self
            .current
            .borrow()
            .as_ref()
            .and_then(|c| services.iter().position(|s| s.key == c.key))
            .unwrap_or(0) as isize;
        let next = (at + step).rem_euclid(services.len() as isize) as usize;
        self.select(&services[next]);
    }

    fn zoom(&self, step: Option<f64>) {
        let Some(service) = self.current.borrow().clone() else {
            return;
        };
        let zoom = step.map_or(1.0, |s| ((service.zoom() + s) * 10.0).round() / 10.0);
        service.set_zoom(zoom);
        let mut state = self.state.borrow_mut();
        if (zoom - 1.0).abs() < f64::EPSILON {
            state.zoom.remove(&service.key);
        } else {
            state.zoom.insert(service.key.clone(), service.zoom());
        }
        state.save();
    }
}

/// The sidebar as a flat list: a separator where each group but the first
/// begins (and before a named first group), then its services.
#[derive(Debug, Clone)]
enum Slot {
    /// The group's name, when it has one.
    Separator(Option<String>),
    Service(config::Service),
}

impl Slot {
    /// "svc:<key>", or "sep:<n>" for the n-th separator in `slots`.
    fn id(&self, slots: &[Slot]) -> String {
        match self {
            Slot::Service(s) => format!("svc:{}", s.key()),
            Slot::Separator(_) => {
                let n = slots
                    .iter()
                    .take_while(|s| !std::ptr::eq(*s, self))
                    .filter(|s| matches!(s, Slot::Separator(_)))
                    .count();
                format!("sep:{n}")
            }
        }
    }
}

fn flatten(groups: &[config::Group]) -> Vec<Slot> {
    let mut slots = Vec::new();
    for (i, g) in groups.iter().enumerate() {
        if i > 0 || g.name.is_some() {
            slots.push(Slot::Separator(g.name.clone()));
        }
        slots.extend(g.services.iter().cloned().map(Slot::Service));
    }
    slots
}

/// Back to groups. A separator stays even with nothing after it yet (one
/// just added, to drag services under); only "Remove separator" takes it
/// away.
fn regroup(slots: Vec<Slot>) -> Vec<config::Group> {
    let mut groups: Vec<config::Group> = Vec::new();
    let mut current = config::Group::default();
    for slot in slots {
        match slot {
            Slot::Separator(name) => {
                let previous = std::mem::replace(
                    &mut current,
                    config::Group {
                        name,
                        services: Vec::new(),
                    },
                );
                // Before a first separator there may be no group at all.
                if !(groups.is_empty() && previous.services.is_empty() && previous.name.is_none()) {
                    groups.push(previous);
                }
            }
            Slot::Service(s) => current.services.push(s),
        }
    }
    groups.push(current);
    groups
}

#[cfg(test)]
mod tests {
    use super::*;

    fn svc(name: &str) -> config::Service {
        config::Service::new(name, "https://a.example/")
    }

    fn names(groups: &[config::Group]) -> Vec<Vec<String>> {
        groups
            .iter()
            .map(|g| g.services.iter().map(|s| s.name.clone()).collect())
            .collect()
    }

    #[test]
    fn flattens_and_regroups() {
        let groups = vec![
            config::Group {
                name: None,
                services: vec![svc("A"), svc("B")],
            },
            config::Group {
                name: None,
                services: vec![svc("C")],
            },
        ];
        let mut slots = flatten(&groups);
        assert_eq!(
            slots.iter().map(|s| s.id(&slots)).collect::<Vec<_>>(),
            ["svc:a", "svc:b", "sep:0", "svc:c"]
        );
        // Moving the separator up one: B joins C's group.
        let sep = slots.remove(2);
        slots.insert(1, sep);
        assert_eq!(names(&regroup(slots.clone())), [vec!["A"], vec!["B", "C"]]);
        // A separator added at the end stays, with nothing under it yet.
        slots.push(Slot::Separator(None));
        let groups = regroup(slots);
        assert_eq!(names(&groups), [vec!["A"], vec!["B", "C"], vec![]]);
        // And flattens back to the same slots.
        assert_eq!(flatten(&groups).len(), 5);
    }
}

/// A folder of ours, 0700, under `parent` (a shared one, 1777):
/// `<parent>/<prefix><uid>`. `None` when it cannot be made, or someone
/// else's folder already has the name.
fn own_dir(parent: &str, prefix: &str) -> Option<PathBuf> {
    use std::os::unix::fs::{MetadataExt, PermissionsExt};
    let uid = rustix::process::getuid().as_raw();
    let dir = PathBuf::from(format!("{parent}/{prefix}{uid}"));
    std::fs::create_dir_all(&dir).ok()?;
    let meta = std::fs::metadata(&dir).ok()?;
    if meta.uid() != uid {
        return None;
    }
    std::fs::set_permissions(&dir, std::fs::Permissions::from_mode(0o700)).ok()?;
    Some(dir)
}

/// Where the web cache goes: `~/.cache`, unless the home is on the
/// network (the hp's is NFS): then WebKit's thousands of small reads and
/// writes — the disk cache, the compiled block lists — would each cross
/// the network, so they go to `/var/tmp/orbit-<uid>` on the machine's own
/// disk (kept across reboots, unlike /tmp). A cache only: nothing is lost
/// if it goes.
fn cache_root() -> PathBuf {
    let home_cache = glib::user_cache_dir();
    if !on_network(&home_cache) {
        return home_cache;
    }
    match own_dir("/var/tmp", "orbit-") {
        Some(local) => {
            log::info!(
                "pathfinder: the home is on the network; the cache goes to {}",
                local.display()
            );
            local
        }
        None => home_cache,
    }
}

/// Where the browser keeps its data — cookies, logins, site storage,
/// trusted certificates, icons: `home` (`~/.local/share/orbit/pathfinder`),
/// unless the home is on the network. Then each machine keeps its own, in
/// `/var/lib/orbit-local/<uid>/pathfinder` (the package makes the shared
/// folder; unlike /var/tmp, nothing there is cleaned by age), the home's
/// copied there the first time. The home's copy stays as it was.
fn data_dir(home: &std::path::Path) -> PathBuf {
    if !on_network(home) {
        return home.to_path_buf();
    }
    let Some(local) = own_dir("/var/lib/orbit-local", "").map(|d| d.join("pathfinder")) else {
        log::warn!("pathfinder: /var/lib/orbit-local is missing; the data stays in the home, on the network");
        return home.to_path_buf();
    };
    if !local.exists() {
        if home.is_dir() {
            log::info!(
                "pathfinder: copying the data from {} to {}",
                home.display(),
                local.display()
            );
            let partial = local.with_extension("copying");
            let _ = std::fs::remove_dir_all(&partial);
            let copied = std::process::Command::new("cp")
                .arg("-a")
                .arg(home)
                .arg(&partial)
                .status()
                .is_ok_and(|s| s.success())
                && std::fs::rename(&partial, &local).is_ok();
            if !copied {
                log::error!("pathfinder: copying the data failed; it stays in the home this time");
                let _ = std::fs::remove_dir_all(&partial);
                return home.to_path_buf();
            }
        } else if std::fs::create_dir_all(&local).is_err() {
            return home.to_path_buf();
        }
    }
    log::info!(
        "pathfinder: the home is on the network; the data is in {}",
        local.display()
    );
    local
}

/// Whether `path` (or the nearest folder above it that exists) is on a
/// network or host-shared filesystem.
fn on_network(path: &std::path::Path) -> bool {
    const NETWORK: &[u64] = &[
        0x6969,      // NFS
        0x517B,      // SMB
        0xFF53_4D42, // CIFS
        0xFE53_4D42, // SMB2
        0x6573_5546, // FUSE (sshfs, virtiofs)
        0x0102_1997, // 9p
        0x00C3_6400, // Ceph
    ];
    let mut at = Some(path);
    while let Some(dir) = at {
        if let Ok(stat) = rustix::fs::statfs(dir) {
            #[allow(clippy::unnecessary_cast)]
            return NETWORK.contains(&(stat.f_type as u64));
        }
        at = dir.parent();
    }
    false
}
