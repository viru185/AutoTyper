//! Built-in keyboard layouts for the *receiving* machine.
//!
//! In key-press mode a key press only says "the key in this position"; the machine that
//! receives it decides which character that is. When a UK laptop types into a server with a
//! US or Indian layout, keys chosen for the UK layout come out as other characters
//! (`@` ↔ `"`, `#` → `\`, ...). These tables pick keys for the server's layout instead.
//!
//! Scan codes are PC "set 1" codes, the ones Windows, RDP and VMs use. Characters a table
//! does not have are sent as Unicode.

use super::plan::Layout;
use crate::job::ServerLayout;

/// One layout: `(scan code, character, character with Shift)` plus AltGr characters.
pub struct StaticLayout {
    keys: &'static [(u8, char, char)],
    altgr: &'static [(u8, char)],
}

/// Keys that are the same on the US and UK layouts.
const COMMON: &[(u8, char, char)] = &[
    (0x02, '1', '!'),
    (0x05, '4', '$'),
    (0x06, '5', '%'),
    (0x07, '6', '^'),
    (0x08, '7', '&'),
    (0x09, '8', '*'),
    (0x0A, '9', '('),
    (0x0B, '0', ')'),
    (0x0C, '-', '_'),
    (0x0D, '=', '+'),
    (0x10, 'q', 'Q'),
    (0x11, 'w', 'W'),
    (0x12, 'e', 'E'),
    (0x13, 'r', 'R'),
    (0x14, 't', 'T'),
    (0x15, 'y', 'Y'),
    (0x16, 'u', 'U'),
    (0x17, 'i', 'I'),
    (0x18, 'o', 'O'),
    (0x19, 'p', 'P'),
    (0x1A, '[', '{'),
    (0x1B, ']', '}'),
    (0x1E, 'a', 'A'),
    (0x1F, 's', 'S'),
    (0x20, 'd', 'D'),
    (0x21, 'f', 'F'),
    (0x22, 'g', 'G'),
    (0x23, 'h', 'H'),
    (0x24, 'j', 'J'),
    (0x25, 'k', 'K'),
    (0x26, 'l', 'L'),
    (0x27, ';', ':'),
    (0x2C, 'z', 'Z'),
    (0x2D, 'x', 'X'),
    (0x2E, 'c', 'C'),
    (0x2F, 'v', 'V'),
    (0x30, 'b', 'B'),
    (0x31, 'n', 'N'),
    (0x32, 'm', 'M'),
    (0x33, ',', '<'),
    (0x34, '.', '>'),
    (0x35, '/', '?'),
    (0x39, ' ', ' '),
];

/// US English. "English (India)" has the same letters, digits and symbols.
const US: &[(u8, char, char)] = &[
    (0x03, '2', '@'),
    (0x04, '3', '#'),
    (0x28, '\'', '"'),
    (0x29, '`', '~'),
    (0x2B, '\\', '|'),
];

/// United Kingdom: `"` and `@` swap places, `#` and `~` get their own key next to Enter,
/// and `\` / `|` sit left of Z.
const UK: &[(u8, char, char)] = &[
    (0x03, '2', '"'),
    (0x04, '3', '£'),
    (0x28, '\'', '@'),
    (0x29, '`', '¬'),
    (0x2B, '#', '~'),
    (0x56, '\\', '|'),
];

const UK_ALTGR: &[(u8, char)] = &[
    (0x05, '€'),
    (0x29, '¦'),
    (0x1E, 'á'),
    (0x12, 'é'),
    (0x17, 'í'),
    (0x18, 'ó'),
    (0x16, 'ú'),
];

static US_LAYOUT: StaticLayout = StaticLayout {
    keys: US,
    altgr: &[],
};

static UK_LAYOUT: StaticLayout = StaticLayout {
    keys: UK,
    altgr: UK_ALTGR,
};

impl StaticLayout {
    /// The built-in table for a server layout; `None` for [`ServerLayout::Local`].
    pub fn for_server(layout: ServerLayout) -> Option<&'static StaticLayout> {
        match layout {
            ServerLayout::Local => None,
            ServerLayout::Us => Some(&US_LAYOUT),
            ServerLayout::Uk => Some(&UK_LAYOUT),
        }
    }

    /// Every key of the layout: `(scan, character, shift, altgr)`.
    pub fn strokes(&self) -> impl Iterator<Item = (u8, char, bool, bool)> + '_ {
        let rows = self.keys.iter().chain(COMMON);
        let plain = rows.clone().map(|&(scan, c, _)| (scan, c, false, false));
        let shifted = rows
            .filter(|&&(_, c, s)| c != s)
            .map(|&(scan, _, s)| (scan, s, true, false));
        let altgr = self.altgr.iter().map(|&(scan, c)| (scan, c, false, true));
        plain.chain(shifted).chain(altgr)
    }
}

/// The [`Layout`] queries over a static table. Virtual keys are not needed here, so the
/// scan code doubles as the "virtual key".
impl Layout for StaticLayout {
    fn vk_for(&self, c: char) -> Option<(u8, u8)> {
        self.strokes()
            .find(|&(_, ch, ..)| ch == c)
            .map(|(scan, _, shift, altgr)| (scan, u8::from(shift) | if altgr { 6 } else { 0 }))
    }

    fn scan_for(&self, vk: u8) -> u16 {
        u16::from(vk)
    }

    fn char_for(&self, vk: u8, _scan: u16, shift: bool, altgr: bool) -> Option<char> {
        self.strokes()
            .find(|&(scan, _, s, a)| scan == vk && s == shift && a == altgr)
            .map(|(_, c, ..)| c)
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::{
        job::Mode,
        text::Token,
        typing::plan::{KeyPress, Stroke, plan, unicode},
    };

    fn key(scan: u16, shift: bool, altgr: bool) -> Stroke {
        Stroke::Key(KeyPress {
            scan,
            extended: false,
            shift,
            altgr,
        })
    }

    fn typed(layout: ServerLayout, c: char) -> Stroke {
        plan(
            Token::Char(c),
            Mode::Scancode,
            StaticLayout::for_server(layout).unwrap(),
        )
    }

    #[test]
    fn every_printable_ascii_character_has_a_key() {
        for layout in [ServerLayout::Us, ServerLayout::Uk] {
            let table = StaticLayout::for_server(layout).unwrap();
            for c in ' '..='~' {
                assert!(table.vk_for(c).is_some(), "{c:?} missing on {layout:?}");
            }
        }
    }

    #[test]
    fn each_key_types_one_character() {
        for layout in [ServerLayout::Us, ServerLayout::Uk] {
            let table = StaticLayout::for_server(layout).unwrap();
            let strokes: Vec<_> = table.strokes().collect();
            for (i, a) in strokes.iter().enumerate() {
                for b in &strokes[i + 1..] {
                    let same_key = (a.0, a.2, a.3) == (b.0, b.2, b.3);
                    assert!(!same_key || a.1 == b.1, "{a:?} vs {b:?} on {layout:?}");
                }
            }
        }
    }

    #[test]
    fn the_keys_that_differ_between_uk_and_us() {
        use ServerLayout::{Uk, Us};
        // @ and "
        assert_eq!(typed(Us, '@'), key(0x03, true, false));
        assert_eq!(typed(Uk, '@'), key(0x28, true, false));
        assert_eq!(typed(Us, '"'), key(0x28, true, false));
        assert_eq!(typed(Uk, '"'), key(0x03, true, false));
        // # ~ \ |
        assert_eq!(typed(Us, '#'), key(0x04, true, false));
        assert_eq!(typed(Uk, '#'), key(0x2B, false, false));
        assert_eq!(typed(Us, '~'), key(0x29, true, false));
        assert_eq!(typed(Uk, '~'), key(0x2B, true, false));
        assert_eq!(typed(Us, '\\'), key(0x2B, false, false));
        assert_eq!(typed(Uk, '\\'), key(0x56, false, false));
        assert_eq!(typed(Us, '|'), key(0x2B, true, false));
        assert_eq!(typed(Uk, '|'), key(0x56, true, false));
        // the rest is shared
        assert_eq!(typed(Us, 'A'), key(0x1E, true, false));
        assert_eq!(typed(Uk, 'A'), key(0x1E, true, false));
    }

    #[test]
    fn characters_missing_from_the_server_layout_are_sent_as_unicode() {
        assert_eq!(typed(ServerLayout::Us, '£'), unicode('£'));
        assert_eq!(typed(ServerLayout::Us, '€'), unicode('€'));
        assert_eq!(typed(ServerLayout::Uk, '€'), key(0x05, false, true));
        assert_eq!(typed(ServerLayout::Uk, 'ß'), unicode('ß'));
    }
}
