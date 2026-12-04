//! Where a file was left, kept between runs: Orbit-Play's place in a
//! long video, Orbit-Read's page in a PDF. A small JSON file under
//! `$XDG_STATE_HOME/orbit` (`~/.local/state/orbit`), by the file's path,
//! the newest `KEPT` files.

use std::{
    collections::HashMap,
    path::{Path, PathBuf},
};

use serde::{Deserialize, Serialize};

/// The most files remembered in one store.
const KEPT: usize = 300;

#[derive(Default, Serialize, Deserialize)]
struct Stored {
    /// By file: the place, and when it was left (a counter).
    files: HashMap<String, (f64, u64)>,
    next: u64,
}

/// One store, as `play/positions.json`.
pub struct Places {
    path: PathBuf,
}

impl Places {
    /// The store at `name` under the state directory.
    pub fn new(name: &str) -> Self {
        let state = std::env::var_os("XDG_STATE_HOME")
            .map(PathBuf::from)
            .unwrap_or_else(|| PathBuf::from(std::env::var_os("HOME").unwrap_or_default()).join(".local/state"));
        Self {
            path: state.join("orbit").join(name),
        }
    }

    fn load(&self) -> Stored {
        std::fs::read_to_string(&self.path)
            .ok()
            .and_then(|text| serde_json::from_str(&text).ok())
            .unwrap_or_default()
    }

    /// Where `file` was left, if it is kept.
    pub fn get(&self, file: &Path) -> Option<f64> {
        self.load().files.get(&key(file)).map(|(at, _)| *at)
    }

    /// `file` left at `at`, or forgotten with `None`.
    pub fn set(&self, file: &Path, at: Option<f64>) {
        let mut stored = self.load();
        match at {
            Some(at) => {
                stored.next += 1;
                let next = stored.next;
                stored.files.insert(key(file), (at, next));
                if stored.files.len() > KEPT {
                    let mut ages: Vec<u64> = stored.files.values().map(|(_, n)| *n).collect();
                    ages.sort_unstable();
                    let oldest = ages[stored.files.len() - KEPT - 1];
                    stored.files.retain(|_, (_, n)| *n > oldest);
                }
            }
            None => {
                if stored.files.remove(&key(file)).is_none() {
                    return;
                }
            }
        }
        if let Some(dir) = self.path.parent() {
            let _ = std::fs::create_dir_all(dir);
        }
        if let Ok(text) = serde_json::to_string(&stored)
            && let Err(err) = std::fs::write(&self.path, text)
        {
            log::warn!("keeping where {} was left: {err}", file.display());
        }
    }
}

fn key(file: &Path) -> String {
    file.to_string_lossy().into_owned()
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn kept_and_forgotten() {
        let dir = std::env::temp_dir().join(format!("orbit-places-{}", std::process::id()));
        let places = Places {
            path: dir.join("p.json"),
        };
        let file = Path::new("/films/a.mkv");
        assert_eq!(places.get(file), None);
        places.set(file, Some(12.5));
        assert_eq!(places.get(file), Some(12.5));
        places.set(file, None);
        assert_eq!(places.get(file), None);
        for i in 0..KEPT + 5 {
            places.set(Path::new(&format!("/f/{i}")), Some(1.0));
        }
        assert_eq!(places.load().files.len(), KEPT);
        assert_eq!(places.get(Path::new("/f/0")), None, "the oldest go");
        let _ = std::fs::remove_dir_all(dir);
    }
}
