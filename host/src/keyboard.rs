//! Tastatur des Tablets (Folio, Pogo-Pins, Bluetooth) als echte Windows-Tasten.
//!
//! Das Tablet schickt die Lage der Taste (Linux-Tastencode), nicht das Zeichen. Daraus wird
//! hier der Scancode einer PC-Tastatur: Welches Zeichen erscheint, entscheidet wie bei jeder
//! Tastatur das in Windows eingestellte Layout (AZERTY, QWERTZ, …), samt AltGr und Tottasten.
//!
//! Nachricht INPUT (Tablet → PC):
//!   Taste:  [3][gedrückt u8: 1/0][Linux-Tastencode u16]
//!           Gedrückthalten: „gedrückt“ kommt wiederholt

use std::collections::BTreeSet;
use windows_sys::Win32::UI::Input::KeyboardAndMouse::{
    SendInput, INPUT, INPUT_0, INPUT_KEYBOARD, KEYBDINPUT, KEYEVENTF_EXTENDEDKEY, KEYEVENTF_KEYUP,
    KEYEVENTF_SCANCODE, VK_NUMLOCK, VK_PAUSE,
};

/// Höchster Tastencode von Linux (KEY_MAX)
const KEY_MAX: u16 = 0x2FF;

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Key {
    pub down: bool,
    /// Linux-Tastencode (input-event-codes.h), auf Android `KeyEvent.getScanCode()`
    pub code: u16,
}

/// Liest eine Tasten-Nachricht; None = keine (gültige) Taste.
pub fn parse(b: &[u8]) -> Option<Key> {
    let &[3, down @ (0 | 1), hi, lo] = b else {
        return None;
    };
    let code = u16::from_be_bytes([hi, lo]);
    (1..=KEY_MAX).contains(&code).then_some(Key {
        down: down == 1,
        code,
    })
}

/// So erwartet Windows die Taste.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
enum WinKey {
    /// Scancode (Satz 1)
    Scan(u16),
    /// Scancode mit Vorsatz E0
    Ext(u16),
    /// Tasten, die sich per Scancode nicht eindeutig angeben lassen: (Tastencode, erweitert)
    Vk(u16, bool),
}

/// Linux-Tastencode → Windows. Die Codes 1–83 sind bei beiden gleich (Haupttastenfeld,
/// F1–F10, Ziffernblock); der Rest steht in der Tabelle.
fn to_windows(code: u16) -> Option<WinKey> {
    use WinKey::*;
    Some(match code {
        69 => Vk(VK_NUMLOCK, true),
        1..=83 => Scan(code),
        86 => Scan(0x56),                     // < > neben der linken Umschalttaste
        87 => Scan(0x57),                     // F11
        88 => Scan(0x58),                     // F12
        89 => Scan(0x73),                     // Ro (Japan, Brasilien)
        92 => Scan(0x79),                     // Henkan
        93 => Scan(0x70),                     // Katakana/Hiragana
        94 => Scan(0x7B),                     // Muhenkan
        96 => Ext(0x1C),                      // Enter im Ziffernblock
        97 => Ext(0x1D),                      // Strg rechts
        98 => Ext(0x35),                      // ÷ im Ziffernblock
        99 => Ext(0x37),                      // Druck
        100 => Ext(0x38),                     // AltGr
        102 => Ext(0x47),                     // Pos1
        103 => Ext(0x48),                     // hoch
        104 => Ext(0x49),                     // Bild auf
        105 => Ext(0x4B),                     // links
        106 => Ext(0x4D),                     // rechts
        107 => Ext(0x4F),                     // Ende
        108 => Ext(0x50),                     // runter
        109 => Ext(0x51),                     // Bild ab
        110 => Ext(0x52),                     // Einfg
        111 => Ext(0x53),                     // Entf
        117 => Scan(0x59),                    // = im Ziffernblock
        119 => Vk(VK_PAUSE, false),           // Pause
        121 => Scan(0x7E),                    // Tausendertrenner im Ziffernblock (Brasilien)
        124 => Scan(0x7D),                    // Yen
        125 => Ext(0x5B),                     // Windows links
        126 => Ext(0x5C),                     // Windows rechts
        127 | 139 => Ext(0x5D),               // Menü
        140 => Ext(0x21),                     // Rechner
        155 => Ext(0x6C),                     // E-Mail
        158 => Ext(0x6A),                     // Zurück
        159 => Ext(0x69),                     // Vorwärts
        163 => Ext(0x19),                     // nächster Titel
        164 => Ext(0x22),                     // Wiedergabe/Pause
        165 => Ext(0x10),                     // voriger Titel
        166 => Ext(0x24),                     // Stopp
        172 => Ext(0x32),                     // Startseite im Browser
        173 => Ext(0x67),                     // Neu laden
        183..=193 => Scan(code - 183 + 0x64), // F13–F23
        194 => Scan(0x76),                    // F24
        217 => Ext(0x65),                     // Suchen
        _ => return None,
    })
}

fn key_input(key: WinKey, down: bool) -> INPUT {
    let up = if down { 0 } else { KEYEVENTF_KEYUP };
    let ext = |on: bool| if on { KEYEVENTF_EXTENDEDKEY } else { 0 };
    let (vk, scan, flags) = match key {
        WinKey::Scan(s) => (0, s, KEYEVENTF_SCANCODE),
        WinKey::Ext(s) => (0, s, KEYEVENTF_SCANCODE | ext(true)),
        // NumLock und Pause haben beide den Scancode 0x45
        WinKey::Vk(vk, e) => (vk, 0x45, ext(e)),
    };
    INPUT {
        r#type: INPUT_KEYBOARD,
        Anonymous: INPUT_0 {
            ki: KEYBDINPUT {
                wVk: vk,
                wScan: scan,
                dwFlags: flags | up,
                time: 0,
                dwExtraInfo: 0,
            },
        },
    }
}

/// Gedrückte Tasten des Tablets. Lässt sie beim Verwerfen los (Verbindung weg), damit in
/// Windows keine Taste hängen bleibt.
#[derive(Default)]
pub struct Keyboard {
    held: BTreeSet<u16>,
    /// unbekannte Tasten, die schon im Log stehen
    unknown: BTreeSet<u16>,
    seen: bool,
    errors: u32,
}

impl Keyboard {
    pub fn handle(&mut self, k: Key) {
        if !self.seen {
            self.seen = true;
            crate::log!("Tastatur: Eingabe vom Tablet aktiv");
        }
        let Some(key) = to_windows(k.code) else {
            // nur Tasten ohne Windows-Gegenstück, nie das Getippte
            if self.unknown.len() < 20 && self.unknown.insert(k.code) {
                crate::log!(
                    "Tastatur: Taste {} ist unbekannt und wird ignoriert",
                    k.code
                );
            }
            return;
        };
        if self.track(k) {
            self.send(key, k.down);
        }
    }

    /// Merkt sich die Taste; false = Loslassen ohne vorheriges Drücken (nichts zu tun).
    fn track(&mut self, k: Key) -> bool {
        if k.down {
            self.held.insert(k.code);
            true
        } else {
            self.held.remove(&k.code)
        }
    }

    /// Alle noch gedrückten Tasten loslassen.
    pub fn release_all(&mut self) {
        for code in std::mem::take(&mut self.held) {
            if let Some(key) = to_windows(code) {
                self.send(key, false);
            }
        }
    }

    fn send(&mut self, key: WinKey, down: bool) {
        let input = key_input(key, down);
        let n = unsafe { SendInput(1, &input, std::mem::size_of::<INPUT>() as i32) };
        if n != 1 {
            self.errors += 1;
            if self.errors <= 3 {
                crate::log!(
                    "Tastatur an Windows übergeben: {}",
                    std::io::Error::last_os_error()
                );
            }
        }
    }
}

impl Drop for Keyboard {
    fn drop(&mut self) {
        self.release_all();
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn parses_keys() {
        // genau so erzeugt von der Android-App (KeyForwarder.keyBytes)
        assert_eq!(
            parse(&[3, 1, 0, 30]),
            Some(Key {
                down: true,
                code: 30
            })
        );
        assert_eq!(
            parse(&[3, 0, 0, 100]),
            Some(Key {
                down: false,
                code: 100
            })
        );
        assert_eq!(parse(&[3, 1, 0, 0]), None);
        assert_eq!(parse(&[3, 1, 3, 0]), None); // über KEY_MAX
        assert_eq!(parse(&[3, 2, 0, 30]), None);
        assert_eq!(parse(&[3, 1, 0]), None);
        assert_eq!(parse(&[1, 1, 0, 30]), None);
        // Touch und Stift lesen Tasten nicht als ihre Nachricht
        assert_eq!(crate::input::parse(&[3, 1, 0, 30]), None);
    }

    #[test]
    fn positions_match_pc_keyboard() {
        use WinKey::*;
        assert_eq!(to_windows(16), Some(Scan(0x10))); // Q auf QWERTY, A auf AZERTY
        assert_eq!(to_windows(57), Some(Scan(0x39))); // Leertaste
        assert_eq!(to_windows(100), Some(Ext(0x38))); // AltGr
        assert_eq!(to_windows(56), Some(Scan(0x38))); // Alt links
        assert_eq!(to_windows(103), Some(Ext(0x48))); // Pfeil hoch, nicht 8 im Ziffernblock
        assert_eq!(to_windows(72), Some(Scan(0x48)));
        assert_eq!(to_windows(183), Some(Scan(0x64)));
        assert_eq!(to_windows(193), Some(Scan(0x6E)));
        assert_eq!(to_windows(84), None);
        assert_eq!(to_windows(KEY_MAX), None);
    }

    #[test]
    fn every_key_is_unique() {
        let keys: Vec<_> = (1..=KEY_MAX)
            .filter(|c| *c != 139) // zweiter Code für Menü
            .filter_map(to_windows)
            .collect();
        for (i, k) in keys.iter().enumerate() {
            assert!(!keys[..i].contains(k), "{k:?} doppelt");
        }
    }

    #[test]
    fn release_only_after_press() {
        let mut kb = Keyboard::default();
        let (down, up) = (
            Key {
                down: true,
                code: 42,
            },
            Key {
                down: false,
                code: 42,
            },
        );
        assert!(!kb.track(up));
        assert!(kb.track(down));
        assert!(kb.track(down), "Wiederholung beim Gedrückthalten");
        assert!(kb.track(up));
        assert!(!kb.track(up));
        assert!(kb.held.is_empty());
    }

    #[test]
    fn input_flags() {
        let i = key_input(WinKey::Ext(0x38), false);
        let k = unsafe { i.Anonymous.ki };
        assert_eq!((k.wVk, k.wScan), (0, 0x38));
        assert_eq!(
            k.dwFlags,
            KEYEVENTF_SCANCODE | KEYEVENTF_EXTENDEDKEY | KEYEVENTF_KEYUP
        );
        let k = unsafe { key_input(WinKey::Vk(VK_PAUSE, false), true).Anonymous.ki };
        assert_eq!((k.wVk, k.dwFlags), (VK_PAUSE, 0));
    }
}
