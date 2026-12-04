# Télécommande Android

La télécommande affiche les vidéos entièrement téléchargées dans Torrent Box et permet de lancer leur lecture sur un lecteur UPnP/DLNA déjà compatible avec l'application Windows. Elle propose aussi Pause, Reprendre et Arrêter. Le téléphone ne télécharge pas les torrents et ne reçoit pas la vidéo : le PC l'envoie directement au lecteur.

## Installation et première connexion

1. Utiliser la nouvelle version `TorrentBox.exe` sur le PC et installer `TorrentBox-Remote.apk` sur le téléphone (Android 8 ou ultérieur).
2. Connecter les appareils au même réseau local. Garder le PC allumé avec Torrent Box ouvert.
3. Ouvrir les deux applications. L'écran **Connexion au PC** recherche automatiquement Torrent Box sur le Wi-Fi et se connecte sans QR code ni demande de validation sur le PC. Le service PC démarre automatiquement, sauf s'il a été désactivé. En cas de demande du pare-feu Windows, autoriser le réseau privé. Si le téléphone n'est pas en Wi-Fi, l'écran le dit et propose **Ouvrir les réglages Wi-Fi**.
4. Dans la bibliothèque, toucher l'icône Cast en haut à droite pour ouvrir la feuille **Lecteur**, choisir la box ou la TV, puis toucher une vidéo : la ligne lance **Lire sur la TV** sur le lecteur choisi. Lancer une autre vidéo remplace la lecture en cours. Le lecteur courant est rappelé dans la ligne d'état sous le nom de l'application (« Connecté · Box du salon »).

Si le réseau empêche la découverte, **Associer autrement** sous le bloc de recherche propose **Scanner le QR code du PC** (demande l'appareil photo) ou **Coller un code** copié depuis Télécommande › Copier le code sur le PC, puis **Associer le PC**. Replier la section ne vide pas le code collé. Ce n'est pas une étape du parcours habituel.

Pendant une lecture, une barre en bas de l'écran affiche le titre, l'état (« Lecture » ou « En pause ») et les boutons **Pause** / **Reprendre** et **Arrêter**. Chaque commande est confirmée par un message bref en bas de l'écran ; un échec reste affiché jusqu'à sa fermeture par la croix. Le menu ⋮ › **Changer de PC…** oublie le PC courant après confirmation (**Oublier et rechercher**) et revient à l'écran de connexion ; les vidéos restent sur le PC. L'application suit le mode sombre du système.

La liste se rafraîchit automatiquement tant que l'application Android est visible. Un champ **Rechercher une vidéo** apparaît au-delà de six vidéos. Elle regroupe les vidéos des torrents terminés et les autres vidéos présentes dans `Téléchargements/TorrentBox`, sous-dossiers inclus. Les nouveaux fichiers du dossier sont proposés après deux observations stables espacées de cinq secondes ; les fichiers des torrents incomplets et les fichiers audio sont exclus. Les commandes restent désactivées si le PC est indisponible ou occupé. Arrêter la lecture courante permet d'en lancer une autre.

La croix de Torrent Box sous Windows masque désormais la fenêtre et garde le moteur actif. La télécommande reste utilisable en arrière-plan. **Quitter Torrent Box**, dans le menu de l'icône près de l'horloge ou le menu Réglages, arrête réellement le service. La version Android 1.0.1 reste compatible avec ce catalogue ; la version 1.1.0 adapte les libellés ; la version 1.3.0 apporte l'interface refondue décrite ici.

La connexion est conservée sur le téléphone. Si les identifiants ou l'adresse du PC changent, la recherche reprend automatiquement après un échec d'authentification ou plusieurs échecs réseau. Le bouton **Désactiver** sur le PC coupe l'accès et conserve ce choix pour les prochains démarrages. **Renouveler la connexion** renouvelle les identifiants, mais les appareils du réseau local peuvent se reconnecter automatiquement. Sur le téléphone, ⋮ › **Changer de PC…** relance la détection.

Le réseau domestique est considéré comme de confiance : tout appareil de ce sous-réseau peut obtenir l'accès à la liste et aux commandes de lecture. Il n'existe pas de validation individuelle des téléphones. Les fichiers restent sur le PC.

Captures de la version 1.3.0 sur Nothing A063 : `docs/captures/android-playing.png` (bibliothèque et barre basse), `android-paused.png`, `android-reader-sheet.png` (feuille Lecteur), `android-dialog.png` (Changer de PC), `android-library-dark.png` (mode sombre), `android-pairing.png` et `android-pairing-code.png` (connexion au PC, Wi-Fi coupé). Spécification : `docs/REFONTE-ANDROID.md`.

## Dépannage

- PC introuvable : même réseau, pas de Wi-Fi invité isolé, bonne interface choisie dans Télécommande, application Windows ouverte, pare-feu privé autorisant TCP 42876 et UDP 42877. Si la télécommande a été désactivée, la réactiver sur le PC. Le QR code permet de contourner une découverte UDP bloquée, mais la connexion HTTPS doit rester accessible.
- Aucun lecteur : allumer le lecteur, puis ouvrir la feuille **Lecteur** (icône Cast) et toucher **Actualiser les lecteurs** ; la carte « Aucun lecteur trouvé » en tête de liste propose la même action. La compatibilité DLNA et les codecs restent ceux de l'application PC.
- PC injoignable : la ligne d'état le signale et les commandes sont désactivées ; laisser la recherche automatique reprendre ou utiliser ⋮ › **Changer de PC…**.
- Appareil photo refusé : la section **Associer autrement** propose **Ouvrir les réglages de l’application** ; sinon, coller le code.
- Association illisible sur Windows : utiliser **Réinitialiser l'association** dans la fenêtre Télécommande.
- Pause/Reprendre transmettent des commandes au lecteur. Le retour vidéo et la position de lecture ne sont pas mesurés par la télécommande.

## Compilation

Projet Kotlin/Compose : `android/`. SDK Android 35, Java 17 ou supérieur compatible avec Gradle 8.11.1 (Java 22 utilisé ici). Renseigner `android/local.properties` ou `ANDROID_HOME`.

`./scripts/build-android.ps1` construit et vérifie la version signée. La clé de signature est créée hors dépôt dans `%LOCALAPPDATA%/TorrentBox/build-signing/remote.p12`. Son mot de passe est conservé dans `password.dpapi`, protégé pour le compte Windows courant. Préserver ces fichiers pour pouvoir installer les futures mises à jour avec la même signature. Ne pas les distribuer.

Les versions de test ont le nom de paquet `fr.torrentbox.remote.debug`, distinct de `fr.torrentbox.remote`. `cargo run --example remote_fixture` lance un serveur HTTPS synthétique de boucle locale, sans ouvrir les torrents ni contacter les lecteurs. Ses données temporaires sont dans `.remote-fixture/`, exclu de la distribution. La variable TORRENT_BOX_FIXTURE_LAN=1 permet les essais sur le Wi-Fi réel. Sans cette variable, le serveur reste en boucle locale ; ADB reverse ne prouve alors pas une connexion Wi-Fi réelle.
