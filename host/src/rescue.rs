//! Eingefrorene adb-Verbindung wiederbeleben.
//!
//! Manchmal steckt das Tablet noch und Windows sieht seine adb-Schnittstelle, aber adb
//! bekommt keine Antwort mehr: Der adb-Dienst auf dem Tablet liest nicht weiter. Dann ist
//! es aus der Geräteliste verschwunden oder bleibt „offline“, und weder `adb reconnect` noch
//! ein neuer adb-Server helfen – nur neu anstecken. Dasselbe erreicht ein Neustart des
//! USB-Geräts in Windows (wie im Geräte-Manager aus- und einschalten). Das braucht
//! Administratorrechte und läuft deshalb über den Hilfsdienst (`tablet-reset`).

use crate::win::{from_wide, wide};
use anyhow::{bail, Result};
use std::mem::{size_of, zeroed};
use std::ptr::{null, null_mut};
use std::time::{Duration, Instant};
use windows_sys::Win32::Devices::DeviceAndDriverInstallation::{
    CM_Get_Device_IDW, CM_Get_Parent, SetupDiCallClassInstaller, SetupDiCreateDeviceInfoList,
    SetupDiDestroyDeviceInfoList, SetupDiEnumDeviceInfo, SetupDiGetClassDevsW,
    SetupDiGetDeviceInstallParamsW, SetupDiGetDeviceRegistryPropertyW, SetupDiOpenDeviceInfoW,
    SetupDiSetClassInstallParamsW, CR_SUCCESS, DICS_FLAG_CONFIGSPECIFIC, DICS_PROPCHANGE,
    DIF_PROPERTYCHANGE, DIGCF_ALLCLASSES, DIGCF_PRESENT, DI_NEEDREBOOT, DI_NEEDRESTART, HDEVINFO,
    SPDRP_COMPATIBLEIDS, SP_CLASSINSTALL_HEADER, SP_DEVINFO_DATA, SP_DEVINSTALL_PARAMS_W,
    SP_PROPCHANGE_PARAMS,
};

// ---------------------------------------------------------------- Wann eingreifen

/// So lange darf adb das Tablet vermissen, bevor eingegriffen wird (kurze Aussetzer und
/// ein Neustart des adb-Servers erledigen sich von selbst).
const GRACE: Duration = Duration::from_secs(3);
/// Zeit für das Tablet, sich nach einem Neustart des USB-Geräts zurückzumelden.
const SPACING: Duration = Duration::from_secs(8);
const MAX_TRIES: u32 = 3;
/// So lange muss die Verbindung halten, bis die Versuche wieder von vorn zählen.
const STABLE: Duration = Duration::from_secs(60);

#[derive(Debug, PartialEq, Eq, Clone, Copy)]
pub enum Step {
    /// nichts zu tun: adb erreicht das Tablet, oder es ist abgezogen
    Idle,
    /// eingefroren, noch abwarten
    Wait,
    /// jetzt das USB-Gerät neu starten
    Reset,
    /// alle Versuche vergeblich
    GiveUp,
}

/// Überwachung eines Tablets.
#[derive(Default)]
pub struct Rescue {
    ok_since: Option<Instant>,
    due: Option<Instant>,
    tries: u32,
}

impl Rescue {
    /// Einmal je Durchlauf. `adb_ok`: adb hat Antwort vom Tablet. `plugged` (nur gefragt,
    /// wenn nicht): Sieht Windows die adb-Schnittstelle des Tablets noch?
    pub fn step(&mut self, now: Instant, adb_ok: bool, plugged: impl FnOnce() -> bool) -> Step {
        if adb_ok {
            let since = *self.ok_since.get_or_insert(now);
            if now.duration_since(since) >= STABLE {
                self.tries = 0;
            }
            self.due = None;
            return Step::Idle;
        }
        self.ok_since = None;
        if !plugged() {
            // abgezogen oder USB-Debugging aus. `tries` bleibt: Beim Neustart des Geräts
            // fehlt es selbst kurz, das darf die Zählung nicht zurücksetzen.
            self.due = None;
            return Step::Idle;
        }
        let due = *self.due.get_or_insert(now + GRACE);
        if self.tries >= MAX_TRIES && now >= due {
            return Step::GiveUp;
        }
        if now < due {
            return Step::Wait;
        }
        self.tries += 1;
        self.due = Some(now + SPACING);
        Step::Reset
    }
}

// ---------------------------------------------------------------- Gerät finden

/// Seriennummer aus `USB\VID_17EF&PID_201C\SERIAL`; None bei Teilgeräten (`…&MI_01\…`)
/// und allem, was nicht am USB hängt.
fn serial_of(instance: &str) -> Option<&str> {
    let mut p = instance.split('\\');
    let (bus, ids, serial) = (p.next()?, p.next()?, p.next()?);
    (p.next().is_none()
        && bus.eq_ignore_ascii_case("USB")
        && ids.to_ascii_uppercase().starts_with("VID_")
        && !ids.to_ascii_uppercase().contains("&MI_"))
    .then_some(serial)
}

/// Kennung der adb-Schnittstelle (Klasse FF, Unterklasse 42, Protokoll 01).
fn is_adb(compatible: &[String]) -> bool {
    compatible
        .iter()
        .any(|c| c.eq_ignore_ascii_case(r"USB\Class_FF&SubClass_42&Prot_01"))
}

unsafe fn compatible_ids(devs: HDEVINFO, info: &SP_DEVINFO_DATA) -> Vec<String> {
    let mut buf = vec![0u16; 2048];
    if SetupDiGetDeviceRegistryPropertyW(
        devs,
        info,
        SPDRP_COMPATIBLEIDS,
        null_mut(),
        buf.as_mut_ptr() as *mut u8,
        (buf.len() * 2) as u32,
        null_mut(),
    ) == 0
    {
        return Vec::new();
    }
    buf.split(|&c| c == 0)
        .filter(|s| !s.is_empty())
        .map(String::from_utf16_lossy)
        .collect()
}

unsafe fn instance_id(devinst: u32) -> Option<String> {
    let mut buf = [0u16; 201]; // MAX_DEVICE_ID_LEN + 1
    (CM_Get_Device_IDW(devinst, buf.as_mut_ptr(), 200, 0) == CR_SUCCESS).then(|| from_wide(&buf))
}

/// Angestecktes USB-Gerät mit dieser Seriennummer, das eine adb-Schnittstelle hat. Bietet
/// das Tablet mehrere Funktionen an (z. B. auch Dateiübertragung), ist es das ganze Gerät.
fn find(serial: &str) -> Option<String> {
    let usb = wide("USB");
    let mut hit = None;
    unsafe {
        let devs = SetupDiGetClassDevsW(
            null(),
            usb.as_ptr(),
            null_mut(),
            DIGCF_ALLCLASSES | DIGCF_PRESENT,
        );
        if devs == -1 {
            return None;
        }
        let mut info: SP_DEVINFO_DATA = zeroed();
        info.cbSize = size_of::<SP_DEVINFO_DATA>() as u32;
        let mut i = 0;
        while hit.is_none() && SetupDiEnumDeviceInfo(devs, i, &mut info) != 0 {
            i += 1;
            if !is_adb(&compatible_ids(devs, &info)) {
                continue;
            }
            let mut parent = 0u32;
            let whole = instance_id(info.DevInst)
                .filter(|id| serial_of(id).is_some())
                .or_else(|| {
                    (CM_Get_Parent(&mut parent, info.DevInst, 0) == CR_SUCCESS)
                        .then(|| instance_id(parent))
                        .flatten()
                });
            hit = whole.filter(|id| serial_of(id).is_some_and(|s| s.eq_ignore_ascii_case(serial)));
        }
        SetupDiDestroyDeviceInfoList(devs);
    }
    hit
}

/// Sieht Windows die adb-Schnittstelle dieses Tablets? (ohne Administratorrechte)
pub fn plugged(serial: &str) -> bool {
    find(serial).is_some()
}

// ---------------------------------------------------------------- Neu starten (Dienst)

/// Startet das USB-Gerät des Tablets neu. Nur Geräte mit adb-Schnittstelle.
pub fn restart(serial: &str) -> Result<()> {
    let Some(id) = find(serial) else {
        bail!("kein USB-Gerät mit adb-Schnittstelle für {serial}");
    };
    let id_w = wide(&id);
    unsafe {
        let devs = SetupDiCreateDeviceInfoList(null(), null_mut());
        if devs == -1 {
            bail!("Geräteliste: {}", std::io::Error::last_os_error());
        }
        let mut info: SP_DEVINFO_DATA = zeroed();
        info.cbSize = size_of::<SP_DEVINFO_DATA>() as u32;
        let mut p: SP_PROPCHANGE_PARAMS = zeroed();
        p.ClassInstallHeader.cbSize = size_of::<SP_CLASSINSTALL_HEADER>() as u32;
        p.ClassInstallHeader.InstallFunction = DIF_PROPERTYCHANGE;
        p.StateChange = DICS_PROPCHANGE;
        p.Scope = DICS_FLAG_CONFIGSPECIFIC;
        let ok = SetupDiOpenDeviceInfoW(devs, id_w.as_ptr(), null_mut(), 0, &mut info) != 0
            && SetupDiSetClassInstallParamsW(
                devs,
                &info,
                &p.ClassInstallHeader,
                size_of::<SP_PROPCHANGE_PARAMS>() as u32,
            ) != 0
            && SetupDiCallClassInstaller(DIF_PROPERTYCHANGE, devs, &info) != 0;
        let err = std::io::Error::last_os_error();
        let mut ip: SP_DEVINSTALL_PARAMS_W = zeroed();
        ip.cbSize = size_of::<SP_DEVINSTALL_PARAMS_W>() as u32;
        let reboot = ok
            && SetupDiGetDeviceInstallParamsW(devs, &info, &mut ip) != 0
            && ip.Flags & (DI_NEEDREBOOT | DI_NEEDRESTART) != 0;
        SetupDiDestroyDeviceInfoList(devs);
        if !ok {
            bail!("{id} neu starten: {err}");
        }
        if reboot {
            bail!("{id}: Windows verschiebt den Neustart des Geräts (noch in Benutzung)");
        }
    }
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;

    const S: Duration = Duration::from_secs(1);

    #[test]
    fn frozen_tablet_is_reset_after_grace() {
        let (mut r, t) = (Rescue::default(), Instant::now());
        assert_eq!(r.step(t, true, || unreachable!()), Step::Idle);
        assert_eq!(r.step(t + S, false, || true), Step::Wait);
        assert_eq!(r.step(t + 3 * S, false, || true), Step::Wait);
        assert_eq!(r.step(t + 4 * S, false, || true), Step::Reset);
        // Gerät fehlt beim Neustart kurz, dann antwortet es wieder
        assert_eq!(r.step(t + 5 * S, false, || false), Step::Idle);
        assert_eq!(r.step(t + 6 * S, true, || unreachable!()), Step::Idle);
    }

    #[test]
    fn short_dropout_and_unplugging_are_left_alone() {
        let (mut r, t) = (Rescue::default(), Instant::now());
        assert_eq!(r.step(t, false, || true), Step::Wait);
        assert_eq!(r.step(t + 2 * S, true, || unreachable!()), Step::Idle);
        // neuer Aussetzer: die Wartezeit beginnt von vorn
        assert_eq!(r.step(t + 4 * S, false, || true), Step::Wait);
        for i in 5..100 {
            assert_eq!(r.step(t + i * S, false, || false), Step::Idle);
        }
    }

    #[test]
    fn gives_up_instead_of_resetting_forever() {
        let (mut r, t) = (Rescue::default(), Instant::now());
        let steps: Vec<Step> = (0..120).map(|i| r.step(t + i * S, false, || true)).collect();
        assert_eq!(steps.iter().filter(|s| **s == Step::Reset).count(), 3);
        assert_eq!(steps.last(), Some(&Step::GiveUp));
        // Nur kurz wieder da: keine neuen Versuche. Erst nach einer stabilen Minute.
        let t = t + 120 * S;
        assert_eq!(r.step(t, true, || unreachable!()), Step::Idle);
        r.step(t + S, false, || true);
        assert_eq!(r.step(t + 5 * S, false, || true), Step::GiveUp);
        r.step(t + 10 * S, true, || unreachable!());
        r.step(t + 70 * S, true, || unreachable!());
        r.step(t + 71 * S, false, || true);
        assert_eq!(r.step(t + 75 * S, false, || true), Step::Reset);
    }

    #[test]
    fn only_whole_usb_devices() {
        assert_eq!(serial_of(r"USB\VID_17EF&PID_201C\TAB0123"), Some("TAB0123"));
        assert_eq!(serial_of(r"USB\VID_17EF&PID_7F21&MI_01\7&119BED0A&0&0001"), None);
        assert_eq!(serial_of(r"USB\ROOT_HUB30\4&84AAC64&0&0"), None);
        assert_eq!(serial_of(r"PCI\VEN_8086&DEV_461D\3&11583659"), None);
    }

    #[test]
    fn only_adb_interfaces() {
        let ids = |s: &[&str]| s.iter().map(|s| s.to_string()).collect::<Vec<_>>();
        assert!(is_adb(&ids(&[
            r"USB\MS_COMP_WINUSB",
            r"USB\Class_ff&SubClass_42&Prot_01"
        ])));
        assert!(!is_adb(&ids(&[r"USB\Class_03&SubClass_01&Prot_01"])));
        assert!(!is_adb(&[]));
    }

    /// Mit echtem Tablet: `USBCD_TEST_SERIAL=… cargo test real_tablet -- --ignored`.
    /// Mit `USBCD_TEST_RESET=1` (als Administrator) wird es wirklich neu gestartet.
    #[test]
    #[ignore = "braucht ein angestecktes Tablet"]
    fn real_tablet() {
        let serial = std::env::var("USBCD_TEST_SERIAL").unwrap();
        assert!(plugged(&serial));
        assert!(!plugged("GIBTESNICHT"));
        if std::env::var("USBCD_TEST_RESET").is_ok() {
            restart(&serial).unwrap();
        }
    }
}
