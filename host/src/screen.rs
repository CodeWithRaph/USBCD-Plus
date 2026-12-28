//! Bildschirm-Voreinstellung je Tablet: Auflösung, Skalierung und Lage neben den anderen
//! Bildschirmen, eingestellt auf dem Tablet (Benachrichtigung → „Bildschirm einstellen“).
//!
//! Windows merkt sich die Anordnung je Kombination angeschlossener Bildschirme – mit anderen
//! Bildschirmen sieht der Tablet-Monitor wieder anders aus. Die Voreinstellung gehört dagegen
//! zum Tablet: Die Lage ist als Seite eines Nachbarn gespeichert statt in Pixeln, sie lässt sich
//! deshalb in jedem Aufbau berechnen. Der `Keeper` stellt sie während der Verbindung wieder her,
//! wenn Windows sie ändert.

use crate::display::{self, Placement, Scale, Screen, VirtualDisplay};
use serde::{Deserialize, Serialize};
use std::sync::atomic::{AtomicBool, Ordering};
use std::sync::{Arc, Mutex};
use std::time::{Duration, Instant};

/// Seite des Nachbarn, an der das Tablet liegt.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub enum Side {
    Left,
    #[default]
    Right,
    Above,
    Below,
}

crate::text_choice!(Side {
    Left = "left",
    Right = "right",
    Above = "above",
    Below = "below",
});

/// Lage des Tablets relativ zu einem anderen Bildschirm.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct Relative {
    /// Kennung des Nachbarn (Screen::id). Ist er nicht angeschlossen, zählt einer desselben
    /// Modells, sonst der Hauptbildschirm.
    pub anchor: String,
    pub side: Side,
    /// Versatz entlang der Kante in Pixeln (0 = oben bzw. links bündig)
    pub offset: i32,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct ScreenPreset {
    /// Voreinstellung bei jedem Aufbau durchsetzen; false = Windows entscheidet wie bisher
    pub locked: bool,
    pub width: u32,
    pub height: u32,
    /// Skalierung in Prozent
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub scale: Option<u32>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub position: Option<Relative>,
}

/// So viele Pixel Kante teilen sich zwei Bildschirme mindestens.
const MIN_CONTACT: i32 = 64;

fn place(o: &Placement, side: Side, offset: i32, w: u32, h: u32) -> Placement {
    let (wi, hi) = (w as i32, h as i32);
    let clamp = |v: i32, own: i32, other: i32| v.clamp(MIN_CONTACT - own, other - MIN_CONTACT);
    let (x, y) = match side {
        Side::Left => (o.x - wi, o.y + clamp(offset, hi, o.height as i32)),
        Side::Right => (o.right(), o.y + clamp(offset, hi, o.height as i32)),
        Side::Above => (o.x + clamp(offset, wi, o.width as i32), o.y - hi),
        Side::Below => (o.x + clamp(offset, wi, o.width as i32), o.bottom()),
    };
    Placement {
        x,
        y,
        width: w,
        height: h,
    }
}

/// Modellteil der Kennung („\\?\DISPLAY#DEL41A8#5&…“ → „DEL41A8“).
fn model(id: &str) -> Option<&str> {
    id.split('#').nth(1).filter(|m| !m.is_empty())
}

fn anchor<'a>(id: &str, others: &'a [Screen]) -> Option<&'a Screen> {
    others
        .iter()
        .find(|o| !id.is_empty() && o.id.eq_ignore_ascii_case(id))
        .or_else(|| {
            let m = model(id)?;
            others.iter().find(|o| model(&o.id) == Some(m))
        })
        .or_else(|| others.iter().find(|o| o.primary))
        .or_else(|| others.first())
}

/// Stelle des Tablets im jetzigen Aufbau. Liegt dort schon ein anderer Bildschirm, rückt das
/// Tablet auf derselben Seite weiter nach außen; andere Bildschirme werden nie verschoben.
pub fn resolve(r: &Relative, w: u32, h: u32, others: &[Screen]) -> Option<(i32, i32)> {
    let mut p = place(&anchor(&r.anchor, others)?.place, r.side, r.offset, w, h);
    while let Some(o) = others.iter().find(|o| p.overlaps(&o.place)) {
        match r.side {
            Side::Left => p.x = o.place.x - w as i32,
            Side::Right => p.x = o.place.right(),
            Side::Above => p.y = o.place.y - h as i32,
            Side::Below => p.y = o.place.bottom(),
        }
    }
    Some((p.x, p.y))
}

/// Auf dem Tablet losgelassene Stelle → nächste freie Kante. Fast bündig bzw. mittig rastet ein.
fn snap(x: i32, y: i32, w: u32, h: u32, others: &[Screen]) -> Option<Relative> {
    let mut best: Option<(i64, Relative)> = None;
    for o in others {
        for side in [Side::Left, Side::Right, Side::Above, Side::Below] {
            let (raw, own, other) = match side {
                Side::Left | Side::Right => (y - o.place.y, h as i32, o.place.height as i32),
                Side::Above | Side::Below => (x - o.place.x, w as i32, o.place.width as i32),
            };
            let offset = [0, other - own, (other - own) / 2]
                .into_iter()
                .filter(|a| (raw - a).abs() <= other / 16)
                .min_by_key(|a| (raw - a).abs())
                .unwrap_or(raw)
                .clamp(MIN_CONTACT - own, other - MIN_CONTACT);
            let p = place(&o.place, side, offset, w, h);
            if others.iter().any(|q| p.overlaps(&q.place)) {
                continue;
            }
            let (dx, dy) = (i64::from(p.x - x), i64::from(p.y - y));
            let dist = dx * dx + dy * dy;
            if best.as_ref().is_none_or(|(b, _)| dist < *b) {
                best = Some((
                    dist,
                    Relative {
                        anchor: o.id.clone(),
                        side,
                        offset,
                    },
                ));
            }
        }
    }
    best.map(|(_, r)| r)
}

/// Größte angebotene Skalierung, die nicht über der gewünschten liegt (bei kleinerer
/// Auflösung bietet Windows weniger Stufen an).
fn scale_target(want: u32, offered: &[u32]) -> Option<u32> {
    offered
        .iter()
        .rev()
        .find(|&&s| s <= want)
        .or_else(|| offered.first())
        .copied()
}

/// Voreinstellung eines Tablets, sofern sie durchgesetzt werden soll.
pub fn locked_preset(serial: &str) -> Option<ScreenPreset> {
    preset_of(serial).filter(|p| p.locked)
}

fn preset_of(serial: &str) -> Option<ScreenPreset> {
    crate::config::current().devices.get(serial)?.screen.clone()
}

/// Tablet-Monitor und die übrigen Bildschirme.
fn split(device: &str, mut all: Vec<Screen>) -> Option<(Screen, Vec<Screen>)> {
    let i = all
        .iter()
        .position(|s| s.device.eq_ignore_ascii_case(device))?;
    let me = all.remove(i);
    Some((me, all))
}

fn is_mirrored(vd: &VirtualDisplay, me: &Screen, others: &[Screen]) -> bool {
    vd.mirrored || others.iter().any(|o| me.place.overlaps(&o.place))
}

/// Auflösung der Voreinstellung mit Bildrate; None, wenn dieses Tablet sie nicht anbietet.
pub fn preset_mode(p: &ScreenPreset, tablet: (u32, u32, u32)) -> Option<(u32, u32, u32)> {
    crate::vdd::offered_modes(tablet.0, tablet.1, tablet.2)
        .into_iter()
        .find(|m| (m.0, m.1) == (p.width, p.height))
}

/// Stelle laut Voreinstellung für die Größe `w`×`h`. Ist das Tablet selbst Hauptbildschirm,
/// liegt es in Windows immer bei 0,0 und lässt sich nicht verschieben.
fn preset_position(
    p: &ScreenPreset,
    me: &Screen,
    others: &[Screen],
    w: u32,
    h: u32,
) -> Option<(i32, i32)> {
    if me.primary {
        return None;
    }
    resolve(p.position.as_ref()?, w, h, others)
}

/// Voreinstellung in Windows setzen; ändert nur, was abweicht.
pub fn apply(vd: &VirtualDisplay, tablet: (u32, u32, u32), p: &ScreenPreset) {
    let Some((me, others)) = split(&vd.device_name, display::screens()) else {
        return;
    };
    if is_mirrored(vd, &me, &others) {
        return;
    }
    let before = (me.place.width, me.place.height);
    let mode = preset_mode(p, tablet)
        .or_else(|| display::mode_of(&vd.device_name))
        .unwrap_or((before.0, before.1, tablet.2));
    let size = (mode.0, mode.1);
    let pos = preset_position(p, &me, &others, size.0, size.1);
    let moved = pos.is_some_and(|xy| xy != (me.place.x, me.place.y));
    if size != before || moved {
        match display::set_mode_at(&vd.device_name, mode, pos) {
            Ok(()) => {
                crate::log!(
                    "Bildschirm-Voreinstellung gesetzt: {}x{}, Position {pos:?}",
                    size.0,
                    size.1
                );
                if size != before {
                    note_resized(size);
                    // Windows übernimmt die Größe nicht sofort; die Skalierung hängt davon ab
                    std::thread::sleep(Duration::from_millis(400));
                }
            }
            Err(e) => crate::log!("Bildschirm-Voreinstellung: {e:#}"),
        }
    }
    if let (Some(want), Some(s)) = (p.scale, display::scale_of(&vd.device_name)) {
        if let Some(pct) = scale_target(want, &s.offered).filter(|t| *t != s.current) {
            match display::set_scale(&vd.device_name, pct) {
                Ok(()) => crate::log!("Skalierung des Tablet-Monitors: {pct} %"),
                Err(e) => crate::log!("Skalierung setzen: {e:#}"),
            }
        }
    }
}

// --- Übertragung an die neue Größe anpassen -------------------------------------------

/// Größe, für die die Übertragung schon neu gestartet wurde – der LayoutWatcher in
/// session.rs bemerkt sie später ebenfalls und soll das Bild nicht ein zweites Mal unterbrechen.
static RESIZED: Mutex<Option<(u32, u32)>> = Mutex::new(None);

fn note_resized(size: (u32, u32)) {
    if let Ok(mut g) = RESIZED.lock() {
        *g = Some(size);
    }
    crate::state::request_reconnect();
}

/// Wurde die Übertragung für diese Größe schon umgestellt? (gilt einmal)
pub fn take_resized(size: (u32, u32)) -> bool {
    RESIZED.lock().is_ok_and(|mut g| g.take() == Some(size))
}

// --- Nachrichten vom und zum Tablet -----------------------------------------------------

/// Einstellung vom Tablet (T_SCREEN_SET); nur die geänderten Felder sind gesetzt.
#[derive(Debug, Clone, Default, PartialEq, Eq, Deserialize)]
#[serde(default)]
struct Command {
    /// Antwort auf „Diese Anzeige behalten?“ (siehe `Trial`)
    keep: Option<bool>,
    size: Option<(u32, u32)>,
    scale: Option<u32>,
    /// losgelassene Stelle (Desktop-Pixel, linke obere Ecke)
    pos: Option<(i32, i32)>,
    locked: Option<bool>,
    brightness: Option<u32>,
}

fn parse(p: &[u8]) -> Option<Command> {
    if p.len() > 1024 {
        return None;
    }
    let mut c: Command = serde_json::from_slice(p).ok()?;
    c.pos = c
        .pos
        .map(|(x, y)| (x.clamp(-100_000, 100_000), y.clamp(-100_000, 100_000)));
    c.brightness = c.brightness.map(|b| b.clamp(5, 100));
    Some(c)
}

static COMMANDS: Mutex<Vec<Command>> = Mutex::new(Vec::new());
static REPORT: Mutex<Option<String>> = Mutex::new(None);

pub fn on_tablet_command(p: &[u8]) {
    let Some(c) = parse(p) else {
        crate::log!("Bildschirm-Einstellung vom Tablet unlesbar – ignoriert");
        return;
    };
    if let Ok(mut q) = COMMANDS.lock() {
        if q.len() < 64 {
            q.push(c);
        }
    }
}

/// Neuer Stand für die Einstellungen auf dem Tablet (T_SCREEN), falls einer wartet.
pub fn take_report() -> Option<String> {
    REPORT.lock().ok()?.take()
}

fn report_json(
    (me, others, mirrored): (&Screen, &[Screen], bool),
    scale: Option<&Scale>,
    tablet: (u32, u32, u32),
    preset: Option<&ScreenPreset>,
    trial_left: Option<u64>,
    brightness: u32,
) -> String {
    let rect = |p: &Placement| serde_json::json!([p.x, p.y, p.width, p.height]);
    let modes: Vec<(u32, u32)> = crate::vdd::offered_modes(tablet.0, tablet.1, tablet.2)
        .iter()
        .map(|m| (m.0, m.1))
        .collect();
    serde_json::json!({
        "tablet": rect(&me.place),
        "screens": others.iter().map(|o| serde_json::json!({
            "rect": rect(&o.place), "name": o.name, "main": o.primary,
        })).collect::<Vec<_>>(),
        "mirrored": mirrored,
        "movable": !mirrored && !me.primary && !others.is_empty(),
        "modes": modes,
        "scales": scale.map(|s| s.offered.clone()).unwrap_or_default(),
        "scale": scale.map_or(0, |s| s.current),
        "recommended": scale.map_or(0, |s| s.recommended),
        // noch nie eingestellt: Vorschlag „immer beibehalten“
        "locked": preset.is_none_or(|p| p.locked),
        "saved": preset.is_some(),
        // Sekunden, bis ohne Antwort die alte Einstellung zurückkommt
        "trial": trial_left,
        "brightness": brightness,
    })
    .to_string()
}

// --- Überwachung während der Verbindung -------------------------------------------------

/// Setzt Einstellungen vom Tablet um und stellt die Voreinstellung wieder her, wenn Windows
/// sie ändert (Bildschirm an- oder abgesteckt, andere gemerkte Anordnung).
pub struct Keeper {
    stop: Arc<AtomicBool>,
}

/// So oft wird im selben Aufbau versucht, die Voreinstellung zu setzen, wenn Windows sie
/// nicht annimmt.
const MAX_TRIES: u32 = 3;

/// Übrige Bildschirme (Kennung, Größe) und Voreinstellung.
type Setup = (Vec<(String, u32, u32)>, ScreenPreset);

/// Bedenkzeit nach einer neuen Auflösung oder Skalierung.
const TRIAL: Duration = Duration::from_secs(15);

/// Neue Auflösung oder Skalierung auf Probe: gespeichert wird erst, wenn das Tablet „behalten“
/// meldet. Sonst kommt nach `TRIAL` die alte zurück – auch wenn das Tablet gar kein Bild zeigt.
struct Trial {
    preset: ScreenPreset,
    before: ScreenPreset,
    until: Instant,
}

struct State {
    serial: String,
    vd: VirtualDisplay,
    tablet: (u32, u32, u32),
    trial: Option<Trial>,
    sent: String,
    /// letzte Beobachtung: erst eingreifen, wenn sich nichts mehr bewegt
    seen: Option<(Vec<Screen>, Option<Scale>)>,
    /// Aufbau und Voreinstellung, für die `tries` zählt
    env: Option<Setup>,
    tries: u32,
}

impl Keeper {
    pub fn start(serial: &str, vd: VirtualDisplay, tablet: (u32, u32, u32)) -> Self {
        let stop = Arc::new(AtomicBool::new(false));
        let flag = stop.clone();
        if let Ok(mut q) = COMMANDS.lock() {
            q.clear();
        }
        take_report();
        let mut st = State {
            serial: serial.to_string(),
            vd,
            tablet,
            trial: None,
            sent: String::new(),
            seen: None,
            env: None,
            tries: 0,
        };
        std::thread::spawn(move || {
            let mut tick = 0u32;
            while !flag.load(Ordering::Relaxed) && !crate::state::shutdown() {
                std::thread::sleep(Duration::from_millis(100));
                tick += 1;
                let cmds = COMMANDS
                    .lock()
                    .map(|mut q| std::mem::take(&mut *q))
                    .unwrap_or_default();
                if !cmds.is_empty() {
                    for c in &cmds {
                        st.command(c);
                    }
                    st.sent.clear(); // Tablet wartet auf eine Antwort, auch wenn nichts anders ist
                    st.report();
                }
                if st.trial.as_ref().is_some_and(|t| Instant::now() >= t.until) {
                    crate::log!("Neue Anzeige nicht bestätigt – zurück zur vorherigen");
                    st.end_trial(false);
                }
                if tick.is_multiple_of(10) {
                    st.enforce();
                    st.report();
                }
            }
            // Verbindung endet ohne Antwort: ebenfalls zurück
            st.end_trial(false);
        });
        Keeper { stop }
    }
}

impl Drop for Keeper {
    fn drop(&mut self) {
        self.stop.store(true, Ordering::Relaxed);
    }
}

impl State {
    fn screens(&self) -> Option<(Screen, Vec<Screen>, bool)> {
        let (me, others) = split(&self.vd.device_name, display::screens())?;
        let mirrored = is_mirrored(&self.vd, &me, &others);
        Some((me, others, mirrored))
    }

    fn store(&self, p: &ScreenPreset) {
        crate::config::update(|c| {
            if let Some(d) = c.devices.get_mut(&self.serial) {
                d.screen = Some(p.clone());
            }
        });
    }

    fn command(&mut self, c: &Command) {
        if let Some(keep) = c.keep {
            self.end_trial(keep);
        }
        if let Some(b) = c.brightness {
            // das Tablet hat sie schon selbst übernommen
            crate::config::update(|cfg| cfg.tablet_brightness = b);
        }
        if c.size.is_none() && c.scale.is_none() && c.pos.is_none() && c.locked.is_none() {
            return;
        }
        let Some((me, others, mirrored)) = self.screens() else {
            return;
        };
        if mirrored || self.trial.is_some() {
            return;
        }
        let scale = display::scale_of(&self.vd.device_name).map(|s| s.current);
        let before = base_preset(preset_of(&self.serial), &me, &others, scale);
        let Some(next) = next_preset(before.clone(), c, &me, &others, self.tablet) else {
            return;
        };
        if needs_trial(&next, &before, &me) {
            self.trial = Some(Trial {
                preset: next.clone(),
                before,
                until: Instant::now() + TRIAL,
            });
        } else {
            self.store(&next);
        }
        apply(&self.vd, self.tablet, &next);
        self.seen = None;
    }

    fn end_trial(&mut self, keep: bool) {
        let Some(t) = self.trial.take() else {
            return;
        };
        if keep {
            self.store(&t.preset);
        } else {
            apply(&self.vd, self.tablet, &t.before);
        }
        self.seen = None;
        self.sent.clear();
    }

    /// Was gerade durchgesetzt wird: die Anzeige auf Probe, sonst die gespeicherte.
    fn enforced(&self) -> Option<ScreenPreset> {
        match &self.trial {
            Some(t) => Some(t.preset.clone()).filter(|p| p.locked),
            None => locked_preset(&self.serial),
        }
    }

    fn enforce(&mut self) {
        let Some(p) = self.enforced() else {
            self.seen = None;
            return;
        };
        let Some((me, others, false)) = self.screens() else {
            self.seen = None;
            return;
        };
        let scale = display::scale_of(&self.vd.device_name);
        if !deviates(&p, &me, &others, scale.as_ref(), self.tablet) {
            self.tries = 0;
            self.seen = None;
            return;
        }
        let env = (
            others
                .iter()
                .map(|o| (o.id.clone(), o.place.width, o.place.height))
                .collect::<Vec<_>>(),
            p.clone(),
        );
        if self.env.as_ref() != Some(&env) {
            self.env = Some(env);
            self.tries = 0;
        }
        let mut now = others;
        now.push(me);
        let now = Some((now, scale));
        if self.seen != now {
            self.seen = now;
            return;
        }
        if self.tries >= MAX_TRIES {
            return;
        }
        self.tries += 1;
        apply(&self.vd, self.tablet, &p);
        self.seen = None;
        if self.tries == MAX_TRIES {
            crate::log!("Windows nimmt die Bildschirm-Voreinstellung in diesem Aufbau nicht an – kein weiterer Versuch");
        }
    }

    fn report(&mut self) {
        let Some((me, others, mirrored)) = self.screens() else {
            return;
        };
        let j = report_json(
            (&me, &others, mirrored),
            display::scale_of(&self.vd.device_name).as_ref(),
            self.tablet,
            self.trial
                .as_ref()
                .map(|t| t.preset.clone())
                .or_else(|| preset_of(&self.serial))
                .as_ref(),
            self.trial.as_ref().map(|t| {
                t.until
                    .saturating_duration_since(Instant::now())
                    .as_millis()
                    .div_ceil(1000) as u64
            }),
            crate::config::current().tablet_brightness.clamp(5, 100),
        );
        if j != self.sent {
            if let Ok(mut g) = REPORT.lock() {
                *g = Some(j.clone());
            }
            self.sent = j;
        }
    }
}

/// Weicht Windows von der Voreinstellung ab?
fn deviates(
    p: &ScreenPreset,
    me: &Screen,
    others: &[Screen],
    scale: Option<&Scale>,
    tablet: (u32, u32, u32),
) -> bool {
    let (w, h) = preset_mode(p, tablet).map_or((me.place.width, me.place.height), |m| (m.0, m.1));
    (w, h) != (me.place.width, me.place.height)
        || preset_position(p, me, others, w, h).is_some_and(|xy| xy != (me.place.x, me.place.y))
        || p.scale
            .zip(scale)
            .and_then(|(want, s)| scale_target(want, &s.offered).map(|t| t != s.current))
            .unwrap_or(false)
}

/// Ausgangspunkt für Änderungen: die durchgesetzte Voreinstellung, sonst der jetzige Stand in
/// Windows. Beim ersten Mal wird sie gleich festgesetzt.
fn base_preset(
    saved: Option<ScreenPreset>,
    me: &Screen,
    others: &[Screen],
    scale: Option<u32>,
) -> ScreenPreset {
    let locked = saved.as_ref().is_none_or(|p| p.locked);
    match saved {
        Some(p) if p.locked => p,
        _ => ScreenPreset {
            locked,
            width: me.place.width,
            height: me.place.height,
            scale,
            position: if me.primary {
                None
            } else {
                snap_exact(me, others)
            },
        },
    }
}

/// Ändert sich die Auflösung oder Skalierung, könnte die Anzeige unbrauchbar werden → nachfragen.
fn needs_trial(next: &ScreenPreset, before: &ScreenPreset, me: &Screen) -> bool {
    (next.width, next.height) != (me.place.width, me.place.height)
        || next.scale != before.scale
}

/// Voreinstellung nach einer Einstellung vom Tablet; None = nichts zu tun.
fn next_preset(
    mut p: ScreenPreset,
    c: &Command,
    me: &Screen,
    others: &[Screen],
    tablet: (u32, u32, u32),
) -> Option<ScreenPreset> {
    let mut changed = false;
    if let Some(l) = c.locked {
        p.locked = l;
        changed = true;
    }
    if let Some((w, h)) = c.size {
        let offered = crate::vdd::offered_modes(tablet.0, tablet.1, tablet.2);
        if offered.iter().any(|m| (m.0, m.1) == (w, h)) {
            (p.width, p.height) = (w, h);
            changed = true;
        }
    }
    if let Some(s) = c.scale.filter(|s| display::SCALES.contains(s)) {
        p.scale = Some(s);
        changed = true;
    }
    if let Some((x, y)) = c.pos.filter(|_| !me.primary) {
        if let Some(r) = snap(x, y, p.width, p.height, others) {
            p.position = Some(r);
            changed = true;
        }
    }
    changed.then_some(p)
}

/// Jetzige Lage als Voreinstellung, ohne Einrasten: Kante, die das Tablet berührt.
fn snap_exact(me: &Screen, others: &[Screen]) -> Option<Relative> {
    let m = &me.place;
    others.iter().find_map(|o| {
        let q = &o.place;
        if !m.touches(q) {
            return None;
        }
        let (side, offset) = if m.right() == q.x {
            (Side::Left, m.y - q.y)
        } else if q.right() == m.x {
            (Side::Right, m.y - q.y)
        } else if m.bottom() == q.y {
            (Side::Above, m.x - q.x)
        } else {
            (Side::Below, m.x - q.x)
        };
        Some(Relative {
            anchor: o.id.clone(),
            side,
            offset,
        })
    })
}

#[cfg(test)]
mod tests {
    use super::*;

    const TABLET: (u32, u32, u32) = (2000, 1200, 60);

    fn screen(id: &str, x: i32, y: i32, w: u32, h: u32, primary: bool) -> Screen {
        Screen {
            device: format!(r"\\.\{id}"),
            id: format!(r"\\?\DISPLAY#{id}#5&1&0&UID1#{{x}}"),
            name: id.into(),
            place: Placement {
                x,
                y,
                width: w,
                height: h,
            },
            primary,
        }
    }

    fn laptop() -> Screen {
        screen("LAP", 0, 0, 1920, 1080, true)
    }

    fn preset(anchor: &Screen, side: Side, offset: i32) -> ScreenPreset {
        ScreenPreset {
            locked: true,
            width: 2000,
            height: 1200,
            scale: Some(150),
            position: Some(Relative {
                anchor: anchor.id.clone(),
                side,
                offset,
            }),
        }
    }

    /// Der Kern der Voreinstellung: andere Bildschirme, gleiche Lage am Nachbarn.
    #[test]
    fn same_side_in_every_setup() {
        let r = preset(&laptop(), Side::Left, 100).position.unwrap();
        assert_eq!(resolve(&r, 2000, 1200, &[laptop()]), Some((-2000, 100)));
        // zusätzlicher Bildschirm rechts: Tablet bleibt links
        let dell = screen("DEL", 1920, 0, 2560, 1440, false);
        assert_eq!(
            resolve(&r, 2000, 1200, &[laptop(), dell]),
            Some((-2000, 100))
        );
        // Nachbar fehlt: dieselbe Seite des Hauptbildschirms
        let office = screen("OFF", 0, 0, 3840, 2160, true);
        assert_eq!(resolve(&r, 2000, 1200, &[office]), Some((-2000, 100)));
        assert_eq!(resolve(&r, 2000, 1200, &[]), None);
    }

    #[test]
    fn moves_outwards_when_occupied() {
        let r = preset(&laptop(), Side::Right, 0).position.unwrap();
        let a = screen("AAA", 1920, 0, 2560, 1440, false);
        let b = screen("BBB", 4480, 0, 1920, 1080, false);
        assert_eq!(resolve(&r, 2000, 1200, &[b, laptop(), a]), Some((6400, 0)));
        // darüber belegt
        let r = preset(&laptop(), Side::Above, 0).position.unwrap();
        let top = screen("TOP", 0, -1440, 2560, 1440, false);
        assert_eq!(resolve(&r, 2000, 1200, &[laptop(), top]), Some((0, -2640)));
    }

    #[test]
    fn same_model_on_other_port() {
        let r = preset(&screen("DEL", 0, 0, 1, 1, false), Side::Below, 0)
            .position
            .unwrap();
        let mut dell = screen("DEL", 1920, 0, 2560, 1440, false);
        dell.id = r"\\?\DISPLAY#DEL#7&9&0&UID8#{x}".into();
        assert_eq!(
            resolve(&r, 2000, 1200, &[laptop(), dell]),
            Some((1920, 1440))
        );
    }

    /// Ein kleinerer Nachbar darf nie eine Lücke erzeugen.
    #[test]
    fn always_touches_a_screen() {
        for side in [Side::Left, Side::Right, Side::Above, Side::Below] {
            for offset in [-9000, -1199, 0, 700, 9000] {
                let r = preset(&laptop(), side, offset).position.unwrap();
                let (x, y) = resolve(&r, 1000, 600, &[laptop()]).unwrap();
                let p = Placement {
                    x,
                    y,
                    width: 1000,
                    height: 600,
                };
                assert!(p.touches(&laptop().place), "{side:?} {offset}");
                assert!(!p.overlaps(&laptop().place));
            }
        }
    }

    #[test]
    fn drop_snaps_to_free_edge() {
        let s = [laptop(), screen("DEL", 1920, 0, 2560, 1440, false)];
        // knapp neben „oben bündig“ links vom Laptop
        let r = snap(-2100, 40, 2000, 1200, &s).unwrap();
        assert_eq!((r.side, r.offset), (Side::Left, 0));
        // mitten auf dem Dell losgelassen: freie Kante, nie überlappend
        let r = snap(2200, 100, 2000, 1200, &s).unwrap();
        let (x, y) = resolve(&r, 2000, 1200, &s).unwrap();
        let p = Placement {
            x,
            y,
            width: 2000,
            height: 1200,
        };
        assert!(s.iter().all(|o| !p.overlaps(&o.place)));
        assert!(s.iter().any(|o| p.touches(&o.place)));
        assert_eq!(snap(0, 0, 2000, 1200, &[]), None);
    }

    fn change(saved: Option<ScreenPreset>, json: &str, me: &Screen) -> Option<ScreenPreset> {
        let s = [laptop()];
        let c = parse(json.as_bytes()).unwrap();
        next_preset(base_preset(saved, me, &s, Some(150)), &c, me, &s, TABLET)
    }

    #[test]
    fn first_change_creates_locked_preset() {
        let me = screen("TAB", 1920, 30, 2000, 1200, false);
        let p = change(None, r#"{"scale":175}"#, &me).unwrap();
        assert!(p.locked);
        assert_eq!((p.width, p.height, p.scale), (2000, 1200, Some(175)));
        let r = p.position.clone().unwrap();
        assert_eq!((r.side, r.offset), (Side::Right, 30));

        // festgesetzt: nur das Geänderte ändert sich, auch wenn Windows gerade abweicht
        let elsewhere = screen("TAB", 0, -1200, 2000, 1200, false);
        let q = change(Some(p), r#"{"size":[1600,960]}"#, &elsewhere).unwrap();
        assert_eq!((q.width, q.height, q.scale), (1600, 960, Some(175)));
        assert_eq!(q.position, Some(r));

        // ausgeschaltet bleibt ausgeschaltet, bis der Schalter wieder an ist
        let q = change(Some(q), r#"{"locked":false}"#, &elsewhere).unwrap();
        assert!(!q.locked);
        let q = change(Some(q), r#"{"scale":100}"#, &elsewhere).unwrap();
        assert!(!q.locked);
        assert_eq!(q.position.unwrap().side, Side::Above);
    }

    /// „Anwenden“ schickt alles auf einmal; die Lage gilt für die neue Größe.
    #[test]
    fn applies_everything_at_once() {
        let me = screen("TAB", 1920, 0, 2000, 1200, false);
        let j = r#"{"size":[1600,960],"scale":125,"pos":[-1600,120],"locked":true}"#;
        let p = change(None, j, &me).unwrap();
        assert_eq!((p.width, p.height, p.scale), (1600, 960, Some(125)));
        let r = p.position.unwrap();
        // unten bündig: 1080 - 960
        assert_eq!((r.side, r.offset), (Side::Left, 120));
    }

    #[test]
    fn asks_only_when_picture_changes() {
        let me = screen("TAB", 1920, 0, 2000, 1200, false);
        let before = base_preset(None, &me, &[laptop()], Some(150));
        let ask = |j: &str| needs_trial(&change(None, j, &me).unwrap(), &before, &me);
        assert!(ask(r#"{"size":[1600,960]}"#));
        assert!(ask(r#"{"scale":175}"#));
        assert!(!ask(r#"{"pos":[-2000,0],"locked":true}"#));
        assert!(!ask(r#"{"locked":false}"#));
    }

    #[test]
    fn rejects_bad_commands() {
        let me = screen("TAB", 1920, 0, 2000, 1200, false);
        for j in [r#"{"size":[1,1]}"#, r#"{"scale":133}"#, r#"{"keep":true}"#] {
            assert_eq!(change(None, j, &me), None);
        }
        assert_eq!(parse(b"kein json"), None);
        assert_eq!(parse(&vec![b' '; 2000]), None);
        assert_eq!(parse(br#"{"brightness":0}"#).unwrap().brightness, Some(5));
    }

    #[test]
    fn detects_deviation() {
        let p = preset(&laptop(), Side::Right, 0);
        let s = |current| Scale {
            offered: vec![100, 125, 150, 175],
            current,
            recommended: 150,
        };
        let at = |x, y, w, h| screen("TAB", x, y, w, h, false);
        let dev = |me: &Screen, sc| deviates(&p, me, &[laptop()], Some(&s(sc)), TABLET);
        assert!(!dev(&at(1920, 0, 2000, 1200), 150));
        assert!(dev(&at(1920, 0, 2000, 1200), 125));
        assert!(dev(&at(-2000, 0, 2000, 1200), 150));
        assert!(dev(&at(1920, 0, 1600, 960), 150));
        // Tablet ist Hauptbildschirm: Lage nicht erzwingbar
        let mut main = at(0, 0, 2000, 1200);
        main.primary = true;
        assert!(!dev(&main, 150));
    }

    #[test]
    fn scale_falls_back_to_offered() {
        assert_eq!(scale_target(200, &[100, 125, 150]), Some(150));
        assert_eq!(scale_target(125, &[100, 125, 150]), Some(125));
        assert_eq!(scale_target(100, &[]), None);
    }

    #[test]
    fn preset_survives_the_settings_file() {
        let mut c = crate::config::Config::default();
        c.devices.insert(
            "R52".into(),
            crate::config::KnownDevice {
                name: "Tab".into(),
                use_as_display: true,
                decoder_prompt: None,
                stream_fallback: None,
                webcam_camera: Some("1".into()),
                screen: Some(preset(&laptop(), Side::Below, -40)),
            },
        );
        let s = toml::to_string_pretty(&c).unwrap();
        let back: crate::config::Config = toml::from_str(&s).unwrap();
        assert_eq!(back.devices, c.devices);
    }
}
