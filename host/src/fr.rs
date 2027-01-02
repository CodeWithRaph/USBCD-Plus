//! Französische Texte, gesucht über den englischen Text aus `tr(deutsch, englisch)`.
//!
//! So bleiben die Aufrufe von `tr` zweisprachig und unverändert. Fehlt hier ein Text, erscheint
//! er auf Englisch; der Test unten sammelt alle Aufrufe ein und meldet jede Lücke.
//! `\u{a0}` = geschütztes Leerzeichen vor : ? ! % und in « ».

#[rustfmt::skip]
pub fn text(en: &str) -> Option<&'static str> {
    Some(match en {
        "no tablet speaker found – VB-CABLE missing, run the USBCD setup again" =>
            "aucun haut-parleur de tablette trouvé – VB-CABLE manque, relancer l'installation d'USBCD",
        "Front camera (selfie)" =>
            "Caméra avant (selfie)",
        "Rear camera" =>
            "Caméra arrière",
        "ultra-wide" =>
            "ultra grand-angle",
        "telephoto" =>
            "téléobjectif",
        "Camera access denied on the tablet" =>
            "Accès à la caméra refusé sur la tablette",
        "For the webcam to show a picture: on the tablet, open Settings → Apps → USBCD → Permissions and allow Camera." =>
            "Pour que la webcam affiche une image\u{a0}: sur la tablette, ouvrir Paramètres → Applications → USBCD → Autorisations et autoriser l'appareil photo.",
        "This Windows version has no virtual cameras (Windows 11 or newer)" =>
            "Cette version de Windows ne gère pas les caméras virtuelles (Windows 11 ou plus récent)",
        "Webcam turned on" =>
            "Webcam activée",
        "Choose it as the camera in Teams, Discord, Zoom or the browser:" =>
            "À choisir comme caméra dans Teams, Discord, Zoom ou le navigateur\u{a0}:",
        "The tablet camera only runs while an app uses it." =>
            "La caméra de la tablette ne fonctionne que lorsqu'une application l'utilise.",
        "Webcam not available" =>
            "Webcam indisponible",
        "The USBCD camera could not be created" =>
            "La caméra USBCD n'a pas pu être créée",
        "Tablet switched off" =>
            "Tablette éteinte",
        "Switch on again: USBCD menu › Switch tablet back on" =>
            "Rallumer\u{a0}: menu USBCD › Rallumer la tablette",
        "Tablet not connected" =>
            "Tablette non connectée",
        "Connect the tablet to the PC via USB-C" =>
            "Relier la tablette au PC en USB-C",
        "Starting camera …" =>
            "Démarrage de la caméra…",
        "Please allow camera access on the tablet" =>
            "Autoriser l'accès à la caméra sur la tablette",
        "Camera access not allowed on the tablet" =>
            "Accès à la caméra non autorisé sur la tablette",
        "Tablet: Settings › Apps › USBCD › Permissions › Camera" =>
            "Tablette\u{a0}: Paramètres › Applications › USBCD › Autorisations › Appareil photo",
        "This tablet has no front camera" =>
            "Cette tablette n'a pas de caméra avant",
        "Pick another camera: USBCD menu › Camera for the webcam" =>
            "Choisir une autre caméra\u{a0}: menu USBCD › Caméra pour la webcam",
        "Tablet camera not available" =>
            "Caméra de la tablette indisponible",
        "Another app on the tablet may be using the camera" =>
            "Une autre application de la tablette utilise peut-être la caméra",
        "Security warning" =>
            "Avertissement de sécurité",
        "Another program occupies the USBCD webcam connection. The webcam stays off. Please check for unknown programs." =>
            "Un autre programme occupe la connexion webcam d'USBCD. La webcam reste désactivée. Vérifiez qu'aucun programme inconnu ne tourne.",
        "USBCD Tablet Speakers" =>
            "USBCD Tablette (haut-parleurs)",
        "There is not enough free storage on the tablet to install the USBCD app. Please free up space in Settings under “Storage”, for example by deleting apps, photos or videos, and reconnect the tablet." =>
            "Il n'y a pas assez d'espace libre sur la tablette pour installer l'application USBCD. Libérez de la place dans Paramètres, «\u{a0}Stockage\u{a0}», par exemple en supprimant des applications, des photos ou des vidéos, puis rebranchez la tablette.",
        "The installed USBCD app does not match this version. Please uninstall it on the tablet and reconnect the tablet." =>
            "L'application USBCD installée ne correspond pas à cette version. Désinstallez-la sur la tablette, puis rebranchez la tablette.",
        "The tablet did not respond for 5 minutes. Please check for an open prompt on it and turn off “Auto Blocker” (Settings → Security and privacy → Auto Blocker), including “Turn on automatically”. Then reconnect the tablet." =>
            "La tablette n'a pas répondu pendant 5 minutes. Vérifiez si une demande y est affichée et désactivez «\u{a0}Auto Blocker\u{a0}» (Paramètres → Sécurité et confidentialité → Blocage automatique), ainsi que sa réactivation automatique. Rebranchez ensuite la tablette.",
        "The tablet did not respond for 5 minutes. Please check for an open prompt on it and reconnect the tablet." =>
            "La tablette n'a pas répondu pendant 5 minutes. Vérifiez si une demande y est affichée, puis rebranchez la tablette.",
        "Samsung blocks the installation. Please turn off “Auto Blocker” (Settings → Security and privacy → Auto Blocker), including “Turn on automatically”, and reconnect the tablet." =>
            "Samsung bloque l'installation. Désactivez «\u{a0}Auto Blocker\u{a0}» (Paramètres → Sécurité et confidentialité → Blocage automatique), ainsi que sa réactivation automatique, puis rebranchez la tablette.",
        "The tablet does not allow installing over USB. Please confirm any open prompt on the tablet and turn on “Install via USB” in the developer options if it exists. Then reconnect the tablet." =>
            "La tablette n'autorise pas l'installation par USB. Confirmez la demande éventuellement affichée sur la tablette et activez «\u{a0}Installer via USB\u{a0}» dans les options pour les développeurs, si cette option existe. Rebranchez ensuite la tablette.",
        "The app could not be installed. Details: menu → “Open settings and log”." =>
            "L'application n'a pas pu être installée. Détails\u{a0}: menu → «\u{a0}Ouvrir les réglages et le journal\u{a0}».",
        "New device detected – confirm under “Devices” in the menu" =>
            "Nouvel appareil détecté – à confirmer dans le menu, sous «\u{a0}Appareils\u{a0}»",
        "New device detected" =>
            "Nouvel appareil détecté",
        "Use it as a second screen? This installs the USBCD app on it." =>
            "L'utiliser comme deuxième écran\u{a0}? L'application USBCD y sera installée.",
        "Use as screen" =>
            "Utiliser comme écran",
        "Never for this device" =>
            "Jamais pour cet appareil",
        "No tablet found" =>
            "Aucune tablette trouvée",
        "Please connect the tablet via USB-C. The first time, tap “Build number” 7 times on the tablet and turn on “USB debugging” in the developer options. Samsung: turn off “Auto Blocker” and “Turn on automatically”." =>
            "Reliez la tablette en USB-C. La première fois, touchez 7 fois «\u{a0}Numéro de build\u{a0}» (ou «\u{a0}Numéro de version\u{a0}») sur la tablette, puis activez «\u{a0}Débogage USB\u{a0}» dans les options pour les développeurs. Samsung\u{a0}: désactivez «\u{a0}Auto Blocker\u{a0}» (Blocage automatique) et sa réactivation automatique.",
        "Tablet is not responding" =>
            "La tablette ne répond plus",
        "The tablet is connected but no longer responds. Please unplug the USB cable and plug it in again. If that does not help, restart the tablet. USB debugging is already on." =>
            "La tablette est branchée mais ne répond plus. Débranchez puis rebranchez le câble USB. Si cela ne suffit pas, redémarrez la tablette. Le débogage USB est déjà activé.",
        "Tablet disconnected" =>
            "Tablette déconnectée",
        "The tablet monitor has been removed." =>
            "L'écran de la tablette a été retiré.",
        "Connecting tablet …" =>
            "Connexion de la tablette…",
        "Allow USB debugging on the tablet" =>
            "Autoriser le débogage USB sur la tablette",
        "Tablet detected – please allow" =>
            "Tablette détectée – autorisation requise",
        "Android device detected" =>
            "Appareil Android détecté",
        "On the tablet, confirm “Allow USB debugging?” with “Always allow from this computer”." =>
            "Sur la tablette, acceptez «\u{a0}Autoriser le débogage USB\u{a0}?\u{a0}» en cochant «\u{a0}Toujours autoriser sur cet ordinateur\u{a0}».",
        "To use it as a screen: confirm “Allow USB debugging?” on the device. Otherwise just ignore this." =>
            "Pour l'utiliser comme écran\u{a0}: acceptez «\u{a0}Autoriser le débogage USB\u{a0}?\u{a0}» sur l'appareil. Sinon, ignorez ce message.",
        "Tablet switched off – menu → “Switch tablet back on”" =>
            "Tablette éteinte – menu → «\u{a0}Rallumer la tablette\u{a0}»",
        "Updating the USBCD app" =>
            "Mise à jour de l'application USBCD",
        "Installing the USBCD app" =>
            "Installation de l'application USBCD",
        "Installing the USBCD app on the tablet …" =>
            "Installation de l'application USBCD sur la tablette…",
        "One moment – the app is being transferred to the tablet." =>
            "Un instant – l'application est transférée sur la tablette.",
        "App installation failed" =>
            "Échec de l'installation de l'application",
        "Tablet connected – USBCD app missing" =>
            "Tablette connectée – application USBCD absente",
        "USBCD app missing on the tablet" =>
            "Application USBCD absente de la tablette",
        "Please install the USBCD app on the tablet (run the USBCD setup again or Android Studio → Run)." =>
            "Installez l'application USBCD sur la tablette (relancer l'installation d'USBCD ou Android Studio → Run).",
        "Tablet connected – display stopped" =>
            "Tablette connectée – affichage arrêté",
        "Tablet display stopped" =>
            "Affichage sur la tablette arrêté",
        "To continue: USBCD icon → “Show on tablet”, or open the USBCD app on the tablet." =>
            "Pour reprendre\u{a0}: icône USBCD → «\u{a0}Afficher sur la tablette\u{a0}», ou ouvrir l'application USBCD sur la tablette.",
        "Tablet is not a separate screen yet" =>
            "La tablette n'est pas encore un écran séparé",
        "Windows is mirroring the display or only using the PC screen. “Extend displays” fixes this – like Windows key + P → Extend." =>
            "Windows duplique l'affichage ou n'utilise que l'écran du PC. «\u{a0}Étendre l'affichage\u{a0}» règle le problème – comme touche Windows + P → Étendre.",
        "Extend displays" =>
            "Étendre l'affichage",
        "Tablet cannot display the picture" =>
            "La tablette ne peut pas afficher l'image",
        "None of this tablet's decoders can decode the picture from the PC, not even at a lower resolution. Details: menu → “Open settings and log”." =>
            "Aucun décodeur de cette tablette ne peut lire l'image du PC, même dans une résolution plus basse. Détails\u{a0}: menu → «\u{a0}Ouvrir les réglages et le journal\u{a0}».",
        "Error – see log for details" =>
            "Erreur – détails dans le journal",
        "USBCD: transmission failed" =>
            "USBCD\u{a0}: échec de la transmission",
        "Retrying in 15 s. Details: menu → “Open settings and log”." =>
            "Nouvel essai dans 15 s. Détails\u{a0}: menu → «\u{a0}Ouvrir les réglages et le journal\u{a0}».",
        "The USBCD helper service is not running – please run the USBCD setup again" =>
            "Le service auxiliaire USBCD ne tourne pas – relancez l'installation d'USBCD",
        "Security warning: another program pretends to be the USBCD helper service" =>
            "Avertissement de sécurité\u{a0}: un autre programme se fait passer pour le service auxiliaire USBCD",
        "Turns the virtual tablet monitor on and off for USBCD. Accepts only fixed commands from the installed USBCD.exe." =>
            "Active et désactive l'écran virtuel de la tablette pour USBCD. N'accepte que des commandes fixes venant du programme USBCD.exe installé.",
        "Getting ready …" =>
            "Préparation…",
        "USBCD: cannot transmit the picture" =>
            "USBCD\u{a0}: impossible de transmettre l'image",
        "The bundled FFmpeg version is too old. Please rebuild and reinstall the USBCD setup." =>
            "La version de FFmpeg fournie est trop ancienne. Recompilez et réinstallez USBCD.",
        "FFmpeg is missing. Please run the USBCD setup again." =>
            "FFmpeg manque. Relancez l'installation d'USBCD.",
        "USBCD: helper service missing" =>
            "USBCD\u{a0}: service auxiliaire absent",
        "Waiting for tablet (connect via USB-C)" =>
            "En attente de la tablette (à relier en USB-C)",
        "Open log" =>
            "Ouvrir le journal",
        "Invalid display data from the tablet" =>
            "Données d'écran invalides reçues de la tablette",
        "The USBCD app on the tablet is outdated – please reconnect the tablet so it gets updated" =>
            "L'application USBCD de la tablette est trop ancienne – rebranchez la tablette pour la mettre à jour",
        "The USBCD app on the tablet rejects the sign-in. Please close the app on the tablet and reconnect the tablet." =>
            "L'application USBCD de la tablette refuse l'authentification. Fermez l'application sur la tablette, puis rebranchez la tablette.",
        "Security warning: another app on the tablet pretends to be USBCD. Nothing was transmitted. Please check the tablet for unknown apps." =>
            "Avertissement de sécurité\u{a0}: une autre application de la tablette se fait passer pour USBCD. Rien n'a été transmis. Vérifiez qu'il n'y a pas d'application inconnue sur la tablette.",
        "The USBCD app on the tablet does not respond – is the tablet unlocked?" =>
            "L'application USBCD de la tablette ne répond pas – la tablette est-elle déverrouillée\u{a0}?",
        "Connected" =>
            "Connecté",
        "Tablet connected" =>
            "Tablette connectée",
        "Sound on the tablet: Sound settings →" =>
            "Son sur la tablette\u{a0}: Paramètres de son →",
        "The tablet shows a copy of the PC screen" =>
            "La tablette affiche une copie de l'écran du PC",
        "Windows is mirroring the display (“Duplicate”). For a separate second screen: “Extend displays” – like Windows key + P → Extend." =>
            "Windows duplique l'affichage («\u{a0}Dupliquer\u{a0}»). Pour un deuxième écran séparé\u{a0}: «\u{a0}Étendre l'affichage\u{a0}» – comme touche Windows + P → Étendre.",
        "The virtual monitor does not appear – check display_match in usbcd.toml" =>
            "L'écran virtuel n'apparaît pas – vérifier display_match dans usbcd.toml",
        "The picture transmission (FFmpeg) keeps stopping – try encoder = \"software\" in usbcd.toml" =>
            "La transmission de l'image (FFmpeg) s'arrête sans cesse – essayer encoder = \"software\" dans usbcd.toml",
        "USBCD is free software under the GNU General Public License v3.0 or later. You may use, share and change it." =>
            "USBCD est un logiciel libre sous licence publique générale GNU v3.0 ou ultérieure. Vous pouvez l'utiliser, le partager et le modifier.",
        "USBCD comes with no warranty, to the extent permitted by law." =>
            "USBCD est fourni sans aucune garantie, dans les limites permises par la loi.",
        "Source code:" =>
            "Code source\u{a0}:",
        "Open the license texts (including the bundled components) now?" =>
            "Ouvrir maintenant les textes des licences (y compris ceux des composants fournis)\u{a0}?",
        "About USBCD" =>
            "À propos d'USBCD",
        "Data saver (10 Mbit/s)" =>
            "Économique (10 Mbit/s)",
        "Standard (automatic)" =>
            "Standard (automatique)",
        "High (40 Mbit/s)" =>
            "Élevée (40 Mbit/s)",
        "Maximum (constant quality, for powerful PCs)" =>
            "Maximale (qualité constante, pour PC puissants)",
        "Lossless still images (exact colours, for powerful PCs)" =>
            "Images fixes sans perte (couleurs exactes, pour PC puissants)",
        "Soft (little force needed)" =>
            "Douce (peu de force nécessaire)",
        "Linear (default)" =>
            "Linéaire (par défaut)",
        "Firm (finer at light pressure)" =>
            "Ferme (plus fine à faible pression)",
        "Right-click (default, also by clicking in the air)" =>
            "Clic droit (par défaut, aussi en cliquant au-dessus de l'écran)",
        "Eraser while held" =>
            "Gomme tant qu'elle est enfoncée",
        "New:" =>
            "Nouveau\u{a0}:",
        "use as screen" =>
            "utiliser comme écran",
        "never use" =>
            "ne jamais utiliser",
        "No devices connected yet" =>
            "Aucun appareil connecté pour l'instant",
        "Install update {v} …" =>
            "Installer la mise à jour {v}…",
        "What's new in {v}?" =>
            "Quoi de neuf dans la {v}\u{a0}?",
        "Show on tablet" =>
            "Afficher sur la tablette",
        "Devices" =>
            "Appareils",
        "Send sound to tablet" =>
            "Envoyer le son vers la tablette",
        "Touch and pen on the tablet" =>
            "Tactile et stylet sur la tablette",
        "Pen pressure" =>
            "Pression du stylet",
        "Pen side button" =>
            "Bouton latéral du stylet",
        "Info overlay on the tablet" =>
            "Afficher les infos techniques sur la tablette",
        "Turn tablet off and on with the PC screen" =>
            "Éteindre et rallumer la tablette avec l'écran du PC",
        "Tablet camera as webcam" =>
            "Caméra de la tablette comme webcam",
        "Camera for the webcam" =>
            "Caméra pour la webcam",
        "“Do not disturb” on the tablet while it is a monitor" =>
            "«\u{a0}Ne pas déranger\u{a0}» sur la tablette tant qu'elle sert d'écran",
        "Tablet volume buttons control the tablet speakers" =>
            "Les boutons de volume de la tablette règlent ses haut-parleurs",
        "Switch tablet back on" =>
            "Rallumer la tablette",
        "Switch tablet off (picture and sound)" =>
            "Éteindre la tablette (image et son)",
        "Picture quality" =>
            "Qualité de l'image",
        "Tablet brightness" =>
            "Luminosité de la tablette",
        "Sound settings (choose USBCD Tablet Speakers) …" =>
            "Paramètres de son (choisir USBCD Tablette)…",
        "Display settings …" =>
            "Paramètres d'affichage…",
        "Open settings and log" =>
            "Ouvrir les réglages et le journal",
        "Start automatically at sign-in" =>
            "Démarrer automatiquement à l'ouverture de session",
        "Check for updates automatically" =>
            "Rechercher les mises à jour automatiquement",
        "Support USBCD" =>
            "Soutenir USBCD",
        "About USBCD …" =>
            "À propos d'USBCD…",
        "Quit USBCD" =>
            "Quitter USBCD",
        "Webcam turned off" =>
            "Webcam désactivée",
        "The USBCD camera has been removed from Windows." =>
            "La caméra USBCD a été retirée de Windows.",
        "Autostart turned off" =>
            "Démarrage automatique désactivé",
        "USBCD no longer starts automatically at sign-in." =>
            "USBCD ne démarre plus automatiquement à l'ouverture de session.",
        "Autostart turned on" =>
            "Démarrage automatique activé",
        "USBCD now starts automatically at sign-in." =>
            "USBCD démarre désormais automatiquement à l'ouverture de session.",
        "Autostart not possible" =>
            "Démarrage automatique impossible",
        "USBCD is running" =>
            "USBCD est en marche",
        "Menu: click the USBCD icon in the taskbar." =>
            "Menu\u{a0}: cliquer sur l'icône USBCD dans la barre des tâches.",
        "Device will not be used" =>
            "L'appareil ne sera pas utilisé",
        "You can change this anytime in the USBCD menu under “Devices”." =>
            "Vous pouvez changer cela à tout moment dans le menu USBCD, sous «\u{a0}Appareils\u{a0}».",
        "USBCD: extending failed" =>
            "USBCD\u{a0}: impossible d'étendre l'affichage",
        "Please press Windows key + P and choose “Extend”." =>
            "Appuyez sur touche Windows + P et choisissez «\u{a0}Étendre\u{a0}».",
        "USBCD update available" =>
            "Mise à jour d'USBCD disponible",
        "Version {v} is available (installed: {i})." =>
            "La version {v} est disponible (installée\u{a0}: {i}).",
        "Update now" =>
            "Mettre à jour",
        "What's new?" =>
            "Quoi de neuf\u{a0}?",
        "Skip version" =>
            "Ignorer cette version",
        "USBCD update not installed" =>
            "Mise à jour d'USBCD non installée",
        "Downloading USBCD update" =>
            "Téléchargement de la mise à jour d'USBCD",
        "Version {v} is being downloaded and verified …" =>
            "La version {v} est en cours de téléchargement et de vérification…",
        "The signature could not be downloaded. Please try again later." =>
            "La signature n'a pas pu être téléchargée. Réessayez plus tard.",
        "The setup could not be downloaded. Please try again later." =>
            "Le programme d'installation n'a pas pu être téléchargé. Réessayez plus tard.",
        "The downloaded setup has no valid signature from the USBCD publisher and was deleted. Please report this in the USBCD project on GitHub." =>
            "Le programme d'installation téléchargé ne porte pas de signature valide de l'éditeur d'USBCD et a été supprimé. Signalez-le dans le projet USBCD sur GitHub.",
        "The setup is not newer than the installed version." =>
            "Le programme d'installation n'est pas plus récent que la version installée.",
        "The setup could not be started." =>
            "Le programme d'installation n'a pas pu être lancé.",
        "not found – Virtual Display Driver missing – run the USBCD setup again" =>
            "introuvable – le pilote Virtual Display Driver manque – relancer l'installation d'USBCD",
        "Virtual Display Driver not found in Device Manager – run the USBCD setup again" =>
            "Virtual Display Driver introuvable dans le Gestionnaire de périphériques – relancer l'installation d'USBCD",
        "Tablet keyboard" =>
            "Clavier de la tablette",
        "Same mouse speed on the tablet as on the PC screen" =>
            "Même vitesse de souris sur la tablette que sur l'écran du PC",
        _ => return None,
    })
}

#[cfg(test)]
mod tests {
    use super::text;

    /// Liest ab `s` ein Rust-Zeichenkettenliteral; liefert Inhalt und Rest dahinter.
    fn literal(s: &str) -> Option<(String, &str)> {
        let mut it = s.trim_start().strip_prefix('"')?.chars();
        let mut out = String::new();
        loop {
            match it.next()? {
                '"' => return Some((out, it.as_str())),
                '\\' => match it.next()? {
                    'n' => out.push('\n'),
                    // Zeilenumbruch im Quelltext: Einrückung der nächsten Zeile gehört nicht dazu
                    '\n' | '\r' => it = it.as_str().trim_start().chars(),
                    c @ ('"' | '\\' | '\'') => out.push(c),
                    c => panic!("Escape \\{c} kennt dieser Test nicht"),
                },
                c => out.push(c),
            }
        }
    }

    /// Englische Texte aller Aufrufe `tr("…", "…")` in src.
    fn english_texts() -> Vec<String> {
        let dir = concat!(env!("CARGO_MANIFEST_DIR"), "/src");
        let mut out = Vec::new();
        for f in std::fs::read_dir(dir).unwrap() {
            let path = f.unwrap().path();
            if path.extension().is_none_or(|e| e != "rs") || path.ends_with("fr.rs") {
                continue;
            }
            let src = std::fs::read_to_string(&path).unwrap();
            for (i, _) in src.match_indices("tr(") {
                // as_ptr( usw. überspringen
                if src[..i].ends_with(|c: char| c.is_alphanumeric() || c == '_') {
                    continue;
                }
                let Some((_, rest)) = literal(&src[i + 3..]) else {
                    continue;
                };
                let Some(rest) = rest.trim_start().strip_prefix(',') else {
                    continue;
                };
                if let Some((en, _)) = literal(rest) {
                    out.push(en);
                }
            }
        }
        out
    }

    #[test]
    fn every_text_is_translated() {
        let all = english_texts();
        assert!(all.len() > 100, "nur {} Texte gefunden", all.len());
        let missing: Vec<_> = all.iter().filter(|e| text(e).is_none()).collect();
        assert!(missing.is_empty(), "ohne Französisch: {missing:#?}");
    }

    #[test]
    fn placeholders_survive() {
        for en in english_texts() {
            let fr = text(&en).unwrap_or_default();
            for p in ["{v}", "{i}"] {
                assert_eq!(en.contains(p), fr.contains(p), "{p} in {en:?}");
            }
        }
    }

    #[test]
    fn speaker_name_is_still_recognized() {
        // audio_device_match sucht nach „USBCD Tablet“
        let name = text("USBCD Tablet Speakers").unwrap();
        assert!(name.contains("USBCD Tablet"));
        assert!(crate::helper::valid_name(name));
    }
}
