# Torrent Box Télécommande — Spécification finale de refonte Android

Base retenue : proposition « Salon » (moyenne des trois jurys 8,48, devant « Télécommande d'abord » 8,34 et « M3 canonique » 7,78). Greffes citées par les juges : feuille « Lecteur » en `ModalBottomSheet` avec icône TV, coche et message « Aucun lecteur trouvé » (Télécommande d'abord) ; Pause / Reprendre à 56 dp et retour haptique (Télécommande d'abord) ; « Associer autrement » repliable sans vider le code (Télécommande d'abord) ; compteur « k sur n » en recherche (Télécommande d'abord) ; rôle `tertiary` = WARNING dans le `ColorScheme`, `windowBackground` jour/nuit, `AnimatedVisibility` sur la barre basse, `runCatching` sur les intents Réglages, Ethernet accepté, règle `displayTitle` sûre, « Changer de PC… » avec points de suspension, carte « Aucun lecteur trouvé » avec action (M3 canonique).

Désaccords tranchés (le choix et sa raison) :

| Sujet | Choix | Pourquoi |
|---|---|---|
| Choix du lecteur | `ModalBottomSheet` ouverte par le bouton Cast, pas `DropdownMenu` | lignes 56 dp sous le pouce, et la feuille s'ouvre même sans lecteur : plus d'impasse « Cast désactivé donc impossible d'actualiser » |
| Barre basse | seulement quand `playing != null` | avec deux vidéos, 72 dp permanents pour un nom de lecteur est trop cher ; le nom vit dans la ligne d'état « Connecté · Box du salon » |
| Accès à « Changer de PC » | menu `MoreVert` › « Changer de PC… » | action rare, convention Android ; une icône `LinkOff` nue à portée de pouce ouvre un dialogue d'oubli |
| Bouton de confirmation du dialogue | « Oublier et rechercher », couleur `primary` | verbe honnête ; pas de rouge, rien n'est détruit (le bureau réserve ERROR à « Supprimer définitivement ») |
| Échec de commande | Snackbar `Indefinite` avec croix | un `Long` de 10 s se manque en regardant la TV ; une carte en flux demanderait une logique nouvelle |
| Wi-Fi coupé, premier chargement, permission caméra | dérivés dans l'UI | « logique ViewModel conservée » ; la variante de M3 canonique allonge le spinner jusqu'au timeout OkHttp |
| Champ de recherche | `OutlinedTextField` `CircleShape` 48 dp, visible si plus de 6 vidéos ou requête non vide | `SearchBar(inputField=…)` change de signature entre versions ; 9 était arbitraire |
| Nettoyage du titre | oui, à l'affichage seulement, avec test JVM | voir § 5 |
| Ligne en lecture | icône `PlayCircle` / `PauseCircle` 24 dp `primary` en `leadingContent` | un point de 6 dp à côté des icônes `Movie` de 24 dp passe pour une icône manquante ; le point + mot reste la règle partout ailleurs |
| Textes | français codé en dur, pas de `strings.xml` | une seule langue, aucune ressource aujourd'hui, pluriels faits par un `when` ; à revoir le jour d'une deuxième langue |
| Écran d'initialisation | même `Scaffold` que la bibliothèque | pas de saut de mise en page au premier affichage |

Écartés : notification média / `MediaSession`, `SearchBar` M3, `BottomAppBar` 80 dp, texte sous les icônes de transport, carte « Lire sur », `NoticeCard`, `PlaybackButton`, tuile et slogan d'association, modification de `RemoteViewModel`, nouvelle dépendance.

Contraintes dures conservées : aucune dépendance ajoutée ; `RemoteViewModel`, `RemoteClient`, `Discovery`, `PairingStore`, `Pairing` inchangés (seuls des champs dérivés en UI) ; `AssociationTest` intact (il n'instancie aucun composable) ; mode sombre système ; cibles 48 dp ; tout en sp.

## 1. Principes

1. Une couleur d'accent (`#126B5E`) réservée aux actions et à la sélection. Un état = un point 6 dp + un mot en couleur de texte ; le mot n'est jamais coloré.
2. Des lignes, pas des cartes : la bibliothèque est une liste de `ListItem` de 72 dp tapables séparés par des hairlines. Sept à huit vidéos par écran au lieu de deux.
3. L'action la plus fréquente est sous le pouce : Pause / Reprendre / Arrêter vivent dans une barre basse qui n'apparaît que pendant une lecture.
4. Un événement passe, un état reste : confirmation = Snackbar auto-fermé ; perte de connexion, erreur du PC, aucun lecteur = carte en flux avec une action. Le message du PC n'est montré que s'il explique un blocage.
5. Android d'abord : `Scaffold` + `TopAppBar` qui se replie, edge-to-edge, mode sombre système, cibles 48 dp, tailles en sp, `liveRegion` sur les `Text` eux-mêmes, en-têtes déclarés.
6. Même vocabulaire que le bureau : « Lire sur la TV », « Lecteur », « Actualiser les lecteurs », « Lecture envoyée », « En pause ». Casse de phrase partout ; gras réservé au nom de l'app.
7. Aucune logique nouvelle dans `RemoteViewModel` : Wi-Fi du téléphone, permission caméra, premier chargement, titre nettoyé, textes de confirmation sont dérivés dans l'UI.

## 2. Système visuel

### 2.1 Couleurs (`Theme.kt`)

`TorrentBoxTheme(content)` = `MaterialTheme(colorScheme = if (isSystemInDarkTheme()) DarkScheme else LightScheme, typography = Typography())`. `MainActivity.onCreate` appelle `enableEdgeToEdge()` avant `setContent`. `res/values/styles.xml` : parent `android:style/Theme.Material.DayNight.NoActionBar`, suppression de `windowLightStatusBar`, `android:windowBackground` = `#F3F6F5` ; nouveau `res/values-night/styles.xml` identique avec `#111A1A` (pas de flash blanc avant Compose). La `Surface` racine actuelle disparaît : le `Scaffold` porte `containerColor = background`.

Clair (`lightColorScheme`) :

| Rôle | Hex | Famille bureau | Usage |
|---|---|---|---|
| `primary` | `#126B5E` | ACCENT | boutons pleins, icônes d'action, point « Lecture », indicateur de progression |
| `onPrimary` | `#FFFFFF` | | |
| `primaryContainer` / `onPrimaryContainer` | `#E5F2ED` / `#1B2F30` | TINT / INK | |
| `secondary` / `onSecondary` | `#536768` / `#FFFFFF` | MUTED | icône du dialogue |
| `secondaryContainer` / `onSecondaryContainer` | `#E5F2ED` / `#1B2F30` | TINT / INK | fond des `FilledTonalIconButton`, carte « Aucun lecteur » |
| `tertiary` / `onTertiary` | `#7D5119` / `#FFFFFF` | WARNING | point « En pause », point « PC occupé » |
| `tertiaryContainer` / `onTertiaryContainer` | `#F7E9D6` / `#4A2F0C` | | non utilisé, défini pour cohérence |
| `background` / `onBackground` | `#F3F6F5` / `#1B2F30` | BACKGROUND / INK | fond d'écran |
| `surface` / `onSurface` | `#FFFFFF` / `#1B2F30` | SURFACE / INK | feuille, dialogue, cartes |
| `surfaceVariant` / `onSurfaceVariant` | `#E5F2ED` / `#536768` | TINT / MUTED | champ de recherche, textes secondaires |
| `surfaceContainerLowest` | `#FFFFFF` | | |
| `surfaceContainerLow` | `#F3F6F5` | | |
| `surfaceContainer` | `#EEF3F1` | HOVER | barre basse, `TopAppBar` repliée |
| `surfaceContainerHigh` | `#FFFFFF` | | dialogue, feuille |
| `surfaceContainerHighest` | `#E7EEEF` | | |
| `outline` | `#788E87` | OUTLINE | point neutre (« Connexion au PC… »), trait des champs |
| `outlineVariant` | `#D6E1DC` | LINE | hairlines, piste de progression, bord de carte |
| `error` / `onError` | `#9E302D` / `#FFFFFF` | ERROR | icône `WifiOff`, texte d'erreur |
| `errorContainer` / `onErrorContainer` | `#F9ECEB` / `#6E1F1C` | | `ErrorCard` |
| `inverseSurface` / `inverseOnSurface` | `#1B2F30` / `#F3F6F5` | INK | Snackbar |
| `inversePrimary` | `#8FD3C4` | | action du Snackbar |
| `scrim` | `#000000` | | |

Contrastes clair (calculés, non mesurés) : INK/`#F3F6F5` 13,5:1 ; MUTED/`#F3F6F5` 5,7:1 ; MUTED/`#E7EEEF` 5,1:1 ; ACCENT/`#F3F6F5` 5,9:1 ; blanc/ACCENT 6,4:1 ; INK/TINT 12,2:1 ; ERROR/`#F9ECEB` 6,2:1 ; `#6E1F1C`/`#F9ECEB` 9,4:1 ; WARNING/`#F3F6F5` 6,3:1 ; `#F3F6F5`/`#1B2F30` 13,5:1 (Snackbar). Tout ≥ 4,5:1, labelMedium 12 sp compris.

Sombre (`darkColorScheme`) :

| Rôle | Hex |
|---|---|
| `primary` / `onPrimary` | `#8FD3C4` / `#0B3A34` |
| `primaryContainer` / `onPrimaryContainer` | `#1F4A43` / `#C9EBE3` |
| `secondary` / `onSecondary` | `#A9BAB6` / `#1B2626` |
| `secondaryContainer` / `onSecondaryContainer` | `#243231` / `#D7E3E0` |
| `tertiary` / `onTertiary` | `#E0B079` / `#3E2708` |
| `tertiaryContainer` / `onTertiaryContainer` | `#5A3A14` / `#FFDFB3` |
| `background` / `onBackground` | `#111A1A` / `#E3ECEA` |
| `surface` / `onSurface` | `#111A1A` / `#E3ECEA` |
| `surfaceVariant` / `onSurfaceVariant` | `#243231` / `#A9BAB6` |
| `surfaceContainerLowest` / `Low` / `Container` / `High` / `Highest` | `#0C1313` / `#171F1F` / `#1B2626` / `#243030` / `#2C3A3A` |
| `outline` / `outlineVariant` | `#5E716E` / `#324140` |
| `error` / `onError` | `#E89590` / `#4A1210` |
| `errorContainer` / `onErrorContainer` | `#5A2420` / `#F6D4D1` |
| `inverseSurface` / `inverseOnSurface` / `inversePrimary` | `#E3ECEA` / `#1B2F30` / `#126B5E` |
| `scrim` | `#000000` |

Contrastes sombre : `#E3ECEA`/`#111A1A` 15,8:1 ; `#A9BAB6`/`#1B2626` 7,5:1 ; `#8FD3C4`/`#111A1A` 10,4:1 ; `#0B3A34`/`#8FD3C4` 7,8:1 ; `#E89590`/`#111A1A` 8,3:1 ; `#F6D4D1`/`#5A2420` 8,0:1 ; `#E0B079`/`#111A1A` 9,2:1.

Aucune couleur hors schéma : le point « En pause » lit `MaterialTheme.colorScheme.tertiary`, le point neutre `outline`.

### 2.2 Typographie

`Typography()` Material 3 par défaut (Roboto système, tout en sp, Dynamic Type natif). Rôles utilisés, rien d'autre :

| Style | Taille | Usage |
|---|---|---|
| `titleLarge` + `FontWeight.Bold` | 22 sp | « Torrent Box » dans la `TopAppBar` (seul gras de l'app) |
| `titleLarge` | 22 sp | « Connexion au PC » |
| `headlineSmall` | 24 sp | titre du dialogue (défaut M3) |
| `titleMedium` | 16 sp | « Vidéos », « Lecteur », titres de ligne, titre de la barre basse, titre d'état vide |
| `bodyMedium` | 14 sp | corps, messages, supporting des cartes |
| `bodySmall` | 12 sp | pied de page, supporting des lignes, message du PC |
| `labelLarge` | 14 sp | boutons (défaut M3) |
| `labelMedium` | 12 sp | mots d'état, compteur, ligne 2 de la barre basse |

Plus aucun texte en majuscules, plus de `headlineLarge`, plus de `FontWeight.Bold` hors du nom de l'app.

### 2.3 Formes et espacements

- Formes : `ListItem` sans forme ; `OutlinedCard`, `ErrorCard`, carte « Aucun lecteur » rayon 12 dp ; champ de recherche `CircleShape` ; boutons M3 par défaut ; dialogue et feuille par défaut (28 dp) ; point d'état cercle 6 dp.
- Échelle 4 / 8 / 16 / 24. Marges d'écran 16 dp (bibliothèque) et 24 dp (association). `TopAppBar` 64 dp. `ListItem` 72 dp (deux lignes). Hairline 1 dp `outlineVariant` inset 16 dp. Barre basse `heightIn(min = 72.dp)`, padding 16 / 8 dp. Progression 4 dp. Cibles tactiles ≥ 48 dp (`IconButton`, `TextButton` `heightIn(48)`, champ 48 dp, lignes de feuille 56 dp). Spinner inline 16 dp (ligne d'état) / 20 dp (association). Icônes 24 dp ; `WifiOff` 16 dp dans la ligne d'état ; 48 dp dans les états vides ; 28 dp dans les boutons de transport de 56 dp.

### 2.4 Icônes (`material-icons-extended`, aucune image)

`Cast` (lecteur), `MoreVert` (plus d'options), `LinkOff` (changer de PC), `Movie` (ligne, état vide), `PlayCircle` / `PauseCircle` (ligne en cours), `PlayArrow` / `Pause` / `Stop` (transport), `Refresh` (actualiser), `Tv` (lignes de la feuille Lecteur), `Check` (lecteur sélectionné), `Search` / `Close` / `SearchOff` (recherche), `WifiOff` (hors Wi-Fi, PC injoignable), `QrCodeScanner`, `ContentPaste`, `ExpandMore` / `ExpandLess` (« Associer autrement »). Le logo `Tv` de l'en-tête et la tuile `LiveTv` disparaissent.

## 3. Structure

`RemoteScreen(state, …)` aiguille : `!state.paired && !state.initializing` → `PairingScreen` ; sinon `LibraryScreen` (qui couvre aussi l'initialisation et le premier chargement, voir § 5.6). Plus de `Column` racine ni de `safeDrawingPadding()` : chaque écran est un `Scaffold` qui gère les insets.

`LibraryScreen` = `Scaffold(topBar, bottomBar, snackbarHost, containerColor = background)` :

- `TopAppBar` (`@OptIn(ExperimentalMaterial3Api::class)`, `enterAlwaysScrollBehavior()`, `containerColor = background`, `scrolledContainerColor = surfaceContainer`). `title` = `Column { Text("Torrent Box", titleLarge, Bold) ; ConnectionStatus(...) }` (voir § 8.1). `actions` = `CastButton` (§ 7) puis `IconButton` `MoreVert` contentDescription « Plus d'options » ouvrant un `DropdownMenu` à un item « Changer de PC… » (leading `LinkOff`, désactivé si `state.working`). Pendant l'initialisation et le premier chargement, `actions` est vide.
- Contenu : `LazyColumn(Modifier.nestedScroll(scrollBehavior.nestedScrollConnection), contentPadding = innerPadding + 16 dp bas)`, chaque item avec `key` et `Modifier.animateItem()`.
- `bottomBar` : `AnimatedVisibility(library?.playing != null, slideInVertically { it } + fadeIn(), slideOutVertically { it } + fadeOut()) { NowPlayingBar(...) }` (§ 6).
- `snackbarHost = SnackbarHost(host)` : le `Scaffold` place le Snackbar au-dessus de la barre basse.

`PairingScreen` = `Scaffold(topBar = TopAppBar(title « Torrent Box » Bold, sans action), containerColor = background)` avec une `Column` `verticalScroll` dedans.

## 4. Écran Association (`PairingScreen.kt`)

`Column(Modifier.padding(innerPadding).verticalScroll(...).padding(24.dp), spacedBy(16.dp))` :

1. `Text("Connexion au PC", titleLarge, Modifier.semantics { heading() })`.
2. `Text("Ouvrez Torrent Box sur le PC, sur le même Wi-Fi que ce téléphone.", bodyMedium, onSurface)`.
3. Bloc d'état sans carte, selon l'état (ci-dessous).
4. `state.error?.let { ErrorCard(it) }`.
5. `TextButton` pleine largeur `heightIn(48)` « Associer autrement » avec icône `ExpandMore` / `ExpandLess` à droite, libellé fixe, bascule `alternative` (`rememberSaveable`). Replier ne vide jamais le code.
6. Si `alternative` : `OutlinedCard(border = 1 dp outlineVariant, shape 12 dp)` avec deux `ListItem` 56 dp cliquables (`role = Button`) :
   - « Scanner le QR code du PC », leading `QrCodeScanner` 24 dp `primary`. Masqué si `!packageManager.hasSystemFeature(PackageManager.FEATURE_CAMERA_ANY)`. Tap → `cameraPermission.launch(Manifest.permission.CAMERA)` où `cameraPermission = rememberLauncherForActivityResult(ActivityResultContracts.RequestPermission()) { ok -> if (ok) scanner.launch(options) else cameraDenied = true }`. `options` inchangées (`QR_CODE`, prompt « Scannez le code affiché dans Torrent Box sur le PC », sans bip, orientation libre). `result.contents == null` = annulation, rien à afficher.
   - « Coller un code », leading `ContentPaste`. Tap → `manual = true`.
   Sous la carte, si `cameraDenied` : `ErrorCard("Autorisez l’appareil photo pour scanner le QR code, ou collez le code d’association.")` + `TextButton` « Ouvrir les réglages de l’application » → `runCatching { startActivity(Intent(Settings.ACTION_APPLICATION_DETAILS_SETTINGS, Uri.fromParts("package", packageName, null))) }`.
   Si `manual` : `OutlinedTextField` label « Code copié depuis le PC », `PasswordVisualTransformation()` conservée, `KeyboardOptions(keyboardType = Password, imeAction = Done)`, `keyboardActions = KeyboardActions(onDone = { if (code.isNotBlank()) pair(code) })`, `maxLines = 3`, limite 16 384 caractères, `trailingIcon = IconButton` 48 dp `ContentPaste` contentDescription « Coller le code » qui lit `LocalClipboardManager.current.getText()?.text?.take(16384)`, `supportingText` = « Sur le PC : Télécommande › Copier le code » si vide, sinon « Code collé (412 caractères) » (nombre réel). Le code reste dans un `remember` simple (jamais `rememberSaveable` : credential). Puis `Button` pleine largeur `heightIn(48)` « Associer le PC », `enabled = code.isNotBlank() && !state.working`, qui appelle `pair(code)` sans vider le champ (le ViewModel bascule l'écran en cas de succès).
7. `state.working` : `Row { CircularProgressIndicator(20.dp, strokeWidth 2.dp) ; Text("Connexion sécurisée au PC…", bodyMedium) }` ; tous les boutons et le champ `enabled = false`.
8. Pied : `Text("Le PC doit rester allumé avec Torrent Box actif, même en arrière-plan.", bodySmall, onSurfaceVariant)`.

Wi-Fi dérivé en UI : `rememberIsOnLocalNetwork()` = `DisposableEffect` qui enregistre un `ConnectivityManager.NetworkCallback` via `registerDefaultNetworkCallback` (lecture initiale `getNetworkCapabilities(activeNetwork)`), vrai si `hasTransport(TRANSPORT_WIFI) || hasTransport(TRANSPORT_ETHERNET)`, désenregistré à la sortie. La découverte UDP du ViewModel continue quoi qu'il en soit.

Bloc 3 selon l'état :

| État | Condition | Rendu |
|---|---|---|
| Recherche | défaut, réseau local présent, `!working` | `Row { CircularProgressIndicator 20 dp ; Text(state.discoveryMessage, bodyMedium, onSurfaceVariant, liveRegion Polite) }` puis `LinearProgressIndicator` 4 dp (piste `outlineVariant`) |
| PC introuvable | idem, message du ViewModel « En attente du PC. Ouvrez Torrent Box sur le même réseau Wi-Fi. » | même rendu |
| Hors réseau local | `!isOnLocalNetwork` | `Row { Icon(WifiOff, 24 dp, error) ; Text("Le téléphone n’est pas en Wi-Fi. Connectez-le au réseau du PC.", bodyMedium, liveRegion Polite) }` + `TextButton` « Ouvrir les réglages Wi-Fi » → `runCatching { startActivity(if (SDK_INT >= 29) Intent(Settings.Panel.ACTION_WIFI) else Intent(Settings.ACTION_WIFI_SETTINGS)) }` ; pas de barre de progression ; `discoveryMessage` non affiché |
| Association en cours | `state.working` | bloc 3 masqué, bloc 7 visible |
| Échec | `state.error != null` | bloc 3 (recherche) + `ErrorCard` Assertive ; le ViewModel affiche déjà « Nouvelle recherche du PC dans quelques secondes… » |
| Caméra refusée | `cameraDenied` | `ErrorCard` + lien réglages ; la ligne QR reste (le système peut redemander) |
| Sans caméra | `!FEATURE_CAMERA_ANY` | ligne QR absente, « Coller un code » seul |

Textes de l'écran, mot pour mot : « Connexion au PC » · « Ouvrez Torrent Box sur le PC, sur le même Wi-Fi que ce téléphone. » · « Le téléphone n’est pas en Wi-Fi. Connectez-le au réseau du PC. » · « Ouvrir les réglages Wi-Fi » · « Connexion sécurisée au PC… » · « Associer autrement » · « Scanner le QR code du PC » · « Coller un code » · « Code copié depuis le PC » · « Coller le code » · « Sur le PC : Télécommande › Copier le code » · « Code collé (412 caractères) » · « Associer le PC » · « Autorisez l’appareil photo pour scanner le QR code, ou collez le code d’association. » · « Ouvrir les réglages de l’application » · « Scannez le code affiché dans Torrent Box sur le PC » · « Le PC doit rester allumé avec Torrent Box actif, même en arrière-plan. ». Supprimés : tuile 88 dp, « Vos films. Votre canapé. », « Choisissez une vidéo… », « Connexion automatique », « QR code de secours », « Utiliser un code d’association ».

## 5. Bibliothèque (`LibraryScreen.kt`, `FilmRow.kt`, `Titles.kt`)

### 5.1 Items de la `LazyColumn`, dans l'ordre

| key | Condition | Contenu |
|---|---|---|
| `loading` | `library == null && state.error == null` | `LinearProgressIndicator` 4 dp pleine largeur + `Text("Chargement des vidéos…", bodyMedium, onSurfaceVariant, padding 16 dp)` ; rien d'autre n'est rendu |
| `error` | `state.error != null` | `ErrorCard(state.error)` |
| `pc-error` | `library.error && message.isNotBlank()` | `ErrorCard(library.message)` |
| `no-reader` | `library.ready && readers.isEmpty()` | `Card(containerColor = secondaryContainer, shape 12 dp)` padding 16 dp : `Text("Aucun lecteur trouvé. Allumez votre box ou votre TV, puis actualisez.", bodyMedium, onSecondaryContainer)` + `TextButton` « Actualiser les lecteurs » (leading `Refresh`, `enabled = enabled && !scanning`, texte « Recherche en cours… » pendant `scanning`) |
| `header` | `library != null` | `Row(padding 16/8 dp, baseline) { Text("Vidéos", titleMedium, heading()) ; Spacer(weight) ; Text(compteur, labelMedium, onSurfaceVariant) }` |
| `search` | `films.size > 6 \|\| query.isNotEmpty()` | voir § 5.4 |
| `empty` | `library.ready && films.isEmpty() && query.isEmpty()` | `EmptyState(Movie, "Aucune vidéo pour l’instant", "Les vidéos apparaissent ici une fois leur téléchargement terminé sur le PC.")` |
| `no-match` | `query.isNotEmpty() && filtered.isEmpty()` | `EmptyState(SearchOff, "Aucun résultat pour « {query} »", null, action = TextButton "Effacer la recherche")` |
| `"$torrentId:$fileIndex"` | par vidéo filtrée | `FilmRow` + `HorizontalDivider(1 dp, outlineVariant, Modifier.padding(start = 16.dp, end = 16.dp))` sauf après la dernière |

Compteur : 0 → « Aucune vidéo » ; 1 → « 1 vidéo » ; n → « n vidéos » ; recherche active → « k sur n ».

`enabled` (lignes, barre basse, actions) = `state.connected && library?.ready == true && !state.working && !library.busy` (inchangé). Filtre inchangé : `title` ou `folder` contient `query` sans casse.

### 5.2 Ligne de vidéo (`FilmRow`)

`ListItem(colors = ListItemDefaults.colors(containerColor = Color.Transparent), modifier = Modifier.clickable(enabled = enabled && reader != null && !isPlaying, onClickLabel = "Lire sur la TV", role = Role.Button) { command("Lecture envoyée à ${reader.name}" + if (playing != null) " (remplace la vidéo en cours)" else "") { it.play(film, reader) } })` :

- `leadingContent` : `Icon(Movie, null, 24 dp, tint primary)` ; si `isPlaying` : `PlayCircle` (ou `PauseCircle` si `paused == true`) 24 dp `primary`.
- `headlineContent` : `Text(displayTitle(film.title), titleMedium, maxLines = 2, ellipsis)`.
- `supportingContent` : `Text(bodySmall, onSurfaceVariant, maxLines = 1, ellipsis)` = `listOf(formatSize(film.size), film.folder.takeIf { it.isNotBlank() && it != title })` joints par « · » ; si `isPlaying` : « Lecture · Box du salon » / « En pause · Box du salon ».
- `trailingContent` : `Icon(PlayArrow, null, tint onSurfaceVariant)` ; absent si `isPlaying`.
- `isPlaying` = `library.playing?.title == film.title` (seule clé disponible dans `Playing`).
- Désactivée : couleurs M3 désactivées (alpha 0,38) via `ListItemDefaults.colors(disabledHeadlineColor = …)` et `clickable(enabled = false)`.

Hauteur ≈ 72 dp, sept à huit lignes visibles sur Pixel 8a.

### 5.3 Nettoyage du titre (`Titles.kt`, décision : oui)

Raison : les noms réels sont des noms de fichiers scene (« Voyage dans les Alpes (2019) MULTI VFF 1080p AV1 OPUS 5.1-DEMO.mkv ») affichés aujourd'hui sur cinq lignes avec le dossier qui répète le titre ; l'utilisateur au canapé veut « Voyage dans les Alpes (2019) ». Le nettoyage se fait à l'affichage uniquement : le modèle, la recherche (qui filtre sur le titre brut) et la commande `play` gardent le titre brut ; le dossier, montré quand il diffère, conserve les tags visibles pour distinguer deux versions.

`fun displayTitle(raw: String): String`, pure, sans dépendance Android :
1. Retire l'extension seulement si elle est connue : `(?i)\.(mkv|mp4|avi|mov|m4v|webm|ts|wmv|mpg|mpeg)$`.
2. Remplace `.` et `_` par un espace, compacte les espaces.
3. Coupe au premier tag connu qui est précédé d'un séparateur (début, espace, parenthèse fermante, tiret) **et** suivi d'un autre tag connu ou de la fin de chaîne. Tags, insensibles à la casse : `MULTI|VFF|VFQ|VOSTFR|TRUEFRENCH|FRENCH|2160p|1080p|720p|480p|x264|x265|H264|H265|AV1|HEVC|OPUS|AAC|AC3|DTS|WEB-?DL|WEB-?RIP|BluRay|BDRip|HDR|10bit`. Un segment `-GROUPE` final après un tag compte comme fin.
4. `trim()` ; si le résultat est vide, retourne `raw`.

Test JUnit `app/src/test/java/fr/torrentbox/remote/DisplayTitleTest.kt`, six cas : « Voyage dans les Alpes (2019) MULTI VFF 1080p AV1 OPUS 5.1-DEMO.mkv » → « Voyage dans les Alpes (2019) » ; « Big Buck Bunny — Démonstration » inchangé ; « The French Dispatch (2021).mkv » → « The French Dispatch (2021) » ; « 1080 Lives.mp4 » → « 1080 Lives » ; « Dune (2021) HDR Edition » inchangé ; « 1080p.mkv » → « 1080p.mkv » (repli sur le brut).

### 5.4 Recherche

`OutlinedTextField(query, …)` `rememberSaveable`, hauteur 48 dp, `shape = CircleShape`, `colors` : conteneur `surfaceVariant`, trait `Transparent` ; `placeholder` « Rechercher une vidéo » ; leading `Search` ; trailing `IconButton Close` contentDescription « Effacer la recherche » si non vide ; `singleLine` ; `KeyboardOptions(imeAction = Search)` ; marges 16 dp horizontales, 8 dp bas. Affiché seulement si `films.size > 6 || query.isNotEmpty()` (la condition inclut la requête pour qu'il ne disparaisse pas pendant la frappe).

### 5.5 États vides (`EmptyState(icon, title, body, action)`)

`Column` centrée, padding 48 dp vertical / 24 dp horizontal : icône 48 dp tint `outline`, titre `titleMedium`, corps `bodyMedium` `onSurfaceVariant` centré, action optionnelle. Textes : « Aucune vidéo pour l’instant » / « Les vidéos apparaissent ici une fois leur téléchargement terminé sur le PC. » ; « Aucun résultat pour « {query} » » / « Effacer la recherche ».

### 5.6 Initialisation et premier chargement

`state.initializing || (state.paired && library == null && state.error == null)` → `LibraryScreen` avec `TopAppBar` sans action, ligne d'état point `outline` + « Connexion au PC… », item `loading`, pas de barre basse. Dérivé en UI ; `RemoteViewModel` intact. Si `state.error` arrive avant la première réponse : ligne d'état « PC injoignable » + `ErrorCard`, item `loading` masqué. Plus jamais « Connexion interrompue » à l'ouverture.

## 6. En cours de lecture (`NowPlayingBar.kt`)

`bottomBar` du `Scaffold`, visible dès que `library.playing != null` (entrée/sortie animées, § 3). `Surface(color = surfaceContainer, tonalElevation = 3.dp)` + `HorizontalDivider` 1 dp `outlineVariant` en haut + `Modifier.navigationBarsPadding()`, padding 16 dp horizontal / 8 dp vertical, `heightIn(min = 72.dp)`.

`Row(verticalAlignment = CenterVertically, spacedBy 8 dp)` :
- `Column(weight 1f)` : `Text(displayTitle(playing.title), titleMedium, onSurface, maxLines 1, ellipsis)` ; `Row(spacedBy 8 dp) { StatusDot(color) ; Text(état, labelMedium, onSurfaceVariant, liveRegion Polite) }`.
- Si `paused != true` : `FilledTonalIconButton(Modifier.size(56.dp)) { Icon(Pause, "Pause", 28 dp) }`.
- Si `paused != false` : `FilledTonalIconButton(56 dp) { Icon(PlayArrow, "Reprendre", 28 dp) }`.
- `IconButton(48 dp) { Icon(Stop, "Arrêter", tint onSurface) }`.

Pause et Reprendre appellent `LocalHapticFeedback.current.performHapticFeedback(HapticFeedbackType.LongPress)` puis `command(...)`. Confirmations passées à `command` : « Pause envoyée », « Reprise envoyée », « Arrêt envoyé ».

| `paused` | Point | Mot | Boutons |
|---|---|---|---|
| `false` | `primary` | « Lecture · Box du salon » | Pause 56, Arrêter 48 |
| `true` | `tertiary` | « En pause · Box du salon » | Reprendre 56, Arrêter 48 |
| `null` (TV muette) | `outline` | « Lecture · Box du salon » | Pause 56, Reprendre 56, Arrêter 48 (176 dp + espacements, titre en `weight`) |

Tous les boutons `enabled = enabled` : PC occupé, commande en cours ou connexion interrompue les grisent, la barre reste (l'utilisateur garde le contexte ; la ligne d'état dit pourquoi). Police 200 % : la `Column` grandit, la barre dépasse 72 dp, les boutons gardent leur taille.

## 7. Lecteur (`ReaderSheet.kt`)

`CastButton` dans la `TopAppBar` : `IconButton` 48 dp `Icon(Cast)`, `Modifier.semantics { role = Role.DropdownList ; contentDescription = "Lecteur : ${reader?.name ?: "aucun"}" }`, `enabled = library != null` (toujours ouvrable une fois la bibliothèque chargée : c'est là que vit « Actualiser les lecteurs »). Tap → `showReaders = true`.

`ReaderSheet` = `ModalBottomSheet(onDismissRequest, sheetState = rememberModalBottomSheetState(), containerColor = surfaceContainerHigh)` :
1. `Text("Lecteur", titleMedium, heading(), padding 16 dp)`.
2. Un `ListItem` 56 dp par lecteur : leading `Icon(Tv)`, headline nom, trailing `Icon(Check, "Sélectionné")` si `id == state.selectedReader` ; `clickable(role = Button) { select(id) ; fermer }`.
3. Si `readers.isEmpty()` : `Text("Aucun lecteur trouvé. Allumez votre box ou votre TV, puis actualisez.", bodyMedium, onSurfaceVariant, padding 16 dp)`.
4. `HorizontalDivider`.
5. `ListItem` « Actualiser les lecteurs », leading `Refresh`, `clickable(enabled = enabled && !scanning) { command("Recherche des lecteurs lancée") { it.scan() } ; fermer }` ; pendant `scanning` : leading `CircularProgressIndicator` 20 dp et supporting « Recherche en cours… ».
6. `Spacer(navigationBarsPadding)`.

Le lecteur courant se lit sans ouvrir la feuille : ligne d'état « Connecté · Box du salon » (§ 8.1). Sans lecteur : « Connecté · Aucun lecteur », lignes désactivées, carte `no-reader` en tête de liste (§ 5.1). `selectReader` et `scan()` inchangés.

## 8. Messages

### 8.1 Ligne d'état (`ConnectionStatus`, sous le titre de la `TopAppBar`)

`Row(spacedBy 8 dp, CenterVertically)` : marqueur + `Text(mot, labelMedium, onSurfaceVariant, Modifier.semantics { liveRegion = Polite })` + spinner 16 dp si `state.working || busy || scanning` + message PC si justifié (`bodySmall`, `onSurfaceVariant`, 1 ligne, ellipsis).

| Cas | Marqueur | Mot |
|---|---|---|
| Initialisation / premier chargement | point `outline` | « Connexion au PC… » |
| `!state.connected` | `Icon(WifiOff, 16 dp, error)` | « PC injoignable » |
| `busy \|\| scanning \|\| !ready` | point `tertiary` | « Connecté » |
| connecté, lecteur choisi | point `primary` | « Connecté · Box du salon » |
| connecté, aucun lecteur | point `primary` | « Connecté · Aucun lecteur » |

Règle d'affichage du message du PC (corrige le constat réel « Torrent retiré. Vos fichiers sont conservés. » permanent) : `library.message.isNotBlank() && (library.error || library.busy || library.scanning || !library.ready)`. Hors de ces cas, le message n'est pas rendu. Quand `library.error`, il est en plus affiché en `ErrorCard` (item `pc-error`), pas dans la ligne d'état.

### 8.2 Snackbars (événements)

`val host = remember { SnackbarHostState() }` ; `LaunchedEffect(state.notice) { state.notice?.let { host.showSnackbar(it.text, withDismissAction = it.failed, duration = if (it.failed) SnackbarDuration.Indefinite else SnackbarDuration.Short) ; dismiss() } }`. Succès : 4 s, sans bouton. Échec : reste jusqu'à la croix, texte `explain(e)` du ViewModel ; si la connexion tombe, `connected` passe à faux et la ligne d'état + `ErrorCard` prennent le relais. `NoticeCard` supprimée.

Textes de confirmation (passés à `command` depuis l'UI) : « Lecture envoyée à Box du salon » · « Lecture envoyée à Box du salon (remplace la vidéo en cours) » · « Pause envoyée » · « Reprise envoyée » · « Arrêt envoyé » · « Recherche des lecteurs lancée ». Pas de point final, casse de phrase, vocabulaire du bureau.

### 8.3 Erreurs (états)

`ErrorCard(message)` : `Surface(color = errorContainer, shape 12 dp)` + `Text(message, bodyMedium, onErrorContainer, padding 16 dp, Modifier.semantics { liveRegion = Assertive })`. Le `liveRegion` quitte le conteneur. Utilisée pour `state.error` (association et bibliothèque), `library.error`, permission caméra refusée.

## 9. Réglages / connexion

Il n'y a pas d'écran de réglages : l'engrenage disparaît. `MoreVert` « Plus d'options » → `DropdownMenu` { `DropdownMenuItem(leadingIcon LinkOff, text "Changer de PC…", enabled = !state.working)` }.

`AlertDialog` (conteneur `surfaceContainerHigh`, défaut M3 28 dp) : `icon = Icon(LinkOff, tint secondary)` ; `title` « Changer de PC ? » ; `text` « Le téléphone oublie ce PC et recherche à nouveau Torrent Box sur le réseau. Les vidéos restent sur le PC. » ; `confirmButton` `TextButton` « Oublier et rechercher » (couleur `primary`, `heightIn(48)`) → `forget()` ; `dismissButton` « Annuler ». Après confirmation, `forget()` ramène à l'écran Association (ViewModel inchangé). « Relancer la détection » et « Fermer » disparaissent.

## 10. Accessibilité

- Contraste ≥ 4,5:1 pour tout texte dans les deux thèmes (tables § 2.1), labelMedium 12 sp compris ; `outline` n'écrit jamais de texte.
- Rien par la couleur seule : point + mot, icône + mot, raison écrite (ligne d'état, cartes) sous chaque contrôle désactivé.
- Cibles ≥ 48 dp : `IconButton`, `TextButton` `heightIn(48)`, champ 48 dp, lignes 56 / 72 dp, transport 48 / 56 dp.
- Dynamic Type : tout en sp, `maxLines = 2` sur les titres de liste, aucun texte sous les icônes de transport, barre basse en `heightIn(min)`.
- TalkBack : `liveRegion` posé sur les `Text` qui changent (Polite : état, barre basse, message de découverte ; Assertive : `ErrorCard`) ; `heading()` sur « Connexion au PC », « Vidéos », « Lecteur » ; `onClickLabel = "Lire sur la TV"` sur les lignes ; `Role.DropdownList` + « Lecteur : Box du salon » sur le bouton Cast ; `contentDescription` sur chaque icône d'action (« Pause », « Reprendre », « Arrêter », « Plus d'options », « Coller le code », « Effacer la recherche », « Sélectionné ») ; `null` sur les icônes décoratives ; `StatusDot` en `clearAndSetSemantics {}` ; Snackbar annoncé nativement.
- Mode sombre système et edge-to-edge : icônes de barre d'état gérées par `enableEdgeToEdge()`, fond de fenêtre jour/nuit.
- Retour haptique sur Pause / Reprendre pour qui regarde la TV et non le téléphone.
- Limite : la validation est une revue manuelle avec TalkBack et police à 200 % sur Pixel 8a, pas une certification.

## 11. Plan d'implémentation

Aucune nouvelle dépendance : `activity-compose` 1.9.3 fournit `enableEdgeToEdge` et `rememberLauncherForActivityResult` ; `material3` (BOM 2024.12.01) fournit `Scaffold`, `TopAppBar`, `ListItem`, `ModalBottomSheet`, `SnackbarHost`, `FilledTonalIconButton`, `OutlinedCard` ; haptique via `LocalHapticFeedback`, presse-papiers via `LocalClipboardManager`, réseau via `ConnectivityManager` (permissions déjà déclarées).

| Étape | Fichiers (`android/app/src/main/java/fr/torrentbox/remote/`) | Contenu | Jours |
|---|---|---|---|
| 1. Fondations | `Theme.kt` (≈ 90 lignes), `Titles.kt` (≈ 30), `res/values/styles.xml`, `res/values-night/styles.xml`, `src/test/.../DisplayTitleTest.kt`, `MainActivity.kt` (`enableEdgeToEdge`, `TorrentBoxTheme`) | schémas clair/sombre, `displayTitle` + six cas de test, thème XML DayNight, suppression de la `Surface` racine | 0,25 |
| 2. Composants | `Status.kt` (≈ 120 : `StatusDot`, `ConnectionStatus`, `ErrorCard`, `EmptyState`), `FilmRow.kt` (≈ 70), `NowPlayingBar.kt` (≈ 80), `ReaderSheet.kt` (≈ 100 : `CastButton`, `ReaderSheet`) | composables purs, sans accès au ViewModel | 0,5 |
| 3. Écrans | `PairingScreen.kt` (≈ 220 : écran, `rememberIsOnLocalNetwork`, carte « Associer autrement », permission caméra), `LibraryScreen.kt` (≈ 200 : `Scaffold`, items, Snackbar, menu, dialogue), `MainActivity.kt` (≈ 60 : Activity, polling existant, `RemoteScreen`) | suppression de `NoticeCard`, `PlaybackButton`, cartes « Lire sur » / « LECTURE SUR », tuile et slogan | 0,5 |
| 4. Vérification | `docs/ANDROID.md`, captures `android-shots/after-*.png` | thèmes clair/sombre, TalkBack, police 200 %, navigation gestuelle et à trois boutons (Snackbar au-dessus de la barre basse), Wi-Fi coupé, caméra refusée, PC occupé ; doc : parcours « Associer autrement », « Changer de PC… », « Lire sur la TV », « Actualiser les lecteurs » ; `./gradlew test` (FormatSizeTest + DisplayTitleTest) | 0,25 |

Total ≈ 1,5 jour. Tous les fichiers restent entre 30 et 220 lignes. Conservés tels quels : `RemoteViewModel.kt`, `RemoteClient.kt`, `Discovery`, `PairingStore`, `Pairing`, `FormatSizeTest`, `AssociationTest`, le point d'entrée de test `fixture_pairing_base64`, la boucle `refresh()` / 2 500 ms.

## 12. Non retenu et risques

Non retenu : notification média / `MediaSession` (POST_NOTIFICATIONS API 33+, hors budget) ; `SearchBar` M3 ; `BottomAppBar` ; barre basse permanente ; `LinkOff` en action directe ; `strings.xml` ; `LocalWarning` ; libellés sous les icônes de transport ; « Lire à la place » ; modification de `RemoteViewModel` pour le Wi-Fi ou `initializing`.

Risques :
- `TopAppBar`, `enterAlwaysScrollBehavior` et `ModalBottomSheet` sont `@ExperimentalMaterial3Api` dans la BOM 2024.12.01 : un `@OptIn` par fichier ; signature susceptible de bouger à la prochaine montée de BOM.
- `displayTitle` reste une heuristique : un titre contenant deux tags consécutifs légitimes serait coupé ; le dossier (nom brut) reste visible en ligne 2 et le test couvre les cas connus. À enrichir avec les vrais noms de la bibliothèque.
- Deux vidéos au même titre brut (`Playing.title` est la seule clé) seraient toutes deux marquées « en lecture » ; cas déjà présent aujourd'hui.
- Détection Wi-Fi par `registerDefaultNetworkCallback` : sur certains constructeurs le réseau actif reste la 5G quelques secondes après l'activation du Wi-Fi ; message persistant ~3 s, aucun blocage (la découverte continue). `Settings.Panel.ACTION_WIFI` n'existe qu'à partir de l'API 29 ; repli `ACTION_WIFI_SETTINGS` sous `runCatching`.
- Snackbar d'échec `Indefinite` : `showSnackbar` suspend jusqu'à la croix ; une commande suivante remet `notice = null` puis un nouveau `Notice`, le `LaunchedEffect` relance et coupe le précédent : acceptable.
- `HapticFeedbackType.LongPress` est le seul type disponible en Compose 1.7 ; retour un peu lourd pour une pause, à retirer si des retours le disent.
- Edge-to-edge : vérifier que la `CaptureActivity` zxing (thème sombre propre) et le clavier au-dessus du champ de code ne masquent rien ; `safeDrawingPadding()` retiré de la racine pour éviter une double marge.
- Contrastes calculés de tête (± 0,2), non mesurés ; à vérifier une fois sur l'appareil, surtout `#A9BAB6` sur `#1B2626`.
- Changement de thème à chaud : l'activité est recréée ; la requête de recherche survit (`rememberSaveable`), le code collé non (volontaire, credential).
