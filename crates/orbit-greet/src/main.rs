//! Orbit-Greet: the face of orbit-core's locked state — login and screen
//! lock are one thing (PLANO-CORE §7). The core launches it on a
//! connection of its own and shows its window, full screen on the monitor
//! with the pointer, only while locked; the password checked by PAM
//! (`pam`), it asks the core to unlock (`link`).
//!
//! Around the card (§7.2): keyboard layout, network and battery in a
//! corner (`status`), power off, reboot and suspend below (`power`, with
//! its commands in `greet.yaml`).
//!
//! With more than one person on the machine and Orbit-Login running the
//! seat (PLANO-CORE §7.4), the others are below the card: choosing one
//! opens their session behind this one, and their password, checked by
//! Orbit-Login, shows it. This session stays locked.
//!
//! With Orbit-Login and orbit-local-station installed, the card also
//! chooses where the session runs, as a display manager chooses a
//! desktop: Local unlocks this one, Remote has Orbit-Login check the same
//! password and open the station (pending §9) on another console, this
//! session staying locked behind.
//!
//! As the greeter (PLANO-DISTRO §6.4: run by a system account, while an
//! encrypted `/home` is shut and no one's session can start), the card is
//! for the default user of Orbit-Login, the others below, and the
//! password goes to Orbit-Login, which opens `/home` with it and shows
//! that user's session; the greeter's ends. Where the seat asks for a name
//! (`greeter: true` of Orbit-Login: a machine of a domain) the card has a
//! field for it, and shows no one.
//!
//! It stays running between locks: at each `locked` the field is emptied
//! and ready. Wrong passwords wait longer each time. Run anywhere else it
//! is a preview: a right password just quits.
//!
//!   orbit-greet [-c|--config DIR]

mod link;
mod pam;
mod power;
mod status;

use std::{
    cell::{Cell, RefCell},
    path::{Path, PathBuf},
    rc::Rc,
    time::Duration,
};

use gtk::{gdk, gio, glib, prelude::*};
use orbit_app::i18n::{number, tr, tr_args};
use orbit_common::{ConfigDir, style::Style};

use crate::link::{Event, Link};

/// Wrong passwords that cost no wait; after them, 2, 4, 8… up to 30 s.
const FREE_TRIES: u32 = 2;
const MAX_WAIT: u64 = 30;

fn main() -> glib::ExitCode {
    env_logger::Builder::from_env(env_logger::Env::default().default_filter_or("info")).init();
    let config = match config_dir() {
        Ok(dir) => dir,
        Err(err) => {
            eprintln!("orbit-greet: {err}");
            return glib::ExitCode::FAILURE;
        }
    };
    // Never unique: a greet the core launches again must not hand over to
    // one still going away and quit.
    let app = gtk::Application::builder()
        .application_id("io.github.julas23.Orbit.Greet")
        .flags(gio::ApplicationFlags::NON_UNIQUE)
        .build();
    let keep = Rc::new(std::cell::RefCell::new(None));
    app.connect_activate(move |app| {
        if !app.windows().is_empty() {
            return;
        }
        let Some(display) = gdk::Display::default() else {
            log::error!("no display");
            app.quit();
            return;
        };
        let dir = ConfigDir::new(&config);
        let style = Style::install(&display, include_str!("../../../data/greet.css"), &dir.style_path());
        let theme = orbit_app::theme::install(&display);
        *keep.borrow_mut() = Some((style, theme));
        let power = dir.app::<power::Config>("greet").unwrap_or_else(|err| {
            log::error!("greet.yaml: {err:#}");
            power::Config::default()
        });
        build(app, &display, power);
    });
    app.run_with_args::<&str>(&[])
}

fn config_dir() -> Result<PathBuf, String> {
    let mut args = std::env::args().skip(1);
    let mut dir = ConfigDir::default_path();
    while let Some(arg) = args.next() {
        match arg.as_str() {
            "-c" | "--config" => dir = args.next().ok_or("--config needs a directory")?.into(),
            "-h" | "--help" => {
                println!("Usage: orbit-greet [-c|--config DIR]  (launched by orbit-core while locked)");
                std::process::exit(0);
            }
            other => return Err(format!("unknown argument: {other}")),
        }
    }
    Ok(dir)
}

/// What the screen holds, for the handlers.
struct Greet {
    /// Who the session is.
    me: String,
    /// Who the card is for: `me`, or someone to switch to.
    chosen: RefCell<String>,
    /// The people who can log in, when Orbit-Login can switch to them.
    people: Vec<orbit_login::User>,
    avatar: gtk::Image,
    name: gtk::Label,
    /// The greeter's field for a name, where the seat asks for one.
    typed: Option<gtk::Entry>,
    real_name: Option<String>,
    others: gtk::Box,
    /// Local or Remote, when the station can be opened.
    modes: gtk::Box,
    remote: gtk::ToggleButton,
    /// Orbit-Login and orbit-local-station are there.
    can_station: bool,
    /// The greeter's: every password goes to Orbit-Login's `login`.
    greeter: bool,
    link: Option<Rc<Link>>,
    app: gtk::Application,
    password: gtk::PasswordEntry,
    message: gtk::Label,
    /// Wrong passwords since the last unlock, and whether a check or a
    /// wait is going on.
    failures: Cell<u32>,
    busy: Cell<bool>,
    /// The password or the question of a power button, and that question.
    pages: gtk::Stack,
    question: gtk::Label,
    yes: gtk::Button,
    no: gtk::Button,
    asked: Cell<Option<power::Action>>,
    power: power::Config,
}

fn build(app: &gtk::Application, display: &gdk::Display, power: power::Config) {
    let (user, real_name) = pam::user();
    let window = gtk::ApplicationWindow::builder()
        .application(app)
        .title("Orbit")
        .css_classes(["orbit-greet"])
        .build();
    // Only the right password leaves.
    window.connect_close_request(|_| glib::Propagation::Stop);

    let time = gtk::Label::builder().css_classes(["time"]).build();
    let date = gtk::Label::builder().css_classes(["date"]).build();
    tick(&time, &date);
    {
        let (time, date) = (time.clone(), date.clone());
        glib::timeout_add_seconds_local(1, move || {
            tick(&time, &date);
            glib::ControlFlow::Continue
        });
    }

    let avatar = gtk::Image::builder().pixel_size(120).css_classes(["avatar"]).build();
    show_avatar(&avatar, &user, &glib::home_dir());
    let name = gtk::Label::builder()
        .label(real_name.as_deref().unwrap_or(&user))
        .css_classes(["name"])
        .build();
    let password = gtk::PasswordEntry::builder()
        .placeholder_text(tr("greet-password"))
        .show_peek_icon(true)
        .css_classes(["password"])
        .build();
    let message = gtk::Label::builder()
        .css_classes(["message"])
        .wrap(true)
        .justify(gtk::Justification::Center)
        .build();
    let local = gtk::ToggleButton::builder()
        .label(tr("greet-local"))
        .active(true)
        .can_focus(false)
        .hexpand(true)
        .build();
    let remote = gtk::ToggleButton::builder()
        .label(tr("greet-remote"))
        .group(&local)
        .can_focus(false)
        .hexpand(true)
        .build();
    let modes = gtk::Box::builder()
        .homogeneous(true)
        .css_classes(["modes", "linked"])
        .visible(false)
        .build();
    modes.append(&local);
    modes.append(&remote);

    let login = gtk::Box::builder().orientation(gtk::Orientation::Vertical).build();
    for widget in [
        avatar.upcast_ref::<gtk::Widget>(),
        name.upcast_ref(),
        modes.upcast_ref(),
        password.upcast_ref(),
        message.upcast_ref(),
    ] {
        login.append(widget);
    }
    let question = gtk::Label::builder()
        .css_classes(["question"])
        .wrap(true)
        .justify(gtk::Justification::Center)
        .build();
    let no = gtk::Button::builder().label(tr("session-no")).hexpand(true).build();
    let yes = gtk::Button::builder()
        .label(tr("session-yes"))
        .hexpand(true)
        .css_classes(["yes"])
        .build();
    let answers = gtk::Box::builder().spacing(10).homogeneous(true).build();
    answers.append(&no);
    answers.append(&yes);
    let confirm = gtk::Box::builder()
        .orientation(gtk::Orientation::Vertical)
        .spacing(20)
        .valign(gtk::Align::Center)
        .css_classes(["confirm"])
        .build();
    confirm.append(&question);
    confirm.append(&answers);
    let pages = gtk::Stack::builder()
        .transition_type(gtk::StackTransitionType::Crossfade)
        .vhomogeneous(true)
        .build();
    pages.add_named(&login, Some("login"));
    pages.add_named(&confirm, Some("confirm"));

    let card = gtk::Box::builder()
        .orientation(gtk::Orientation::Vertical)
        .halign(gtk::Align::Center)
        .valign(gtk::Align::Center)
        .css_classes(["card"])
        .build();
    let others = gtk::Box::builder()
        .spacing(10)
        .halign(gtk::Align::Center)
        .css_classes(["others"])
        .build();
    for widget in [
        time.upcast_ref::<gtk::Widget>(),
        date.upcast_ref(),
        pages.upcast_ref(),
        others.upcast_ref(),
    ] {
        card.append(widget);
    }
    let screen = gtk::Overlay::builder().child(&card).build();
    screen.add_overlay(&status::new(display));

    let link = Link::connect(display);
    if link.is_none() {
        log::warn!("no orbit_greet_v1: not launched by orbit-core; a preview (the right password quits)");
    }
    // Someone to switch to only from a lock the core holds, on a seat
    // Orbit-Login runs.
    let people = if link.is_some() && orbit_login::available() {
        orbit_login::users()
    } else {
        Vec::new()
    };
    let greeter = user == orbit_login::GREETER && link.is_some() && orbit_login::available();
    let typed = (greeter && (orbit_login::asks_name() || people.is_empty())).then(|| {
        let entry = gtk::Entry::builder()
            .placeholder_text(tr("greet-user"))
            .input_purpose(gtk::InputPurpose::Name)
            .css_classes(["password", "user"])
            .build();
        login.insert_child_after(&entry, Some(&name));
        name.set_visible(false);
        entry
    });
    let people = if typed.is_some() { Vec::new() } else { people };
    let people = if greeter || (power.people && people.len() > 1 && people.iter().any(|p| p.name == user)) {
        people
    } else {
        Vec::new()
    };
    // The remote session likewise, with the station installed.
    let can_station = !greeter
        && link.is_some()
        && orbit_login::available()
        && glib::find_program_in_path("orbit-local-station").is_some();
    modes.set_visible(can_station);
    let greet = Rc::new(Greet {
        chosen: RefCell::new(user.clone()),
        me: user,
        people,
        avatar,
        name,
        typed: typed.clone(),
        real_name,
        others,
        modes,
        remote,
        can_station,
        greeter,
        link: link.clone(),
        app: app.clone(),
        password: password.clone(),
        message,
        failures: Cell::new(0),
        busy: Cell::new(false),
        pages,
        question,
        yes: yes.clone(),
        no: no.clone(),
        asked: Cell::new(None),
        power,
    });
    {
        let greet = greet.clone();
        screen.add_overlay(&power::new(move |action| greet.ask(action)));
    }
    window.set_child(Some(&screen));
    {
        let greet = greet.clone();
        no.connect_clicked(move |_| greet.back());
    }
    {
        let greet = greet.clone();
        yes.connect_clicked(move |_| greet.answered());
    }
    // Escape leaves a question; nothing else of the keys is the greet's.
    let keys = gtk::EventControllerKey::new();
    {
        let greet = greet.clone();
        keys.connect_key_pressed(move |_, key, _, _| {
            if key == gdk::Key::Escape && greet.asked.get().is_some() {
                greet.back();
                return glib::Propagation::Stop;
            }
            if key == gdk::Key::Escape && !greet.greeter && *greet.chosen.borrow() != greet.me && !greet.busy.get() {
                greet.choose(&greet.me.clone());
                return glib::Propagation::Stop;
            }
            glib::Propagation::Proceed
        });
    }
    window.add_controller(keys);
    {
        let greet = greet.clone();
        password.connect_activate(move |_| greet.submit());
    }
    if let Some(link) = &link {
        let greet = greet.clone();
        link.watch(move |event| greet.event(event));
    }
    if let Some(typed) = &typed {
        let password = password.clone();
        typed.connect_activate(move |typed| {
            if !typed.text().trim().is_empty() {
                password.grab_focus();
            }
        });
    } else if greeter {
        let first = orbit_login::default_user().filter(|d| greet.people.iter().any(|p| &p.name == d));
        let first = first.unwrap_or_else(|| greet.people[0].name.clone());
        greet.choose(&first);
    } else {
        greet.show_others();
    }
    window.present();
    greet.focus();
}

impl Greet {
    /// To the first field still to fill.
    fn focus(&self) {
        match &self.typed {
            Some(typed) if typed.text().trim().is_empty() => typed.grab_focus(),
            _ => self.password.grab_focus(),
        };
    }

    /// The fields taken or not, while a check or a wait goes on.
    fn open(&self, open: bool) {
        self.password.set_sensitive(open);
        if let Some(typed) = &self.typed {
            typed.set_sensitive(open);
        }
    }

    /// The core locked or unlocked.
    fn event(self: &Rc<Self>, event: Event) {
        log::info!("{event:?}");
        self.password.set_text("");
        self.back();
        if !self.busy.get() && *self.chosen.borrow() != self.me {
            self.choose(&self.me.clone());
        }
        if event == Event::Locked && !self.busy.get() {
            self.choose_local();
            self.message.set_text("");
            if let Some(typed) = &self.typed {
                typed.set_text("");
            }
            self.open(true);
            self.focus();
        }
    }

    /// A power button: suspend at once, the others after a "yes".
    fn ask(&self, action: power::Action) {
        let Some(question) = action.question() else {
            action.run(&self.power);
            return;
        };
        self.question.set_text(&question);
        if action == power::Action::Poweroff {
            self.yes.add_css_class("poweroff");
        } else {
            self.yes.remove_css_class("poweroff");
        }
        self.asked.set(Some(action));
        self.pages.set_visible_child_name("confirm");
        // "No" first, so a stray Enter does not take the machine down.
        self.no.grab_focus();
    }

    fn answered(&self) {
        if let Some(action) = self.asked.get() {
            action.run(&self.power);
        }
        self.back();
    }

    /// Back to the password.
    fn back(&self) {
        if self.asked.take().is_none() {
            return;
        }
        self.pages.set_visible_child_name("login");
        if self.password.is_sensitive() {
            self.focus();
        }
    }

    /// Enter in the field: the password goes to PAM, in a thread (a wrong
    /// one takes pam_unix a couple of seconds).
    fn submit(self: &Rc<Self>) {
        if self.busy.get() {
            return;
        }
        if let Some(typed) = &self.typed {
            let name = typed.text().trim().to_owned();
            if name.is_empty() {
                typed.grab_focus();
                return;
            }
            *self.chosen.borrow_mut() = name;
        }
        let password = self.password.text().to_string();
        self.password.set_text("");
        if password.is_empty() {
            return;
        }
        self.busy.set(true);
        self.open(false);
        self.message.set_text(&tr("greet-checking"));
        let user = self.chosen.borrow().clone();
        if user != self.me {
            return self.switch(user, password);
        }
        if self.modes.is_visible() && self.remote.is_active() {
            return self.station(password);
        }
        let (tx, rx) = async_channel::bounded(1);
        std::thread::spawn(move || {
            let _ = tx.send_blocking(pam::check(&user, password));
        });
        let greet = self.clone();
        glib::spawn_future_local(async move {
            let result = rx
                .recv()
                .await
                .unwrap_or_else(|_| Err(pam::Refused("PAM thread died".into())));
            greet.checked(result);
        });
    }

    /// The password of someone else: Orbit-Login checks it and shows
    /// their session; this one stays locked, back on its own user. The
    /// greeter's goes away instead.
    fn switch(self: &Rc<Self>, user: String, password: String) {
        let (tx, rx) = async_channel::bounded(1);
        let request = if self.greeter {
            orbit_login::Request::Login { user, password }
        } else {
            orbit_login::Request::Switch { user, password }
        };
        std::thread::spawn(move || {
            let reply = orbit_login::call(&request);
            let _ = tx.send_blocking(reply);
        });
        let greet = self.clone();
        glib::spawn_future_local(async move {
            let reply = rx
                .recv()
                .await
                .unwrap_or_else(|_| Err(std::io::Error::other("thread died")));
            match reply {
                Ok(orbit_login::Reply::Ok) if greet.greeter => {
                    log::info!("{} logged in", greet.chosen.borrow());
                    greet.message.set_text("");
                }
                Ok(orbit_login::Reply::Ok) => {
                    log::info!("switched to {}", greet.chosen.borrow());
                    greet.failures.set(0);
                    greet.busy.set(false);
                    greet.message.set_text("");
                    greet.open(true);
                    greet.choose(&greet.me.clone());
                }
                Ok(orbit_login::Reply::Refused(why)) => greet.checked(Err(pam::Refused(why))),
                Ok(orbit_login::Reply::Error(why)) => {
                    log::error!("orbit-login: {why}");
                    greet.refused(&why, 0);
                }
                Err(err) => {
                    log::error!("orbit-login: {err}");
                    greet.refused(&err.to_string(), 0);
                }
            }
        });
    }

    /// Remote: Orbit-Login checks the password and shows the station on
    /// another console; this session stays locked, back on Local.
    fn station(self: &Rc<Self>, password: String) {
        let (tx, rx) = async_channel::bounded(1);
        std::thread::spawn(move || {
            let _ = tx.send_blocking(orbit_login::call(&orbit_login::Request::Station { password }));
        });
        let greet = self.clone();
        glib::spawn_future_local(async move {
            let reply = rx
                .recv()
                .await
                .unwrap_or_else(|_| Err(std::io::Error::other("thread died")));
            match reply {
                Ok(orbit_login::Reply::Ok) => {
                    log::info!("the remote session is on screen");
                    greet.failures.set(0);
                    greet.busy.set(false);
                    greet.message.set_text("");
                    greet.open(true);
                    greet.choose_local();
                }
                Ok(orbit_login::Reply::Refused(why)) => greet.checked(Err(pam::Refused(why))),
                Ok(orbit_login::Reply::Error(why)) => {
                    log::error!("orbit-login: {why}");
                    greet.refused(&why, 0);
                }
                Err(err) => {
                    log::error!("orbit-login: {err}");
                    greet.refused(&err.to_string(), 0);
                }
            }
        });
    }

    /// Local again, the default at every lock.
    fn choose_local(&self) {
        if let Some(local) = self.modes.first_child().and_downcast::<gtk::ToggleButton>() {
            local.set_active(true);
        }
    }

    /// The card is for `user` now: their picture and name, and the others
    /// below. Their session starts opening behind this one.
    fn choose(self: &Rc<Self>, user: &str) {
        let Some(person) = self.people.iter().find(|p| p.name == user) else {
            return;
        };
        *self.chosen.borrow_mut() = user.to_owned();
        // Another person's session is always local.
        self.modes.set_visible(self.can_station && user == self.me);
        self.choose_local();
        if user == self.me {
            show_avatar(&self.avatar, user, &glib::home_dir());
            self.name.set_text(self.real_name.as_deref().unwrap_or(user));
        } else {
            show_avatar(&self.avatar, user, &person.home);
            self.name.set_text(person.shown());
        }
        if user != self.me && !self.greeter {
            let user = user.to_owned();
            std::thread::spawn(move || {
                match orbit_login::call(&orbit_login::Request::Prepare { user: user.clone() }) {
                    Ok(orbit_login::Reply::Ok) => log::info!("{user}'s session is ready"),
                    reply => log::warn!("preparing {user}: {reply:?}"),
                }
            });
        }
        self.failures.set(0);
        self.password.set_text("");
        self.message.set_text("");
        self.show_others();
        if self.password.is_sensitive() {
            self.focus();
        }
    }

    /// The people the card is not for, as buttons.
    fn show_others(self: &Rc<Self>) {
        while let Some(child) = self.others.first_child() {
            self.others.remove(&child);
        }
        let chosen = self.chosen.borrow().clone();
        for person in self.people.iter().filter(|p| p.name != chosen) {
            let picture = gtk::Image::builder().pixel_size(30).css_classes(["avatar"]).build();
            let home = if person.name == self.me {
                glib::home_dir()
            } else {
                person.home.clone()
            };
            show_avatar(&picture, &person.name, &home);
            let row = gtk::Box::builder().spacing(10).build();
            row.append(&picture);
            row.append(&gtk::Label::new(Some(person.shown())));
            let button = gtk::Button::builder()
                .child(&row)
                .css_classes(["other"])
                .can_focus(false)
                .build();
            let (greet, name) = (self.clone(), person.name.clone());
            button.connect_clicked(move |_| {
                if !greet.busy.get() {
                    greet.choose(&name);
                }
            });
            self.others.append(&button);
        }
        self.others.set_visible(self.others.first_child().is_some());
    }

    fn checked(self: &Rc<Self>, result: Result<(), pam::Refused>) {
        match result {
            Ok(()) => {
                log::info!("password accepted");
                self.failures.set(0);
                self.busy.set(false);
                self.message.set_text("");
                self.open(true);
                match &self.link {
                    Some(link) => link.unlock(),
                    None => self.app.quit(),
                }
            }
            Err(pam::Refused(why)) => {
                log::warn!("password refused: {why}");
                let failures = self.failures.get() + 1;
                self.failures.set(failures);
                let wait = failures
                    .checked_sub(FREE_TRIES)
                    .map(|n| MAX_WAIT.min(1 << n.min(5)))
                    .unwrap_or(0);
                self.refused(&why, wait);
            }
        }
    }

    /// Says why, and keeps the field off for `wait` seconds, counting down.
    fn refused(self: &Rc<Self>, why: &str, wait: u64) {
        let text = if why.contains("Authentication failure") {
            tr("greet-wrong")
        } else if why.contains("Permission denied") {
            tr("greet-denied")
        } else if why == orbit_login::DOMAIN_AWAY {
            tr("greet-domain")
        } else {
            why.to_owned()
        };
        if wait == 0 {
            self.message.set_text(&text);
            self.busy.set(false);
            self.open(true);
            self.focus();
            return;
        }
        let left = Cell::new(wait);
        let greet = self.clone();
        let show = move || {
            greet.message.set_text(&format!(
                "{text}\n{}",
                tr_args("greet-wait", &[("seconds", number(left.get() as f64))])
            ));
            if left.get() == 0 {
                greet.message.set_text(&text);
                greet.busy.set(false);
                greet.open(true);
                greet.focus();
                return glib::ControlFlow::Break;
            }
            left.set(left.get() - 1);
            glib::ControlFlow::Continue
        };
        show();
        glib::timeout_add_local(Duration::from_secs(1), show);
    }
}

/// The clock, as the panel writes it ("ter 21 out").
fn tick(time: &gtk::Label, date: &gtk::Label) {
    let Ok(now) = glib::DateTime::now_local() else { return };
    let fmt = |f: &str| now.format(f).map(|s| s.to_string()).unwrap_or_default();
    time.set_text(&fmt("%H:%M"));
    date.set_text(&fmt("%a %-d %b"));
}

/// A user's picture in `image`: their `~/.face` (if this user may read
/// it), or AccountsService's, or the theme's generic one.
fn show_avatar(image: &gtk::Image, user: &str, home: &Path) {
    // AccountsService's first: Orbit-Settings sets it (Users and groups),
    // and another person's home may not be readable.
    match [
        PathBuf::from("/var/lib/AccountsService/icons").join(user),
        home.join(".face"),
    ]
    .into_iter()
    .find(|p| p.is_file() && std::fs::File::open(p).is_ok())
    {
        Some(path) => image.set_from_file(Some(&path)),
        None => image.set_icon_name(Some("avatar-default-symbolic")),
    }
}
