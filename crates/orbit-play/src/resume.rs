//! Going on from where it stopped (docs/pending.md, Orbit-Play ★): the
//! place in a long file (a film, a lecture: five minutes or more) is kept
//! when it is left (another file, the window closed) and gone back to
//! when it is opened again. Not kept near either end: from the first
//! half minute, or the last, it starts from the beginning.
//!
//! Kept in `~/.local/state/orbit/play/positions.json`
//! (`orbit_common::places`).

use std::path::Path;

use orbit_common::places::Places;

/// Files shorter than this start from the beginning (songs).
const LONG: f64 = 300.0;
/// Nor is a place this near either end kept.
const MARGIN: f64 = 30.0;

fn places() -> Places {
    Places::new("play/positions.json")
}

/// Where to start `file`, if it was left in the middle.
pub fn place(file: &Path) -> Option<f64> {
    places().get(file)
}

/// `file` left at `at` seconds of `length`: kept, or forgotten near an end.
pub fn leave(file: &Path, at: f64, length: f64) {
    places().set(file, worth_keeping(at, length).then_some(at));
}

fn worth_keeping(at: f64, length: f64) -> bool {
    length >= LONG && at >= MARGIN && at <= length - MARGIN
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn what_is_kept() {
        assert!(worth_keeping(600.0, 3600.0));
        assert!(!worth_keeping(10.0, 3600.0), "the beginning");
        assert!(!worth_keeping(3590.0, 3600.0), "the end");
        assert!(!worth_keeping(100.0, 200.0), "a song");
    }
}
