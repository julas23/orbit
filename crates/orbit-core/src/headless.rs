//! The headless backend: a core with no screen and no input devices of
//! its own, for a session used only from elsewhere (docs/PLANO-MULTISESSION.md,
//! phase 1). It needs no seat — no DRM master, no libinput, no console —
//! only a GPU's render node, which any member of the `render` group may
//! open, so it runs in a seatless session (an SSH login, `systemd-run`)
//! beside the machine's own.
//!
//!   orbit-core --headless[=/dev/dri/renderDN] [--output WxH@R]
//!
//! Its monitors are virtual ones (`virtual_output.rs`): `--output` makes
//! `HEADLESS-1` at start, and `output NAME create WxH@R` more (as
//! `orbit-remote-server serve --virtual` does for its client). They are
//! drawn only into screen copies, which is how the remote server takes
//! them; their input is the remote server's virtual pointer and keyboard.
//!
//! The render node: the one given, else `ORBIT_RENDER_NODE`, else the
//! first `/dev/dri/renderD*` (on a machine with two GPUs, give the one
//! that is not drawing the local screen, so the two sessions do not share
//! one).

use std::{fs::OpenOptions, os::unix::fs::OpenOptionsExt, path::PathBuf};

use smithay::{
    backend::{
        allocator::gbm::GbmDevice,
        drm::{DrmDeviceFd, DrmNode},
        egl::{EGLContext, EGLDisplay},
        renderer::{ImportDma, ImportEgl, ImportMemWl, gles::GlesRenderer},
    },
    reexports::calloop::EventLoop,
    utils::DeviceFd,
    wayland::dmabuf::{DmabufFeedbackBuilder, DmabufGlobal, DmabufState},
};

use crate::state::{Backend, Orbit};

pub struct HeadlessData {
    pub renderer: GlesRenderer,
    pub dmabuf_state: DmabufState,
    _dmabuf_global: DmabufGlobal,
    pub node: PathBuf,
}

/// The render node to use: `wanted`, else `ORBIT_RENDER_NODE`, else the
/// first one there is.
fn render_node(wanted: Option<PathBuf>) -> anyhow::Result<PathBuf> {
    if let Some(path) = wanted.or_else(|| std::env::var_os("ORBIT_RENDER_NODE").map(PathBuf::from)) {
        return Ok(path);
    }
    let mut nodes: Vec<PathBuf> = std::fs::read_dir("/dev/dri")?
        .flatten()
        .map(|e| e.path())
        .filter(|p| {
            p.file_name()
                .is_some_and(|n| n.to_string_lossy().starts_with("renderD"))
        })
        .collect();
    nodes.sort();
    nodes
        .into_iter()
        .next()
        .ok_or_else(|| anyhow::anyhow!("no render node in /dev/dri"))
}

pub fn init(
    _event_loop: &mut EventLoop<'static, Orbit>,
    state: &mut Orbit,
    wanted: Option<PathBuf>,
) -> anyhow::Result<()> {
    let path = render_node(wanted)?;
    let file = OpenOptions::new()
        .read(true)
        .write(true)
        .custom_flags(libc_flags())
        .open(&path)
        .map_err(|e| anyhow::anyhow!("opening {}: {e} (is this user in the render group?)", path.display()))?;
    let node = DrmNode::from_path(&path)?;
    tracing::info!("headless on {} ({})", path.display(), node);
    let fd = DrmDeviceFd::new(DeviceFd::from(std::os::fd::OwnedFd::from(file)));
    let gbm = GbmDevice::new(fd)?;
    let display = unsafe { EGLDisplay::new(gbm)? };
    let context = EGLContext::new(&display)?;
    let mut renderer = unsafe { GlesRenderer::new(context)? };

    // Client buffers: dmabuf v5 with feedback naming this node, and wl_drm,
    // as on the screen (see `winit`).
    let mut dmabuf_state = DmabufState::new();
    let formats = renderer.dmabuf_formats();
    let dmabuf_global = match DmabufFeedbackBuilder::new(node.dev_id(), formats.clone()).build() {
        Ok(feedback) => dmabuf_state.create_global_with_default_feedback::<Orbit>(&state.display_handle, &feedback),
        Err(_) => dmabuf_state.create_global::<Orbit>(&state.display_handle, formats),
    };
    if let Err(err) = renderer.bind_wl_display(&state.display_handle) {
        tracing::warn!("no wl_drm, GL clients may draw in software: {err:?}");
    }
    state.shm_state.update_formats(renderer.shm_formats());
    state.backend = Backend::Headless(Box::new(HeadlessData {
        renderer,
        dmabuf_state,
        _dmabuf_global: dmabuf_global,
        node: path,
    }));
    Ok(())
}

/// O_CLOEXEC | O_NOCTTY, as the DRM backend opens its device.
fn libc_flags() -> i32 {
    // Linux's values on every architecture Debian ships for.
    const O_CLOEXEC: i32 = 0o2_000_000;
    const O_NOCTTY: i32 = 0o400;
    O_CLOEXEC | O_NOCTTY
}

/// `--output WxH@R` (the rate optional, 60 by default).
pub fn parse_output(spec: &str) -> Option<((u16, u16), f64)> {
    let (size, rate) = spec.split_once('@').unwrap_or((spec, "60"));
    let (w, h) = size.split_once('x')?;
    Some(((w.parse().ok()?, h.parse().ok()?), rate.parse().ok()?))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn outputs() {
        assert_eq!(parse_output("1920x1080@60"), Some(((1920, 1080), 60.0)));
        assert_eq!(parse_output("1280x720"), Some(((1280, 720), 60.0)));
        assert_eq!(parse_output("1280"), None);
    }
}
