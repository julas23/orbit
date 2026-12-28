//! Orbit-Settings: every setting of the desktop, in one window
//! (docs/PLANO-SETTINGS.md): the pages in groups with a search over all of
//! them (`pages.rs`); and the desktop's menu.
//!
//!   orbit-settings [PAGE[/SECTION]]   the window, on that page (`services`,
//!                                     `monitors`, `wallpaper`…)
//!   orbit-settings agent              removable media and the location
//!                                     service, in the background (`agent`)
//!   orbit-settings screen-reader on|off|toggle   Orca (`a11y`)
//!   orbit-settings menu X Y OUTPUT    the menu of a right click on the
//!                                     desktop (orbit-core's
//!                                     `desktop_menu`), at X Y of OUTPUT
//!
//! The window is single: started again, the running one comes forward on
//! the page asked for. Typing anywhere in it, or Ctrl+F, searches.

mod a11y;
mod about;
mod advanced;
mod agent;
mod agents_page;
mod appearance;
mod apps_page;
mod bluetooth;
mod boot;
mod core;
mod datetime;
mod devices;
mod housekeeping;
mod dbus;
mod dock_page;
mod drives;
mod helper;
mod keyboard;
mod lock_page;
mod menu;
mod monitors;
mod mouse;
mod network;
mod notify_page;
mod pages;
mod panel_page;
mod passwd;
mod power;
mod printers;
mod privacy;
mod region;
mod services;
mod shortcuts;
mod sound;
mod storage;
mod updates_page;
mod users;
mod wallpaper;
mod wifi;
mod windows;

use std::{cell::RefCell, path::PathBuf, rc::Rc};

use gtk::{gdk, gio, glib, prelude::*};
use orbit_app::i18n::tr;
use orbit_common::{ConfigDir, style::Style};

const CSS: &str = include_str!("../../../data/settings.css");

fn main() -> glib::ExitCode {
    env_logger::Builder::from_env(env_logger::Env::default().default_filter_or("info")).init();
    let mut args: Vec<String> = std::env::args().skip(1).collect();
    let mut config = ConfigDir::default_path();
    if let Some(i) = args.iter().position(|a| a == "-c" || a == "--config") {
        args.remove(i);
        if i < args.len() {
            config = PathBuf::from(args.remove(i));
        }
    }
    match args.first().map(String::as_str) {
        Some("menu") => {
            let x = args.get(1).and_then(|v| v.parse().ok()).unwrap_or(0);
            let y = args.get(2).and_then(|v| v.parse().ok()).unwrap_or(0);
            let output = args.get(3).cloned().unwrap_or_default();
            menu::run(config, (x, y), output)
        }
        Some("housekeeping") => housekeeping::run(),
        Some("agent") => agent::run(config),
        Some("screen-reader") => a11y::run_screen_reader(config, args.get(1).map(String::as_str)),
        Some("drives") if args.get(1).is_some_and(|a| a == "--mount") => drives::mount_at_login(config),
        Some("-h" | "--help") => {
            let ids: Vec<&str> = pages::PAGES.iter().map(|p| p.id).collect();
            println!("Usage: orbit-settings [-c DIR] [{}] | menu X Y OUTPUT | housekeeping | drives --mount | agent | screen-reader on|off|toggle", ids.join("|"));
            glib::ExitCode::SUCCESS
        }
        _ => window(config),
    }
}

/// Installs the stylesheet and the system's colours; kept for the run.
fn style(config: &std::path::Path) -> Option<(Style, orbit_app::theme::Theme)> {
    let display = gdk::Display::default()?;
    let dir = ConfigDir::new(config);
    Some((
        Style::install(&display, CSS, &dir.style_path()),
        orbit_app::theme::install(&display),
    ))
}

fn window(config: PathBuf) -> glib::ExitCode {
    let app = gtk::Application::builder()
        .application_id("io.github.julas23.Orbit.Settings")
        .flags(gio::ApplicationFlags::HANDLES_COMMAND_LINE)
        .build();
    let keep = Rc::new(RefCell::new(None));
    let stack: Rc<RefCell<Option<gtk::Stack>>> = Rc::default();
    app.connect_command_line(move |app, line| {
        let page = line
            .arguments()
            .iter()
            .skip(1)
            .filter_map(|a| a.to_str().and_then(pages::find))
            .next()
            .map_or("wallpaper", |p| p.id);
        if keep.borrow().is_none() {
            *keep.borrow_mut() = style(&config);
        }
        let built = stack.borrow().clone();
        let stack = match built {
            Some(stack) => stack,
            None => {
                let made = build(app, &ConfigDir::new(&config));
                *stack.borrow_mut() = Some(made.clone());
                made
            }
        };
        stack.set_visible_child_name(page);
        if let Some(window) = app.windows().first() {
            window.present();
        }
        0.into()
    });
    app.run()
}

fn build(app: &gtk::Application, dir: &ConfigDir) -> gtk::Stack {
    let window = gtk::ApplicationWindow::builder()
        .application(app)
        .title(tr("settings-title"))
        .default_width(900)
        .default_height(640)
        .css_classes(["orbit-settings"])
        .build();
    // Each page as wide as it needs, not as the widest one: the window fits
    // the tile the core gives it.
    let stack = gtk::Stack::builder()
        .transition_type(gtk::StackTransitionType::Crossfade)
        .hexpand(true)
        .hhomogeneous(false)
        .vhomogeneous(false)
        .build();
    for page in pages::PAGES {
        let widget = match page.id {
            "wallpaper" => wallpaper::page(dir),
            "monitors" => monitors::page(dir),
            "network" => network::page(),
            "power" => power::page(dir),
            "bluetooth" => bluetooth::page(),
            "sound" => sound::page(),
            "keyboard" => keyboard::page(dir),
            "mouse" => mouse::page(dir),
            "windows" => windows::page(dir),
            "shortcuts" => shortcuts::page(dir),
            "appearance" => appearance::page(dir),
            "panel" => panel_page::page(dir),
            "dock" => dock_page::page(dir),
            "notifications" => notify_page::page(dir),
            "apps" => apps_page::page(dir),
            "agents" => agents_page::page(dir),
            "users" => users::page(),
            "lock" => lock_page::page(dir),
            "privacy" => privacy::page(dir),
            "updates" => updates_page::page(),
            "drives" => drives::page(dir),
            "storage" => storage::page(dir),
            "devices" => devices::page(dir),
            "printers" => printers::page(),
            "boot" => boot::page(),
            "datetime" => datetime::page(),
            "region" => region::page(),
            "about" => about::page(),
            "services" => services::page(),
            "advanced" => advanced::page(dir),
            "accessibility" => a11y::page(dir),
            _ => continue,
        };
        stack.add_titled(&widget, Some(page.id), &tr(page.title));
    }
    let (sidebar, search) = pages::sidebar(&stack);
    search.set_key_capture_widget(Some(&window));
    let body = gtk::Box::new(gtk::Orientation::Horizontal, 0);
    body.append(&sidebar);
    body.append(&stack);
    window.set_child(Some(&body));
    let close = gtk::EventControllerKey::new();
    close.connect_key_pressed({
        let window = window.clone();
        move |_, key, _, mods| {
            let ctrl = mods.contains(gdk::ModifierType::CONTROL_MASK);
            if ctrl && key == gdk::Key::f {
                search.grab_focus();
                return glib::Propagation::Stop;
            }
            if key == gdk::Key::Escape && !search.text().is_empty() {
                search.set_text("");
                return glib::Propagation::Stop;
            }
            if key == gdk::Key::Escape || (ctrl && key == gdk::Key::w) {
                window.close();
                return glib::Propagation::Stop;
            }
            glib::Propagation::Proceed
        }
    });
    window.add_controller(close);
    stack
}

/// A titled row of a page: the label on the left, `widget` on the right.
pub fn row(label: &str, widget: &impl IsA<gtk::Widget>) -> gtk::Box {
    let row = gtk::Box::builder().spacing(10).css_classes(["row"]).build();
    row.append(&gtk::Label::builder().label(label).xalign(0.0).hexpand(true).build());
    row.append(widget);
    row
}

/// A dropdown of `labels` whose button cuts a long one short (the list
/// shows them whole), so a long name does not widen the page.
pub fn short_dropdown(labels: &[String]) -> gtk::DropDown {
    let drop = gtk::DropDown::from_strings(&labels.iter().map(String::as_str).collect::<Vec<_>>());
    let factory = gtk::SignalListItemFactory::new();
    factory.connect_setup(|_, item| {
        let label = gtk::Label::builder().xalign(0.0).ellipsize(gtk::pango::EllipsizeMode::End).max_width_chars(24).build();
        if let Some(i) = item.downcast_ref::<gtk::ListItem>() {
            i.set_child(Some(&label));
        }
    });
    factory.connect_bind(|_, item| {
        let Some(item) = item.downcast_ref::<gtk::ListItem>() else { return };
        let text = item.item().and_downcast::<gtk::StringObject>().map(|s| s.string());
        if let (Some(label), Some(text)) = (item.child().and_downcast::<gtk::Label>(), text) {
            label.set_label(&text);
            label.set_tooltip_text(Some(&text));
        }
    });
    drop.set_factory(Some(&factory));
    let list = gtk::SignalListItemFactory::new();
    list.connect_setup(|_, item| {
        if let Some(i) = item.downcast_ref::<gtk::ListItem>() {
            i.set_child(Some(&gtk::Label::builder().xalign(0.0).build()));
        }
    });
    list.connect_bind(|_, item| {
        let Some(item) = item.downcast_ref::<gtk::ListItem>() else { return };
        let text = item.item().and_downcast::<gtk::StringObject>().map(|s| s.string());
        if let (Some(label), Some(text)) = (item.child().and_downcast::<gtk::Label>(), text) {
            label.set_label(&text);
        }
    });
    drop.set_list_factory(Some(&list));
    drop
}

/// A card with its title: the pages' usual block.
pub fn power_card(title: &str) -> gtk::Box {
    let card = gtk::Box::builder()
        .orientation(gtk::Orientation::Vertical)
        .spacing(10)
        .css_classes(["card"])
        .build();
    card.append(&gtk::Label::builder().label(title).xalign(0.0).css_classes(["heading"]).build());
    card
}

/// A line under a page's controls that says what went wrong, or empty.
pub fn message() -> gtk::Label {
    gtk::Label::builder()
        .xalign(0.0)
        .wrap(true)
        .visible(false)
        .css_classes(["message"])
        .build()
}

pub fn say(label: &gtk::Label, text: &str) {
    label.set_label(text);
    label.set_visible(!text.is_empty());
}
