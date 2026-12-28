//! Who may answer: polkit sends identities — users (`unix-user`, by uid)
//! and groups (`unix-group`, by gid: the `sudo` group of Debian's admin
//! rule) — and the agent turns them into login names, by the system's name
//! service: a domain's people and groups too.

use std::collections::HashMap;

use gtk::glib;

/// A login name and its full name, if the account has one.
#[derive(Debug, Clone, PartialEq)]
pub struct User {
    pub name: String,
    pub real_name: Option<String>,
}

/// Where names come from: the system's name service, or a test's.
struct Names<'a> {
    by_uid: &'a dyn Fn(u32) -> Option<orbit_login::User>,
    by_name: &'a dyn Fn(&str) -> Option<orbit_login::User>,
    members: &'a dyn Fn(u32) -> Vec<String>,
    /// The people whose own group this is.
    of_group: &'a dyn Fn(u32) -> Vec<String>,
}

/// The users behind `identities`, the one running the agent first if it is
/// among them (the usual case: an admin asked for their own password),
/// then in polkit's order, each once.
pub fn users(identities: &[(String, HashMap<String, glib::Variant>)]) -> Vec<User> {
    let me = glib::user_name().to_string_lossy().into_owned();
    let names = Names {
        by_uid: &orbit_login::account_by_uid,
        by_name: &orbit_login::account,
        members: &orbit_login::members,
        of_group: &|gid| {
            let people = orbit_login::users().into_iter();
            people.filter(|u| u.gid == gid).map(|u| u.name).collect()
        },
    };
    resolve(identities, &names, &me)
}

fn resolve(identities: &[(String, HashMap<String, glib::Variant>)], names: &Names, me: &str) -> Vec<User> {
    let mut found: Vec<String> = Vec::new();
    for (kind, details) in identities {
        let id = |key: &str| details.get(key).and_then(|v| v.get::<u32>());
        match kind.as_str() {
            "unix-user" => found.extend(id("uid").and_then(names.by_uid).map(|u| u.name)),
            "unix-group" => {
                if let Some(gid) = id("gid") {
                    found.extend((names.members)(gid));
                    found.extend((names.of_group)(gid));
                }
            }
            other => log::warn!("identity of an unknown kind: {other}"),
        }
    }
    let mut seen: Vec<String> = Vec::new();
    for name in found {
        if !seen.contains(&name) {
            seen.push(name);
        }
    }
    if let Some(i) = seen.iter().position(|n| n == me) {
        let mine = seen.remove(i);
        seen.insert(0, mine);
    }
    seen.into_iter()
        .map(|name| User {
            real_name: (names.by_name)(&name).and_then(|u| u.real_name),
            name,
        })
        .collect()
}

#[cfg(test)]
mod tests {
    use super::*;
    use gtk::prelude::ToVariant;

    fn resolve_here(ids: &[(String, HashMap<String, glib::Variant>)]) -> Vec<User> {
        let person = |name: &str, uid: u32, real: Option<&str>| orbit_login::User {
            name: name.into(),
            uid,
            gid: uid,
            real_name: real.map(str::to_owned),
            home: "/".into(),
            shell: "/bin/bash".into(),
        };
        let all = [
            person("root", 0, None),
            person("juliano", 1000, Some("Juliano")),
            person("ana", 1001, None),
        ];
        let names = Names {
            by_uid: &|uid| all.iter().find(|u| u.uid == uid).cloned(),
            by_name: &|name| all.iter().find(|u| u.name == name).cloned(),
            members: &|gid| {
                if gid == 27 {
                    vec!["ana".into(), "juliano".into()]
                } else {
                    Vec::new()
                }
            },
            of_group: &|gid| all.iter().filter(|u| u.gid == gid).map(|u| u.name.clone()).collect(),
        };
        resolve(ids, &names, "juliano")
    }

    fn identity(kind: &str, key: &str, id: u32) -> (String, HashMap<String, glib::Variant>) {
        (kind.into(), HashMap::from([(key.to_owned(), id.to_variant())]))
    }

    #[test]
    fn the_sudo_group_gives_its_members_me_first() {
        let users = resolve_here(&[identity("unix-group", "gid", 27)]);
        let names: Vec<&str> = users.iter().map(|u| u.name.as_str()).collect();
        assert_eq!(names, ["juliano", "ana"]);
        assert_eq!(users[0].real_name.as_deref(), Some("Juliano"));
        assert_eq!(users[1].real_name, None);
    }

    #[test]
    fn a_user_by_uid_and_no_repeats() {
        let ids = [identity("unix-user", "uid", 0), identity("unix-group", "gid", 0)];
        let users = resolve_here(&ids);
        assert_eq!(users.iter().map(|u| u.name.as_str()).collect::<Vec<_>>(), ["root"]);
    }
}
