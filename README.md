<h1 align="center">Torrent Box</h1>

<p align="center">
  <strong>Télécharger un torrent, puis le regarder sur la TV du salon. Rien d'autre.</strong><br>
  Client BitTorrent Windows en Rust, lecture DLNA/UPnP en un clic, télécommande Android.
</p>

<p align="center">
  <img alt="Rust 1.90" src="https://img.shields.io/badge/Rust-1.90-dea584?logo=rust&logoColor=white">
  <img alt="egui" src="https://img.shields.io/badge/UI-egui%20%2F%20eframe-4a8a7a">
  <img alt="librqbit" src="https://img.shields.io/badge/BitTorrent-librqbit%209-126b5e">
  <img alt="Android 8+" src="https://img.shields.io/badge/Android-8%2B%20%C2%B7%20Compose-3ddc84?logo=android&logoColor=white">
  <img alt="Licence Apache-2.0" src="https://img.shields.io/badge/licence-Apache--2.0-blue">
</p>

<p align="center">
  <img src="docs/captures/refonte-sharing.png" alt="Torrent Box — vue Partage avec le panneau Lecture sur la TV (données de démonstration)" width="900">
</p>

Torrent Box est une application de bureau française qui fait deux choses : télécharger des torrents et envoyer les fichiers terminés vers un lecteur UPnP/DLNA du réseau local (décodeur TV, téléviseur connecté). Le PC reste le serveur du fichier ; rien n'est transcodé, copié sur la box ni envoyé à un service en ligne. Une télécommande Android permet de lancer la lecture depuis le canapé.

Projet indépendant, inspiré du besoin couvert par BiglyBT. Aucun code de BiglyBT n'est repris.

## Ce qu'il fait

- **Télécharger** : fichiers `.torrent` ou liens magnet (Ctrl+V n'importe où dans la fenêtre, glisser-déposer), dossier de destination au choix, pause et reprise, retrait en deux temps (retirer de la liste ou supprimer définitivement les fichiers et le `.torrent`).
- **Partager** : port d'écoute fixe en TCP et uTP, option UPnP pour l'ouvrir sur la box, état du port dans la barre d'état.
- **Regarder** : recherche automatique des lecteurs DLNA, bouton **Lire sur la TV**, Pause / Reprendre / Arrêter, fin de lecture détectée ; le PC ne se met pas en veille pendant le film.
- **Vidéos du dossier** : les autres vidéos de `Téléchargements/TorrentBox` sont lisibles sur la TV de la même façon.
- **Télécommande Android** : association automatique sur le Wi-Fi (QR code ou code collé en secours), liste des vidéos, choix du lecteur, lecture et commandes, HTTPS épinglé.
- **Arrière-plan** : la croix masque la fenêtre dans la zone de notification ; téléchargements, partage, lecture et télécommande continuent.
- **Informations PeerID** : info-hash, Peer ID, clé d'annonce et ports, dans l'onglet Avancé.

## Captures

<table>
  <tr>
    <td align="center"><img src="docs/captures/refonte-downloads.png" alt="Vue Téléchargements avec l'inspecteur Détails" width="440"><br><sub>Téléchargements et inspecteur</sub></td>
    <td align="center"><img src="docs/captures/refonte-inspector-sheet.png" alt="Petite fenêtre : le panneau Lecture sur la TV devient une feuille" width="440"><br><sub>Petite fenêtre : l'inspecteur devient une feuille</sub></td>
  </tr>
  <tr>
    <td align="center"><img src="docs/captures/refonte-casting.png" alt="Lecture en cours sur la TV, pastille dans la barre d'état" width="440"><br><sub>Lecture en cours</sub></td>
    <td align="center"><img src="docs/captures/refonte-remove.png" alt="Feuille Retirer ou supprimer ce torrent" width="440"><br><sub>Retrait en deux temps</sub></td>
  </tr>
</table>

<table>
  <tr>
    <td align="center"><img src="docs/captures/android-playing.png" alt="Télécommande Android : bibliothèque et barre de lecture" width="220"><br><sub>Télécommande</sub></td>
    <td align="center"><img src="docs/captures/android-reader-sheet.png" alt="Feuille Lecteur" width="220"><br><sub>Choix du lecteur</sub></td>
    <td align="center"><img src="docs/captures/android-pairing-code.png" alt="Connexion au PC, association par code" width="220"><br><sub>Connexion au PC</sub></td>
    <td align="center"><img src="docs/captures/android-library-dark.png" alt="Mode sombre" width="220"><br><sub>Mode sombre</sub></td>
  </tr>
</table>

Toutes les captures utilisent des données de démonstration : scènes `TORRENT_BOX_PREVIEW` pour le bureau (voir [DESIGN.md](DESIGN.md)), serveur `examples/remote_fixture` pour la télécommande.

## Démarrage rapide

### Télécharger

La page [Releases](https://github.com/SGromy/torrent-box/releases/latest) fournit `TorrentBox.exe` (Windows 10/11 x64, sans installation), l'archive `TorrentBox-Windows.zip` avec la documentation, et `TorrentBox-Remote.apk` (Android 8 ou supérieur). Les empreintes SHA-256 sont dans les notes de chaque version. Windows SmartScreen peut demander une confirmation au premier lancement : l'exécutable n'est pas signé par un certificat commercial.

### Compiler sous Windows

Prérequis : [rustup](https://rustup.rs) et les outils C++ MSVC de Visual Studio Build Tools avec le SDK Windows. `rust-toolchain.toml` sélectionne Rust 1.90.0 pour ce projet uniquement.

```powershell
cargo run --locked --release
```

Pour produire `dist/TorrentBox.exe` et l'archive de distribution :

```powershell
./scripts/package.ps1
```

Le premier build compile aussi les bibliothèques graphiques et TLS et prend plusieurs minutes. L'exécutable ne dépend ni de Java ni de Node.js.

1. **Ajouter un torrent** (Ctrl+O) : fichier `.torrent`, lien magnet ou dépôt sur la fenêtre.
2. Le torrent passe de **Téléchargements** à **Partage** dès qu'il est terminé.
3. Dans **Partage**, choisir le lecteur dans le panneau de droite et cliquer **Lire sur la TV**.

Le détail de chaque écran, du mode arrière-plan, du partage et de la compatibilité des box est dans [docs/GUIDE.md](docs/GUIDE.md).

### Compiler la télécommande Android

Projet Kotlin / Jetpack Compose dans `android/` (SDK 35, Java 17+, Gradle 8.11). `./scripts/build-android.ps1` construit l'APK release signé avec une clé créée hors dépôt. Installer l'APK, ouvrir Torrent Box sur le PC : la télécommande trouve le PC sur le Wi-Fi sans QR code ni validation. [Installation, dépannage et compilation](docs/ANDROID.md).

## Raccourcis clavier

| Touche | Action |
|---|---|
| Ctrl+O | Ajouter un torrent |
| Ctrl+V | Coller un lien magnet |
| Ctrl+F | Filtrer la liste |
| Ctrl+I | Afficher ou masquer l'inspecteur |
| Ctrl+1 / 2 / 3 | Téléchargements / Partage / Vidéos du dossier |
| ↑ ↓ Début Fin | Sélection |
| Espace | Suspendre ou reprendre |
| Entrée | Lire sur la TV (ou ouvrir l'inspecteur) |
| Suppr / Maj+Suppr | Retirer / Supprimer définitivement |
| F5 | Actualiser les lecteurs |

## Sous le capot

- **Moteur** : [librqbit](https://github.com/ikatson/rqbit) 9 (session, persistance, écoute TCP + uTP), [librqbit-upnp](https://github.com/ikatson/rqbit) pour l'ouverture du port.
- **Interface** : [egui / eframe](https://github.com/emilk/egui) 0.33, thème sur mesure (palette à un seul accent, Segoe UI, lignes peintes), spécification dans [docs/REFONTE.md](docs/REFONTE.md).
- **Lecture TV** : découverte SSDP, validation des descriptions UPnP, `SetAVTransportURI` / `Play` / `Pause` / `Stop`, serveur HTTP limité au fichier choisi et à l'adresse du lecteur, suivi `GetTransportInfo`.
- **Télécommande** : serveur HTTPS local avec certificat auto-signé épinglé par le téléphone, jeton par association, découverte UDP sur le sous-réseau domestique ; côté Android, Compose Material 3, OkHttp, stockage chiffré par le Keystore ([docs/REFONTE-ANDROID.md](docs/REFONTE-ANDROID.md)).
- **Vérification** : `cargo clippy -D warnings`, tests Rust (transfert BitTorrent réel sur la boucle locale, HTTP, SOAP, télécommande), tests JUnit et lint Android, captures d'interface reproductibles. Résultats dans [docs/VALIDATION.md](docs/VALIDATION.md).

```powershell
cargo fmt --check
cargo clippy --locked --all-targets --all-features -- -D warnings
cargo test --locked --all-targets
```

## Limites connues

- Windows seulement pour l'application de bureau (zone de notification, DPAPI, maintien de l'éveil).
- Pas de transcodage : le lecteur doit accepter les codecs du fichier ; les sous-titres externes ne sont pas envoyés.
- Pas de Chromecast, d'AirPlay, de catalogue `ContentDirectory` ni de lecture avant la fin du téléchargement.
- Liens magnet BitTorrent v1 uniquement (`urn:btih:`).
- Le réseau domestique est considéré comme de confiance pour la télécommande : voir [docs/SECURITY.md](docs/SECURITY.md).

## Licence

Code sous licence [Apache-2.0](LICENSE). Les dépendances conservent leurs propres licences ; le composant `librqbit-tracker-comms` embarqué est documenté dans [docs/THIRD-PARTY-NOTICES.md](docs/THIRD-PARTY-NOTICES.md). Ce projet n'est pas affilié à BiglySoftware.
