# Validation locale — 22 octobre 2026

## Périmètre

Windows x64, Rust 1.90.0. Les tests n'utilisent que des données synthétiques et des dossiers temporaires. Aucune lecture n'est déclenchée sur un appareil réel par les tests.

## Vérifications exécutées

- `cargo check --all-targets` : réussi.
- `cargo clippy --locked --all-targets --all-features -- -D warnings` : réussi après correction des remarques de simplification.
- `cargo test --locked --all-targets` : **8 tests réussis, 0 échec** lors de l'exécution finale après corrections.
- `cargo fmt --check` : réussi.
- Transfert BitTorrent réel entre deux sessions sur la boucle locale : fichier de 512 Kio, comparaison de tous les octets, vérification de la complétude, lecture via HTTP, pause, restauration de session et retrait du torrent sans effacer le fichier.
- Refus des entrées invalides, des liens non magnet et des noms de torrent comportant des traversées de dossiers ou des chemins absolus.
- HTTP : lecture partielle `206`, plage invalide `416`, `HEAD`, chemin inconnu `404`, méthode interdite `405`, client non autorisé `403`, fermeture de l'écoute et révocation sur connexion persistante.
- UPnP : ordre `SetAVTransportURI` / `Play`, pause, reprise, arrêt, métadonnées XML avec accents et caractères réservés, signalement d'une faute SOAP malgré un statut HTTP 200.
- Validation des descriptions : refus des adresses de contrôle étrangères au lecteur, noms DNS et identifiants intégrés.
- Recherche SSDP exécutée sur le réseau réel : **deux appareils découverts**, un décodeur TV Orange et un téléviseur LG webOS. Leurs descriptions UPnP annoncent AVTransport. Aucune commande de lecture n'a été envoyée.
- Interface native : démarrage réel, session initialisée, état « Prêt », capture examinée visuellement, fermeture normale avec code 0. Il s'agit d'une vérification visuelle du démarrage, pas d'un parcours automatisé de tous les boutons.
- `cargo build --locked --release` : réussi, puis relancé par le script de distribution sur le code final.
- Exécutable de la première version : ouverture réelle sous Windows, fenêtre « Torrent Box » réactive, fermeture normale avec code de sortie 0.

## Correction du bouton de lecture

Après le signalement d'un bouton « Lire sur la box » grisé malgré un téléchargement terminé, la revue du code a confirmé que la première version exigeait une recherche manuelle des lecteurs sans expliquer cette condition près du fichier. Les autres causes de désactivation étaient une opération en cours ou une lecture déjà active. L'état exact de la fenêtre lors du signalement n'a pas été capturé.

La recherche démarre maintenant automatiquement après l'ouverture de la session. La sélection doit correspondre à un lecteur réellement présent dans la liste. Un message visible et une aide au survol expliquent chaque cause de désactivation. La recherche ne déclenche aucune lecture automatiquement.

Vérifications après correction : Clippy sur toutes les cibles et options sans avertissement, formatage conforme, huit tests existants réussis et compilation optimisée réussie. Le moteur torrent et les fichiers téléchargés n'ont pas été modifiés. La capture d'accueil ci-dessus documente la première version ; elle ne constitue pas une validation visuelle du correctif.

## Refonte graphique et informations PeerID

Les skills redesign-existing-projects, design-system et accessibility ont été appliqués à l’interface native. La navigation sépare Téléchargements et Partage, selon le booléen de fin du moteur, avec tableau, détails, ajout modal et lecture TV. Les données de session et les fichiers téléchargés ne sont pas migrés.

Compilation optimisée finale réussie (`cargo build --locked --release`). Validation après intégration PeerID : **15 tests réussis** (8 unités bibliothèque, 4 unités interface, 3 intégrations), Clippy toutes cibles avec et sans option de capture sans avertissement. Les tests couvrent le passage de vue à la fin du torrent, la conservation des terminés en pause dans Partage, la sélection des vrais indices de fichiers, le rendu sans action et l’activation de la couche modale après la première frame.

Le nouveau test d’intégration crée un tracker HTTP sur 127.0.0.1 et compare l’annonce reçue avec les diagnostics : clé exacte, Peer ID binaire, info-hash et port. Il contrôle l’isolation entre identités, l’indisponibilité de la clé en pause, la correspondance avec une nouvelle annonce après reprise et l’expiration de l’accès diagnostique après arrêt. Les tests de formats vérifient les octets non UTF-8 et la suppression des identifiants, chemins et paramètres des URL affichées. Le test existant de téléchargement vérifie aussi l’état de fin avant/après pause et restauration.

Le composant tracker local est comparé au code de la crate 9.0.1 : seuls l’accès diagnostique en lecture et son enregistrement à la création sont ajoutés. Le registre emploie des références faibles et ne prolonge pas la vie des annonces. Aucune API réseau de diagnostic, lecture de mémoire d’un autre processus, modification de tracker ou persistance d’identités n’est ajoutée. Les commandes de retrait conservent `delete_files = false`. Les contrôles de fin de fichier et d’accès HTTP/DLNA restent actifs.

Aperçus natifs Windows réalisés dans un profil temporaire, sans session réseau : Téléchargements, Partage, PeerID, petite fenêtre, ajout, noms longs, absence de lecteur et liste vide. Les captures utilisent uniquement des noms et identités synthétiques. Elles vérifient le rendu, pas un parcours utilisateur complet au clavier ou avec lecteur d’écran. Voir [Partage](captures/refonte-sharing.png), [Téléchargements](captures/refonte-downloads.png) et [PeerID](captures/refonte-peerid.png).

L’utilisateur a confirmé que le téléchargement et la lecture fonctionnaient avant cette refonte. L’agent n’a pas relancé la lecture sur la TV réelle pendant cette intervention.

## Livraison

## Télécommande Android et connexion automatique

Application Kotlin/Compose pour Android 8+, contrôle HTTPS et découverte locale UDP. Conformément au choix final de l'utilisateur, le téléphone accède automatiquement aux vidéos depuis le réseau domestique : aucun QR code, numéro à comparer ou bouton d'autorisation sur le PC. La frontière de confiance est le sous-réseau local sélectionné, pas une liste blanche de téléphones. Voir SECURITY.md.

Vérifications exécutées sur le code final de cette intégration :

- **20 tests Rust réussis** : 9 bibliothèque, 4 interface, 3 parcours torrent/PeerID et 4 tests HTTPS de télécommande. Ils couvrent le refus des autres sous-réseaux et adresses publiques, le contrôle du jeton, Origin, la taille des corps, les réponses des commandes, le renouvellement des identifiants, l'invalidation des demandes après arrêt et la délivrance immédiate de l'accès local sans validation PC.
- Clippy toutes cibles/options avec `-D warnings` réussi ; formatage vérifié.
- **4 tests instrumentés Android réussis** sur Nothing A063, Android 15 : adresses d'association invalides refusées ; HTTPS et mauvais jeton ; stockage chiffré, rechargement, IV renouvelé et détection d'altération ; découverte Wi-Fi et connexion sans approbation suivies de Lecture, Pause, Reprendre et Arrêter contre le lecteur synthétique. L'état du serveur confirme chaque commande et l'absence de lecture restante à la fin. Aucun relais ADB réseau n'était nécessaire pour cette exécution sur le Wi-Fi réel.
- Le test de stockage utilise un sous-dossier isolé. Le test Wi-Fi exige le certificat du serveur de démonstration et vérifie ses noms synthétiques avant toute commande. Il ne touche pas aux torrents utilisateur ni à une vraie box.
- Écrans observés directement via ARTEMIS pendant le développement : accueil, recherche et bibliothèque connectée avec deux vidéos de démonstration. L'exploration autonome Pro a été interrompue après une indisponibilité 503 du fournisseur ; elle ne constitue pas un parcours graphique complet validé. Le retrait final de la confirmation PC est vérifié par les tests de connexion/API ci-dessus.
- Compilation Android debug réussie. Les builds signés et Lint des itérations précédentes ont réussi ; les résultats, tailles et empreintes de la livraison finale sont consignés dans LIVRAISON-ANDROID.md.

Les tests n'ont lancé aucune vidéo sur une vraie box. Les commandes Android empruntent les contrôles DLNA existants, couverts par les tests SOAP. L'image sur le téléviseur reste à vérifier lors du premier usage réel. La recherche reprend après un refus du jeton ou plusieurs échecs réseau ; un cycle complet de veille du PC et un changement DHCP réel n'ont pas été testés.

Si l'ancien exécutable est ouvert, le script produit `TorrentBox-MiseAJour.exe` sans arrêter les transferts. Fermer l'ancienne fenêtre avant d'ouvrir la mise à jour. Les chiffres et empreintes de la section suivante décrivent la livraison précédente.

## Livraison précédente (historique)

La version Windows et son archive sont produites avec `scripts/package.ps1`. La fonction de capture est une option de développement (`ui-capture`), absente de la version distribuée.

- Exécutable après refonte et intégration PeerID : `dist/TorrentBox.exe`, 20352000 octets.
- Archive : `dist/TorrentBox-Windows.zip`, contenant l'exécutable, le mode d'emploi, la licence et les documents de validation.
- SHA-256 de l'exécutable livré : `C5AF067BC538DDD7DDE0FED4533C62BEC28725F749DDC581B6AD1277DA72F3EB`.

## Limites des preuves

Le lecteur des tests SOAP est simulé. Le transfert BitTorrent est réel, mais local : aucun téléchargement depuis un essaim Internet n'a été effectué. Le fichier synthétique sert à vérifier les octets transférés, pas le décodage audio/vidéo.

Un décodeur Orange a été découvert ; sa génération exacte n’a pas été confirmée. La confirmation d’usage par l’utilisateur précède la refonte et ne constitue pas un test exhaustif des codecs et sous-titres. L’image sur le téléviseur et le passage du flux média à travers le pare-feu n’ont pas été revérifiés par l’agent dans la nouvelle version. La réussite de la découverte, des tests et de la compilation ne doit pas être présentée comme une preuve de lecture réelle sur cette box.


## Arrière-plan et vidéos du dossier — 22 octobre 2026

- `cargo test --all-targets --all-features` : 22 tests réussis (11 bibliothèque, 4 interface, 4 HTTPS, 3 workflows torrent).
- `cargo clippy --all-targets --all-features -- -D warnings` et `cargo fmt --all -- --check` : réussis.
- Compilation Windows optimisée et compilation/lint Android release : réussies. APK 1.1.0 signée vérifiée et installée.
- Sur la release Windows : WM_CLOSE masque la vraie fenêtre sans arrêter le processus ; HTTPS répond et une commande de recherche de lecteurs est acceptée, puis achevée, en arrière-plan.
- Le callback natif de double-clic de notification rouvre la fenêtre. La commande Quitter du menu natif arrête le processus et le port HTTPS, y compris depuis la fenêtre masquée.
- Un fichier synthétique dans un sous-dossier a été ajouté pendant que la release était masquée. La télécommande réelle a affiché ce fichier avec la vidéo torrent existante (ARTEMIS). Après retrait du fichier synthétique, elle est revenue à une seule vidéo ; aucun fichier utilisateur n'a été supprimé.
- L'onglet Vidéos du dossier et son chemin ont été ouverts et contrôlés via UI Automation Windows. La version finale est relancée, la télécommande indique PC connecté.
- Cette validation n'a pas déclenché de lecture sur une TV réelle, ni mesuré un téléchargement actif dans la fenêtre masquée. Le transfert BitTorrent synthétique fait partie des tests automatiques ; la disponibilité des commandes et l'actualisation du catalogue en arrière-plan ont été vérifiées dans l'application réelle.

## Revue de code et améliorations — 30 octobre 2026

Corrections appliquées après la revue : ajouts sans verrou global (un lien magnet ne bloque plus l'application ni la télécommande), sélecteurs de fichiers hors du fil de l'interface, maintien de l'éveil du PC pendant une lecture TV, suivi de l'état du lecteur (`GetTransportInfo`) avec fin de lecture automatique et bouton Pause/Reprendre unique, remplacement d'une lecture en cours, recherche automatique des lecteurs toutes les 30 secondes tant qu'aucun n'est trouvé, message des lecteurs séparé de la barre d'état, détection des torrents déjà présents, collage d'un magnet avec Ctrl+V, validation par Entrée, temps restant, pourcentage arrondi vers le bas, ligne du tableau entièrement cliquable, tailles « 1,40 Go » identiques sur le PC et Android, titres Android limités au nom du fichier avec le dossier en sous-titre, écriture atomique des identifiants de la télécommande et parcours du dossier vidéo ralenti hors consultation. Nouveau : choix du dossier de destination des torrents, mémorisé, et bouton « Ouvrir le dossier » du torrent.

Vérifications exécutées sur ce code :

- `cargo fmt --check` réussi ; `cargo clippy --locked --all-targets -- -D warnings` réussi avec et sans `--all-features`.
- `cargo test --locked --all-targets` : **28 tests réussis, 0 échec**. Nouveaux tests : formats de taille et de durée, suivi de l'état du lecteur (fin après un vrai démarrage, lecteur muet non suivi, lecteur perdu), réponse `GetTransportInfo` du lecteur simulé, collage d'un magnet, destination choisie (sous-dossier conservé pour un torrent à plusieurs fichiers, fichier unique à la racine, dossier absent refusé, doublon signalé).
- Android : `:app:testDebugUnitTest` (format des tailles) et `:app:assembleDebug` réussis. Les tests instrumentés et la version signée n'ont pas été relancés.
- Aperçus natifs `downloads`, `sharing`, `add` et `small` capturés et examinés.

Ajout ultérieur : fenêtre Retirer avec **Retirer de la liste** ou **Supprimer définitivement** (fichiers et `.torrent` d'origine). **32 tests Rust réussis** ; nouveaux tests : effacement des seuls fichiers du torrent et de son dossier vidé (fichier voisin conservé), `.torrent` effacé uniquement si son info-hash correspond, liste des `.torrent` conservée après redémarrage, texte de confirmation. Aperçu `remove` capturé et examiné.

Non vérifié : lecture sur un vrai décodeur ou téléviseur (suivi d'état, remplacement de lecture), mise en veille réelle de Windows pendant un film, dialogue de choix de dossier sur le poste de l'utilisateur.

## Deuxième revue — 30 octobre 2026

Relecture indépendante du bureau et de la télécommande, constats vérifiés dans le code avant correction.

- Android : la recherche du PC reprend après un échec d'association (elle restait bloquée sur « PC trouvé »). Les commandes sont confirmées et leurs erreurs restent affichées jusqu'à fermeture. Le message d'activité du PC est visible. Seules les erreurs réseau comptent pour relancer la détection. Messages distincts pour une réponse illisible, 429 et 503. Accessibilité : régions annoncées par TalkBack, libellés lus une seule fois, bouton d'effacement de la recherche.
- Bureau :
  - une erreur ponctuelle de fichier ne vide plus « Vidéos du dossier », et le parcours ne canonicalise plus que les vidéos ;
  - l'ajout de plusieurs `.torrent` donne un bilan unique ;
  - une suppression incomplète nomme les fichiers restés et garde le `.torrent` ;
  - le dossier de destination d'un torrent à fichier unique n'est plus supprimé avec lui ;
  - la lecture en cours n'est arrêtée qu'une fois le nouveau fichier prêt, et elle reprend sa place en cas d'échec ;
  - un magnet mal formé est refusé dans le formulaire ;
  - l'état de la télécommande est reconstruit au plus une fois par seconde ;
  - le tableau des torrents s'agrandit avec la fenêtre ;
  - un dossier mémorisé introuvable est signalé au lieu d'un repli silencieux.
- Vérifications : `cargo fmt --check` ; `cargo clippy --locked --all-targets -- -D warnings`, avec et sans `--all-features` ; **33 tests Rust réussis** (nouveaux : bilan d'un ajout groupé, dossier de destination conservé après suppression) ; Android `:app:testDebugUnitTest`, `:app:assembleDebug` et `:app:lintDebug` réussis.
- Non vérifié : comportement sur un vrai téléphone avec TalkBack, ajout d'un magnet avec dossier choisi sur un vrai réseau (vérifié par lecture du code de librqbit uniquement), lecture sur la TV.

## Connexions entrantes et UPnP — 31 octobre 2026

Cause du partage proche de zéro : la session librqbit était créée sans écoute (`listen: None`), donc aucun pair ne pouvait se connecter au PC. Elle écoute désormais sur un port TCP fixe mémorisé, avec repli sur un port libre s'il est occupé. Option UPnP désactivée par défaut, activable sans redémarrer la session. Le port et l'état de l'UPnP sont affichés dans le menu Application et sous la navigation.

Non vérifié : joignabilité réelle du port depuis Internet, acceptation de l'UPnP par la box de l'utilisateur, effet sur le volume partagé. Ils dépendent de la box, du fournisseur d'accès et des pairs présents.

uTP activé en plus de TCP sur le même port (`ListenerMode::TcpAndUtp`) : les connexions sortantes tentent les deux protocoles et l'écoute accepte les deux. librqbit garde TCP seul si le port UDP est indisponible. Son code indique que uTP n'est pas encore son réglage par défaut ; la stabilité sur une longue durée n'a pas été vérifiée ici. L'UPnP ne redirige que le TCP.
