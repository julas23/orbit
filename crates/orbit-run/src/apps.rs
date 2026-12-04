//! The installed applications (their desktop files, as GIO lists them),
//! fuzzy matched against the word typed (docs/pending.md, Orbit-Run ★).
//!
//! A match is the word's letters in order in the app's name (or its
//! executable, its generic name, its keywords), scored: the name starting
//! with the word first, then the word at the start of the name's words,
//! then letters next to each other, a short name over a long one. Case
//! and accents do not count ("calc" finds "Calculadora", "reg" finds
//! "Região").

use gtk::{gio, prelude::*};

/// One application, as shown and launched.
pub struct App {
    pub info: gio::AppInfo,
    pub name: String,
    pub detail: String,
    /// What is matched, folded (`fold`): the name first.
    pub haystacks: Vec<String>,
}

/// Every application that asks to be shown, by name.
pub fn all() -> Vec<App> {
    let mut apps: Vec<App> = gio::AppInfo::all()
        .into_iter()
        .filter(|info| info.should_show())
        .map(|info| {
            let name = info.display_name().to_string();
            let mut haystacks = vec![fold(&name)];
            let mut detail = info.description().map(|d| d.to_string()).unwrap_or_default();
            if let Some(desktop) = info.downcast_ref::<gio_unix::DesktopAppInfo>() {
                if let Some(generic) = desktop.generic_name() {
                    haystacks.push(fold(&generic));
                    if detail.is_empty() {
                        detail = generic.to_string();
                    }
                }
                haystacks.extend(desktop.keywords().iter().map(|k| fold(k)));
            }
            let exe = info.executable();
            if let Some(exe) = exe.file_name() {
                haystacks.push(fold(&exe.to_string_lossy()));
            }
            App {
                info,
                name,
                detail,
                haystacks,
            }
        })
        .collect();
    apps.sort_by_key(|a| fold(&a.name));
    apps.dedup_by(|a, b| a.name == b.name && a.info.executable() == b.info.executable());
    apps
}

/// The best `most` apps for `typed`, best first, as indices into `apps`.
pub fn matching(apps: &[App], typed: &str, most: usize) -> Vec<usize> {
    let typed = fold(typed.trim());
    if typed.is_empty() {
        return Vec::new();
    }
    let mut scored: Vec<(i32, usize)> = apps
        .iter()
        .enumerate()
        .filter_map(|(i, app)| {
            // The name counts fully; the other words (keywords, the
            // executable) less than a word of the name.
            let best = app
                .haystacks
                .iter()
                .enumerate()
                .filter_map(|(i, hay)| score(hay, &typed).map(|s| if i == 0 { s } else { s - 40 }))
                .max()?;
            Some((best, i))
        })
        .collect();
    scored.sort_by(|a, b| b.0.cmp(&a.0).then_with(|| apps[a.1].name.len().cmp(&apps[b.1].name.len())));
    scored.into_iter().take(most).map(|(_, i)| i).collect()
}

/// How well `needle` matches `hay` (both folded), or `None`.
pub fn score(hay: &str, needle: &str) -> Option<i32> {
    if hay.starts_with(needle) {
        return Some(100 - hay.chars().count().min(40) as i32);
    }
    // The word at the start of one of the name's words.
    if hay
        .split(|c: char| !c.is_alphanumeric())
        .any(|word| word.starts_with(needle))
    {
        return Some(70 - hay.chars().count().min(40) as i32);
    }
    // In order, scattered: each letter next to the one before counts more.
    let hay: Vec<char> = hay.chars().collect();
    let mut at = 0;
    let mut points = 0;
    let mut last: Option<usize> = None;
    for c in needle.chars() {
        let found = hay[at..].iter().position(|&h| h == c)? + at;
        points += match last {
            Some(l) if found == l + 1 => 5,
            _ if found == 0 || !hay[found - 1].is_alphanumeric() => 3,
            _ => 1,
        };
        last = Some(found);
        at = found + 1;
    }
    // Letters strewn one by one about a long name are no match.
    if points < 2 * needle.chars().count() as i32 {
        return None;
    }
    Some(points * 2 - hay.len().min(40) as i32 / 4)
}

/// Lower case, the accents taken off (Portuguese and the like).
pub fn fold(text: &str) -> String {
    text.chars()
        .flat_map(char::to_lowercase)
        .map(|c| match c {
            'á' | 'à' | 'â' | 'ã' | 'ä' => 'a',
            'é' | 'è' | 'ê' | 'ë' => 'e',
            'í' | 'ì' | 'î' | 'ï' => 'i',
            'ó' | 'ò' | 'ô' | 'õ' | 'ö' => 'o',
            'ú' | 'ù' | 'û' | 'ü' => 'u',
            'ç' => 'c',
            'ñ' => 'n',
            c => c,
        })
        .collect()
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn folded() {
        assert_eq!(fold("Região Çé"), "regiao ce");
    }

    #[test]
    fn scores_in_order() {
        let prefix = score("calculadora", "calc").unwrap();
        let word = score("orbit calc", "calc").unwrap();
        let scattered = score("system monitor", "smon").unwrap();
        assert!(prefix > word && word > scattered, "{prefix} {word} {scattered}");
        assert!(score("firefox", "fx").is_some());
        assert!(score("firefox", "xf").is_none());
        assert!(score("terminal", "trm").unwrap() < score("terminal", "term").unwrap());
        assert!(score("sweet home 3d", "regiao").is_none());
    }
}

#[cfg(test)]
mod live {
    /// `cargo test -p orbit-run live_matches -- --ignored --nocapture`:
    /// what a few words find among the apps installed here.
    #[test]
    #[ignore]
    fn live_matches() {
        let apps = super::all();
        println!("{} apps", apps.len());
        for word in ["calc", "term", "regiao", "fire", "sett", "blink", "vid"] {
            let found: Vec<&str> = super::matching(&apps, word, 6).iter().map(|&i| apps[i].name.as_str()).collect();
            println!("{word:8} {found:?}");
        }
    }
}
