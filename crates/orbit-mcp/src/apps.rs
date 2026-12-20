//! The installed applications, by their desktop files, found by a name as
//! a person says it ("calculadora", "files", "firefox"), and the command
//! that opens one, which orbit-core runs (`exec`), so the program is the
//! session's and not the agent's.

use std::{collections::HashMap, path::PathBuf};

pub struct App {
    /// `org.gnome.Nautilus` for `org.gnome.Nautilus.desktop`.
    pub id: String,
    pub name: String,
    generic: String,
    keywords: Vec<String>,
    exec: String,
    pub path: PathBuf,
}

/// The applications a menu shows, the user's own first (the same id in
/// two places: the first found wins, as the XDG spec has it).
pub fn all() -> Vec<App> {
    let mut dirs: Vec<PathBuf> = Vec::new();
    let home = std::env::var_os("HOME").map(PathBuf::from).unwrap_or_default();
    dirs.push(
        std::env::var_os("XDG_DATA_HOME")
            .map(PathBuf::from)
            .unwrap_or_else(|| home.join(".local/share")),
    );
    let system = std::env::var("XDG_DATA_DIRS").unwrap_or_else(|_| "/usr/local/share:/usr/share".into());
    dirs.extend(system.split(':').filter(|d| !d.is_empty()).map(PathBuf::from));
    let mut seen: HashMap<String, ()> = HashMap::new();
    let mut apps = Vec::new();
    for dir in dirs {
        let base = dir.join("applications");
        let mut stack = vec![base.clone()];
        while let Some(at) = stack.pop() {
            let Ok(entries) = std::fs::read_dir(&at) else { continue };
            for entry in entries.flatten() {
                let path = entry.path();
                if path.is_dir() {
                    stack.push(path);
                    continue;
                }
                if path.extension().is_none_or(|e| e != "desktop") {
                    continue;
                }
                let Ok(rel) = path.strip_prefix(&base) else { continue };
                let id = rel.with_extension("").to_string_lossy().replace('/', "-");
                if seen.insert(id.clone(), ()).is_some() {
                    continue;
                }
                if let Some(app) = std::fs::read_to_string(&path).ok().and_then(|text| parse(&id, &text, path.clone())) {
                    apps.push(app);
                }
            }
        }
    }
    apps
}

fn parse(id: &str, text: &str, path: PathBuf) -> Option<App> {
    let lang = std::env::var("LC_ALL")
        .or_else(|_| std::env::var("LC_MESSAGES"))
        .or_else(|_| std::env::var("LANG"))
        .unwrap_or_default();
    let lang = lang.split(['.', '@']).next().unwrap_or_default().to_owned();
    let short = lang.split('_').next().unwrap_or_default().to_owned();
    let mut fields: HashMap<String, String> = HashMap::new();
    let mut in_entry = false;
    for line in text.lines() {
        let line = line.trim();
        if line.starts_with('[') {
            in_entry = line == "[Desktop Entry]";
            continue;
        }
        if !in_entry {
            continue;
        }
        if let Some((key, value)) = line.split_once('=') {
            fields.entry(key.trim().to_owned()).or_insert_with(|| value.trim().to_owned());
        }
    }
    let get = |key: &str| {
        fields
            .get(&format!("{key}[{lang}]"))
            .or_else(|| fields.get(&format!("{key}[{short}]")))
            .or_else(|| fields.get(key))
            .cloned()
            .unwrap_or_default()
    };
    let yes = |key: &str| fields.get(key).is_some_and(|v| v == "true");
    if fields.get("Type").is_some_and(|t| t != "Application") || yes("Hidden") || yes("NoDisplay") {
        return None;
    }
    let exec = fields.get("Exec")?.clone();
    Some(App {
        id: id.to_owned(),
        name: get("Name"),
        generic: get("GenericName"),
        keywords: get("Keywords").split(';').filter(|k| !k.is_empty()).map(str::to_owned).collect(),
        exec,
        path,
    })
}

/// Lower case, without accents: "Região" and "regiao" are the same word.
fn plain(text: &str) -> String {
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

/// How well `query` names `app`: 0 not at all.
fn score(app: &App, query: &str) -> u32 {
    let q = plain(query);
    let name = plain(&app.name);
    let id = plain(&app.id);
    let program = app.exec.split_whitespace().next().unwrap_or_default();
    let program = plain(program.rsplit('/').next().unwrap_or_default());
    if name == q || id == q || id.rsplit('.').next() == Some(&q) {
        100
    } else if program == q {
        90
    } else if name.starts_with(&q) {
        80
    } else if name.split([' ', '-']).any(|w| w.starts_with(&q)) {
        70
    } else if name.contains(&q) || id.contains(&q) {
        60
    } else if plain(&app.generic).contains(&q) || app.keywords.iter().any(|k| plain(k).starts_with(&q)) {
        40
    } else {
        0
    }
}

/// The application `query` names best, or the closest names if none does.
pub fn find(query: &str) -> Result<App, String> {
    let mut apps: Vec<(u32, App)> = all().into_iter().map(|a| (score(&a, query), a)).collect();
    apps.sort_by(|a, b| b.0.cmp(&a.0).then(a.1.name.len().cmp(&b.1.name.len())));
    match apps.into_iter().next() {
        Some((s, app)) if s > 0 => Ok(app),
        _ => Err(format!("no installed application is called {query:?}")),
    }
}

/// Single quotes for `sh -c`.
pub fn quote(text: &str) -> String {
    format!("'{}'", text.replace('\'', r"'\''"))
}

/// The command that opens `app` (with `target`, a file or an address, if
/// given): `gio launch`, which knows the desktop file's field codes and
/// terminal programs; else its Exec line without the field codes.
pub fn command(app: &App, target: Option<&str>) -> String {
    let target = target.map(quote).unwrap_or_default();
    if std::path::Path::new("/usr/bin/gio").exists() {
        return format!("gio launch {} {target}", quote(&app.path.to_string_lossy())).trim_end().to_owned();
    }
    let exec: Vec<&str> = app
        .exec
        .split_whitespace()
        .filter(|w| !(w.len() == 2 && w.starts_with('%')))
        .collect();
    format!("{} {target}", exec.join(" ")).trim_end().to_owned()
}

#[cfg(test)]
mod tests {
    use super::*;

    fn app(text: &str) -> App {
        parse("org.example.Files", text, PathBuf::from("/usr/share/applications/org.example.Files.desktop")).expect("an app")
    }

    #[test]
    fn desktop_files() {
        let a = app("[Desktop Entry]\nType=Application\nName=Files\nName[pt_BR]=Arquivos\nExec=files %U\nKeywords=folder;manager;\n[Desktop Action new]\nName=New window\nExec=files --new\n");
        assert_eq!(a.exec, "files %U");
        assert_eq!(a.keywords, vec!["folder", "manager"]);
        assert!(parse("x", "[Desktop Entry]\nName=X\nExec=x\nNoDisplay=true\n", PathBuf::new()).is_none());
    }

    #[test]
    fn names_as_people_say_them() {
        let a = app("[Desktop Entry]\nName=Região e idioma\nExec=/usr/bin/orbit-settings region\nKeywords=language;\n");
        assert_eq!(score(&a, "regiao"), 80);
        assert_eq!(score(&a, "idioma"), 70);
        assert_eq!(score(&a, "orbit-settings"), 90);
        assert_eq!(score(&a, "language"), 40);
        assert_eq!(score(&a, "browser"), 0);
    }

    #[test]
    fn quoting() {
        assert_eq!(quote("it's"), r"'it'\''s'");
    }
}
