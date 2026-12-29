//! Maus auf dem Tablet-Monitor so schnell wie auf dem Hauptbildschirm.
//!
//! Windows bewegt den Zeiger in Pixeln und rechnet dabei nur die Anzeigeskalierung des
//! jeweiligen Bildschirms ein (seit Windows 10 1709). Die Pixel eines Tablets sind aber viel
//! kleiner als die eines normalen Monitors: Selbst mit der empfohlenen Skalierung legt der
//! Zeiger dort bei gleicher Handbewegung weniger Zentimeter zurück und wirkt träge.
//!
//! Solange der Zeiger auf dem Tablet-Monitor ist, stellt USBCD deshalb die Zeigergeschwindigkeit
//! so, dass die Strecke in Zentimetern gleich bleibt, und nimmt das beim Verlassen zurück.
//! Der Wert wird nie dauerhaft in Windows gespeichert (kein SPIF_UPDATEINIFILE).

use crate::display::{self, Placement, VirtualDisplay};
use crate::edid::SizeMm;
use std::ffi::c_void;
use std::path::PathBuf;
use std::sync::atomic::{AtomicBool, Ordering};
use std::sync::Arc;
use std::time::{Duration, Instant};
use windows_sys::Win32::Foundation::POINT;
use windows_sys::Win32::Graphics::Gdi::HMONITOR;
use windows_sys::Win32::UI::HiDpi::{GetDpiForMonitor, MDT_RAW_DPI};
use windows_sys::Win32::UI::WindowsAndMessaging::{
    GetCursorPos, SystemParametersInfoW, SPI_GETMOUSE, SPI_GETMOUSESPEED, SPI_SETMOUSESPEED,
};

/// Faktor der 20 Stufen ohne „Zeigerbeschleunigung verbessern“ (Stufe 10 = 1).
const STEPS: [f64; 20] = [
    0.03125, 0.0625, 0.125, 0.25, 0.375, 0.5, 0.625, 0.75, 0.875, 1.0, 1.25, 1.5, 1.75, 2.0, 2.25,
    2.5, 2.75, 3.0, 3.25, 3.5,
];

/// Faktor einer Stufe; mit Zeigerbeschleunigung zählt jede Stufe gleich viel.
fn gain(step: u32, accel: bool) -> f64 {
    let s = step.clamp(1, 20);
    if accel {
        f64::from(s) / 10.0
    } else {
        STEPS[s as usize - 1]
    }
}

/// Stufe, die dem `factor`-fachen von `base` am nächsten kommt.
fn matched(base: u32, factor: f64, accel: bool) -> u32 {
    let want = (gain(base, accel) * factor).ln();
    (1..=20)
        .min_by(|a, b| {
            let d = |s: u32| (gain(s, accel).ln() - want).abs();
            d(*a).total_cmp(&d(*b))
        })
        .unwrap_or(base)
}

/// Pixeldichte und Skalierung eines Bildschirms.
#[derive(Debug, Clone, Copy, PartialEq)]
struct Density {
    ppi: f64,
    scale: u32,
}

/// Um wie viel schneller der Zeiger auf dem Tablet laufen muss. Windows bewegt ihn um
/// Skalierung × Pixel; geteilt durch die Pixeldichte ist das die Strecke auf dem Glas.
fn factor(tablet: Density, main: Density) -> Option<f64> {
    let ok = |d: &Density| (50.0..=700.0).contains(&d.ppi) && d.scale > 0;
    if !ok(&tablet) || !ok(&main) {
        return None;
    }
    let reach = |d: Density| f64::from(d.scale) / d.ppi;
    Some((reach(main) / reach(tablet)).clamp(0.25, 4.0))
}

/// Was gerade gilt, solange der Zeiger auf dem Tablet ist.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
enum Now {
    /// Zeiger woanders: Einstellung des Nutzers
    Own,
    /// angepasst; `base` gilt wieder beim Verlassen
    Matched { base: u32, set: u32 },
    /// vom Nutzer geändert, während der Zeiger auf dem Tablet war: bleibt so
    Changed,
}

/// Nächster Zustand; Windows bekommt die Stufe aus dem zweiten Wert (falls vorhanden).
/// `target` rechnet die Stufe des Nutzers um, None = Zeiger nicht auf dem Tablet.
fn step(now: Now, current: u32, target: Option<&dyn Fn(u32) -> u32>) -> (Now, Option<u32>) {
    let change = |v: u32| (v != current).then_some(v);
    match (now, target) {
        (Now::Matched { set, .. }, Some(_)) if current != set => (Now::Changed, None),
        (Now::Matched { base, .. }, Some(t)) => {
            let set = t(base);
            (Now::Matched { base, set }, change(set))
        }
        (Now::Own, Some(t)) => {
            let set = t(current);
            (Now::Matched { base: current, set }, change(set))
        }
        (Now::Changed, Some(_)) => (Now::Changed, None),
        (Now::Matched { base, set }, None) if current == set => (Now::Own, change(base)),
        (_, None) => (Now::Own, None),
    }
}

// --- Windows ------------------------------------------------------------------------------

fn speed() -> Option<u32> {
    let mut v = 0u32;
    let ok = unsafe {
        SystemParametersInfoW(SPI_GETMOUSESPEED, 0, &mut v as *mut u32 as *mut c_void, 0)
    };
    (ok != 0 && (1..=20).contains(&v)).then_some(v)
}

/// Gilt sofort, aber nur bis zur Abmeldung.
fn set_speed(v: u32) -> bool {
    unsafe { SystemParametersInfoW(SPI_SETMOUSESPEED, 0, v as usize as *mut c_void, 0) != 0 }
}

/// „Zeigerbeschleunigung verbessern“ eingeschaltet?
fn acceleration() -> bool {
    let mut m = [0i32; 3];
    unsafe { SystemParametersInfoW(SPI_GETMOUSE, 0, m.as_mut_ptr().cast(), 0) != 0 && m[2] != 0 }
}

fn cursor() -> Option<(i32, i32)> {
    let mut p = POINT { x: 0, y: 0 };
    (unsafe { GetCursorPos(&mut p) } != 0).then_some((p.x, p.y))
}

/// Echte Pixeldichte eines Monitors laut seiner Beschreibung (EDID).
fn raw_ppi(device: &str) -> Option<f64> {
    let hm = display::hmonitor_for(device)? as usize as HMONITOR;
    let (mut x, mut y) = (0u32, 0u32);
    let r = unsafe { GetDpiForMonitor(hm, MDT_RAW_DPI, &mut x, &mut y) };
    (r >= 0 && x > 0).then_some(f64::from(x))
}

fn contains(p: &Placement, (x, y): (i32, i32)) -> bool {
    (p.x..p.right()).contains(&x) && (p.y..p.bottom()).contains(&y)
}

/// Lage des Tablet-Monitors und Faktor; None, wenn nichts anzupassen ist (gespiegelt, einziger
/// Bildschirm, Größe eines der beiden unbekannt).
fn measure(vd: &VirtualDisplay, size: SizeMm) -> Option<(Placement, f64)> {
    let all = display::screens();
    let me = all
        .iter()
        .find(|s| s.device.eq_ignore_ascii_case(&vd.device_name))?;
    let mut others = all.iter().filter(|s| s.device != me.device);
    if vd.mirrored || others.clone().any(|o| o.place.overlaps(&me.place)) {
        return None;
    }
    let main = others.clone().find(|o| o.primary).or_else(|| others.next())?;
    let tablet = Density {
        ppi: f64::from(me.place.width) * 25.4 / f64::from(size.w),
        scale: display::scale_of(&me.device)?.current,
    };
    let main = Density {
        ppi: raw_ppi(&main.device)?,
        scale: display::scale_of(&main.device)?.current,
    };
    Some((me.place, factor(tablet, main)?))
}

// --- Absturz oder Beenden mit Gewalt (Setup): beim nächsten Start zurücknehmen ----------------

fn note_path() -> PathBuf {
    crate::config::data_dir().join("mauszeiger.tmp")
}

fn parse_note(s: &str) -> Option<(u32, u32)> {
    let mut it = s.split_whitespace().map(|v| v.parse::<u32>().ok());
    let (base, set) = (it.next()??, it.next()??);
    ((1..=20).contains(&base) && (1..=20).contains(&set)).then_some((base, set))
}

/// Beim Programmstart: Endete USBCD, während die Geschwindigkeit angepasst war, die des
/// Nutzers wiederherstellen (außer sie wurde inzwischen geändert).
pub fn recover() {
    let Ok(s) = std::fs::read_to_string(note_path()) else {
        return;
    };
    if let Some((base, set)) = parse_note(&s) {
        if base != set && speed() == Some(set) && set_speed(base) {
            crate::log!("Mausgeschwindigkeit zurückgestellt: Stufe {base}");
        }
    }
    let _ = std::fs::remove_file(note_path());
}

// --- Überwachung während der Verbindung ---------------------------------------------------

pub struct Matcher {
    stop: Arc<AtomicBool>,
    thread: Option<std::thread::JoinHandle<()>>,
}

impl Matcher {
    /// `size`: echte Größe des Tablet-Displays; unbekannt = Windows entscheidet wie bisher.
    pub fn start(vd: VirtualDisplay, size: Option<SizeMm>) -> Self {
        let stop = Arc::new(AtomicBool::new(false));
        let flag = stop.clone();
        let thread = size.map(|size| std::thread::spawn(move || run(&flag, &vd, size)));
        Matcher { stop, thread }
    }
}

impl Drop for Matcher {
    fn drop(&mut self) {
        self.stop.store(true, Ordering::Relaxed);
        // warten: erst danach gilt sicher wieder die Einstellung des Nutzers
        if let Some(t) = self.thread.take() {
            let _ = t.join();
        }
    }
}

fn run(stop: &AtomicBool, vd: &VirtualDisplay, size: SizeMm) {
    let mut now = Now::Own;
    let mut noted: Option<(u32, u32)> = None;
    let mut area: Option<(Placement, f64)> = None;
    let mut logged: Option<f64> = None;
    let mut checked: Option<Instant> = None;
    let mut was_on = false;
    while !stop.load(Ordering::Relaxed) && !crate::state::shutdown() {
        std::thread::sleep(Duration::from_millis(15));
        let refresh = checked.is_none_or(|t| t.elapsed() >= Duration::from_secs(1));
        if refresh {
            checked = Some(Instant::now());
            area = crate::config::current()
                .match_mouse_speed
                .then(|| measure(vd, size))
                .flatten();
            if let Some((_, f)) = area.filter(|(_, f)| logged != Some(*f)) {
                logged = Some(f);
                crate::log!("Maus auf dem Tablet-Monitor: {f:.2}-fache Geschwindigkeit, damit sie sich wie auf dem Hauptbildschirm bewegt");
            }
        }
        let on = area
            .zip(cursor())
            .filter(|((place, _), at)| contains(place, *at))
            .map(|((_, f), _)| f);
        // zwischendurch nur bei einem Wechsel etwas tun
        if !refresh && on.is_some() == was_on {
            continue;
        }
        was_on = on.is_some();
        let Some(current) = speed() else { continue };
        let accel = acceleration();
        let target = on.map(|f| move |base: u32| matched(base, f, accel));
        let (next, set) = step(
            now,
            current,
            target.as_ref().map(|t| t as &dyn Fn(u32) -> u32),
        );
        if let Some(v) = set {
            if let Now::Matched { base, set } = next {
                if noted != Some((base, set)) {
                    let _ = std::fs::write(note_path(), format!("{base} {set}"));
                    noted = Some((base, set));
                }
            }
            if !set_speed(v) {
                continue; // beim nächsten Durchlauf erneut
            }
        }
        now = next;
    }
    if let Some(current) = speed() {
        if let (_, Some(base)) = step(now, current, None) {
            set_speed(base);
        }
    }
    if noted.is_some() {
        let _ = std::fs::remove_file(note_path());
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    const MAIN: Density = Density {
        ppi: 92.0,
        scale: 100,
    };

    #[test]
    fn small_pixels_need_more_speed() {
        // Idea Tab 11″ (274 ppi) neben 24″ Full HD
        let tab = |scale| Density { ppi: 274.0, scale };
        assert!((factor(tab(200), MAIN).unwrap() - 1.489).abs() < 0.01);
        assert!((factor(tab(100), MAIN).unwrap() - 2.978).abs() < 0.01);
        // gleiche Dichte und Skalierung: nichts zu tun
        assert_eq!(factor(MAIN, MAIN), Some(1.0));
        // unsinnige Angaben (z. B. Fernseher ohne Größe)
        assert_eq!(factor(tab(200), Density { ppi: 9.0, scale: 100 }), None);
    }

    #[test]
    fn nearest_step() {
        assert_eq!(matched(10, 1.0, false), 10);
        assert_eq!(matched(10, 1.489, false), 12);
        assert_eq!(matched(10, 1.489, true), 15);
        assert_eq!(matched(6, 2.0, false), 10);
        assert_eq!(matched(18, 4.0, false), 20); // schneller geht es nicht
    }

    #[test]
    fn restores_own_speed() {
        let t = |b: u32| b + 5;
        let on: Option<&dyn Fn(u32) -> u32> = Some(&t);
        let m = Now::Matched { base: 10, set: 15 };
        assert_eq!(step(Now::Own, 10, on), (m, Some(15)));
        assert_eq!(step(m, 15, on), (m, None));
        assert_eq!(step(m, 15, None), (Now::Own, Some(10)));
        assert_eq!(step(Now::Own, 10, None), (Now::Own, None));
    }

    #[test]
    fn keeps_what_the_user_changes() {
        let t = |b: u32| b + 5;
        let on: Option<&dyn Fn(u32) -> u32> = Some(&t);
        let m = Now::Matched { base: 10, set: 15 };
        assert_eq!(step(m, 8, on), (Now::Changed, None));
        assert_eq!(step(Now::Changed, 8, on), (Now::Changed, None));
        assert_eq!(step(Now::Changed, 8, None), (Now::Own, None));
        assert_eq!(step(m, 8, None), (Now::Own, None));
    }

    #[test]
    fn note_after_a_crash() {
        assert_eq!(parse_note("10 15"), Some((10, 15)));
        assert_eq!(parse_note("10"), None);
        assert_eq!(parse_note("0 15"), None);
        assert_eq!(parse_note("x y"), None);
    }
}
