<p align="center">
  <img src="installer/USBCD-logo.png" width="128" height="128" alt="Logo USBCD">
</p>

# USBCD-Plus – une tablette Android comme deuxième écran, avec haut-parleurs et webcam (USB-C, Windows 11)

*English version: [README.md](README.md) · Deutsche Version: [README.de.md](README.de.md)*

## Ce que USBCD-Plus a de plus que USBCD

USBCD-Plus est un fork personnel de [USBCD](https://github.com/samuelgoestomars2607/USBCD), de Samuel E. Ramirez. Il garde tout ce que
fait l'original (image, son, tactile, stylet, webcam) et y ajoute **un réglage d'écran permanent sur la tablette, le
clavier physique et le français**.

| | USBCD d'origine (0.6.29) | USBCD-Plus |
|---|---|---|
| **Régler l'écran de la tablette** | sur le PC, dans les paramètres d'affichage de Windows | aussi **sur la tablette** : un panneau pour la position, la résolution, l'échelle et la luminosité |
| **Quand on branche d'autres écrans** | seule la dernière position est retenue, et reprise si elle convient encore ; Windows gère le reste | résolution, échelle et position sont **enregistrées pour chaque tablette et rétablies** dès que Windows les change |
| **Luminosité** | 4 niveaux, dans le menu sur le PC | en plus, un curseur de 5 à 100 % sur la tablette |
| **Accès aux réglages** | menu USBCD sur le PC | en plus, une **notification sur la tablette**, présente tant que l'application est ouverte et cachée en plein écran |
| **Clavier physique de la tablette** | seules les touches de volume agissent sur le PC | **tout ce que l'on tape s'écrit dans Windows**, sauf les touches qu'Android garde pour lui |
| **Langues** | anglais, allemand | anglais, allemand et **français** (programme, application, installateur et guide) |

En détail : [Réglages de l'écran](#réglages-de-lécran-sur-la-tablette) · [Clavier](#clavier)

<p align="center">
  <img src="docs/usbcd-screen-settings-fr.png" width="420" alt="Panneau « Écran de cet appareil » : plan des écrans, résolution, échelle, luminosité et option Toujours garder ce réglage">
</p>

*Le panneau de réglage, généré par le code de l'application aux dimensions de la tablette de référence (Android simulé,
écrans d'exemple).*

### Tablette de référence

Les ajouts de ce fork sont conçus pour la **Lenovo Idea Tab 11"** et son clavier :

| | Lenovo Idea Tab 11" |
|---|---|
| Modèle | TB336FU (version Wi-Fi) |
| Écran | 11", 2560 × 1600 (16:10), 90 Hz |
| Puce | MediaTek Dimensity 6300 |
| Système | Android 15 ou plus récent |
| USB | USB-C, USB 2.0 |
| Clavier | Lenovo Folio Keyboard for Idea Tab, relié par 3 contacts (pogo pins) |

Source : [fiche technique de Lenovo](https://psref.lenovo.com/syspool/Sys/PDF/Lenovo_Tablets/Idea_Tab/Idea_Tab_Spec.pdf).
Les autres tablettes Android 8.0 ou plus récentes restent prises en charge.

**État des essais :** le code compile et les tests automatiques passent, mais les ajouts n'ont pas encore été essayés sur
la vraie tablette reliée à un PC Windows. C'est pourquoi elle ne figure pas parmi les
[tablettes testées](README.md#tested-tablets).

> **Mises à jour :** la recherche automatique suit le projet d'origine. Installer une de ses versions remplacerait
> USBCD-Plus et ses ajouts. Décochez *Rechercher les mises à jour automatiquement* dans le menu et prenez les nouvelles
> versions dans les [releases de ce fork](../../releases).

## Comment ça se présente

Ce guide couvre l'installation, l'utilisation et le dépannage. La comparaison avec d'autres applications, le détail des
choix de sécurité et la compilation depuis les sources sont dans le [README anglais](README.md).

Reliez la tablette en USB-C → Windows reçoit un **nouvel écran** avec la résolution native et la fréquence maximale de
la tablette. Une sortie audio **« USBCD Tablette (haut-parleurs) »** peut aussi être choisie dans Windows. Quand vous
débranchez la tablette, l'écran disparaît.

Windows propose aussi des résolutions plus petites au même format (Tab S6 Lite : 1600 × 960, 1280 × 768, 1000 × 600).
L'image est transmise à cette taille puis agrandie par la tablette, ce qui soulage les PC modestes. Si le décodeur de la
tablette n'atteint pas la fréquence maximale en pleine résolution, une résolution plus petite donne aussi plus d'images
par seconde. Pour un texte plus grand, l'échelle reste le choix le plus net.

Si Windows duplique l'affichage, la tablette montre la même image que l'écran du PC. Pour un deuxième écran séparé :
touche Windows + P → *Étendre*. Avec *Écran du PC uniquement*, l'écran de la tablette s'éteint jusqu'à ce que Windows
affiche de nouveau l'écran de la tablette.

<p align="center">
  <img src="docs/usbcd-connect.gif" width="100%" alt="Branchement de la tablette : Windows la signale comme connectée et une fenêtre est glissée sur son écran">
</p>

Langue : français, anglais ou allemand. L'installation propose la langue de Windows, le programme Windows et
l'application de la tablette suivent chacun la langue de leur système. Le journal technique (`usbcd.log`) est en allemand.

## Configuration requise

* Windows 11 (64 bits).
* Une tablette Android 8.0 ou plus récente et un câble USB-C de données. USBCD adapte la résolution et la fréquence aux
  capacités de la puce. Les [tablettes testées](README.md#tested-tablets) sont dans le README anglais.
* Recommandé : une carte graphique avec encodeur matériel (NVIDIA, AMD ou Intel). Sinon, l'encodage logiciel prend le
  relais, plus lentement.

## Installation

### Tablette (une seule fois)
1. Débloquer les options pour les développeurs : toucher 7 fois *Numéro de build* (ou *Numéro de version*).
   * Samsung : Paramètres → À propos de la tablette → Informations sur le logiciel
   * La plupart des autres tablettes : Paramètres → À propos de la tablette
2. Paramètres → Options pour les développeurs (souvent sous *Système*) → activer **Débogage USB**.
3. Samsung avec One UI 6 ou plus récent : désactiver **Auto Blocker** (Paramètres → Sécurité et confidentialité →
   Blocage automatique). Tant qu'il est actif, la tablette bloque les commandes USB et USBCD ne peut ni installer ni
   lancer son application. À partir de One UI 8.5, désactiver aussi sa réactivation automatique sur la même page, sinon
   il revient au bout de 30 minutes.

### PC
1. Lancer **`USBCD-Setup-<version>.exe`**. Windows demande jusqu'à deux fois d'installer un pilote (écran, VB-CABLE) :
   cliquer à chaque fois sur *Installer*. Redémarrer une fois après la première installation de VB-CABLE.
2. Brancher la tablette et accepter « Autoriser le débogage USB ? » en cochant **« Toujours autoriser sur cet
   ordinateur »**. L'application est alors transférée sur la tablette, puis mise à jour avec chaque nouvelle version.

## Utilisation

USBCD est une **icône dans la zone de notification** (parfois sous ^). Un clic ouvre le menu :

| Entrée du menu | Effet |
|---|---|
| État | par exemple « Connecté : Galaxy Tab S6 Lite · 2000×1200 · 60 Hz » |
| Afficher sur la tablette | rouvre l'application si elle a été fermée sur la tablette |
| Appareils | tous les appareils connus ; coche = utilisé comme écran, un clic change le choix |
| Envoyer le son vers la tablette | transmission du son activée ou non |
| Tactile et stylet sur la tablette | les doigts et le stylet commandent Windows (activé par défaut) |
| Clavier de la tablette | un clavier branché à la tablette écrit dans Windows (activé par défaut), voir plus bas |
| Même vitesse de souris sur la tablette que sur l'écran du PC | compense les pixels plus petits de la tablette (activé par défaut), voir plus bas |
| Pression du stylet | Douce · Linéaire (par défaut) · Ferme |
| Bouton latéral du stylet | Clic droit (par défaut) · Gomme tant qu'elle est enfoncée |
| Afficher les infos techniques sur la tablette | images/s, débit, temps de décodage et aller-retour USB (désactivé par défaut) |
| Éteindre et rallumer la tablette avec l'écran du PC | l'écran de la tablette suit celui du PC, aussi au verrouillage (activé par défaut) |
| Caméra de la tablette comme webcam | ajoute la caméra « USBCD Tablet Webcam » à Windows (désactivé par défaut) |
| Caméra pour la webcam | visible seulement si la tablette a plusieurs caméras utilisables ; retenu pour chaque tablette |
| « Ne pas déranger » sur la tablette tant qu'elle sert d'écran | pas de notification par-dessus l'image ; demande une autorisation unique sur la tablette (désactivé par défaut) |
| Les boutons de volume de la tablette règlent ses haut-parleurs | règle « USBCD Tablette (haut-parleurs) » dans Windows (activé par défaut) |
| Éteindre la tablette (image et son) | retire l'écran sans débrancher ; la même entrée le rallume |
| Qualité de l'image | Économique (10 Mbit/s) · Standard (automatique) · Élevée (40 Mbit/s) · Maximale, et *Images fixes sans perte* |
| Luminosité de la tablette | 100 % · 75 % · 50 % · 25 %, effet immédiat |
| Paramètres de son / Paramètres d'affichage | ouvre les paramètres de Windows |
| Ouvrir les réglages et le journal | dossier avec `usbcd.toml` et `usbcd.log` |
| Démarrer automatiquement à l'ouverture de session | démarrage automatique activé ou non |
| Installer la mise à jour… | apparaît dès qu'une nouvelle version existe |
| Rechercher les mises à jour automatiquement | interroge GitHub peu après le démarrage, puis chaque jour (activé par défaut) |
| Soutenir USBCD | ouvre la page de don de l'auteur, facultatif |
| À propos d'USBCD… | version, licence et absence de garantie |

**Comportement :**
* **Nouvel appareil :** USBCD n'installe et ne lance rien sans demander. Une notification propose *Utiliser comme écran*
  ou *Jamais pour cet appareil*. Le choix est retenu et se change dans le menu, sous *Appareils*.
* Pour un appareil autorisé, l'application s'ouvre dès le branchement.
* Si vous fermez l'application, elle reste fermée ; reprenez avec *Afficher sur la tablette*.
* Les coupures USB brèves sont rattrapées en 2 s environ, l'écran reste en place.
* **Vitesse de la souris :** les pixels d'une tablette sont bien plus petits que ceux d'un écran de bureau, la souris y
  paraît donc plus lente. Tant que le pointeur est sur la tablette, USBCD adapte la vitesse de Windows pour qu'il parcoure
  la même distance que sur l'écran principal, puis rend votre réglage. Rien n'est enregistré dans Windows. Il faut que
  les deux écrans indiquent leur taille réelle.
* **Fond d'écran :** la tablette reçoit l'image de l'écran principal, remise en place après un changement de résolution.
  Si l'ajustement choisi dans Windows (Étirer, Ajuster, Centrer, Mosaïque) ne convient qu'aux autres écrans, USBCD
  choisit *Remplir*, à condition que rien ne change sur eux.
* **Démarrage automatique :** il passe par le Planificateur de tâches, USBCD n'apparaît donc pas dans *Gestionnaire des
  tâches → Applications de démarrage*.

### Réglages de l'écran sur la tablette

Tant que l'application est ouverte, une notification silencieuse reste
présente et indique la résolution, l'échelle et la luminosité. Elle est cachée en plein écran : balayez depuis le bord
supérieur et touchez *Régler l'écran de cet appareil*. Les réglages s'ouvrent à côté de l'image, qui continue ; touchez
à côté ou revenez en arrière pour les fermer.
* **Position :** faites glisser *Cet appareil* là où il se trouve par rapport à vos écrans.
* **Résolution et échelle :** rien ne change avant *Appliquer* ; *Annuler* abandonne vos choix. Après un changement de
  résolution ou d'échelle, la tablette demande *Garder cet affichage ?* Sans réponse, l'ancien réglage revient après
  15 secondes.
* **Luminosité :** effet immédiat.
* **Toujours garder ce réglage** (activé par défaut) : Windows retient une disposition différente pour chaque combinaison
  d'écrans. USBCD enregistre la vôtre pour cette tablette et la rétablit dès que Windows la change, même si le
  changement vient des paramètres d'affichage de Windows. La position est retenue par rapport à un écran voisin. S'il
  n'est pas branché, c'est le même côté de l'écran principal qui compte ; si la place est prise, la tablette se décale
  vers l'extérieur. Les autres écrans ne sont jamais déplacés.
* Quand Windows duplique l'affichage, rien ne peut être changé. Si la tablette est l'écran principal, sa position est fixe.
* Android 13 ou plus récent demande une fois si USBCD peut afficher des notifications. En cas de refus : Paramètres →
  Applications → USBCD → Notifications.

### Tactile et stylet

Le stylet arrive dans Windows comme un vrai stylet, avec pression, survol, bouton latéral et, si
le stylet la fournit, inclinaison. Les doigts touchent, glissent et font défiler ; pendant le dessin, la paume est ignorée.
* Les programmes qui ne connaissent que l'ancien pilote WinTab ne reçoivent pas la pression.
* Windows interdit au tactile et au stylet de commander les fenêtres ouvertes avec des droits d'administrateur.
* Samsung ouvre *Air Command* avec le bouton du S Pen. Pour le réserver à Windows, désactivez-le dans les paramètres du
  S Pen de la tablette.

### Clavier

Un clavier branché à la tablette (étui à contacts, Bluetooth) écrit dans Windows tant que l'image est
affichée, dans la fenêtre active, quel que soit l'écran.
* USBCD envoie la position de la touche, comme un clavier de PC. Le caractère dépend de la disposition choisie dans
  **Windows** : prenez celle qui est imprimée sur les touches (Français pour un clavier AZERTY).
* Android garde certaines touches pour lui : en général Windows/Recherche, Accueil, Alt + Tab et la luminosité.
* Ctrl + Alt + Suppr et les fenêtres ouvertes avec des droits d'administrateur ne sont pas accessibles.
* Le pavé tactile d'un clavier n'est pas encore pris en charge.
* Une touche ne fait rien ? Si `usbcd.log` contient « Taste … ist unbekannt », signalez ce numéro.

### Webcam

Activez *Caméra de la tablette comme webcam*, puis choisissez « USBCD Tablet Webcam » dans Teams, Discord,
Zoom ou le navigateur. La caméra avant est utilisée, sauf autre choix sous *Caméra pour la webcam*. Elle ne fonctionne
que lorsqu'une application l'utilise. La tablette demande une fois l'accès à la caméra. Image : 1280×720, jusqu'à
30 images/s. Teams est difficile avec les caméras virtuelles en général.

## Mises à jour

**Avec USBCD-Plus, désactivez cette recherche** : elle suit le projet d'origine, dont les versions n'ont pas les ajouts de
ce fork (voir [plus haut](#ce-que-usbcd-plus-a-de-plus-que-usbcd)).

Peu après le démarrage, puis une fois par jour, USBCD cherche une nouvelle version dans le projet GitHub de l'éditeur.
Une notification propose **Mettre à jour**, **Quoi de neuf ?** et **Ignorer cette version**. Rien ne s'installe sans votre
clic : USBCD télécharge le programme d'installation, vérifie sa signature et le lance seulement ensuite. Vos réglages
sont conservés.

## Autres réglages

`%LOCALAPPDATA%\USBCD\usbcd.toml` (menu → *Ouvrir les réglages et le journal*). Le menu règle les valeurs les plus utiles.

| Clé | Par défaut | Signification |
|---|---|---|
| `encoder` | `"auto"` | `nvenc` / `amf` / `qsv` / `software` |
| `codec` | `"auto"` | `hevc` / `avc` |
| `bitrate_mbps` | `0` | 0 = automatique (20 à 80 Mbit/s) |
| `max_fps` | `0` | 0 = maximum de la tablette |
| `tablet_brightness` | `100` | luminosité de la tablette en % |
| `audio_enabled` | `true` | envoyer le son |
| `audio_device_rename` | `"USBCD Tablette (haut-parleurs)"` | nom des haut-parleurs dans Windows (en français) |
| `auto_switch_audio` | `false` | choisir les haut-parleurs de la tablette comme sortie par défaut au branchement |
| `volume_mode` | `"auto"` | `manual` / `off` si le volume de Windows agit deux fois ou pas du tout |
| `hide_cable_output` | `true` | cacher le côté enregistrement « CABLE Output » |
| `display_position` | – | retenu quand vous déplacez l'écran dans les paramètres de Windows ; supprimer la ligne = à droite de l'écran principal |
| `screen` | – | pour chaque tablette, sous `[devices.….screen]` : résolution, échelle et position réglées sur la tablette, prioritaires sur `display_position` ; `locked = false` ou section supprimée = Windows décide |
| `tablet_input` | `true` | le tactile et le stylet commandent Windows |
| `tablet_keyboard` | `true` | le clavier de la tablette écrit dans Windows |
| `match_mouse_speed` | `true` | même vitesse de souris sur la tablette que sur l'écran principal |
| `pen_pressure` | `"linear"` | courbe de pression : `soft` / `linear` / `hard` |
| `pen_button` | `"right_click"` | bouton latéral : `right_click` / `eraser` |
| `show_stats` | `false` | infos techniques sur la tablette |
| `follow_pc_power` | `true` | l'écran de la tablette suit celui du PC |
| `webcam` | `false` | caméra de la tablette comme webcam |
| `webcam_camera` | – | pour chaque tablette, sous `[devices.…]` : caméra choisie ; supprimer la ligne = caméra avant |
| `tablet_dnd` | `false` | « Ne pas déranger » tant que la tablette sert d'écran |
| `tablet_volume_keys` | `true` | les boutons de volume règlent les haut-parleurs de la tablette |
| `sparse_frames` | `true` | n'envoyer une image que si quelque chose change |
| `quality_max` | `false` | qualité *Maximale* |
| `lossless_stills` | `false` | images fixes sans perte |
| `stream_priority` | `true` | priorité à la transmission de l'image ; `false` si un autre programme en souffre |
| `update_check` | `true` | rechercher les mises à jour |
| `update_skip` | `""` | version ignorée |

## Dépannage

Tout est dans `usbcd.log` (menu → *Ouvrir les réglages et le journal*), en allemand. Menu Démarrer → **USBCD –
Diagnostic** réunit les informations utiles dans `diagnose.txt`.

* **« Service auxiliaire absent » :** relancer l'installation (*Services* → « USBCD Helper » doit être *En cours
  d'exécution*).
* **« Avertissement de sécurité : une autre application… se fait passer pour USBCD » :** vérifier qu'il n'y a pas
  d'application inconnue sur la tablette, puis la redémarrer.
* **La tablette se déconnecte alors que le câble est branché et le débogage USB activé :** la liaison adb s'est figée.
  USBCD-Plus le détecte et redémarre tout seul la connexion USB de la tablette (3 essais). Si la notification « La
  tablette ne répond plus » s'affiche, rebrancher le câble, puis redémarrer la tablette.
* **Pas d'image, ou elle s'arrête :** essayer menu → *Qualité de l'image → Économique*. Pour forcer l'encodage logiciel,
  mettre `encoder = "software"` dans `usbcd.toml`.
* **L'écran n'apparaît pas :** Gestionnaire de périphériques → *Cartes graphiques* doit contenir « Virtual Display
  Driver » (désactivé volontairement tant qu'aucune tablette n'est branchée).
* **Pas de son :** « USBCD Tablette (haut-parleurs) » est-il choisi dans Windows, et *Envoyer le son vers la tablette*
  activé ?
* **L'application ne s'installe pas :** suivre la notification. Souvent, une demande attend sur la tablette. Si
  l'application présente ne correspond pas, la désinstaller sur la tablette.
* **Tablette Samsung non détectée, ou l'application ne démarre pas :** vérifier Auto Blocker (voir Installation).
* **Autre tablette non détectée :** les tablettes sous Android 8 ou 9 et les Amazon Fire peuvent demander le pilote USB
  de leur fabricant.
* **« Image non prise en charge » :** aucun décodeur de la tablette n'a pu lire l'image, même à la plus petite taille.
* **Une application reste noire sur la tablette (Signal, par exemple) :** elle bloque les captures d'écran, et USBCD doit
  capturer l'image pour l'envoyer. Gardez-la sur l'écran du PC ou désactivez sa protection.

**Désinstaller :** *Paramètres → Applications → USBCD*. Le programme, le service, l'écran virtuel, les réglages et les
journaux sont supprimés. Il est demandé si VB-CABLE et l'application de la tablette doivent l'être aussi.

## Limites

* Le débogage USB doit rester activé.
* Sur Xiaomi, Redmi et POCO, « Installer via USB » demande un compte Xiaomi (et une carte SIM sur les appareils qui en
  acceptent une).
* Latence typique de 1 à 3 images.
* Une seule tablette à la fois.

## Sécurité et confidentialité

* USBCD fonctionne sans droits d'administrateur. Le petit service « USBCD Helper » n'accepte que des commandes fixes.
* L'image, le son, le tactile, le stylet, le clavier et la webcam ne passent que par le câble USB. Il n'y a ni télémétrie, ni
  publicité, ni compte. La seule connexion à Internet est la recherche de mises à jour sur GitHub.
* Le débogage USB donne au PC connecté un accès étendu à la tablette. Ne choisissez « Toujours autoriser » que sur vos
  propres PC et révoquez les autres autorisations dans les options pour les développeurs.

## Licence

Copyright © 2026 Samuel E. Ramirez. USBCD est un logiciel libre sous
[licence publique générale GNU v3.0 ou ultérieure](LICENSE), fourni sans aucune garantie, dans les limites permises par
la loi. Composants tiers et licences : [installer/THIRD-PARTY.txt](installer/THIRD-PARTY.txt).

Samsung, Galaxy, Android, Windows et les autres noms cités sont des marques de leurs propriétaires. USBCD est un projet
indépendant, sans lien avec ces entreprises.
