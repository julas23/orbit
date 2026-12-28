//! People and groups by the system's name service (nsswitch.conf), which
//! knows a domain's (SSSD) besides those of `/etc/passwd`.

use std::ffi::{CStr, CString, c_char};

use crate::User;

/// Runs one of the `get…_r` calls with a buffer that grows to what it asks.
fn lookup<T: Copy, R>(
    call: impl Fn(*mut T, *mut c_char, usize, *mut *mut T) -> i32,
    read: impl Fn(&T) -> Option<R>,
) -> Option<R> {
    let mut size = 4096;
    while size <= 4 << 20 {
        let mut buffer = vec![0 as c_char; size];
        let mut entry = std::mem::MaybeUninit::<T>::uninit();
        let mut found: *mut T = std::ptr::null_mut();
        match call(entry.as_mut_ptr(), buffer.as_mut_ptr(), size, &mut found) {
            // Safety: found, it points at `entry`, whose strings are in
            // `buffer`, alive until `read` is done with them.
            0 if !found.is_null() => return read(unsafe { &*found }),
            libc::ERANGE => size *= 4,
            _ => return None,
        }
    }
    None
}

fn text(s: *const c_char) -> String {
    if s.is_null() {
        return String::new();
    }
    // Safety: a string of the entry being read.
    unsafe { CStr::from_ptr(s) }.to_string_lossy().into_owned()
}

fn person(entry: &libc::passwd) -> Option<User> {
    let name = text(entry.pw_name);
    let gecos = text(entry.pw_gecos);
    let real = gecos.split(',').next().unwrap_or_default().trim();
    Some(User {
        uid: entry.pw_uid,
        gid: entry.pw_gid,
        real_name: (!real.is_empty() && real != name).then(|| real.to_owned()),
        home: text(entry.pw_dir).into(),
        shell: text(entry.pw_shell),
        name,
    })
}

pub fn by_name(name: &str) -> Option<User> {
    let name = CString::new(name).ok()?;
    // Safety: every pointer is alive for the call.
    lookup(
        |entry, buffer, size, found| unsafe { libc::getpwnam_r(name.as_ptr(), entry, buffer, size, found) },
        person,
    )
}

pub fn by_uid(uid: u32) -> Option<User> {
    // Safety: as above.
    lookup(
        |entry, buffer, size, found| unsafe { libc::getpwuid_r(uid, entry, buffer, size, found) },
        person,
    )
}

/// The members a group lists, by name.
pub fn members(gid: u32) -> Vec<String> {
    // Safety: as above; `gr_mem` is an array of strings ending in null.
    lookup(
        |entry, buffer, size, found| unsafe { libc::getgrgid_r(gid, entry, buffer, size, found) },
        |group: &libc::group| {
            let mut names = Vec::new();
            let mut at = group.gr_mem;
            while !at.is_null() && !unsafe { *at }.is_null() {
                names.push(text(unsafe { *at }));
                at = unsafe { at.add(1) };
            }
            Some(names)
        },
    )
    .unwrap_or_default()
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn root_is_known_and_a_stranger_is_not() {
        assert_eq!(by_name("root").map(|u| u.uid), Some(0));
        assert_eq!(by_uid(0).map(|u| u.name).as_deref(), Some("root"));
        assert!(by_name("no-such-person-here").is_none());
        assert!(by_name("a\0b").is_none());
    }
}
