//! Orbit-Run: a line over the screen where a command is typed and run
//! (Mod+R in orbit-core). Enter runs it through `sh -c`, detached, and
//! closes; a program that does not exist is said and the line stays. Tab
//! completes the program from $PATH, then files; Up and Down walk the
//! history (`line`). Esc, a click beside the card, or Mod+R again close it.
//!
//! While one word is typed, the installed applications that match it are
//! listed under the line (`apps`, fuzzy: "calc", "term", "regiao"); the
//! first is chosen, and Enter opens it, unless the word is a program on
//! the PATH, which Enter runs as before. Up and Down choose in the list
//! (above its first, the command again); a click opens one.
//!
//!   orbit-run [-c|--config DIR] [TEXT]   TEXT already typed

mod apps;
mod line;

use std::{
    cell::{Cell, RefCell},
    os::unix::process::CommandExt,
    path::PathBuf,
    rc::Rc,
};

use gtk::{gdk, glib, prelude::*};
use gtk4_layer_shell::{Edge, KeyboardMode, Layer, LayerShell};
use orbit_app::i18n::{tr, tr_args};
use orbit_common::{ConfigDir, style::Style};

fn main() -> glib::ExitCode {
    env_logger::Builder::from_env(env_logger::Env::default().default_filter_or("info")).init();
    let (config, typed) = match config_dir() {
        Ok(found) => found,
        Err(err) => {
            eprintln!("orbit-run: {err}");
            return glib::ExitCode::FAILURE;
        }
    };
    // Unique: started again while open (Mod+R twice), it closes.
    let app = gtk::Application::builder()
        .application_id("io.github.julas23.Orbit.Run")
        .build();
    let keep = Rc::new(RefCell::new(None));
    app.connect_activate(move |app| {
        if let Some(window) = app.active_window() {
            window.close();
            return;
        }
        let Some(display) = gdk::Display::default() else {
            log::error!("no display");
            app.quit();
            return;
        };
        let dir = ConfigDir::new(&config);
        let style = Style::install(&display, include_str!("../../../data/run.css"), &dir.style_path());
        let theme = orbit_app::theme::install(&display);
        *keep.borrow_mut() = Some((style, theme));
        show(app, &typed);
    });
    app.run_with_args::<&str>(&[])
}

fn show(app: &gtk::Application, start: &str) {
    let window = gtk::Window::builder()
        .application(app)
        .title(tr("run-title"))
        .css_classes(["orbit-run"])
        .build();
    if gtk4_layer_shell::is_supported() {
        window.init_layer_shell();
        window.set_namespace(Some("orbit-run"));
        window.set_layer(Layer::Overlay);
        for edge in [Edge::Top, Edge::Bottom, Edge::Left, Edge::Right] {
            window.set_anchor(edge, true);
        }
        window.set_exclusive_zone(-1);
        window.set_keyboard_mode(KeyboardMode::Exclusive);
    } else {
        window.set_resizable(false);
    }

    let icon = gtk::Image::builder()
        .icon_name("system-run-symbolic")
        .pixel_size(20)
        .css_classes(["icon"])
        .build();
    let entry = gtk::Entry::builder()
        .placeholder_text(tr("run-placeholder"))
        .hexpand(true)
        .css_classes(["command"])
        .build();
    let field = gtk::Box::builder().spacing(10).css_classes(["field"]).build();
    field.append(&icon);
    field.append(&entry);
    let message = gtk::Label::builder()
        .wrap(true)
        .wrap_mode(gtk::pango::WrapMode::WordChar)
        .xalign(0.0)
        .visible(false)
        .css_classes(["message"])
        .build();
    let card = gtk::Box::builder()
        .orientation(gtk::Orientation::Vertical)
        .halign(gtk::Align::Center)
        .valign(gtk::Align::Start)
        .css_classes(["card"])
        .build();
    let list = gtk::ListBox::builder()
        .selection_mode(gtk::SelectionMode::Single)
        .visible(false)
        .css_classes(["apps"])
        .build();
    card.append(&field);
    card.append(&list);
    card.append(&message);
    window.set_child(Some(&card));

    let programs = Rc::new(line::programs());
    let apps = Rc::new(apps::all());
    // The apps listed now (indices into `apps`), and the one chosen.
    let shown: Rc<RefCell<Vec<usize>>> = Rc::default();
    let chosen: Rc<Cell<Option<usize>>> = Rc::default();
    let choose = {
        let (list, chosen) = (list.clone(), chosen.clone());
        move |to: Option<usize>| {
            chosen.set(to);
            match to.and_then(|i| list.row_at_index(i as i32)) {
                Some(row) => list.select_row(Some(&row)),
                None => list.unselect_all(),
            }
        }
    };
    let launch = {
        let (window, apps) = (window.clone(), apps.clone());
        move |i: usize| {
            let context = gdk::Display::default().map(|d| d.app_launch_context());
            match apps[i].info.launch(&[], context.as_ref()) {
                Ok(()) => window.close(),
                Err(err) => log::warn!("run: opening {}: {err}", apps[i].name),
            }
        }
    };
    // The list for what is typed: shown for one word, hidden otherwise.
    let refresh = {
        let (list, apps, shown, programs, choose) = (list.clone(), apps.clone(), shown.clone(), programs.clone(), choose.clone());
        move |text: &str| {
            while let Some(child) = list.first_child() {
                list.remove(&child);
            }
            let word = text.trim();
            let found = if word.is_empty() || word.contains(char::is_whitespace) {
                Vec::new()
            } else {
                apps::matching(&apps, word, 6)
            };
            for &i in &found {
                list.append(&app_row(&apps[i]));
            }
            list.set_visible(!found.is_empty());
            let command = programs.binary_search_by(|p| p.as_str().cmp(word)).is_ok() || word.contains('/');
            *shown.borrow_mut() = found;
            choose(if shown.borrow().is_empty() || command { None } else { Some(0) });
        }
    };
    list.connect_row_activated({
        let (shown, launch) = (shown.clone(), launch.clone());
        move |_, row| {
            if let Some(&i) = shown.borrow().get(row.index() as usize) {
                launch(i);
            }
        }
    });
    let history = Rc::new(RefCell::new(line::History::load()));
    // Where Up and Down are in the history (its length: the line typed).
    let at = Rc::new(Cell::new(history.borrow().lines.len()));
    let typed = Rc::new(RefCell::new(String::new()));

    let say = {
        let message = message.clone();
        move |text: &str, error: bool| {
            message.set_label(text);
            message.set_visible(!text.is_empty());
            if error {
                message.add_css_class("error");
            } else {
                message.remove_css_class("error");
            }
        }
    };

    entry.connect_activate({
        let (window, programs, history, say) = (window.clone(), programs.clone(), history.clone(), say.clone());
        let (shown, chosen, launch) = (shown.clone(), chosen.clone(), launch.clone());
        move |entry| {
            if let Some(i) = chosen.get().and_then(|c| shown.borrow().get(c).copied()) {
                return launch(i);
            }
            let text = entry.text().trim().to_owned();
            let Some(program) = line::program(&text) else { return };
            if !line::exists(program, &programs) {
                say(
                    &tr_args("run-not-found", &[("program", program.to_owned().into())]),
                    true,
                );
                return;
            }
            match run(&text) {
                Ok(()) => {
                    history.borrow_mut().push(&text);
                    window.close();
                }
                Err(err) => say(&err.to_string(), true),
            }
        }
    });
    entry.connect_changed({
        let say = say.clone();
        move |entry| {
            say("", false);
            refresh(&entry.text());
        }
    });

    let keys = gtk::EventControllerKey::new();
    keys.set_propagation_phase(gtk::PropagationPhase::Capture);
    keys.connect_key_pressed({
        let (window, entry, say) = (window.clone(), entry.clone(), say.clone());
        move |_, key, _, _| {
            let walk = |to: usize| {
                let lines = &history.borrow().lines;
                if at.get() == lines.len() {
                    *typed.borrow_mut() = entry.text().into();
                }
                at.set(to);
                let text = lines.get(to).cloned().unwrap_or_else(|| typed.borrow().clone());
                entry.set_text(&text);
                entry.set_position(-1);
            };
            match key {
                gdk::Key::Escape => window.close(),
                gdk::Key::Tab => {
                    let (done, shown) = line::complete(&entry.text(), &programs);
                    entry.set_text(&done);
                    entry.set_position(-1);
                    say(&shown.join("  "), false);
                }
                // In the list of apps when there is one.
                gdk::Key::Down if !shown.borrow().is_empty() => {
                    let last = shown.borrow().len() - 1;
                    choose(Some(chosen.get().map_or(0, |c| (c + 1).min(last))));
                }
                gdk::Key::Up if !shown.borrow().is_empty() => choose(chosen.get().and_then(|c| c.checked_sub(1))),
                gdk::Key::Up if at.get() > 0 => walk(at.get() - 1),
                gdk::Key::Down if at.get() < history.borrow().lines.len() => walk(at.get() + 1),
                gdk::Key::Up | gdk::Key::Down => {}
                _ => return glib::Propagation::Proceed,
            }
            glib::Propagation::Stop
        }
    });
    window.add_controller(keys);

    // A click beside the card closes.
    let click = gtk::GestureClick::new();
    click.connect_pressed({
        let (window, card) = (window.clone(), card.clone());
        move |_, _, x, y| {
            let inside = card
                .compute_bounds(&window)
                .is_some_and(|b| b.contains_point(&gtk::graphene::Point::new(x as f32, y as f32)));
            if !inside {
                window.close();
            }
        }
    });
    window.add_controller(click);

    window.present();
    entry.grab_focus();
    if !start.is_empty() {
        entry.set_text(start);
        entry.set_position(-1);
    }
}

/// A row of the apps' list: its icon, name and what it is.
fn app_row(app: &apps::App) -> gtk::ListBoxRow {
    let icon = gtk::Image::builder().pixel_size(30).build();
    if let Some(gicon) = app.info.icon() {
        icon.set_from_gicon(&gicon);
    } else {
        icon.set_icon_name(Some("application-x-executable"));
    }
    let name = gtk::Label::builder().label(&app.name).xalign(0.0).css_classes(["name"]).build();
    let text = gtk::Box::builder()
        .orientation(gtk::Orientation::Vertical)
        .valign(gtk::Align::Center)
        .build();
    text.append(&name);
    if !app.detail.is_empty() {
        text.append(
            &gtk::Label::builder()
                .label(&app.detail)
                .xalign(0.0)
                .ellipsize(gtk::pango::EllipsizeMode::End)
                .max_width_chars(50)
                .css_classes(["detail"])
                .build(),
        );
    }
    let row = gtk::Box::builder().spacing(10).build();
    row.append(&icon);
    row.append(&text);
    gtk::ListBoxRow::builder().child(&row).build()
}

/// Runs `line` through `sh -c`, in a process group of its own so it
/// outlives this window.
fn run(line: &str) -> std::io::Result<()> {
    std::process::Command::new("sh")
        .args(["-c", line])
        .stdin(std::process::Stdio::null())
        .process_group(0)
        .spawn()
        .map(drop)
}

/// The config directory, and the text to start with.
fn config_dir() -> Result<(PathBuf, String), String> {
    let mut args = std::env::args().skip(1);
    let mut dir = ConfigDir::default_path();
    let mut typed = Vec::new();
    while let Some(arg) = args.next() {
        match arg.as_str() {
            "-c" | "--config" => dir = args.next().ok_or("--config needs a directory")?.into(),
            "-h" | "--help" => {
                println!("Usage: orbit-run [-c|--config DIR] [TEXT]  (type a command and run it, or open an app)");
                std::process::exit(0);
            }
            other if other.starts_with('-') && typed.is_empty() => return Err(format!("unknown argument: {other}")),
            other => typed.push(other.to_owned()),
        }
    }
    Ok((dir, typed.join(" ")))
}
