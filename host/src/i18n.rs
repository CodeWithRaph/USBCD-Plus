//! Sprache der Texte: Deutsch oder Französisch, wenn Windows so eingestellt ist, sonst Englisch.

use std::sync::OnceLock;

#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum Lang {
    De,
    En,
    Fr,
}

static LANG: OnceLock<Lang> = OnceLock::new();

pub fn lang() -> Lang {
    *LANG.get_or_init(ui_lang)
}

#[cfg(windows)]
fn ui_lang() -> Lang {
    let id = unsafe { windows_sys::Win32::Globalization::GetUserDefaultUILanguage() };
    from_langid(id)
}

/// Primäre Sprach-ID (untere 10 Bit): gilt für alle Länder (de-AT, fr-CA …).
#[cfg(any(windows, test))]
fn from_langid(id: u16) -> Lang {
    match id & 0x3ff {
        0x07 => Lang::De,
        0x0c => Lang::Fr,
        _ => Lang::En,
    }
}

#[cfg(not(windows))]
fn ui_lang() -> Lang {
    match std::env::var("LANG") {
        Ok(l) if l.starts_with("de") => Lang::De,
        Ok(l) if l.starts_with("fr") => Lang::Fr,
        _ => Lang::En,
    }
}

/// Text in der Sprache von Windows. Französisch steht in `fr.rs`.
pub fn tr<'a>(de: &'a str, en: &'a str) -> &'a str {
    pick(lang(), de, en)
}

fn pick<'a>(lang: Lang, de: &'a str, en: &'a str) -> &'a str {
    match lang {
        Lang::De => de,
        Lang::En => en,
        Lang::Fr => crate::fr::text(en).unwrap_or(en),
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn language_from_windows() {
        assert_eq!(from_langid(0x0407), Lang::De); // de-DE
        assert_eq!(from_langid(0x0c07), Lang::De); // de-AT
        assert_eq!(from_langid(0x040c), Lang::Fr); // fr-FR
        assert_eq!(from_langid(0x0c0c), Lang::Fr); // fr-CA
        assert_eq!(from_langid(0x0409), Lang::En); // en-US
        assert_eq!(from_langid(0x0410), Lang::En); // it-IT
    }

    #[test]
    fn picks_the_text() {
        assert_eq!(pick(Lang::De, "Geräte", "Devices"), "Geräte");
        assert_eq!(pick(Lang::En, "Geräte", "Devices"), "Devices");
        assert_eq!(pick(Lang::Fr, "Geräte", "Devices"), "Appareils");
        // noch nicht übersetzt: Englisch statt leer
        assert_eq!(pick(Lang::Fr, "x", "not translated"), "not translated");
    }
}
