//! Keys by name, and characters, as the evdev codes the virtual keyboard
//! sends. The core reads those codes with the seat's own keymap, so a
//! character is typed with the key (and the Shift or AltGr) that makes it
//! in that keymap and its active layout: `'` on US International is AltGr+'
//! (the key alone is a dead key), `ç` on the Brazilian layout has a key of
//! its own.

use xkbcommon::xkb;

pub const SHIFT: u32 = 42;
pub const CTRL: u32 = 29;
pub const ALT: u32 = 56;
pub const SUPER: u32 = 125;
pub const ALTGR: u32 = 100;
pub const RETURN: u32 = 28;
pub const TAB: u32 = 15;

/// A key pressed with the modifiers it needs: modifiers down in order, the
/// key down and up, the modifiers up in reverse.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Stroke {
    pub mods: Vec<u32>,
    pub key: u32,
}

/// A key's evdev code by name: X's names and the common short ones, case
/// ignored (`Return`, `esc`, `PageDown`, `F5`, `XF86AudioPlay`).
pub fn named(name: &str) -> Option<u32> {
    let lower = name.to_ascii_lowercase();
    if let Some(n) = lower.strip_prefix('f').and_then(|n| n.parse::<u32>().ok()) {
        return match n {
            1..=10 => Some(58 + n),
            11 => Some(87),
            12 => Some(88),
            13..=24 => Some(183 + n - 13),
            _ => None,
        };
    }
    Some(match lower.as_str() {
        "return" | "enter" | "kp_enter" => RETURN,
        "escape" | "esc" => 1,
        "tab" => TAB,
        "backspace" => 14,
        "delete" | "del" => 111,
        "insert" | "ins" => 110,
        "home" => 102,
        "end" => 107,
        "pageup" | "page_up" | "prior" => 104,
        "pagedown" | "page_down" | "next" => 109,
        "up" => 103,
        "down" => 108,
        "left" => 105,
        "right" => 106,
        "space" => 57,
        "minus" => 12,
        "equal" => 13,
        "print" | "printscreen" => 99,
        "menu" | "contextmenu" => 127,
        "capslock" | "caps_lock" => 58,
        "pause" => 119,
        "ctrl" | "control" | "control_l" | "ctrl_l" => CTRL,
        "control_r" | "ctrl_r" => 97,
        "shift" | "shift_l" => SHIFT,
        "shift_r" => 54,
        "alt" | "alt_l" => ALT,
        "altgr" | "alt_r" | "iso_level3_shift" => ALTGR,
        "super" | "super_l" | "mod" | "meta" | "win" | "logo" => SUPER,
        "super_r" => 126,
        "xf86audioraisevolume" | "volumeup" => 115,
        "xf86audiolowervolume" | "volumedown" => 114,
        "xf86audiomute" | "mute" => 113,
        "xf86audioplay" | "play" => 164,
        "xf86audionext" => 163,
        "xf86audioprev" => 165,
        "xf86monbrightnessup" => 225,
        "xf86monbrightnessdown" => 224,
        _ => return None,
    })
}

/// Whether `code` is a modifier key.
pub fn is_modifier(code: u32) -> bool {
    matches!(code, SHIFT | 54 | CTRL | 97 | ALT | ALTGR | SUPER | 126)
}

/// The seat's keymap and its active layout.
pub struct Keymap {
    keymap: xkb::Keymap,
    /// The active layout (`xkb_active_layout_index`), for the keys that
    /// differ between layouts.
    pub layout: u32,
}

impl Keymap {
    /// A keymap by its names, as `/etc/default/keyboard` gives them.
    #[cfg(test)]
    pub fn from_names(layout: &str, variant: &str) -> Option<Self> {
        let context = xkb::Context::new(xkb::CONTEXT_NO_FLAGS);
        let keymap =
            xkb::Keymap::new_from_names(&context, "evdev", "pc105", layout, variant, None, xkb::KEYMAP_COMPILE_NO_FLAGS)?;
        Some(Self { keymap, layout: 0 })
    }

    /// The keymap a wl_keyboard handed over.
    pub fn from_fd(fd: std::os::fd::OwnedFd, size: usize) -> anyhow::Result<Self> {
        let context = xkb::Context::new(xkb::CONTEXT_NO_FLAGS);
        // SAFETY: the compositor's keymap fd, of that size, mapped private
        // and read only.
        let keymap = unsafe {
            xkb::Keymap::new_from_fd(&context, fd, size, xkb::KEYMAP_FORMAT_TEXT_V1, xkb::KEYMAP_COMPILE_NO_FLAGS)
        }?
        .ok_or_else(|| anyhow::anyhow!("the seat's keymap does not compile"))?;
        Ok(Self { keymap, layout: 0 })
    }

    /// How to type `c`: its key and the modifiers it needs, if the keymap
    /// has it on a key at all (no dead keys, no keypad).
    pub fn char_stroke(&self, c: char) -> Option<Stroke> {
        match c {
            '\n' | '\r' => return Some(Stroke { mods: Vec::new(), key: RETURN }),
            '\t' => return Some(Stroke { mods: Vec::new(), key: TAB }),
            _ => {}
        }
        let wanted = xkb::utf32_to_keysym(c as u32);
        if wanted.raw() == 0 {
            return None;
        }
        self.keysym_stroke(wanted)
    }

    fn keysym_stroke(&self, wanted: xkb::Keysym) -> Option<Stroke> {
        let km = &self.keymap;
        let index = |name: &str| match km.mod_get_index(name) {
            xkb::MOD_INVALID => 0,
            i => 1u32 << i,
        };
        let shift = index(xkb::MOD_NAME_SHIFT);
        let level3 = index("Mod5") | index("LevelThree");
        let level3_key = self.level3_key();
        let mut best: Option<(u32, Stroke)> = None;
        for raw in km.min_keycode().raw()..=km.max_keycode().raw() {
            let key = xkb::Keycode::new(raw);
            let Some(evdev) = raw.checked_sub(8) else { continue };
            let layouts = km.num_layouts_for_key(key);
            if layouts == 0 {
                continue;
            }
            let layout = self.layout % layouts;
            for level in 0..km.num_levels_for_key(key, layout) {
                if km.key_get_syms_by_level(key, layout, level) != [wanted] {
                    continue;
                }
                let mut masks = [0u32; 8];
                let n = km.key_get_mods_for_level(key, layout, level, &mut masks);
                for &mask in &masks[..n.min(masks.len())] {
                    if mask & !(shift | level3) != 0 {
                        continue;
                    }
                    let mut mods = Vec::new();
                    if mask & shift != 0 {
                        mods.push(SHIFT);
                    }
                    if mask & level3 != 0 {
                        match level3_key {
                            Some(k) => mods.push(k),
                            None => continue,
                        }
                    }
                    // Fewer modifiers first; the keypad last.
                    let score = mods.len() as u32 * 2 + u32::from(keypad(evdev));
                    if best.as_ref().is_none_or(|(s, _)| score < *s) {
                        best = Some((score, Stroke { mods, key: evdev }));
                    }
                }
            }
        }
        best.map(|(_, stroke)| stroke)
    }

    /// The key that gives the third level (AltGr), as evdev's code: the
    /// right Alt when it does (the keymaps also put it on <LVL3>, a key no
    /// keyboard has).
    fn level3_key(&self) -> Option<u32> {
        let km = &self.keymap;
        let want = xkb::Keysym::ISO_Level3_Shift;
        let keys: Vec<u32> = (km.min_keycode().raw()..=km.max_keycode().raw())
            .filter(|&raw| {
                let key = xkb::Keycode::new(raw);
                let layouts = km.num_layouts_for_key(key);
                layouts > 0 && km.key_get_syms_by_level(key, self.layout % layouts, 0) == [want]
            })
            .filter_map(|raw| raw.checked_sub(8))
            .collect();
        keys.iter().copied().find(|&k| k == ALTGR).or(keys.first().copied())
    }

    /// One combination, `ctrl+shift+t`, `super+1`, `Return`, `ctrl+plus`:
    /// modifiers by name, then a key by name or a character of the keymap
    /// (with whatever Shift it needs).
    pub fn combo(&self, text: &str) -> Result<Stroke, String> {
        let parts: Vec<&str> = text.split('+').collect();
        // "ctrl++" and "+" are the plus key.
        let (mods, key) = match parts.as_slice() {
            [.., "", ""] => (&parts[..parts.len() - 2], "+"),
            [rest @ .., key] => (rest, *key),
            [] => return Err("no key".into()),
        };
        let mut stroke = Stroke { mods: Vec::new(), key: 0 };
        for m in mods {
            let code = named(m).filter(|c| is_modifier(*c)).ok_or_else(|| format!("not a modifier: {m}"))?;
            stroke.mods.push(code);
        }
        if let Some(code) = named(key) {
            stroke.key = code;
            return Ok(stroke);
        }
        let mut chars = key.chars();
        let c = match (chars.next(), chars.next()) {
            (Some(c), None) => Some(c),
            _ => match key.to_ascii_lowercase().as_str() {
                "plus" => Some('+'),
                "comma" => Some(','),
                "period" | "dot" => Some('.'),
                "slash" => Some('/'),
                "backslash" => Some('\\'),
                "semicolon" => Some(';'),
                "apostrophe" | "quote" => Some('\''),
                "grave" | "backtick" => Some('`'),
                "bracketleft" => Some('['),
                "bracketright" => Some(']'),
                _ => None,
            },
        };
        let c = c.ok_or_else(|| format!("not a key: {key}"))?;
        // Letters by their key, whatever case was written: ctrl+C is ctrl+c.
        let lower = c.to_lowercase().next().unwrap_or(c);
        let found = self
            .char_stroke(lower)
            .filter(|s| s.mods.is_empty())
            .or_else(|| self.char_stroke(c))
            .ok_or_else(|| format!("the keyboard layout has no key for {c:?}"))?;
        for m in found.mods {
            if !stroke.mods.contains(&m) {
                stroke.mods.push(m);
            }
        }
        stroke.key = found.key;
        Ok(stroke)
    }
}

fn keypad(evdev: u32) -> bool {
    matches!(evdev, 55 | 71..=83 | 96 | 98 | 117 | 121)
}

#[cfg(test)]
mod tests {
    use super::*;

    fn stroke(mods: &[u32], key: u32) -> Option<Stroke> {
        Some(Stroke { mods: mods.to_vec(), key })
    }

    #[test]
    fn us() {
        let us = Keymap::from_names("us", "").expect("xkeyboard-config");
        assert_eq!(us.char_stroke('a'), stroke(&[], 30));
        assert_eq!(us.char_stroke('A'), stroke(&[SHIFT], 30));
        assert_eq!(us.char_stroke('\''), stroke(&[], 40));
        assert_eq!(us.char_stroke('"'), stroke(&[SHIFT], 40));
        assert_eq!(us.char_stroke('1'), stroke(&[], 2));
        assert_eq!(us.char_stroke('\n'), stroke(&[], RETURN));
        assert_eq!(us.char_stroke('ç'), None);
        assert_eq!(us.char_stroke('😀'), None);
    }

    #[test]
    fn us_international_without_dead_keys() {
        let intl = Keymap::from_names("us", "alt-intl").expect("xkeyboard-config");
        // The apostrophe key alone is dead_acute: the apostrophe is AltGr's.
        assert_eq!(intl.char_stroke('\''), stroke(&[ALTGR], 40));
        assert_eq!(intl.char_stroke('"'), stroke(&[SHIFT, ALTGR], 40));
        assert_eq!(intl.char_stroke('a'), stroke(&[], 30));
    }

    #[test]
    fn brazilian() {
        let br = Keymap::from_names("br", "").expect("xkeyboard-config");
        assert_eq!(br.char_stroke('ç'), stroke(&[], 39));
        assert_eq!(br.char_stroke('Ç'), stroke(&[SHIFT], 39));
    }

    #[test]
    fn two_layouts_follow_the_active_one() {
        let mut both = Keymap::from_names("us,br", "").expect("xkeyboard-config");
        assert_eq!(both.char_stroke(';'), stroke(&[], 39));
        both.layout = 1;
        assert_eq!(both.char_stroke('ç'), stroke(&[], 39));
    }

    #[test]
    fn combinations() {
        let us = Keymap::from_names("us", "").expect("xkeyboard-config");
        assert_eq!(us.combo("ctrl+c"), Ok(Stroke { mods: vec![CTRL], key: 46 }));
        assert_eq!(us.combo("ctrl+C"), Ok(Stroke { mods: vec![CTRL], key: 46 }));
        assert_eq!(us.combo("ctrl+shift+t"), Ok(Stroke { mods: vec![CTRL, SHIFT], key: 20 }));
        assert_eq!(us.combo("Return"), Ok(Stroke { mods: vec![], key: RETURN }));
        assert_eq!(us.combo("super+1"), Ok(Stroke { mods: vec![SUPER], key: 2 }));
        assert_eq!(us.combo("alt+F4"), Ok(Stroke { mods: vec![ALT], key: 62 }));
        assert_eq!(us.combo("ctrl+plus"), Ok(Stroke { mods: vec![CTRL, SHIFT], key: 13 }));
        assert_eq!(us.combo("ctrl++"), Ok(Stroke { mods: vec![CTRL, SHIFT], key: 13 }));
        assert!(us.combo("hyper+x").is_err());
        assert!(us.combo("ctrl+nothing").is_err());
    }
}
