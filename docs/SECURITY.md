# Frontières de sécurité

## Données et réseau

Les fichiers `.torrent`, les liens magnet, les noms de fichiers, les descriptions SSDP/XML et les réponses des lecteurs sont considérés comme non fiables. La bibliothèque librqbit gère le protocole BitTorrent et la validation de ses métadonnées. Aucun algorithme cryptographique propre n'est introduit.

L'ajout, la suppression et la gestion des torrents restent dans la fenêtre native. La télécommande Android expose uniquement la liste des vidéos terminées, les lecteurs et les commandes de lecture par une API HTTPS locale, dans le mode réseau domestique de confiance choisi par l’utilisateur. Le service local démarre avec le PC et peut être désactivé durablement. Le serveur HTTP de médias est distinct et n'est ouvert que lors d'une lecture, sur l'interface utilisée pour découvrir le lecteur.

## Mesures appliquées

- Un verrou exclusif empêche deux instances de modifier simultanément les mêmes données.
- Les fichiers `.torrent` sont limités à 32 Mio et les liens magnet à 16 Kio.
- Les nouveaux torrents ne sont pas autorisés à écraser des fichiers déjà présents par défaut. La restauration des fichiers gérés est confiée à librqbit et revérifie les morceaux.
- Les médias sont obtenus par identifiant de torrent et de fichier. Un chemin fourni par HTTP n'est jamais interprété comme chemin disque.
- La lecture nécessite un torrent terminé, dans un état exploitable, avec une taille de fichier conforme. La canonicalisation vérifie que le fichier reste dans le dossier du torrent.
- Le serveur expose un seul média à une URL aléatoire UUID v4, créée par le générateur aléatoire de la bibliothèque. Cette URL n'est ni enregistrée dans un journal applicatif ni montrée dans l'interface. Seule l'adresse IP du lecteur sélectionné est autorisée.
- L'arrêt annule les corps de réponse actifs, révoque l'accès sur les connexions déjà ouvertes et ferme l'écoute. Des données déjà tamponnées dans le lecteur peuvent encore être lues.
- Pendant une lecture, le PC interroge le lecteur toutes les 5 secondes (`GetTransportInfo`). Un arrêt confirmé après un démarrage réel, ou 30 secondes sans réponse d'un lecteur qui répondait, révoque l'URL. Un lecteur qui ne répond jamais à cette commande n'est pas suivi : seul Arrêter ferme alors l'accès.
- Tant qu'une lecture est active, l'application demande à Windows de ne pas se mettre en veille (`SetThreadExecutionState`) ; la demande est retirée à la fin de la lecture ou à la fermeture.
- Le dossier de destination des nouveaux torrents est choisi par l'utilisateur dans la boîte de dialogue Windows, puis mémorisé dans le dossier de données local. Il n'est jamais fourni par le réseau ni par la télécommande. Les fichiers placés hors du dossier TorrentBox restent lus via l'identifiant de leur torrent, avec la même canonicalisation dans le dossier de ce torrent.
- Les URL de description et de commande UPnP doivent utiliser une adresse IPv4 littérale correspondant à l'émetteur SSDP. Les noms DNS, identifiants intégrés et redirections HTTP sont refusés. Le client UPnP ignore les proxys système.
- Les réponses de découverte sont limitées au sous-réseau de l'interface. Le nombre de descriptions par interface, la taille XML et les délais HTTP sont bornés. Les entités DTD sont refusées par le parseur XML par défaut.
- Les titres et URL sont échappés dans le XML SOAP et DIDL-Lite.
- Les erreurs SOAP sont vérifiées même lorsque le lecteur renvoie HTTP 200. L'interface parle de commande acceptée et demande de vérifier l'image.
- La suppression définitive n'existe que dans la fenêtre du PC, jamais dans la télécommande, derrière une confirmation qui détaille ce qui sera effacé. librqbit efface uniquement les fichiers listés par le torrent dans son dossier, puis les dossiers devenus vides ; les fichiers restés présents (ouverts ailleurs) sont signalés. Le `.torrent` d'origine, mémorisé à l'ajout dans le dossier de données local, n'est effacé que s'il existe encore et que son info-hash correspond au torrent supprimé. Les torrents ajoutés par lien magnet ou avant cette version n'ont pas de `.torrent` connu. La suppression est refusée pendant une lecture TV de ce torrent.
- Pas de modification du pare-feu Windows.
- Le moteur BitTorrent écoute sur un port fixe, en TCP et en uTP (UDP, même numéro), en IPv4 et IPv6, pour les connexions entrantes des pairs ; librqbit n'accepte que les poignées de main portant l'info-hash d'un torrent géré. Si le port fixe est occupé, un port libre est pris pour la session.
- L'ouverture UPnP de ce port sur la box est une option désactivée par défaut, mémorisée dans le dossier de données local. Elle ne concerne que ce port BitTorrent, en TCP uniquement, jamais la télécommande (42876/42877) ni le serveur média. Le bail de 60 secondes est renouvelé toutes les 30 secondes tant que l'option est cochée ; il expire d'ici une minute après sa désactivation ou la fermeture de l'application.
- Les causes détaillées susceptibles de contenir des URL de trackers privées ne sont pas affichées dans les erreurs de téléchargement. Aucun secret n'est demandé.

## Informations PeerID

Les diagnostics lisent uniquement la session librqbit de l’application. Le Peer ID et l’info-hash viennent du torrent géré. La clé et le port d’annonce sont lus dans l’annonceur actif par une extension locale en lecture du composant tracker. Ce registre ne possède que des références faibles, exige le couple info-hash/Peer ID et ne garde pas les annonceurs actifs après arrêt. Il n’introduit ni serveur HTTP de diagnostic ni capture réseau.

Les données restent en mémoire et ne sont pas exportées automatiquement. La clé est masquée jusqu’au clic Afficher ; la copie est explicite. Les chemins, paramètres, fragments et identifiants des URL de trackers ne sont jamais transmis au panneau de diagnostic. Le test d’intégration utilise des fichiers synthétiques et un tracker de boucle locale. Le dossier historique `PeerID`, ses JSON et les fichiers utilisateur ne sont pas lus à l’exécution ni inclus dans la distribution.

## Association de la télécommande

La découverte automatique utilise UDP 42877, avec une requête portant un nonce aléatoire. Les réponses sont limitées au sous-réseau de l'interface choisie et à dix par seconde ; elles contiennent l'adresse, le nom générique et le certificat public, jamais le jeton. Android vérifie que l'IP annoncée correspond à l'émetteur, puis ouvre HTTPS avec ce certificat. La première découverte relève d'une confiance au premier contact sur un réseau réputé sûr : sans comparaison hors bande, elle ne protège pas contre un appareil local qui se fait passer pour le PC.

À la demande explicite de l'utilisateur, aucun QR code ni accord sur le PC n'est exigé. L'API d'association délivre automatiquement les identifiants aux appareils du sous-réseau privé sélectionné. Cette appartenance réseau constitue l'autorisation ; il ne s'agit pas d'une liste blanche de téléphones. Un autre appareil de ce réseau peut donc lister les vidéos et commander la lecture. Les adresses publiques, IPv6, autres sous-réseaux privés et requêtes de navigateur avec Origin sont refusées. Les routes de contrôle vérifient aussi le sous-réseau et le jeton. L'application ne publie pas le service sur Internet et n'ouvre pas de port sur le routeur ; le routeur et ses éventuels proxys/redirections restent dans la zone de confiance.

Le serveur HTTPS écoute uniquement l'adresse IPv4 privée choisie et le port TCP 42876. Il ne configure ni le routeur ni le pare-feu. Il utilise rustls avec un certificat local généré par rcgen (ECDSA P-256) contenant l'adresse IP dans son SAN. Le QR code transporte le certificat public, l'adresse et un jeton aléatoire de 64 caractères hexadécimaux (deux UUID v4, 244 bits aléatoires). Ce code doit être transmis en personne et rester privé : sa possession permet de commander les lectures.

Android utilise le certificat associé comme unique ancre de confiance via TrustManagerFactory et conserve la vérification de nom d'hôte TLS d'OkHttp. Les redirections, les proxys, les URL publiques/DNS, les identifiants intégrés, les paramètres et les fragments sont refusés. Seule la version de débogage autorise la boucle locale pour les essais. Aucune option de désactivation de TLS n'est utilisée.

Le certificat privé et le jeton sont chiffrés au repos côté PC par Windows DPAPI, lié au compte Windows. Sur Android, l'association est conservée dans le dossier privé exclu des sauvegardes, sous AES-256-GCM avec une clé Android Keystore non exportée, un IV frais produit par le fournisseur pour chaque écriture, un tag de 128 bits et une AAD composée du nom du paquet et de la version du format. Les écritures Android sont atomiques. Une association illisible échoue explicitement et nécessite une nouvelle association ; aucun repli en clair n'est prévu. Le niveau matériel du Keystore dépend du téléphone.

Le jeton est envoyé dans Authorization, comparé en temps constant et jamais dans une URL. Les requêtes portant Origin sont refusées, aucune règle CORS n'est ouverte, les réponses portent no-store. Le corps JSON de commande est limité à 4 Kio, la file à 8 demandes et l'attente d'acceptation à 5 secondes. La fenêtre PC valide de nouveau le lecteur et le fichier terminé. Une nouvelle lecture remplace la précédente : celle-ci reçoit d'abord Stop et son URL est révoquée. Les identifiants du téléphone ne deviennent jamais des chemins ou des URL arbitraires. L'API n'expose ni diagnostics PeerID, ni clés de trackers, ni ajout/suppression de torrent.

Désactiver ferme le serveur et invalide les demandes encore en attente. Renouveler la connexion change le certificat et le jeton ; un changement d’adresse les régénère aussi. Les appareils du réseau local peuvent ensuite obtenir automatiquement les nouveaux identifiants. Pour supprimer tout accès, utiliser Désactiver. Relancer la détection efface l’association Android et reprend la recherche. Les secrets restent accessibles à l'application en mémoire pendant l'usage ; un processus compromis sous le même compte ou un téléphone compromis est hors de cette frontière. L'association peut commander le PC tant qu'il reste activé, sans confirmation locale à chaque lecture.

## Limites de lecture et de validation

### Catalogue local et arrière-plan

La fermeture de la fenêtre Windows ne révoque plus l'accès réseau : elle masque la
fenêtre, tandis qu'un traitement indépendant continue de traiter les événements,
les commandes de télécommande et les actualisations. **Quitter Torrent Box** arrête
ce traitement puis la session, le serveur de télécommande et le serveur média.

Le catalogue local parcourt uniquement le dossier TorrentBox et ses sous-dossiers ;
un élément illisible ou qui se résout hors de ce dossier est ignoré, sans vider la liste,
même lorsqu'un autre dossier de destination est choisi pour les torrents, avec des
limites de 50 000 éléments et 32 niveaux. Il est relu toutes les 5 secondes quand
l'onglet est affiché ou qu'une télécommande consulte la liste, sinon toutes les minutes. Les jonctions
et liens symboliques sont ignorés. Tous les fichiers appartenant à un torrent,
terminé ou non, sont exclus. Si les métadonnées torrent manquent, ce catalogue est
temporairement vidé. Deux observations identiques de taille et de date de
modification sont requises ; cela limite l'apparition des copies en cours, sans
garantir la complétude d'un fichier téléchargé par un autre logiciel.

Le protocole Android conserve ses champs numériques : le torrent_id réservé
4294967295 désigne la bibliothèque locale, file_index est un identifiant aléatoire
du catalogue. Aucun chemin fourni par le téléphone n'est utilisé. La lecture
revérifie l'appartenance au dossier, la taille, la date et l'absence de prise en
charge par un torrent, puis réutilise le serveur média limité au lecteur choisi.
L'ajout de fichiers au dossier les rend donc visibles aux télécommandes autorisées
du réseau domestique. Le dossier local reste dans la zone de confiance.

UPnP/DLNA utilise ici HTTP en clair sur le réseau local. L'adresse IP autorisée et l'URL aléatoire ne sont pas une authentification forte du téléviseur. Un réseau local hostile ou un appareil compromis reste hors des garanties de ce mécanisme. La validation TLS demeure active pour les échanges HTTPS du moteur torrent.

La détection de complétude repose sur la vérification des morceaux par librqbit, puis sur la taille du fichier. Une modification locale de même taille après vérification n'est pas détectée en continu. La canonicalisation ne constitue pas une protection contre un processus local malveillant remplaçant un fichier ou un lien pendant son ouverture. Le compte Windows local et le dossier de téléchargement sont dans la zone de confiance.

Le statut de lecture physique, les codecs, le pare-feu et le comportement d'une box réelle doivent être testés sur le matériel cible. Les tests avec un lecteur simulé ne prouvent pas une compatibilité matérielle universelle. Ce document n'est pas une attestation de conformité ni un audit indépendant des dépendances.
