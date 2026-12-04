//! Session modes (docs/improvements.md, "Perfis de sessão / modos de
//! foco"): one command switches what the session does around the work.
//!
//!   session_mode normal|presentation|focus
//!   session_mode toggle presentation|focus   (back to normal if it is on)
//!
//! - **presentation**: the effects off whatever `effects:` says (the
//!   wallpaper's animation and video paused, the lock's eyes, the blur,
//!   the shadows, the animations), the screen kept on and unlocked
//!   (nothing idle counts), and notifications held (do not disturb).
//! - **focus**: notifications held; everything else as usual.
//! - **normal**: as the configuration says.
//!
//! The core does the effects and the idleness; holding notifications is
//! orbit-notify's, which follows Orbit's own `session_mode` event (sent at
//! once on subscribing, as `lock` is). The mode is not kept across a
//! restart of the core.

use serde_json::json;

use crate::state::Orbit;

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum SessionMode {
    #[default]
    Normal,
    Presentation,
    Focus,
}

impl SessionMode {
    pub fn parse(name: &str) -> Option<Self> {
        match name {
            "normal" => Some(Self::Normal),
            "presentation" => Some(Self::Presentation),
            "focus" => Some(Self::Focus),
            _ => None,
        }
    }

    pub fn name(self) -> &'static str {
        match self {
            Self::Normal => "normal",
            Self::Presentation => "presentation",
            Self::Focus => "focus",
        }
    }
}

impl Orbit {
    /// `session_mode …`, from the IPC.
    pub fn session_mode_command(&mut self, words: &[&str]) -> Result<(), String> {
        let mode = match words {
            [name] => SessionMode::parse(name),
            ["toggle", name] => {
                SessionMode::parse(name).map(|m| if self.session_mode == m { SessionMode::Normal } else { m })
            }
            _ => None,
        }
        .ok_or_else(|| {
            format!(
                "session_mode: normal, presentation, focus, or toggle one: {}",
                words.join(" ")
            )
        })?;
        self.set_session_mode(mode);
        Ok(())
    }

    pub fn set_session_mode(&mut self, mode: SessionMode) {
        if self.session_mode == mode {
            return;
        }
        tracing::info!("session mode: {}", mode.name());
        self.session_mode = mode;
        // Idleness counts from now: the time spent presenting is not idle.
        self.idle.last_input = std::time::Instant::now();
        self.emit("session_mode", |s| json!({ "change": s.session_mode.name() }));
        // The effects are asked for at every frame and every wallpaper tick:
        // a frame now shows the change.
        self.request_render();
    }

    /// Whether the mode keeps the screen on and the session unlocked.
    pub fn presenting(&self) -> bool {
        self.session_mode == SessionMode::Presentation
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn names() {
        for mode in [SessionMode::Normal, SessionMode::Presentation, SessionMode::Focus] {
            assert_eq!(SessionMode::parse(mode.name()), Some(mode));
        }
        assert_eq!(SessionMode::parse("work"), None);
    }
}
