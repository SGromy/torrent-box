# Livraison Android et Windows — 22 octobre 2026

Version actuelle : connexion automatique sur le réseau domestique, sans QR code ni demande d'autorisation dans Torrent Box, fonctionnement Windows en arrière-plan et catalogue des vidéos du dossier.

- Windows : **TorrentBox.exe**, 23954944 octets, compilation optimisée réussie.
- Android : **TorrentBox-Remote.apk**, 1398223 octets, Android 8 minimum, version 1.1.0 (code 3), paquet `fr.torrentbox.remote`.
- APK release signée : signature v2 vérifiée avec apksigner ; installation réussie sur le téléphone Nothing A063 connecté. Les paquets de test ont été désinstallés.
- Lint Android release : zéro erreur. Des avertissements restent concernant les versions de dépendances/SDK plus récentes et l'orientation de la caméra de secours.
- Validation actuelle : 22 tests Rust, Clippy toutes cibles/options sans avertissement et contrôle Android release réussis. Les tests instrumentés Android et le test Wi-Fi sur lecteur synthétique des livraisons antérieures sont détaillés plus bas ; ils ne sont pas présentés comme relancés pour les changements de libellés de la version 1.1.0.
- Le serveur de démonstration est arrêté. Aucun téléchargement utilisateur ni aucune lecture sur une vraie box n'a été modifié pendant les tests.

## Utilisation

Quitter l'ancienne version avec **Quitter Torrent Box** (ou fermer sa fenêtre si elle précède le mode arrière-plan), lancer le nouvel exécutable Windows, puis ouvrir **Torrent Box Télécommande** sur Android. Les appareils doivent être sur le même réseau local. Choisir une vidéo et toucher **Lire sur la box**. Si plusieurs lecteurs sont présents, sélectionner la box dans **Lire sur**.

La version finale autorise les appareils du sous-réseau domestique sélectionné. Le bouton **Désactiver** du panneau Télécommande coupe cet accès. Le PC doit rester allumé et Torrent Box ouvert. L'image sur une vraie box reste à vérifier au premier usage de cette version.

## Empreintes SHA-256

Windows : `8929AE1946223B980FA02C7709508FEB7400F3C52E21A040B765672485DB684C`

Android : `778E263B03B4EE97033A5E2DA1D56683078BAEBE96315AA7AFE33E11C69DB4A7`

## Arrière-plan Windows et vidéos du dossier

La croix masque la fenêtre ; le moteur est traité par un fil indépendant. L'icône
de notification propose Ouvrir et Quitter ; un double-clic restaure la fenêtre.
Le menu Application propose aussi l'arrêt réel. Une restauration native de la
fenêtre précède les commandes egui, car une fenêtre masquée ne traitait pas
toujours les demandes de rafraîchissement lors des premiers essais.

Les vidéos indépendantes du dossier Téléchargements/TorrentBox et de ses
sous-dossiers sont recensées toutes les cinq secondes, après deux observations
stables, dans Vidéos du dossier et sur Android. Les fichiers des torrents, y
compris incomplets, sont exclus. Les commandes gardent le protocole numérique
compatible avec Android 1.0.1. Android 1.1.0 ajuste les libellés et a été installé
sur le Nothing A063 après vérification de sa signature v2.

La release Windows a été testée par messages natifs Windows : fenêtre réellement
invisible après la croix, réponse HTTPS et commande de recherche des lecteurs
acceptée en arrière-plan, réouverture par le callback de double-clic de l'icône,
puis arrêt du processus et du serveur après la commande Quitter du menu natif.
Un fichier synthétique ajouté au dossier pendant que la fenêtre était masquée
est apparu dans la télécommande, observé avec ARTEMIS. Il a été retiré après l'essai.
Les téléchargements utilisateur sont conservés. Aucune lecture TV n'a été lancée.

Les tests Rust de cette évolution couvrent aussi les fichiers modifiés/supprimés,
les exclusions et le confinement au dossier. Les tests Android instrumentés de
la section 1.0.1 ci-dessous sont historiques ; cette évolution ne change que les
libellés Android. Les résultats récents sont dans `logs/background-tests.log`,
`logs/background-clippy.log`, `logs/background-release.log` et `logs/android-library-release.log`.

## Correctif de connexion Android 1.0.1

Erreur reproduite sur le téléphone via ADB : `NetworkOnMainThreadException`
dans `ConscryptEngineSocket.close` / `RealConnectionPool.evictAll`. La découverte
UDP et l'association HTTPS du PC fonctionnaient, mais la fermeture du client TLS
sur le fil principal interrompait le parcours d'association dans le ViewModel.

Le parcours HTTPS complet utilise maintenant Dispatchers.IO. La fermeture d'un
RemoteClient appelé depuis le fil principal est également déportée sur l'exécuteur
du client, y compris lors des callbacks de cycle de vie. La validation TLS reste
active. Les diagnostics ne journalisent que les types d'exception et les positions
du code, sans jeton ni réponse réseau.

Validation exécutée le 22 octobre 2026 :
- Compilation release et lint réussis ; signature APK v2 vérifiée.
- Installation de la release 1.0.1 sur le Nothing A063 confirmée par ADB.
- Quatre tests instrumentés ciblés réussis sur un serveur synthétique isolé :
  validation des adresses, TLS et rejet de jeton incorrect, stockage chiffré,
  fermeture d'une connexion TLS établie depuis le fil principal.
- Sur la release installée, ARTEMIS observe « PC connecté », une vidéo téléchargée
  et le lecteur « Decodeur TV Orange » provenant du vrai Torrent Box sur le Wi-Fi.
- Aucune commande de lecture n'a été envoyée au décodeur pendant ce diagnostic.

Preuves locales : `logs/android-discovery-fix-device-tests.log` et
`logs/android-discovery-fix-release.log`. Les 20 tests Rust et les tests de commandes
Wi-Fi sur lecteur synthétique mentionnés plus haut appartiennent à la livraison
précédente ; ils n'ont pas été relancés pour ce correctif Android.
