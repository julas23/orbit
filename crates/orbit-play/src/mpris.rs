//! MPRIS (docs/pending.md, Orbit-Play ★): the player on the session bus as
//! `org.mpris.MediaPlayer2.orbitplay`, so the panel's media module, the
//! media keys and any other MPRIS client see what plays and control it:
//! play, pause, previous and next in the folder, seeking, the volume;
//! the title, artist, album and length of what plays.
//!
//! The player tells this module what changed (`Mpris::changed`), which
//! goes out as `PropertiesChanged`; a seek goes out as `Seeked`.

use std::rc::{Rc, Weak};

use gtk::{
    gio,
    glib::{self, Variant, VariantDict},
    prelude::*,
};

use crate::player::Player;

const NAME: &str = "org.mpris.MediaPlayer2.orbitplay";
const PATH: &str = "/org/mpris/MediaPlayer2";
const ROOT: &str = "org.mpris.MediaPlayer2";
const PLAYER: &str = "org.mpris.MediaPlayer2.Player";

const XML: &str = r#"<node>
  <interface name="org.mpris.MediaPlayer2">
    <method name="Raise"/>
    <method name="Quit"/>
    <property name="CanQuit" type="b" access="read"/>
    <property name="CanRaise" type="b" access="read"/>
    <property name="HasTrackList" type="b" access="read"/>
    <property name="Identity" type="s" access="read"/>
    <property name="DesktopEntry" type="s" access="read"/>
    <property name="SupportedUriSchemes" type="as" access="read"/>
    <property name="SupportedMimeTypes" type="as" access="read"/>
  </interface>
  <interface name="org.mpris.MediaPlayer2.Player">
    <method name="Next"/>
    <method name="Previous"/>
    <method name="Pause"/>
    <method name="PlayPause"/>
    <method name="Stop"/>
    <method name="Play"/>
    <method name="Seek"><arg name="Offset" type="x" direction="in"/></method>
    <method name="SetPosition">
      <arg name="TrackId" type="o" direction="in"/>
      <arg name="Position" type="x" direction="in"/>
    </method>
    <method name="OpenUri"><arg name="Uri" type="s" direction="in"/></method>
    <signal name="Seeked"><arg name="Position" type="x"/></signal>
    <property name="PlaybackStatus" type="s" access="read"/>
    <property name="Rate" type="d" access="read"/>
    <property name="Metadata" type="a{sv}" access="read"/>
    <property name="Volume" type="d" access="read"/>
    <property name="Position" type="x" access="read"/>
    <property name="MinimumRate" type="d" access="read"/>
    <property name="MaximumRate" type="d" access="read"/>
    <property name="CanGoNext" type="b" access="read"/>
    <property name="CanGoPrevious" type="b" access="read"/>
    <property name="CanPlay" type="b" access="read"/>
    <property name="CanPause" type="b" access="read"/>
    <property name="CanSeek" type="b" access="read"/>
    <property name="CanControl" type="b" access="read"/>
  </interface>
</node>"#;

/// What the bus is told of what plays.
#[derive(Debug, Clone, Default)]
pub struct Track {
    /// Changes with each file (MPRIS's track id).
    pub number: u64,
    pub url: String,
    pub title: String,
    pub artist: Option<String>,
    pub album: Option<String>,
    pub length_us: i64,
}

pub struct Mpris {
    conn: gio::DBusConnection,
    _held: Vec<Box<dyn std::any::Any>>,
}

impl Mpris {
    /// Serves `player` on `conn`; `None` (said in the log) when it cannot.
    pub fn serve(conn: &gio::DBusConnection, player: &Rc<Player>) -> Option<Self> {
        let node = gio::DBusNodeInfo::for_xml(XML)
            .map_err(|err| log::warn!("play: MPRIS: {err}"))
            .ok()?;
        let mut held: Vec<Box<dyn std::any::Any>> = Vec::new();
        for name in [ROOT, PLAYER] {
            let info = node.lookup_interface(name)?;
            let (call, get) = (Rc::downgrade(player), Rc::downgrade(player));
            let id = conn
                .register_object(PATH, &info)
                .method_call(move |_, _, _, _, method, params, invocation| {
                    if let Some(player) = call.upgrade() {
                        method_call(&player, method, &params);
                    }
                    invocation.return_value(None);
                })
                .property(move |_, _, _, interface, property| property_of(&get, interface, property))
                .build()
                .map_err(|err| log::warn!("play: MPRIS {name}: {err}"))
                .ok()?;
            held.push(Box::new(id));
        }
        let owner = gio::bus_own_name_on_connection(
            conn,
            NAME,
            gio::BusNameOwnerFlags::NONE,
            |_, _| log::info!("play: serving {NAME}"),
            |_, _| log::warn!("play: {NAME} is taken"),
        );
        held.push(Box::new(owner));
        Some(Self {
            conn: conn.clone(),
            _held: held,
        })
    }

    /// `properties` of the player changed: told to the bus.
    pub fn changed(&self, player: &Rc<Player>, properties: &[&str]) {
        let weak = Rc::downgrade(player);
        let changed = VariantDict::new(None);
        for property in properties {
            changed.insert_value(property, &property_of(&weak, PLAYER, property));
        }
        let empty: Vec<String> = Vec::new();
        let body = (PLAYER, changed.end(), empty).to_variant();
        let _ = self
            .conn
            .emit_signal(None, PATH, "org.freedesktop.DBus.Properties", "PropertiesChanged", Some(&body));
    }

    /// The player seeked (to `position_us`).
    pub fn seeked(&self, position_us: i64) {
        let _ = self
            .conn
            .emit_signal(None, PATH, PLAYER, "Seeked", Some(&(position_us,).to_variant()));
    }
}

fn method_call(player: &Rc<Player>, method: &str, params: &Variant) {
    match method {
        "Raise" => player.window().present(),
        "Quit" => player.window().close(),
        "Next" => player.step(1),
        "Previous" => player.step(-1),
        "Pause" => player.pause(),
        "Play" => player.play(),
        "PlayPause" => player.toggle(),
        "Stop" => player.pause(),
        "Seek" => {
            let offset = params.child_value(0).get::<i64>().unwrap_or(0);
            player.seek_to_us(player.position_us() + offset);
        }
        "SetPosition" => {
            let position = params.child_value(1).get::<i64>().unwrap_or(0);
            player.seek_to_us(position);
        }
        "OpenUri" => {
            if let Some(path) = params
                .child_value(0)
                .get::<String>()
                .and_then(|uri| gio::File::for_uri(&uri).path())
            {
                player.open(&path);
            }
        }
        _ => {}
    }
}

fn property_of(player: &Weak<Player>, interface: &str, property: &str) -> Variant {
    let Some(player) = player.upgrade() else {
        return false.to_variant();
    };
    if interface == ROOT {
        return match property {
            "CanQuit" | "CanRaise" => true.to_variant(),
            "HasTrackList" => false.to_variant(),
            "Identity" => "Orbit-Play".to_variant(),
            "DesktopEntry" => "io.github.julas23.Orbit.Play".to_variant(),
            "SupportedUriSchemes" => vec!["file"].to_variant(),
            _ => Vec::<String>::new().to_variant(),
        };
    }
    let track = player.track();
    match property {
        "PlaybackStatus" => match (track.url.is_empty(), player.is_playing()) {
            (true, _) => "Stopped",
            (false, true) => "Playing",
            (false, false) => "Paused",
        }
        .to_variant(),
        "Rate" => player.current_rate().to_variant(),
        "MinimumRate" => 0.25f64.to_variant(),
        "MaximumRate" => 4.0f64.to_variant(),
        "Volume" => player.volume().to_variant(),
        "Position" => player.position_us().to_variant(),
        "Metadata" => metadata(&track),
        "CanGoNext" => player.can_step(1).to_variant(),
        "CanGoPrevious" => player.can_step(-1).to_variant(),
        "CanPlay" | "CanPause" | "CanSeek" => (!track.url.is_empty()).to_variant(),
        _ => true.to_variant(),
    }
}

fn metadata(track: &Track) -> Variant {
    let dict = VariantDict::new(None);
    let id = glib::variant::ObjectPath::try_from(format!("/io/github/julas23/Orbit/Play/track/{}", track.number))
        .unwrap_or_else(|_| glib::variant::ObjectPath::try_from("/org/mpris/MediaPlayer2/TrackList/NoTrack").expect("a path"));
    dict.insert_value("mpris:trackid", &id.to_variant());
    if !track.url.is_empty() {
        dict.insert_value("xesam:url", &track.url.to_variant());
        dict.insert_value("xesam:title", &track.title.to_variant());
    }
    if track.length_us > 0 {
        dict.insert_value("mpris:length", &track.length_us.to_variant());
    }
    if let Some(artist) = &track.artist {
        dict.insert_value("xesam:artist", &vec![artist.as_str()].to_variant());
    }
    if let Some(album) = &track.album {
        dict.insert_value("xesam:album", &album.to_variant());
    }
    dict.end()
}
