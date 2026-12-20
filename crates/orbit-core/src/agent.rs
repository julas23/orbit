//! The agent's hands: an AI agent (Claude Code, or any other that speaks
//! MCP) uses the desktop through `orbit-mcp`, as the Chrome extension lets
//! it use a browser. It sees the screens through screencopy, as any client
//! does, and moves the pointer and types through a virtual pointer and a
//! virtual keyboard, which the core gives only to orbit-remote-server, the
//! on-screen keyboard and orbit-mcp (`input`).
//!
//! What keeps the user in charge:
//!
//! - **It shows.** While the agent looks or acts, an orange frame (the
//!   moon's colour) runs round every monitor, and stays for `SHOWN` after
//!   the last thing it did. The frame is not in screen copies.
//! - **It stops.** `agent stop` (Mod+Shift+Escape, `agent toggle`) drops
//!   whatever it sends, until `agent allow` (the same keys again); a
//!   notification says so each time.
//! - **Not while locked**, and not at a password prompt: no key it presses
//!   reaches the greet, the polkit agent, the keyring's prompts, Orbit-Safe
//!   or a pinentry. The user types passwords.
//!
//! Only presses and moves are held back: a release always goes through, so
//! a key or button the agent held when it was stopped is not left down.
//!
//!   agent check [keys]       may it act now (and the keyboard too)? marks
//!                            it as acting; the error says why not
//!   agent stop|allow|toggle
//!
//! orbit-mcp asks `agent check` before each action, so the agent is told
//! why, instead of its input vanishing.

use std::{
    collections::HashMap,
    time::{Duration, Instant},
};

use serde_json::json;
use smithay::{
    backend::renderer::{
        element::{Id, Kind, solid::SolidColorRenderElement},
        utils::CommitCounter,
    },
    output::Output,
    reexports::{
        calloop::timer::{TimeoutAction, Timer},
        wayland_server::{Client, Resource, backend::ClientId},
    },
    utils::{Physical, Rectangle, Size},
    wayland::seat::WaylandFocus,
};

use crate::state::Orbit;

/// How long the frame stays after the agent's last move.
const SHOWN: Duration = Duration::from_secs(4);

/// The frame's colour: the moon's orange (#ff9500), a little see-through,
/// premultiplied.
const ORANGE: [f32; 4] = [0.9, 0.5256, 0.0, 0.9];

/// The frame's width, in logical pixels.
const WIDTH: f64 = 4.0;

pub struct Agent {
    /// Held back by the user (`agent stop`).
    pub stopped: bool,
    /// When it last looked or acted: the frame shows until `SHOWN` after.
    last: Option<Instant>,
    /// A timer is set to take the frame away.
    timer: bool,
    /// Which clients are orbit-mcp, once asked (`/proc` read once each).
    clients: HashMap<ClientId, bool>,
    /// The frame's four edges, the same elements frame after frame.
    ids: [Id; 4],
}

impl Default for Agent {
    fn default() -> Self {
        Self {
            stopped: false,
            last: None,
            timer: false,
            clients: HashMap::new(),
            ids: [Id::new(), Id::new(), Id::new(), Id::new()],
        }
    }
}

impl Orbit {
    /// `agent …`, from the IPC.
    pub fn agent_command(&mut self, words: &[&str]) -> Result<(), String> {
        match words {
            ["check"] => self.agent_check(false),
            ["check", "keys"] => self.agent_check(true),
            ["stop"] => {
                self.set_agent_stopped(true);
                Ok(())
            }
            ["allow"] => {
                self.set_agent_stopped(false);
                Ok(())
            }
            ["toggle"] => {
                self.set_agent_stopped(!self.agent.stopped);
                Ok(())
            }
            _ => Err(format!("agent: check [keys], stop, allow or toggle, not {}", words.join(" "))),
        }
    }

    fn agent_check(&mut self, keys: bool) -> Result<(), String> {
        self.agent_may(keys)?;
        self.agent_acted();
        Ok(())
    }

    fn set_agent_stopped(&mut self, stopped: bool) {
        if self.agent.stopped == stopped {
            return;
        }
        tracing::info!("agent: {}", if stopped { "stopped by the user" } else { "allowed again" });
        self.agent.stopped = stopped;
        self.emit("agent", |s| json!({ "change": if s.agent.stopped { "stopped" } else { "allowed" } }));
        if stopped {
            self.agent.last = None;
            self.request_render();
            self.spawn(
                "notify-send -a Orbit -i process-stop 'The agent was stopped' \
                 'Nothing it sends reaches the desktop. Mod+Shift+Escape lets it act again.'",
            );
        } else {
            self.spawn("notify-send -a Orbit -i media-playback-start 'The agent may act again' 'Mod+Shift+Escape stops it.'");
        }
    }

    /// Whether the agent may act now, the keyboard too when `keys`; the
    /// error says why not, for the agent to tell the user.
    fn agent_may(&self, keys: bool) -> Result<(), String> {
        if self.locked() {
            return Err("The session is locked: nothing reaches it until the user unlocks it.".into());
        }
        if self.agent.stopped {
            return Err("The user stopped the agent (Mod+Shift+Escape). Ask them before going on: \
                        the same keys let it act again."
                .into());
        }
        if keys && let Some(program) = self.prompt_focused() {
            return Err(format!(
                "The keyboard is on a password prompt ({program}): the user types there, not the agent."
            ));
        }
        Ok(())
    }

    /// The agent looked or acted: the frame shows, and goes `SHOWN` later.
    fn agent_acted(&mut self) {
        let first = self.agent.last.is_none_or(|t| t.elapsed() >= SHOWN);
        self.agent.last = Some(Instant::now());
        if first {
            self.request_render();
        }
        if self.agent.timer {
            return;
        }
        self.agent.timer = true;
        let inserted = self.loop_handle.insert_source(Timer::from_duration(SHOWN), |_, _, state| {
            match state.agent.last.map(|t| t.elapsed()) {
                Some(gone) if gone < SHOWN => TimeoutAction::ToDuration(SHOWN - gone),
                _ => {
                    state.agent.timer = false;
                    state.request_render();
                    TimeoutAction::Drop
                }
            }
        });
        if let Err(err) = inserted {
            self.agent.timer = false;
            tracing::warn!("agent: the frame's timer: {err}");
        }
    }

    /// Whether `client` is orbit-mcp (asked once per client).
    pub fn is_agent(&mut self, client: &Client) -> bool {
        let dh = &self.display_handle;
        *self
            .agent
            .clients
            .entry(client.id())
            .or_insert_with(|| program_of(dh, client).is_some_and(|name| name == "orbit-mcp"))
    }

    /// Whether a virtual device's event from `client` goes through: the
    /// agent's presses and moves only while it may act (its keys not at a
    /// password prompt); releases always; anyone else's always.
    pub fn agent_passes(&mut self, client: Option<Client>, keys: bool, release: bool) -> bool {
        let Some(client) = client else { return true };
        if !self.is_agent(&client) {
            return true;
        }
        if release {
            return true;
        }
        match self.agent_may(keys) {
            Ok(()) => {
                self.agent_acted();
                true
            }
            Err(why) => {
                tracing::debug!("agent: held back: {why}");
                false
            }
        }
    }

    /// The program with the keyboard, when it asks for a password.
    fn prompt_focused(&self) -> Option<String> {
        let focus = self.seat.get_keyboard()?.current_focus()?;
        let surface = focus.wl_surface()?;
        let client = self.display_handle.get_client(surface.id()).ok()?;
        program_of(&self.display_handle, &client).filter(|name| orbit_ipc::agent::is_prompt(name))
    }

    /// The frame round `output`, while the agent is acting.
    pub fn agent_frame(&self, output: &Output, size: Size<i32, Physical>) -> Vec<SolidColorRenderElement> {
        if self.agent.stopped || self.agent.last.is_none_or(|t| t.elapsed() >= SHOWN) {
            return Vec::new();
        }
        let width = (WIDTH * output.current_scale().fractional_scale()).round().max(1.0) as i32;
        edges(size, width)
            .into_iter()
            .zip(&self.agent.ids)
            .map(|(rect, id)| {
                SolidColorRenderElement::new(id.clone(), rect, CommitCounter::default(), ORANGE, Kind::Unspecified)
            })
            .collect()
    }
}

/// The four edges of a `size` screen, `width` wide: top, bottom, left, right.
fn edges(size: Size<i32, Physical>, width: i32) -> [Rectangle<i32, Physical>; 4] {
    let (w, h) = (size.w, size.h);
    [
        Rectangle::new((0, 0).into(), (w, width).into()),
        Rectangle::new((0, h - width).into(), (w, width).into()),
        Rectangle::new((0, width).into(), (width, h - 2 * width).into()),
        Rectangle::new((w - width, width).into(), (width, h - 2 * width).into()),
    ]
}

/// The name of `client`'s program (" (deleted)" after an upgrade dropped).
fn program_of(dh: &smithay::reexports::wayland_server::DisplayHandle, client: &Client) -> Option<String> {
    let credentials = client.get_credentials(dh).ok()?;
    orbit_ipc::agent::program(u32::try_from(credentials.pid).ok()?)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_frame_runs_round_the_screen() {
        let [top, bottom, left, right] = edges((1920, 1080).into(), 4);
        assert_eq!((top.loc.y, top.size.w, top.size.h), (0, 1920, 4));
        assert_eq!((bottom.loc.y, bottom.size.h), (1076, 4));
        assert_eq!((left.loc.x, left.loc.y, left.size.h), (0, 4, 1072));
        assert_eq!((right.loc.x, right.size.w), (1916, 4));
    }
}
