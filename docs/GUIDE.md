# Guide d'utilisation de Torrent Box

Ce guide détaille le fonctionnement de l'application Windows. Le [README](../README.md) donne la vue d'ensemble, [ANDROID.md](ANDROID.md) couvre la télécommande.

## Mise à jour

Si la mise à jour est fournie sous le nom `TorrentBox-MiseAJour.exe`, choisir **Quitter Torrent Box** dans l'ancienne version (ou fermer sa fenêtre si elle précède le mode arrière-plan), puis lancer ce nouveau fichier. Les téléchargements et la bibliothèque sont conservés dans le même dossier de données. Ne pas lancer les deux versions simultanément.

## Utilisation sous Windows

1. Lancer `TorrentBox.exe` (version compilée par `scripts/package.ps1`), ou `cargo run --locked` depuis les sources.
2. Cliquer **Ajouter un torrent** (Ctrl+O), puis déposer ou choisir un ou plusieurs fichiers `.torrent`, ou coller un lien **magnet** (Entrée démarre). Un lien magnet collé avec Ctrl+V n'importe où dans la fenêtre ouvre directement cette feuille, et un fichier glissé sur la fenêtre est ajouté, y compris pendant une autre opération. **Changer…** choisit où enregistrer les nouveaux torrents ; ce choix est mémorisé et **Revenir au dossier TorrentBox** rétablit le dossier par défaut. Un torrent déjà présent n'est pas ajouté deux fois. Plusieurs fichiers ajoutés ensemble donnent un seul bilan : ajoutés, déjà présents et en échec. Un lien magnet mal formé est signalé sous le champ, qui garde le lien. Si le dossier mémorisé n'est plus disponible (disque débranché), la feuille l'indique et **Démarrer le téléchargement** reste désactivé.
3. La vue **Téléchargements** contient les torrents en cours : chaque ligne montre le nom, la barre d'avancement, « reçu sur total · % · temps restant » et l'état (point coloré et mot). Dès que le moteur confirme leur fin, ils passent automatiquement dans **Partage**, sans déplacement des fichiers sur disque. Le champ **Filtrer** (Ctrl+F) réduit la liste par nom ; les flèches ↑/↓ changent la sélection ; Ctrl+1/2/3 changent de vue.
4. Dans **Partage**, sélectionner le torrent : le panneau **Lecture sur la TV**, à droite (ou derrière **Infos** / Ctrl+I dans une fenêtre de moins de 1 100 px de large), propose le lecteur et, pour un torrent à plusieurs fichiers, le fichier à lire. La recherche des lecteurs démarre automatiquement ; **Actualiser** (F5) la relance.
5. Cliquer **Lire sur la TV** (Entrée ou un double-clic sur la ligne font de même). Les commandes Pause/Reprendre et Arrêter apparaissent ensuite dans ce panneau, et une pastille de la barre d'état rappelle la lecture en cours depuis toutes les vues ; si le lecteur indique son état, un seul bouton Pause ou Reprendre est proposé. **Lire ce fichier à la place** remplace la lecture en cours ; si ce nouveau fichier ne peut pas être préparé, le film en cours continue. Quand le film se termine sur la TV, la lecture est libérée automatiquement. Un lecteur allumé après le PC apparaît seul : la recherche reprend toutes les 30 secondes tant qu'aucun lecteur n'est trouvé.
6. Sous le bloc de lecture, les onglets **Détails** (état, reçu, débits, temps restant, dossier), **Fichiers** et, en Partage, **Avancé** (Informations PeerID). **Suspendre / Reprendre** (Espace) contrôle le transfert ou le partage ; **Retirer…** (Suppr) propose deux choix : **Retirer de la liste**, qui garde les fichiers, ou **Supprimer définitivement…** (Maj+Suppr), qui demande une seconde confirmation puis efface de l'ordinateur les fichiers du torrent et le fichier `.torrent` d'origine. La fenêtre indique la taille, le dossier et le nom du `.torrent` concernés ; la suppression est impossible pendant une lecture TV de ce torrent. Un clic droit sur une ligne donne les mêmes commandes.
7. **Réglages → Ouvrir le dossier TorrentBox** ouvre le dossier `Téléchargements/TorrentBox` réellement utilisé par Windows ; **Ouvrir le dossier**, dans Détails, ouvre celui du torrent sélectionné.

La liste, la destination de chaque torrent et les pauses sont enregistrées dans le dossier de données local de l'application, sous `%LOCALAPPDATA%`. Les morceaux sont revérifiés lors d'une réouverture. **Retirer de la liste** conserve les fichiers ; seule **Supprimer définitivement** les efface.

## Arrière-plan et vidéos du dossier

Sous Windows, **la croix masque la fenêtre dans la zone de notification**. Les téléchargements, le partage, la lecture TV et la télécommande continuent. Double-cliquer sur l'icône Torrent Box près de l'horloge pour rouvrir la fenêtre, ou faire un clic droit puis **Ouvrir Torrent Box**. Pour arrêter réellement l'application, choisir **Quitter Torrent Box** dans ce menu ou dans le menu **Réglages** de la fenêtre. Pendant une lecture sur la TV, Torrent Box empêche la mise en veille automatique de Windows, puis la rétablit à l'arrêt. En dehors des lectures, le PC doit rester allumé et éveillé pour télécharger. L'application ne démarre pas automatiquement avec Windows.

La vue **Vidéos du dossier** recense les autres vidéos dans `Téléchargements/TorrentBox` et ses sous-dossiers. Elles apparaissent aussi dans la télécommande Android, avec les vidéos des torrents terminés. L'actualisation se fait toutes les cinq secondes lorsque cet onglet est affiché ou qu'une télécommande est ouverte, sinon toutes les minutes ; un nouveau fichier apparaît après deux observations sans changement de taille ni de date de modification. Les torrents enregistrés dans un autre dossier restent lisibles depuis **Partage**, mais ce dossier n'est pas parcouru. Les fichiers des torrents sont exclus de cette vue, même lorsqu'ils sont incomplets, pour éviter les doublons et conserver la vérification des téléchargements. Les liens symboliques et jonctions ne sont pas parcourus. Le lecteur doit toujours prendre en charge le format et les codecs du fichier.

Les torrents terminés restent en partage tant qu'ils ne sont pas mis en pause. Le téléchargement et la lecture n'utilisent aucun compte ni service cloud propre à Torrent Box. Les pairs et trackers voient les informations habituelles d'un échange BitTorrent, notamment l'adresse IP publique.

## Informations PeerID intégrées

Dans **Partage → sélectionner un torrent → onglet Avancé** :

- Info-hash, Peer ID en texte, hexadécimal et encodage URL, avec copie individuelle.
- Clé d'annonce tracker réellement utilisée par librqbit, affichable à la demande en décimal et hexadécimal ; port annoncé et port d'écoute effectif, s'il est ouvert.
- Octets reçus, envoyés et restant à recevoir ; serveurs des trackers configurés, sans chemins, paramètres ni identifiants privés.

Cette fonction lit la session de **Torrent Box** sans modifier les trackers. Le Peer ID est commun aux torrents d'une session librqbit et change au redémarrage. La clé est propre à l'annonceur du torrent et peut changer après une reprise ; son format u32 diffère de la clé alphanumérique BiglyBT.

En pause, sans tracker ou avant le démarrage de l'annonceur, la clé est indiquée comme indisponible ; aucune valeur historique n'est présentée comme active. Les compteurs sont ceux du moteur local, pas des statistiques certifiées par le tracker. Les identités ne sont ni exportées automatiquement ni enregistrées dans un journal par cette fonction. La copie dans le presse-papiers se fait uniquement au clic.

Le petit composant tracker est fourni avec un accès diagnostique en lecture : [description du patch](../vendor/librqbit-tracker-comms/TORRENTBOX-PATCH.md), [notice de licence](THIRD-PARTY-NOTICES.md).

## Compatibilité de la box

La fonction correspond à l'envoi direct vers un **MediaRenderer UPnP/DLNA**, avec les commandes `SetAVTransportURI` puis `Play`. Le PC reste le serveur du fichier : il doit rester allumé pendant la lecture. Le fichier n'est pas copié sur le disque de la box.

- Une box Internet seule n'est pas nécessairement un lecteur. Le décodeur TV, le téléviseur ou un autre lecteur doit annoncer le service **AVTransport**.
- La recherche locale a détecté un décodeur TV Orange et un téléviseur LG webOS, dont le service de commande est reconnu, et la lecture a été confirmée en usage réel avant la refonte graphique. Une acceptation de commande ne prouve pas que le téléviseur affiche une image : cela dépend aussi des codecs.
- MP4, MKV, AVI, TS, MPEG, MOV, WebM et plusieurs formats audio sont proposés, **sans conversion ni transcodage**. Le lecteur doit accepter les codecs du fichier. Les sous-titres externes ne sont pas envoyés séparément.
- Cette version ne fournit pas de catalogue à parcourir depuis le menu de la TV (`ContentDirectory`), de Chromecast, d'AirPlay ou de lecture avant la fin du téléchargement.
- La recherche utilise les interfaces IPv4 privées du PC. Le réseau invité, l'isolation Wi-Fi, un VPN ou un pare-feu peuvent empêcher la découverte ou la lecture.
- Si Windows demande une autorisation de pare-feu, autoriser l'application sur le **réseau privé** utilisé par le lecteur. L'application ne modifie jamais le pare-feu Windows.
- **Partage :** Torrent Box accepte les connexions des autres pairs sur un port fixe, en TCP et en uTP (UDP, même numéro), choisi au premier lancement et indiqué dans le menu **Réglages** et dans la barre d'état. Sans connexion entrante, le partage reste proche de zéro. L'option **Ouvrir ce port sur la box (UPnP)**, désactivée par défaut, demande à la box d'ouvrir ce seul port en TCP tant qu'elle est cochée ; sinon, rediriger ce port en TCP et en UDP vers le PC dans l'interface de la box. L'UPnP de librqbit ne couvre pas l'UDP : pour recevoir aussi des connexions uTP entrantes, rediriger l'UDP à la main. Les connexions uTP sortantes fonctionnent sans redirection. L'application ne peut pas vérifier elle-même que le port est joignable depuis Internet.
- Les liens magnet doivent contenir un identifiant BitTorrent v1 (`urn:btih:`). Le support des torrents purement v2 n'est pas proposé dans cette version.

Diagnostic sans lancer de lecture :

```powershell
cargo run --locked --example diagnostic_reseau
```

## Validation

```powershell
cargo fmt --check
cargo clippy --locked --all-targets -- -D warnings
cargo test --locked --all-targets
```

Les tests génèrent leurs données dans des dossiers temporaires. Le scénario BitTorrent transfère un fichier synthétique entre deux sessions sur `127.0.0.1`, sans DHT ni trackers publics. Il vérifie le contenu, la pause, la restauration et le retrait sans suppression. Les tests réseau couvrent aussi la lecture HTTP, `HEAD`, les plages d'octets, les commandes SOAP et les rejets d'accès. Les résultats effectivement obtenus sont consignés dans [VALIDATION.md](VALIDATION.md).

## Organisation du code

- `src/main.rs` : actions, tâches, dossier de destination et verrou d'instance unique.
- `src/playback.rs` : lecture TV, suivi de l'état du lecteur et maintien de l'éveil du PC.
- `src/bridge.rs` : commandes et état transmis à la télécommande Android.
- `src/desktop.rs` : zone de notification et moteur indépendant de la visibilité de la fenêtre.
- `src/library.rs` : catalogue des vidéos du dossier et validation avant lecture.
- `src/ui/` : barre d'outils, barre latérale, liste, inspecteur (lecture TV, détails, fichiers, PeerID), feuilles et thème.
- `src/identity.rs` : diagnostics locaux et formats du Peer ID.
- `src/preview.rs` : aperçus synthétiques isolés, option de développement uniquement.
- `src/torrent.rs` : session BitTorrent, progression et sélection de fichiers terminés.
- `src/dlna.rs` : recherche SSDP, validation des appareils et commandes UPnP.
- `src/media.rs` : serveur HTTP limité au média choisi et à l'adresse du lecteur.
- `tests/workflow.rs` : parcours BitTorrent local reproductible.
- `android/` : télécommande Kotlin / Jetpack Compose.

Voir [SECURITY.md](SECURITY.md) pour les frontières de sécurité et les limites, [REFONTE.md](REFONTE.md) et [REFONTE-ANDROID.md](REFONTE-ANDROID.md) pour les spécifications d'interface.
