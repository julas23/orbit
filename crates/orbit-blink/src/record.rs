//! Recording the screen as video (docs/pending.md, Orbit-Blink ★).
//!
//! ```text
//! orbit-blink record [screen|window|area] [--cursor]
//! ```
//!
//! The first run starts recording (the focused screen, the focused
//! window's place, or an area chosen on the frozen screen); the same
//! command again stops it (the running one is told with SIGINT, its pid
//! kept in `$XDG_RUNTIME_DIR/orbit-blink-record.pid`). The video is saved
//! in the home directory like the captures and announced by the same card.
//!
//! The frames are wlr-screencopy copies of the output (`capture::Grabber`),
//! `FPS` a second at most, cut to the place, given to GStreamer: H.264 in
//! MP4 by VA-API, x264 or openh264, whichever is installed first; VP8 in
//! WebM when none is. No sound.

use std::{
    path::PathBuf,
    sync::{
        Arc,
        atomic::{AtomicBool, Ordering},
    },
    time::{Duration, Instant},
};

use anyhow::Context as _;
use gst::prelude::*;
use gtk::glib;

use crate::{
    capture::Grabber,
    image::{Image, Rect},
};

/// Frames a second, at most.
const FPS: u64 = 30;

fn pid_file() -> PathBuf {
    glib::user_runtime_dir().join("orbit-blink-record.pid")
}

/// Stops the recording running, if one is: whether one was.
pub fn stop_running() -> bool {
    let Some(pid) = std::fs::read_to_string(pid_file())
        .ok()
        .and_then(|s| s.trim().parse::<i32>().ok())
    else {
        return false;
    };
    let alive = std::fs::read_to_string(format!("/proc/{pid}/comm")).is_ok_and(|c| c.trim() == "orbit-blink");
    if !alive {
        let _ = std::fs::remove_file(pid_file());
        return false;
    }
    log::info!("stopping the recording of {pid}");
    // SAFETY: kill(2) has no memory effects.
    unsafe { libc::kill(pid, libc::SIGINT) };
    true
}

/// The encoder chain and the file's extension.
fn encoder() -> anyhow::Result<(&'static str, &'static str)> {
    gst::init()?;
    let has = |name: &str| gst::ElementFactory::find(name).is_some();
    Ok(if has("vah264enc") {
        ("videoconvert ! video/x-raw,format=NV12 ! vah264enc ! h264parse ! mp4mux", "mp4")
    } else if has("x264enc") {
        (
            "videoconvert ! video/x-raw,format=I420 ! x264enc tune=zerolatency speed-preset=veryfast ! \
             video/x-h264,profile=high ! h264parse ! mp4mux",
            "mp4",
        )
    } else if has("openh264enc") {
        ("videoconvert ! video/x-raw,format=I420 ! openh264enc ! h264parse ! mp4mux", "mp4")
    } else if has("vp8enc") {
        ("videoconvert ! vp8enc deadline=1 cpu-used=8 ! webmmux", "webm")
    } else {
        anyhow::bail!("no video encoder installed (gstreamer1.0-plugins-ugly gives x264)")
    })
}

/// What the recording ended with: the file and its first frame, or why not.
pub type Done = anyhow::Result<(PathBuf, Image)>;

/// Records `rect` (physical pixels) of output `output` until SIGINT or
/// SIGTERM, then calls `done` on the main loop.
pub fn start(output: String, rect: Option<Rect>, cursor: bool, path: impl FnOnce(&str) -> PathBuf, done: impl FnOnce(Done) + 'static) {
    let stop = Arc::new(AtomicBool::new(false));
    for signal in [2, 15] {
        let stop = stop.clone();
        glib_unix::unix_signal_add_local(signal, move || {
            stop.store(true, Ordering::SeqCst);
            glib::ControlFlow::Continue
        });
    }
    let (chain, extension) = match encoder() {
        Ok(e) => e,
        Err(err) => return done(Err(err)),
    };
    let path = path(extension);
    let _ = std::fs::write(pid_file(), std::process::id().to_string());
    let (tx, rx) = async_channel::bounded::<Done>(1);
    let thread_path = path.clone();
    std::thread::spawn(move || {
        let result = record(&output, rect, cursor, chain, &thread_path, &stop);
        let _ = tx.send_blocking(result.map(|first| (thread_path, first)));
    });
    glib::spawn_future_local(async move {
        let result = rx.recv().await.unwrap_or_else(|_| Err(anyhow::anyhow!("the recording stopped")));
        let _ = std::fs::remove_file(pid_file());
        done(result);
    });
}

fn record(output: &str, rect: Option<Rect>, cursor: bool, chain: &str, path: &std::path::Path, stop: &AtomicBool) -> anyhow::Result<Image> {
    let mut grabber = Grabber::new(output)?;
    let cut = |image: Image| -> Option<Image> {
        let full = Rect {
            x: 0,
            y: 0,
            width: image.width,
            height: image.height,
        };
        let r = rect.and_then(|r| r.intersect(full)).unwrap_or(full);
        // Encoders want even sizes.
        image.crop(Rect {
            width: r.width & !1,
            height: r.height & !1,
            ..r
        })
    };
    let first = cut(grabber.grab(cursor)?).context("the place is off the screen")?;
    let (width, height) = (first.width, first.height);

    let pipeline = gst::parse::launch(&format!(
        "appsrc name=src is-live=true format=time ! queue ! {chain} ! filesink name=sink"
    ))?
    .downcast::<gst::Pipeline>()
    .map_err(|_| anyhow::anyhow!("not a pipeline"))?;
    let src = pipeline
        .by_name("src")
        .context("no appsrc")?
        .downcast::<gst_app::AppSrc>()
        .map_err(|_| anyhow::anyhow!("not an appsrc"))?;
    pipeline
        .by_name("sink")
        .context("no filesink")?
        .set_property("location", path.to_string_lossy().as_ref());
    src.set_caps(Some(
        &gst::Caps::builder("video/x-raw")
            .field("format", "BGRx")
            .field("width", width)
            .field("height", height)
            .field("framerate", gst::Fraction::new(0, 1))
            .build(),
    ));
    pipeline.set_state(gst::State::Playing)?;
    log::info!("recording {output} {width}×{height} into {}", path.display());

    let started = Instant::now();
    let frame = Duration::from_nanos(1_000_000_000 / FPS);
    let mut image = Some(first.clone());
    let bus = pipeline.bus().context("no bus")?;
    let mut failed = None;
    while !stop.load(Ordering::SeqCst) {
        let at = started.elapsed();
        let picture = match image.take() {
            Some(i) => Some(i),
            None => grabber.grab(cursor).ok().and_then(cut),
        };
        if let Some(picture) = picture.filter(|p| p.width == width && p.height == height) {
            let mut buffer = gst::Buffer::from_mut_slice(picture.bgrx);
            buffer.get_mut().expect("a new buffer").set_pts(gst::ClockTime::from_nseconds(at.as_nanos() as u64));
            if src.push_buffer(buffer).is_err() {
                break;
            }
        }
        if let Some(message) = bus.pop_filtered(&[gst::MessageType::Error]) {
            if let gst::MessageView::Error(err) = message.view() {
                failed = Some(anyhow::anyhow!("{}", err.error()));
            }
            break;
        }
        if let Some(rest) = frame.checked_sub(started.elapsed() - at) {
            std::thread::sleep(rest);
        }
    }
    // The file is finished by the end of the stream going through.
    let _ = src.end_of_stream();
    let end = bus.timed_pop_filtered(gst::ClockTime::from_seconds(15), &[gst::MessageType::Eos, gst::MessageType::Error]);
    let _ = pipeline.set_state(gst::State::Null);
    if let Some(err) = failed {
        return Err(err);
    }
    match end.as_ref().map(|m| m.view()) {
        Some(gst::MessageView::Error(err)) => anyhow::bail!("{}", err.error()),
        None => log::warn!("the video's end did not come through in time"),
        _ => {}
    }
    log::info!("recorded {:.1} s", started.elapsed().as_secs_f64());
    Ok(first)
}

/// `rect` (global logical pixels) as physical pixels of the screen at
/// `logical`, `scale` physical pixels to a logical one.
pub fn physical(rect: Rect, logical: Rect, scale: f64) -> Rect {
    Rect {
        x: (f64::from(rect.x - logical.x) * scale).round() as i32,
        y: (f64::from(rect.y - logical.y) * scale).round() as i32,
        width: (f64::from(rect.width) * scale).round() as i32,
        height: (f64::from(rect.height) * scale).round() as i32,
    }
}
