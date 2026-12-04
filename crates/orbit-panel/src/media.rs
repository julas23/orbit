//! Small media buttons — previous, play/pause, next — for whatever player
//! is on the session bus (MPRIS: Spotify, browsers, Orbit-Play, mpv…).
//! The player playing now is the one controlled; with none playing, the
//! first one found. The middle button shows play or pause as the player is,
//! checked every two seconds while the panel runs; the buttons' tooltips
//! say what plays (title — artist, and the player).

use std::time::Duration;

use gtk::{gio, glib, prelude::*};
use orbit_app::i18n::tr;

const PREFIX: &str = "org.mpris.MediaPlayer2.";
const PATH: &str = "/org/mpris/MediaPlayer2";
const PLAYER: &str = "org.mpris.MediaPlayer2.Player";

const PREVIOUS: &str = "\u{f04ae}"; // 󰒮
const PLAY: &str = "\u{f040a}"; // 󰐊
const PAUSE: &str = "\u{f03e4}"; // 󰏤
const NEXT: &str = "\u{f04ad}"; // 󰒭

/// The bus names of the players, and whether each is playing.
async fn players(bus: &gio::DBusConnection) -> Vec<(String, bool)> {
    let names = bus
        .call_future(
            Some("org.freedesktop.DBus"),
            "/org/freedesktop/DBus",
            "org.freedesktop.DBus",
            "ListNames",
            None,
            Some(glib::VariantTy::new("(as)").expect("a type")),
            gio::DBusCallFlags::NONE,
            1000,
        )
        .await
        .ok()
        .and_then(|v| v.child_value(0).get::<Vec<String>>())
        .unwrap_or_default();
    let mut found = Vec::new();
    for name in names.into_iter().filter(|n| n.starts_with(PREFIX)) {
        let status = bus
            .call_future(
                Some(&name),
                PATH,
                "org.freedesktop.DBus.Properties",
                "Get",
                Some(&(PLAYER, "PlaybackStatus").to_variant()),
                Some(glib::VariantTy::new("(v)").expect("a type")),
                gio::DBusCallFlags::NONE,
                1000,
            )
            .await
            .ok()
            .and_then(|v| v.child_value(0).as_variant())
            .and_then(|v| v.get::<String>());
        found.push((name, status.as_deref() == Some("Playing")));
    }
    found
}

/// What `name` plays, in a line: "Title — Artist (player)".
async fn playing(bus: &gio::DBusConnection, name: &str) -> Option<String> {
    let metadata = bus
        .call_future(
            Some(name),
            PATH,
            "org.freedesktop.DBus.Properties",
            "Get",
            Some(&(PLAYER, "Metadata").to_variant()),
            Some(glib::VariantTy::new("(v)").expect("a type")),
            gio::DBusCallFlags::NONE,
            1000,
        )
        .await
        .ok()
        .and_then(|v| v.child_value(0).as_variant())?;
    let dict = glib::VariantDict::new(Some(&metadata));
    let title = dict.lookup::<String>("xesam:title").ok().flatten().filter(|t| !t.is_empty());
    let artist = dict
        .lookup::<Vec<String>>("xesam:artist")
        .ok()
        .flatten()
        .map(|a| a.join(", "))
        .filter(|a| !a.is_empty());
    let player = name.strip_prefix(PREFIX).unwrap_or(name);
    let player = player.split('.').next().unwrap_or(player);
    let what = match (title, artist) {
        (Some(title), Some(artist)) => format!("{title} — {artist}"),
        (Some(title), None) => title,
        (None, Some(artist)) => artist,
        (None, None) => return Some(player.to_owned()),
    };
    Some(format!("{what} ({player})"))
}

/// The player to act on: the one playing, else the first.
async fn current(bus: &gio::DBusConnection) -> Option<(String, bool)> {
    let players = players(bus).await;
    players.iter().find(|(_, playing)| *playing).or(players.first()).cloned()
}

fn button(glyph: &str, tooltip: &str) -> gtk::Button {
    gtk::Button::builder()
        .label(glyph)
        .tooltip_text(tooltip)
        .css_classes(["flat", "media-button"])
        .hexpand(true)
        .build()
}

/// The three buttons, in a row.
pub fn controls() -> gtk::Widget {
    let row = gtk::Box::builder()
        .css_classes(["media-controls"])
        .homogeneous(true)
        .build();
    let Ok(bus) = gio::bus_get_sync(gio::BusType::Session, gio::Cancellable::NONE) else {
        return row.upcast();
    };
    let previous = button(PREVIOUS, &tr("media-previous"));
    let play = button(PLAY, &tr("media-play-pause"));
    let next = button(NEXT, &tr("media-next"));
    row.append(&previous);
    row.append(&play);
    row.append(&next);

    let update = {
        let (bus, buttons) = (
            bus.clone(),
            [
                (previous.downgrade(), "media-previous"),
                (play.downgrade(), "media-play-pause"),
                (next.downgrade(), "media-next"),
            ],
        );
        move || {
            let (bus, buttons) = (bus.clone(), buttons.clone());
            glib::spawn_future_local(async move {
                let state = current(&bus).await;
                let what = match &state {
                    Some((name, _)) => playing(&bus, name).await,
                    None => None,
                };
                for (i, (button, tip)) in buttons.iter().enumerate() {
                    let Some(button) = button.upgrade() else { continue };
                    let tooltip = match &what {
                        Some(what) => format!("{}\n{what}", tr(tip)),
                        None => tr(tip),
                    };
                    button.set_tooltip_text(Some(&tooltip));
                    if i == 1 {
                        button.set_label(if state.as_ref().is_some_and(|(_, p)| *p) { PAUSE } else { PLAY });
                        button.set_sensitive(state.is_some());
                    }
                }
            });
        }
    };

    for (widget, method) in [(&previous, "Previous"), (&play, "PlayPause"), (&next, "Next")] {
        let (bus, update) = (bus.clone(), update.clone());
        widget.connect_clicked(move |_| {
            let (bus, update) = (bus.clone(), update.clone());
            glib::spawn_future_local(async move {
                if let Some((name, _)) = current(&bus).await {
                    let sent = bus
                        .call_future(Some(&name), PATH, PLAYER, method, None, None, gio::DBusCallFlags::NONE, 2000)
                        .await;
                    if let Err(err) = sent {
                        log::warn!("media: {name} {method}: {err}");
                    }
                }
                // The player takes a moment to change its state.
                glib::timeout_add_local_once(Duration::from_millis(300), update);
            });
        });
    }

    update();
    let weak = row.downgrade();
    glib::timeout_add_seconds_local(2, move || {
        if weak.upgrade().is_none() {
            return glib::ControlFlow::Break;
        }
        update();
        glib::ControlFlow::Continue
    });
    row.upcast()
}
