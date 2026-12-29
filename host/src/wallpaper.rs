//! Hintergrundbild beim An- und Abmelden des Tablet-Monitors erhalten.
//!
//! Ändert sich die Monitor-Anordnung, verliert Windows manchmal das Hintergrundbild
//! (schwarzer Desktop) – das passiert mit vielen virtuellen Monitoren. USBCD merkt
//! sich deshalb vor dem Einschalten des Tablet-Monitors das Bild jedes Bildschirms
//! und setzt es danach über die offizielle Windows-Schnittstelle (IDesktopWallpaper)
//! wieder. Der Tablet-Monitor bekommt das Bild des Hauptbildschirms.
//! Passt es wegen der Windows-Einstellung „Anpassung“ (z. B. Gestreckt, Angepasst, Zentriert)
//! nur auf die anderen Bildschirme, wird auf „Ausfüllen“ gestellt (siehe `fills_better`).
//! Diashow, Windows-Blickpunkt und einfarbige Hintergründe bleiben unangetastet.

use crate::win::{wide, ComPtr};
use std::collections::BTreeMap;
use std::ffi::c_void;
use std::sync::Mutex;
use windows_sys::core::{GUID, HRESULT, PCWSTR, PWSTR};
use windows_sys::Win32::Foundation::RECT;
use windows_sys::Win32::System::Com::{
    CoCreateInstance, CoInitializeEx, CoTaskMemFree, CoUninitialize, CLSCTX_ALL,
    COINIT_APARTMENTTHREADED,
};

const CLSID_DESKTOP_WALLPAPER: GUID = GUID::from_u128(0xc2cf3110_460e_4fc1_b9d0_8a1c0c9cc4bd);
const IID_IDESKTOP_WALLPAPER: GUID = GUID::from_u128(0xb92b56a9_8b55_4e14_9a89_0199bbb6f93b);
const DSS_SLIDESHOW: i32 = 2;
// DESKTOP_WALLPAPER_POSITION – gilt in Windows für alle Bildschirme gemeinsam
const DWPOS_CENTER: i32 = 0;
const DWPOS_TILE: i32 = 1;
const DWPOS_STRETCH: i32 = 2;
const DWPOS_FIT: i32 = 3;
const DWPOS_FILL: i32 = 4;

/// Bild je Monitor (Geräte-Pfad → Bilddatei) vor dem Einschalten des Tablet-Monitors.
#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct Snapshot {
    pub per_monitor: BTreeMap<String, String>,
    /// Hauptbildschirm (Geräte-Pfad)
    pub main: Option<String>,
}

static LAST: Mutex<Option<Snapshot>> = Mutex::new(None);

/// IDesktopWallpaper (COM-Zeiger siehe win.rs).
struct Wp(ComPtr);
impl std::ops::Deref for Wp {
    type Target = ComPtr;
    fn deref(&self) -> &ComPtr {
        &self.0
    }
}
impl Wp {
    unsafe fn new() -> Option<Wp> {
        let mut p = std::ptr::null_mut();
        let hr = CoCreateInstance(
            &CLSID_DESKTOP_WALLPAPER,
            std::ptr::null_mut(),
            CLSCTX_ALL,
            &IID_IDESKTOP_WALLPAPER,
            &mut p,
        );
        (hr >= 0 && !p.is_null()).then_some(Wp(ComPtr(p)))
    }
    unsafe fn take(s: PWSTR) -> String {
        if s.is_null() {
            return String::new();
        }
        let mut n = 0;
        while *s.add(n) != 0 {
            n += 1;
        }
        let r = String::from_utf16_lossy(std::slice::from_raw_parts(s, n));
        CoTaskMemFree(s as *const c_void);
        r
    }
    /// Aktive Monitore (Geräte-Pfad).
    unsafe fn monitors(&self) -> Vec<String> {
        let count: unsafe extern "system" fn(*mut c_void, *mut u32) -> HRESULT = self.f(6);
        let at: unsafe extern "system" fn(*mut c_void, u32, *mut PWSTR) -> HRESULT = self.f(5);
        let rect: unsafe extern "system" fn(*mut c_void, PCWSTR, *mut RECT) -> HRESULT = self.f(7);
        let mut n = 0u32;
        if count(self.0 .0, &mut n) < 0 {
            return Vec::new();
        }
        let mut v = Vec::new();
        for i in 0..n.min(16) {
            let mut p: PWSTR = std::ptr::null_mut();
            if at(self.0 .0, i, &mut p) >= 0 {
                let id = Self::take(p);
                let w = wide(&id);
                let mut r: RECT = std::mem::zeroed();
                // nur Monitore, die gerade zum Desktop gehören
                if rect(self.0 .0, w.as_ptr(), &mut r) == 0 && r.right > r.left {
                    v.push(id);
                }
            }
        }
        v
    }
    unsafe fn get(&self, monitor: &str) -> String {
        let get: unsafe extern "system" fn(*mut c_void, PCWSTR, *mut PWSTR) -> HRESULT = self.f(4);
        let w = wide(monitor);
        let mut p: PWSTR = std::ptr::null_mut();
        if get(self.0 .0, w.as_ptr(), &mut p) >= 0 {
            Self::take(p)
        } else {
            String::new()
        }
    }
    unsafe fn set(&self, monitor: &str, path: &str) -> bool {
        let set: unsafe extern "system" fn(*mut c_void, PCWSTR, PCWSTR) -> HRESULT = self.f(3);
        let (m, p) = (wide(monitor), wide(path));
        set(self.0 .0, m.as_ptr(), p.as_ptr()) >= 0
    }
    unsafe fn position(&self) -> Option<i32> {
        let get: unsafe extern "system" fn(*mut c_void, *mut i32) -> HRESULT = self.f(11);
        let mut p = 0i32;
        (get(self.0 .0, &mut p) >= 0).then_some(p)
    }
    unsafe fn set_position(&self, p: i32) -> bool {
        let set: unsafe extern "system" fn(*mut c_void, i32) -> HRESULT = self.f(10);
        set(self.0 .0, p) >= 0
    }
    unsafe fn slideshow(&self) -> bool {
        let status: unsafe extern "system" fn(*mut c_void, *mut i32) -> HRESULT = self.f(17);
        let mut s = 0i32;
        status(self.0 .0, &mut s) >= 0 && s & DSS_SLIDESHOW != 0
    }
}
/// In einem eigenen STA-Thread ausführen (Shell-COM).
fn on_sta<T: Send + 'static>(f: impl FnOnce() -> T + Send + 'static) -> Option<T> {
    std::thread::spawn(move || unsafe {
        CoInitializeEx(std::ptr::null(), COINIT_APARTMENTTHREADED as u32);
        let r = f();
        CoUninitialize();
        r
    })
    .join()
    .ok()
}

/// Windows-Blickpunkt (Spotlight) als Desktop-Hintergrund?
fn spotlight() -> bool {
    use windows_sys::Win32::System::Registry::{RegGetValueW, HKEY_CURRENT_USER, RRF_RT_REG_DWORD};
    let key = wide(r"Software\Microsoft\Windows\CurrentVersion\DesktopSpotlight\Settings");
    let val = wide("EnabledState");
    let mut v = 0u32;
    let mut len = 4u32;
    unsafe {
        RegGetValueW(
            HKEY_CURRENT_USER,
            key.as_ptr(),
            val.as_ptr(),
            RRF_RT_REG_DWORD,
            std::ptr::null_mut(),
            &mut v as *mut u32 as *mut c_void,
            &mut len,
        ) == 0
            && v != 0
    }
}

fn usable(p: &str) -> bool {
    !p.trim().is_empty() && std::path::Path::new(p).is_file()
}

/// Bild je Monitor merken (vor dem Einschalten des Tablet-Monitors).
pub fn remember() {
    let snap = on_sta(|| unsafe {
        let wp = Wp::new()?;
        let mut s = Snapshot {
            main: crate::display::screens()
                .into_iter()
                .find(|s| s.primary)
                .map(|s| s.id),
            ..Default::default()
        };
        for m in wp.monitors() {
            let p = wp.get(&m);
            if usable(&p) {
                s.per_monitor.insert(m, p);
            }
        }
        Some(s)
    })
    .flatten();
    if let Some(s) = snap {
        if !s.per_monitor.is_empty() {
            if let Ok(mut g) = LAST.lock() {
                *g = Some(s);
            }
        }
    }
}

/// Was nach einer Änderung der Anordnung zu setzen ist: (Monitor, Bild).
/// Monitore mit fehlendem Bild bekommen ihr gemerktes Bild bzw. das des
/// Hauptbildschirms; mit `refresh` werden auch vorhandene Bilder neu gesetzt (Windows zeichnet
/// sie dann neu, falls nur die Anzeige schwarz geblieben ist).
pub fn plan(
    snap: &Snapshot,
    current: &[(String, String)],
    refresh: bool,
    exists: impl Fn(&str) -> bool,
) -> Vec<(String, String)> {
    let is_main = |m: &str| {
        snap.main
            .as_ref()
            .is_some_and(|x| x.eq_ignore_ascii_case(m))
    };
    let fallback = snap
        .per_monitor
        .iter()
        .find(|(m, p)| is_main(m) && exists(p))
        .or_else(|| snap.per_monitor.iter().find(|(_, p)| exists(p)))
        .map(|(_, p)| p.clone())
        .or_else(|| current.iter().map(|(_, p)| p).find(|p| exists(p)).cloned());
    let Some(fallback) = fallback else {
        return Vec::new(); // einfarbiger Hintergrund o. Ä. – nichts anfassen
    };
    let mut v = Vec::new();
    for (m, p) in current {
        if exists(p) {
            if refresh {
                v.push((m.clone(), p.clone()));
            }
        } else {
            let want = snap
                .per_monitor
                .get(m)
                .filter(|s| exists(s))
                .cloned()
                .unwrap_or_else(|| fallback.clone());
            v.push((m.clone(), want));
        }
    }
    v
}

// --- Anpassung ----------------------------------------------------------------------------

/// Bildgröße aus dem Dateikopf (PNG, BMP, JPEG); None bei anderen Formaten.
fn image_size(b: &[u8]) -> Option<(u32, u32)> {
    let be16 = |i: usize| Some(u32::from(u16::from_be_bytes(b.get(i..i + 2)?.try_into().ok()?)));
    let be32 = |i: usize| Some(u32::from_be_bytes(b.get(i..i + 4)?.try_into().ok()?));
    let le32 = |i: usize| Some(i32::from_le_bytes(b.get(i..i + 4)?.try_into().ok()?));
    let size = if b.starts_with(b"\x89PNG\r\n\x1a\n") {
        (be32(16)?, be32(20)?)
    } else if b.starts_with(b"BM") {
        // negative Höhe = Zeilen von oben nach unten
        (le32(18)?.unsigned_abs(), le32(22)?.unsigned_abs())
    } else if b.starts_with(&[0xFF, 0xD8]) {
        let mut i = 2;
        loop {
            if *b.get(i)? != 0xFF {
                return None;
            }
            match *b.get(i + 1)? {
                0xFF => i += 1, // Füllbyte
                // Bildkopf (SOF0–SOF15 ohne DHT, JPG und DAC)
                0xC0..=0xC3 | 0xC5..=0xC7 | 0xC9..=0xCB | 0xCD..=0xCF => {
                    break (be16(i + 7)?, be16(i + 5)?)
                }
                _ => i += 2 + be16(i + 2)? as usize,
            }
        }
    } else {
        return None;
    };
    (size.0 > 0 && size.1 > 0).then_some(size)
}

fn size_of_file(path: &str) -> Option<(u32, u32)> {
    use std::io::Read;
    let mut b = Vec::new();
    // Der Bildkopf steht vorn; davor liegen höchstens Vorschaubild und Farbprofil
    std::fs::File::open(path)
        .ok()?
        .take(4 << 20)
        .read_to_end(&mut b)
        .ok()?;
    image_size(&b)
}

/// Größe eines Bildschirms und seines Bilds (None = unbekannt).
type Picture = ((u32, u32), Option<(u32, u32)>);

fn same_shape(a: (u32, u32), b: (u32, u32)) -> bool {
    let (x, y) = (
        f64::from(a.0) * f64::from(b.1),
        f64::from(a.1) * f64::from(b.0),
    );
    (x - y).abs() <= 0.01 * x.max(y)
}

/// Füllt „Ausfüllen“ das Tablet besser, ohne dass sich auf den anderen Bildschirmen etwas
/// ändert? Die Anpassung gilt in Windows für alle Bildschirme. Hat das Bild genau die Form der
/// anderen Bildschirme, sieht es dort mit jeder Anpassung gleich aus, auf dem Tablet dagegen
/// verzerrt (Gestreckt), mit Rand (Angepasst) oder abgeschnitten (Zentriert, Nebeneinander).
/// `others`: (Bildschirm, Bild); Bilder unbekannter Größe → nichts ändern.
fn fills_better(position: i32, tablet: Picture, others: &[Picture]) -> bool {
    let unchanged = |screen: (u32, u32), img: (u32, u32)| match position {
        DWPOS_STRETCH | DWPOS_FIT => same_shape(screen, img),
        DWPOS_CENTER | DWPOS_TILE => screen == img,
        _ => false, // schon „Ausfüllen“ oder über alle Bildschirme gespannt
    };
    let ((screen, Some(img)), false) = (tablet, others.is_empty()) else {
        return false;
    };
    !unchanged(screen, img) && others.iter().all(|(s, i)| i.is_some_and(|i| unchanged(*s, i)))
}

/// Anpassung auf „Ausfüllen“ stellen, wenn das nur dem Tablet-Monitor hilft.
unsafe fn fit_tablet(wp: &Wp) {
    let Some(pos) = wp.position().filter(|p| *p < DWPOS_FILL) else {
        return;
    };
    let patterns = crate::config::current().display_match;
    let Some(vd) = crate::display::find_virtual_display(&patterns).filter(|d| d.attached) else {
        return;
    };
    let (mut tablet, mut others) = (None, Vec::new());
    for s in crate::display::screens() {
        let e = (
            (s.place.width, s.place.height),
            size_of_file(&wp.get(&s.id)),
        );
        if s.device.eq_ignore_ascii_case(&vd.device_name) {
            tablet = Some(e);
        } else {
            others.push(e);
        }
    }
    if tablet.is_some_and(|t| fills_better(pos, t, &others)) && wp.set_position(DWPOS_FILL) {
        crate::log!("Hintergrundbild: Anpassung {pos} passt nicht auf den Tablet-Monitor – auf „Ausfüllen“ gestellt (andere Bildschirme sehen gleich aus)");
    }
}

/// Nach dem Ein- oder Ausschalten des Tablet-Monitors und nach einem Wechsel seiner
/// Auflösung aufrufen (wartet kurz, bis
/// Windows die neue Anordnung übernommen hat).
pub fn restore_later() {
    let Some(snap) = LAST.lock().ok().and_then(|g| g.clone()) else {
        return;
    };
    std::thread::spawn(move || {
        std::thread::sleep(std::time::Duration::from_millis(1500));
        if spotlight() {
            return;
        }
        let done = on_sta(move || unsafe {
            let wp = Wp::new()?;
            if wp.slideshow() {
                return Some(0);
            }
            let current: Vec<(String, String)> = wp
                .monitors()
                .into_iter()
                .map(|m| (m.clone(), wp.get(&m)))
                .collect();
            let mut n = 0;
            for (m, p) in plan(&snap, &current, true, usable) {
                if wp.set(&m, &p) {
                    n += 1;
                }
            }
            fit_tablet(&wp);
            Some(n)
        })
        .flatten();
        if let Some(n) = done.filter(|n| *n > 0) {
            crate::log!("Hintergrundbild auf {n} Bildschirm(en) wiederhergestellt");
        }
    });
}

#[cfg(test)]
mod tests {
    use super::*;

    fn snap(v: &[(&str, &str)]) -> Snapshot {
        Snapshot {
            per_monitor: v
                .iter()
                .map(|(a, b)| (a.to_string(), b.to_string()))
                .collect(),
            main: Some("main".into()),
        }
    }
    fn cur(v: &[(&str, &str)]) -> Vec<(String, String)> {
        v.iter()
            .map(|(a, b)| (a.to_string(), b.to_string()))
            .collect()
    }
    fn exists(p: &str) -> bool {
        p.ends_with(".jpg")
    }

    #[test]
    fn fills_black_monitors() {
        let s = snap(&[("main", "a.jpg")]);
        let c = cur(&[("main", ""), ("tablet", "")]);
        assert_eq!(
            plan(&s, &c, false, exists),
            cur(&[("main", "a.jpg"), ("tablet", "a.jpg")])
        );
    }

    #[test]
    fn keeps_user_changes_and_refreshes() {
        // Nutzer hat inzwischen ein neues Bild gewählt: bleibt, wird nur neu gesetzt
        let s = snap(&[("main", "a.jpg")]);
        let c = cur(&[("main", "b.jpg"), ("tablet", "")]);
        assert_eq!(
            plan(&s, &c, true, exists),
            cur(&[("main", "b.jpg"), ("tablet", "a.jpg")])
        );
        assert_eq!(plan(&s, &c, false, exists), cur(&[("tablet", "a.jpg")]));
    }

    #[test]
    fn tablet_gets_the_main_picture() {
        // „a“ steht in der Liste vor dem Hauptbildschirm
        let s = snap(&[("a", "side.jpg"), ("main", "main.jpg")]);
        let c = cur(&[("a", "side.jpg"), ("main", "main.jpg"), ("tablet", "")]);
        assert_eq!(plan(&s, &c, false, exists), cur(&[("tablet", "main.jpg")]));
    }

    #[test]
    fn fill_only_when_others_stay_the_same() {
        const FHD: (u32, u32) = (1920, 1080);
        const TAB: (u32, u32) = (2560, 1600);
        let img = |i| (TAB, Some(i));
        // 16:9-Bild, 16:9-Hauptbildschirm, 16:10-Tablet
        for p in [DWPOS_CENTER, DWPOS_TILE, DWPOS_STRETCH, DWPOS_FIT] {
            assert!(fills_better(p, img(FHD), &[(FHD, Some(FHD))]), "{p}");
        }
        assert!(fills_better(DWPOS_FIT, img((3840, 2160)), &[(FHD, Some((3840, 2160)))]));
        // schon „Ausfüllen“, über alle gespannt
        assert!(!fills_better(DWPOS_FILL, img(FHD), &[(FHD, Some(FHD))]));
        assert!(!fills_better(5, img(FHD), &[(FHD, Some(FHD))]));
        // kleines zentriertes Bild oder Rand auf dem Hauptbildschirm: so gewollt
        assert!(!fills_better(DWPOS_CENTER, img((400, 300)), &[(FHD, Some((400, 300)))]));
        assert!(!fills_better(DWPOS_FIT, img((1000, 1000)), &[(FHD, Some((1000, 1000)))]));
        // passt schon auf das Tablet, Größe unbekannt, kein anderer Bildschirm
        assert!(!fills_better(DWPOS_FIT, img(TAB), &[(FHD, Some(FHD))]));
        assert!(!fills_better(DWPOS_FIT, img(FHD), &[(FHD, None)]));
        assert!(!fills_better(DWPOS_FIT, img(FHD), &[]));
    }

    #[test]
    fn reads_image_sizes() {
        let mut png = b"\x89PNG\r\n\x1a\n\0\0\0\rIHDR".to_vec();
        png.extend([0, 0, 0x0F, 0, 0, 0, 0x08, 0x70]);
        assert_eq!(image_size(&png), Some((3840, 2160)));
        // JPEG: APP0-Block, dann Bildkopf mit Höhe und Breite
        let jpg = [
            0xFF, 0xD8, 0xFF, 0xE0, 0, 4, 1, 2, 0xFF, 0xC2, 0, 17, 8, 0x04, 0x38, 0x07, 0x80, 3,
        ];
        assert_eq!(image_size(&jpg), Some((1920, 1080)));
        assert_eq!(image_size(&jpg[..12]), None);
        let mut bmp = b"BM".to_vec();
        bmp.resize(18, 0);
        bmp.extend(800i32.to_le_bytes());
        bmp.extend((-600i32).to_le_bytes());
        assert_eq!(image_size(&bmp), Some((800, 600)));
        assert_eq!(image_size(b"RIFF....WEBP"), None);
        assert_eq!(image_size(b""), None);
    }

    #[test]
    fn solid_color_untouched() {
        let s = Snapshot::default();
        let c = cur(&[("main", ""), ("tablet", "")]);
        assert!(plan(&s, &c, true, exists).is_empty());
    }
}
