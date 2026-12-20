//! The agent's hands: a virtual pointer per monitor (wlr-virtual-pointer,
//! positions as fractions of that monitor) and a virtual keyboard
//! (virtual-keyboard, read with the seat's own keymap, as
//! orbit-remote-server's). orbit-core gives them to orbit-mcp by its
//! program, and holds back what it sends while the user stopped it, the
//! session is locked, or the keyboard is on a password prompt
//! (orbit-core `agent.rs`).

use std::{
    os::fd::{AsFd, OwnedFd},
    thread::sleep,
    time::{Duration, Instant},
};

use anyhow::Context;
use wayland_client::{
    Connection, Dispatch, EventQueue, Proxy, QueueHandle, WEnum,
    globals::{GlobalListContents, registry_queue_init},
    protocol::{
        wl_keyboard::{self, KeymapFormat, WlKeyboard},
        wl_output, wl_pointer, wl_registry,
        wl_seat::WlSeat,
    },
};
use wayland_protocols_misc::zwp_virtual_keyboard_v1::client::{
    zwp_virtual_keyboard_manager_v1::ZwpVirtualKeyboardManagerV1, zwp_virtual_keyboard_v1::ZwpVirtualKeyboardV1,
};
use wayland_protocols_wlr::virtual_pointer::v1::client::{
    zwlr_virtual_pointer_manager_v1::ZwlrVirtualPointerManagerV1, zwlr_virtual_pointer_v1::ZwlrVirtualPointerV1,
};

use crate::keys::{Keymap, Stroke};

/// Positions go to the core as fractions of this.
const EXTENT: u32 = 65_535;
/// Between two events: some programs drop what comes all at once.
const PAUSE: Duration = Duration::from_millis(4);

pub const BTN_LEFT: u32 = 0x110;
pub const BTN_RIGHT: u32 = 0x111;
pub const BTN_MIDDLE: u32 = 0x112;

pub struct Hands {
    conn: Connection,
    queue: EventQueue<State>,
    state: State,
    seat: WlSeat,
    pointers: ZwlrVirtualPointerManagerV1,
    outputs: Vec<wl_output::WlOutput>,
    /// The pointer made for each monitor so far, and the one used last.
    made: Vec<(String, ZwlrVirtualPointerV1)>,
    last: Option<usize>,
    keyboard: ZwpVirtualKeyboardV1,
    pub keymap: Keymap,
    start: Instant,
}

impl Hands {
    pub fn open() -> anyhow::Result<Self> {
        let conn = Connection::connect_to_env().context("connecting to the Wayland display")?;
        let (globals, mut queue) = registry_queue_init::<State>(&conn)?;
        let qh = queue.handle();
        // orbit-core shows these two to orbit-mcp only (by its program),
        // and only from the version that knows the agent.
        const HIDDEN: &str = "orbit-core gives the agent no virtual pointer and keyboard: \
                              it is older than orbit-mcp, or this program is not named orbit-mcp";
        let pointers: ZwlrVirtualPointerManagerV1 = globals.bind(&qh, 2..=2, ()).context(HIDDEN)?;
        let keyboards: ZwpVirtualKeyboardManagerV1 = globals.bind(&qh, 1..=1, ()).context(HIDDEN)?;
        let seat: WlSeat = globals.bind(&qh, 1..=8, ()).context("no seat")?;
        let mut state = State::default();
        let outputs: Vec<wl_output::WlOutput> = globals.contents().with_list(|list| {
            list.iter()
                .filter(|g| g.interface == "wl_output")
                .enumerate()
                .map(|(index, g)| {
                    state.names.push(String::new());
                    globals.registry().bind(g.name, g.version.min(4), &qh, index)
                })
                .collect()
        });
        // The seat's keymap, as any client's keyboard gets it.
        let probe = seat.get_keyboard(&qh, ());
        queue.roundtrip(&mut state)?;
        queue.roundtrip(&mut state)?;
        probe.release();
        let (fd, size) = state.keymap.take().context("the seat sent no keymap")?;
        let keymap = Keymap::from_fd(fd, size)?;
        let keyboard = keyboards.create_virtual_keyboard(&seat, &qh, ());
        // No keymap of its own: the seat's.
        let none = std::fs::File::open("/dev/null")?;
        keyboard.keymap(KeymapFormat::NoKeymap as u32, none.as_fd(), 0);
        queue.roundtrip(&mut state)?;
        Ok(Self {
            conn,
            queue,
            state,
            seat,
            pointers,
            outputs,
            made: Vec::new(),
            last: None,
            keyboard,
            keymap,
            start: Instant::now(),
        })
    }

    fn time(&self) -> u32 {
        self.start.elapsed().as_millis() as u32
    }

    fn flush(&mut self) -> anyhow::Result<()> {
        self.conn.flush()?;
        self.queue.dispatch_pending(&mut self.state)?;
        sleep(PAUSE);
        Ok(())
    }

    /// The pointer to (fx, fy), fractions of the monitor `output`.
    pub fn move_to(&mut self, output: &str, fx: f64, fy: f64) -> anyhow::Result<()> {
        let index = match self.made.iter().position(|(n, _)| n == output) {
            Some(i) => i,
            None => {
                let at = self
                    .state
                    .names
                    .iter()
                    .position(|n| n == output)
                    .with_context(|| format!("no monitor {output}"))?;
                let qh = self.queue.handle();
                let pointer =
                    self.pointers.create_virtual_pointer_with_output(Some(&self.seat), Some(&self.outputs[at]), &qh, ());
                self.made.push((output.to_owned(), pointer));
                self.made.len() - 1
            }
        };
        self.last = Some(index);
        let at = |v: f64| (v.clamp(0.0, 1.0) * f64::from(EXTENT)).round() as u32;
        let time = self.time();
        let pointer = &self.made[index].1;
        pointer.motion_absolute(time, at(fx), at(fy), EXTENT, EXTENT);
        pointer.frame();
        self.flush()
    }

    fn pointer(&self) -> anyhow::Result<&ZwlrVirtualPointerV1> {
        self.last
            .map(|i| &self.made[i].1)
            .context("the pointer has not been placed yet")
    }

    pub fn button(&mut self, button: u32, down: bool) -> anyhow::Result<()> {
        let time = self.time();
        let pointer = self.pointer()?;
        let state = if down { wl_pointer::ButtonState::Pressed } else { wl_pointer::ButtonState::Released };
        pointer.button(time, button, state);
        pointer.frame();
        self.flush()
    }

    /// Wheel notches: `dy` down, `dx` right (negative: up, left).
    pub fn scroll(&mut self, dx: i32, dy: i32) -> anyhow::Result<()> {
        let time = self.time();
        let pointer = self.pointer()?;
        pointer.axis_source(wl_pointer::AxisSource::Wheel);
        for (axis, notches) in [(wl_pointer::Axis::VerticalScroll, dy), (wl_pointer::Axis::HorizontalScroll, dx)] {
            if notches != 0 {
                pointer.axis_discrete(time, axis, f64::from(notches) * 15.0, notches);
            }
        }
        pointer.frame();
        self.flush()
    }

    pub fn key(&mut self, code: u32, down: bool) -> anyhow::Result<()> {
        let time = self.time();
        self.keyboard.key(time, code, u32::from(down));
        self.flush()
    }

    /// Modifiers down, the key down and up, the modifiers up.
    pub fn stroke(&mut self, stroke: &Stroke) -> anyhow::Result<()> {
        for m in &stroke.mods {
            self.key(*m, true)?;
        }
        let pressed = self.key(stroke.key, true);
        let released = self.key(stroke.key, false);
        for m in stroke.mods.iter().rev() {
            self.key(*m, false)?;
        }
        pressed.and(released)
    }
}

impl Drop for Hands {
    fn drop(&mut self) {
        for (_, pointer) in &self.made {
            pointer.destroy();
        }
        self.keyboard.destroy();
        let _ = self.conn.flush();
    }
}

#[derive(Default)]
struct State {
    names: Vec<String>,
    keymap: Option<(OwnedFd, usize)>,
}

impl Dispatch<wl_output::WlOutput, usize> for State {
    fn event(
        state: &mut Self,
        _: &wl_output::WlOutput,
        event: wl_output::Event,
        index: &usize,
        _: &Connection,
        _: &QueueHandle<Self>,
    ) {
        if let wl_output::Event::Name { name } = event {
            state.names[*index] = name;
        }
    }
}

impl Dispatch<WlKeyboard, ()> for State {
    fn event(state: &mut Self, _: &WlKeyboard, event: wl_keyboard::Event, _: &(), _: &Connection, _: &QueueHandle<Self>) {
        if let wl_keyboard::Event::Keymap { format: WEnum::Value(KeymapFormat::XkbV1), fd, size } = event {
            state.keymap = Some((fd, size as usize));
        }
    }
}

macro_rules! ignore {
    ($($t:ty),*) => {$(
        impl Dispatch<$t, ()> for State {
            fn event(_: &mut Self, _: &$t, _: <$t as Proxy>::Event, _: &(), _: &Connection, _: &QueueHandle<Self>) {}
        }
    )*};
}
ignore!(ZwlrVirtualPointerManagerV1, ZwlrVirtualPointerV1, ZwpVirtualKeyboardManagerV1, ZwpVirtualKeyboardV1, WlSeat);

impl Dispatch<wl_registry::WlRegistry, GlobalListContents> for State {
    fn event(
        _: &mut Self,
        _: &wl_registry::WlRegistry,
        _: wl_registry::Event,
        _: &GlobalListContents,
        _: &Connection,
        _: &QueueHandle<Self>,
    ) {
    }
}
