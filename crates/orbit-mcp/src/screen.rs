//! What the agent sees: a monitor copied by wlr-screencopy (as Orbit-Blink
//! does it, `orbit-blink/src/capture.rs`), cut to a window or an area,
//! scaled to a size a model reads whole, as PNG.
//!
//! A screenshot is also the agent's coordinate system: the points it gives
//! to click and type are pixels of the last screenshot (`View`), which the
//! server turns back into the layout's logical pixels.

use std::{
    io::Read,
    os::fd::{AsFd, OwnedFd},
};

use anyhow::{Context, bail};
use wayland_client::{
    Connection, Dispatch, EventQueue, Proxy, QueueHandle, WEnum,
    globals::{GlobalListContents, registry_queue_init},
    protocol::{wl_buffer, wl_output, wl_registry, wl_shm, wl_shm_pool},
};
use wayland_protocols_wlr::screencopy::v1::client::{
    zwlr_screencopy_frame_v1::{self as frame, ZwlrScreencopyFrameV1},
    zwlr_screencopy_manager_v1::ZwlrScreencopyManagerV1,
};

use crate::desktop::Rect;

/// The longest edge and the most pixels of an image sent to the model:
/// what it reads without scaling it down again, so its points are exact.
const MAX_EDGE: f64 = 1568.0;
const MAX_PIXELS: f64 = 1_150_000.0;

/// An image, 3 bytes (R, G, B) a pixel, top row first.
pub struct Image {
    pub width: u32,
    pub height: u32,
    pub rgb: Vec<u8>,
}

/// How a screenshot's pixels map to the layout: a point (x, y) of the
/// image is (origin.x + x · per_px, origin.y + y · per_px).
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct View {
    pub origin: (f64, f64),
    /// Logical pixels per image pixel.
    pub per_px: f64,
    pub width: u32,
    pub height: u32,
}

impl Default for View {
    /// Before any screenshot: the layout's own pixels.
    fn default() -> Self {
        Self { origin: (0.0, 0.0), per_px: 1.0, width: u32::MAX, height: u32::MAX }
    }
}

impl View {
    pub fn in_layout(self, x: f64, y: f64) -> (f64, f64) {
        (self.origin.0 + x * self.per_px, self.origin.1 + y * self.per_px)
    }

    /// A point of the layout as a pixel of this view, if it is in it.
    pub fn in_view(self, x: f64, y: f64) -> Option<(i64, i64)> {
        let px = (x - self.origin.0) / self.per_px;
        let py = (y - self.origin.1) / self.per_px;
        (px >= 0.0 && py >= 0.0 && px < f64::from(self.width) && py < f64::from(self.height))
            .then(|| (px.round() as i64, py.round() as i64))
    }

    /// The rectangle (x, y, w, h) of this view, in the layout.
    pub fn rect_to_layout(self, x: f64, y: f64, w: f64, h: f64) -> Rect {
        let (lx, ly) = self.in_layout(x, y);
        Rect { x: lx, y: ly, w: w * self.per_px, h: h * self.per_px }
    }
}

/// The size `w`×`h` is scaled to, at most `limit` times (no growing past
/// it), within `MAX_EDGE` and `MAX_PIXELS`.
pub fn fit(w: f64, h: f64, limit: f64) -> (u32, u32) {
    let k = (MAX_EDGE / w.max(h)).min((MAX_PIXELS / (w * h)).sqrt()).min(limit);
    (((w * k).round() as u32).max(1), ((h * k).round() as u32).max(1))
}

/// `rect` (the layout's logical pixels) of the monitor `output` placed at
/// `output_rect`, as an image of `size` pixels.
pub fn shot(output: &str, output_rect: Rect, rect: Rect, size: (u32, u32)) -> anyhow::Result<Image> {
    let full = capture(output)?;
    // Physical pixels per logical pixel on this monitor.
    let k = f64::from(full.width) / output_rect.w.max(1.0);
    let x0 = ((rect.x - output_rect.x) * k).round().max(0.0) as u32;
    let y0 = ((rect.y - output_rect.y) * k).round().max(0.0) as u32;
    let w = ((rect.w * k).round() as u32).min(full.width.saturating_sub(x0)).max(1);
    let h = ((rect.h * k).round() as u32).min(full.height.saturating_sub(y0)).max(1);
    Ok(resize(&full, (x0, y0, w, h), size))
}

/// The part (x, y, w, h) of `image`, scaled to `size` by averaging.
fn resize(image: &Image, (x0, y0, w, h): (u32, u32, u32, u32), (dw, dh): (u32, u32)) -> Image {
    let mut rgb = Vec::with_capacity((dw * dh * 3) as usize);
    let sx = f64::from(w) / f64::from(dw);
    let sy = f64::from(h) / f64::from(dh);
    for y in 0..dh {
        let top = y0 + (f64::from(y) * sy) as u32;
        let bottom = (y0 + (f64::from(y + 1) * sy).ceil() as u32).clamp(top + 1, y0 + h);
        for x in 0..dw {
            let left = x0 + (f64::from(x) * sx) as u32;
            let right = (x0 + (f64::from(x + 1) * sx).ceil() as u32).clamp(left + 1, x0 + w);
            let mut sum = [0u32; 3];
            for yy in top..bottom {
                let row = (yy * image.width) as usize * 3;
                for xx in left..right {
                    let p = row + xx as usize * 3;
                    sum[0] += u32::from(image.rgb[p]);
                    sum[1] += u32::from(image.rgb[p + 1]);
                    sum[2] += u32::from(image.rgb[p + 2]);
                }
            }
            let n = (bottom - top) * (right - left);
            rgb.extend(sum.map(|s| (s / n) as u8));
        }
    }
    Image { width: dw, height: dh, rgb }
}

pub fn png(image: &Image) -> anyhow::Result<Vec<u8>> {
    let mut out = Vec::new();
    let mut encoder = png::Encoder::new(&mut out, image.width, image.height);
    encoder.set_color(png::ColorType::Rgb);
    encoder.set_depth(png::BitDepth::Eight);
    encoder.set_compression(png::Compression::Fast);
    encoder.write_header()?.write_image_data(&image.rgb)?;
    Ok(out)
}

/// The monitor named `name`, as the compositor draws it (no cursor).
fn capture(name: &str) -> anyhow::Result<Image> {
    let conn = Connection::connect_to_env().context("connecting to the Wayland display")?;
    let (globals, mut queue) = registry_queue_init::<State>(&conn)?;
    let qh = queue.handle();
    let shm: wl_shm::WlShm = globals.bind(&qh, 1..=1, ()).context("no wl_shm")?;
    let manager: ZwlrScreencopyManagerV1 = globals
        .bind(&qh, 1..=3, ())
        .context("the compositor has no wlr-screencopy")?;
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
    queue.roundtrip(&mut state)?;
    let index = state
        .names
        .iter()
        .position(|n| n == name)
        .with_context(|| format!("no monitor {name}"))?;
    copy(&conn, &mut queue, &mut state, &shm, &manager, &outputs[index])
}

fn copy(
    conn: &Connection,
    queue: &mut EventQueue<State>,
    state: &mut State,
    shm: &wl_shm::WlShm,
    manager: &ZwlrScreencopyManagerV1,
    output: &wl_output::WlOutput,
) -> anyhow::Result<Image> {
    let qh = queue.handle();
    state.frame = FrameState::default();
    let frame = manager.capture_output(0, output, &qh, ());
    let version = manager.version();
    let announced = |f: &FrameState| f.buffer_done || (version < 3 && f.format.is_some());
    while !announced(&state.frame) && !state.frame.failed {
        queue.blocking_dispatch(state)?;
    }
    let Some((format, width, height, stride)) = state.frame.format else {
        bail!("the compositor refused the screen copy (is the session locked?)");
    };
    let size = (stride * height) as usize;
    let fd: OwnedFd = rustix::fs::memfd_create("orbit-mcp", rustix::fs::MemfdFlags::CLOEXEC)?;
    rustix::fs::ftruncate(&fd, size as u64)?;
    let pool = shm.create_pool(fd.as_fd(), size as i32, &qh, ());
    let buffer = pool.create_buffer(0, width as i32, height as i32, stride as i32, format, &qh, ());
    frame.copy(&buffer);
    conn.flush()?;
    while !state.frame.ready && !state.frame.failed {
        queue.blocking_dispatch(state)?;
    }
    frame.destroy();
    buffer.destroy();
    pool.destroy();
    if state.frame.failed {
        bail!("the compositor could not copy the screen (is the session locked?)");
    }
    let mut raw = vec![0u8; size];
    std::fs::File::from(fd).read_exact(&mut raw)?;
    let (w, h) = (width as usize, height as usize);
    let mut rgb = Vec::with_capacity(w * h * 3);
    for y in 0..h {
        let row = if state.frame.y_invert { h - 1 - y } else { y };
        for px in raw[row * stride as usize..][..w * 4].chunks_exact(4) {
            match format {
                // Little-endian XRGB: B, G, R, X in memory.
                wl_shm::Format::Xrgb8888 | wl_shm::Format::Argb8888 => rgb.extend([px[2], px[1], px[0]]),
                // XBGR: R, G, B, X.
                _ => rgb.extend([px[0], px[1], px[2]]),
            }
        }
    }
    Ok(Image { width, height, rgb })
}

#[derive(Default)]
struct FrameState {
    format: Option<(wl_shm::Format, u32, u32, u32)>,
    buffer_done: bool,
    y_invert: bool,
    ready: bool,
    failed: bool,
}

#[derive(Default)]
struct State {
    names: Vec<String>,
    frame: FrameState,
}

impl Dispatch<ZwlrScreencopyFrameV1, ()> for State {
    fn event(
        state: &mut Self,
        _: &ZwlrScreencopyFrameV1,
        event: frame::Event,
        _: &(),
        _: &Connection,
        _: &QueueHandle<Self>,
    ) {
        match event {
            frame::Event::Buffer { format, width, height, stride } => {
                if let WEnum::Value(format) = format
                    && matches!(
                        format,
                        wl_shm::Format::Xrgb8888
                            | wl_shm::Format::Argb8888
                            | wl_shm::Format::Xbgr8888
                            | wl_shm::Format::Abgr8888
                    )
                    && state.frame.format.is_none()
                {
                    state.frame.format = Some((format, width, height, stride));
                }
            }
            frame::Event::BufferDone => state.frame.buffer_done = true,
            frame::Event::Flags { flags: WEnum::Value(flags) } => {
                state.frame.y_invert = flags.contains(frame::Flags::YInvert);
            }
            frame::Event::Ready { .. } => state.frame.ready = true,
            frame::Event::Failed => state.frame.failed = true,
            _ => {}
        }
    }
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

macro_rules! ignore {
    ($($t:ty),*) => {$(
        impl Dispatch<$t, ()> for State {
            fn event(_: &mut Self, _: &$t, _: <$t as Proxy>::Event, _: &(), _: &Connection, _: &QueueHandle<Self>) {}
        }
    )*};
}
ignore!(wl_shm::WlShm, wl_shm_pool::WlShmPool, wl_buffer::WlBuffer, ZwlrScreencopyManagerV1);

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

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn sizes_the_model_reads_whole() {
        assert_eq!(fit(1920.0, 1080.0, 1.0), (1430, 804));
        assert_eq!(fit(800.0, 600.0, 1.0), (800, 600));
        assert_eq!(fit(400.0, 300.0, 2.0), (800, 600));
        let (w, h) = fit(3840.0, 2160.0, 1.0);
        assert!(f64::from(w * h) <= MAX_PIXELS && f64::from(w.max(h)) <= MAX_EDGE);
    }

    #[test]
    fn views_map_both_ways() {
        let view = View { origin: (1920.0, 0.0), per_px: 1920.0 / 1430.0, width: 1430, height: 804 };
        let (x, y) = view.in_layout(715.0, 402.0);
        assert!((x - 2880.0).abs() < 1.0 && (y - 539.7).abs() < 1.0);
        assert_eq!(view.in_view(x, y), Some((715, 402)));
        assert_eq!(view.in_view(100.0, 100.0), None);
    }

    #[test]
    fn scaling_averages() {
        let image = Image { width: 2, height: 2, rgb: vec![0, 0, 0, 255, 255, 255, 255, 255, 255, 0, 0, 0] };
        let small = resize(&image, (0, 0, 2, 2), (1, 1));
        assert_eq!(small.rgb, vec![127, 127, 127]);
        let part = resize(&image, (1, 0, 1, 1), (1, 1));
        assert_eq!(part.rgb, vec![255, 255, 255]);
    }
}
