//! Going on from where it stopped (docs/pending.md, Orbit-Play ★): the
//! place in a long file (a film, a lecture: five minutes or more) is kept
//! when it is left (another file, the window closed) and gone back to
//! when it is opened again. Not kept near either end: from the first
//! half minute, or the last, it starts from the beginning.
//!
//! Kept in `~/.local/state/orbit/play/positions.json`, the newest
//! `KEPT` files.

use std::{
    collections::HashMap,
    path::{Path, PathBuf},
};

use serde::{Deserialize, Serialize};

/// Files shorter than this start from the beginning (songs).
const LONG: f64 = 300.0;
/// Nor is a place this near either end kept.
const MARGIN: f64 = 30.0;
/// The most files remembered.
const KEPT: usize = 300;

#[derive(Default, Serialize, Deserialize)]
struct Places {
    /// By file: the place in seconds, and when it was left (a counter).
    files: HashMap<String, (f64, u64)>,
    next: u64,
}

fn path() -> PathBuf {
    let state = std::env::var_os("XDG_STATE_HOME")
        .map(PathBuf::from)
        .unwrap_or_else(|| PathBuf::from(std::env::var_os("HOME").unwrap_or_default()).join(".local/state"));
    state.join("orbit/play/positions.json")
}

fn load() -> Places {
    std::fs::read_to_string(path())
        .ok()
        .and_then(|text| serde_json::from_str(&text).ok())
        .unwrap_or_default()
}

fn save(places: &Places) {
    let path = path();
    if let Some(dir) = path.parent() {
        let _ = std::fs::create_dir_all(dir);
    }
    if let Ok(text) = serde_json::to_string(places)
        && let Err(err) = std::fs::write(&path, text)
    {
        log::warn!("play: keeping the place: {err}");
    }
}

/// Where to start `file`, if it was left in the middle.
pub fn place(file: &Path) -> Option<f64> {
    load().files.get(&file.to_string_lossy().into_owned()).map(|(at, _)| *at)
}

/// `file` left at `at` seconds of `length`: kept, or forgotten near an end.
pub fn leave(file: &Path, at: f64, length: f64) {
    let mut places = load();
    let key = file.to_string_lossy().into_owned();
    if worth_keeping(at, length) {
        places.next += 1;
        let next = places.next;
        places.files.insert(key, (at, next));
        if places.files.len() > KEPT {
            let mut ages: Vec<u64> = places.files.values().map(|(_, n)| *n).collect();
            ages.sort_unstable();
            let oldest = ages[places.files.len() - KEPT - 1];
            places.files.retain(|_, (_, n)| *n > oldest);
        }
    } else if places.files.remove(&key).is_none() {
        return;
    }
    save(&places);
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
