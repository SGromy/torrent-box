# Torrent Box — Spécification finale de refonte

Base retenue : proposition « Salon » (gagnante des trois jurys). Greffes : pastille « En cours de lecture » dans la barre d'état et retrait en deux temps (Pupitre) ; vue par défaut sur Partage, chaque état vide porte une action, raccourcis affichés dans les tooltips et le menu contextuel (Grand écran). Écartés : vignettes-affiches, squelette animé, colonnes triables, onglet Trackers, langage de 20 glyphes, refactor Palette/mode sombre, réordonnancement de la barre latérale, libellés 11 pt, deuxième composant de ligne.

## 1. Principes

1. Une liste, un inspecteur, une couleur d'accent : l'accent (#126B5E) ne sert qu'aux actions et à la sélection, jamais à un mot d'état.
2. Le spectateur TV voit sur chaque ligne nom, avancement, temps restant ; le bouton « Lire sur la TV » est toujours au même endroit et atteignable en un clic.
3. Le chrome tombe de 190 px à 80 px (barre d'outils 52 + barre d'état 28) : à 760 × 600 la liste montre 6 lignes au lieu de 2 ; rien ne défile sauf la liste et l'inspecteur.
4. Un état = un point coloré + un mot ; un bouton désactivé = une raison écrite ; un texte tronqué = un tooltip.
5. Le jargon (PeerID, trackers, port) reste derrière l'onglet « Avancé » et le menu « Réglages ».

## 2. Système visuel

### 2.1 Palette (`theme.rs`, thème clair)

| Constante | Hex | Usage | Contraste sur blanc |
|---|---|---|---|
| `BACKGROUND` | `#F3F6F5` | fond de fenêtre, panneau central | — |
| `SURFACE` | `#FFFFFF` | barres, cartes, inspecteur, feuilles | — |
| `SIDEBAR` *(nouveau)* | `#EEF2F1` | fond de la barre latérale | — |
| `HOVER` *(nouveau)* | `#EEF3F1` | survol des lignes et rangées nav | — |
| `TINT` | `#E5F2ED` | sélection, badges, fonds doux | — |
| `LINE` | `#D6E1DC` | hairlines, piste de progression, trait désactivé | — |
| `OUTLINE` | `#788E87` | trait secondaire, remplissage « en pause », points neutres, texte désactivé | ≈ 4,0:1 (désactivé uniquement) |
| `MUTED` | `#536768` | captions, libellés | ≈ 6,0:1 |
| `INK` | `#1B2F30` | texte | ≈ 14:1 |
| `ACCENT` | `#126B5E` | primaire, barre de sélection, points actifs | ≈ 6,5:1 (blanc sur accent ≈ 6,5:1) |
| `ACCENT_HOVER` *(nouveau)* | `#0E5649` | primaire survolé | blanc ≈ 8:1 |
| `ACCENT_PRESSED` *(nouveau)* | `#0B463C` | primaire pressé | blanc ≈ 9:1 |
| `ERROR` | `#9E302D` | erreurs, action irréversible | ≈ 7,3:1 |
| `ERROR_HOVER` *(nouveau)* | `#86261F` | danger survolé | — |
| `WARNING` | `#7D5119` | point « En pause » | ≈ 6,9:1 |

Désactivé (tous types) : fond `SURFACE`, trait 1 px `LINE`, texte `OUTLINE` ; plus aucun alpha délavé (`add.png`, `loading.png`). La couleur `rgb(149,201,181)` codée en dur dans `torrents.rs` disparaît : piste `LINE`, remplissage `ACCENT`, pause `OUTLINE`, erreur `ERROR`.

### 2.2 Typographie

- Fichiers : `C:\Windows\Fonts\segoeui.ttf` → `FontFamily::Proportional` (existant) ; `segoeuisb.ttf` → `FontFamily::Name("semibold")` (même garde `WINDIR` ; si absent, « semibold » pointe sur Regular et un `log::warn!` unique). `consola.ttf` → `FontFamily::Monospace` pour les valeurs PeerID (repli : monospace egui).
- Helper `theme::semibold(text, size) -> RichText` ; `.strong()` n'est plus utilisé nulle part (il ne change pas la graisse sous `override_text_color`).
- Échelle, six tailles, rien d'autre :

| Taille | Graisse | Rôle |
|---|---|---|
| 12 | Semibold `MUTED`, `extra_letter_spacing(1.0)` | libellé de section « Bibliothèque », libellés de champ |
| 13 | Regular `MUTED` ou `INK` | captions, ligne 2 des lignes, barre d'état, valeurs secondaires |
| 15 | Regular `INK` ; Semibold pour noms et libellés de boutons | corps, boutons, champs |
| 17 | Semibold `INK` | titres de vue, d'inspecteur, de feuille, d'état vide |
| 20 | Semibold | overlay de dépôt, titre « en cours de lecture » |
| 13 mono | Consolas | valeurs PeerID |

`text_styles` : Heading 17 semibold, Body 15, Button 15 semibold, Small 13, Monospace 13.
Chiffres : toujours alignés à droite quand ils sont en colonne. Segoe UI a des chiffres à chasse fixe par défaut ; si les débits tremblent à l'écran, passer les débits/tailles en Consolas 14 (`FontFamily::Monospace`). egui n'expose pas les fonctionnalités OpenType.

### 2.3 Espacements, tailles, rayons

- Échelle 4 / 8 / 16 / 24 uniquement. `item_spacing (8, 8)`, `button_padding (12, 6)`, `interact_size.y 36`, marges de panneau 16, marges de feuille 24, entre blocs 16, entre sections 24 + hairline.
- Hauteurs : barre d'outils 52, barre d'état 28, rangées nav 32, lignes de liste 72, boutons/champs/combos 36, bouton « Lire sur la TV » 40, onglets 32, lignes de fichiers 36, en-tête de vue 44.
- Largeurs : barre latérale 200, inspecteur 320, feuilles 520 (ajout, inspecteur), 460 (retirer), 510 (télécommande).
- Rayons : 6 boutons/champs/rangées nav ; 8 cartes, feuilles, zone de dépôt ; 4 badges ; 3 barre de progression ; 12 overlay de dépôt. Pas de bordure sur les cartes, pas d'ombre hors celle de `Modal`.
- Points d'état 6 px, barre de sélection 3 px, barre de progression 6 px, tuiles icône 24 (barre d'outils) / 28 (inspecteur) / 48 (états vides).

### 2.4 Icônes (peintes au `painter`, trait 1,6 px, bouts ronds, une couleur)

`Icon::Download` (tuile barre d'outils, état vide Téléchargements), `Icon::Tv` (inspecteur), `Icon::File` (état vide Partage, Vidéos du dossier) existent. Ajouter `Icon::Chevron` utilisé par `ComboBox::icon` et `CollapsingHeader::icon` pour remplacer les triangles pleins d'egui, et `Icon::Play` (triangle plein 12 px, pour la pastille de la barre d'état). Aucun autre glyphe ; les boutons portent du texte.

### 2.5 États des contrôles

| Contrôle | Repos | Survol | Pressé | Focus | Désactivé |
|---|---|---|---|---|---|
| Primaire | `ACCENT`, texte blanc 15 Semibold | `ACCENT_HOVER` | `ACCENT_PRESSED` | anneau 2 px `ACCENT` à 2 px | `SURFACE` + `LINE` + `OUTLINE` |
| Secondaire | `SURFACE`, trait 1 px `OUTLINE`, texte `INK` | `TINT` + trait `ACCENT` 1 px | `TINT` + trait 2 px | idem | idem |
| Danger fantôme | sans fond, trait 1 px `OUTLINE`, texte `ERROR` | trait `ERROR` | `TINT` rougi : fond `#F9ECEB` | idem | idem |
| Danger plein (étape 2 du retrait seulement) | `ERROR`, blanc | `ERROR_HOVER` | `ERROR_HOVER` | idem | idem |
| Texte (« Copier », « Revenir au dossier TorrentBox ») | sans fond, texte `ACCENT`, 32 h | `TINT` | `TINT` | idem | texte `OUTLINE` |
| Ligne de liste | `SURFACE` | `HOVER` | — | anneau 2 px `ACCENT` inset 2 | — |
| Ligne sélectionnée | `TINT` + barre gauche 3 px `ACCENT` | `TINT` | — | idem | — |
| Rangée nav | `SIDEBAR` | `HOVER` | — | idem | — |
| Rangée nav sélectionnée | `TINT`, libellé Semibold `INK` | `TINT` | — | idem | — |

Implémentation du primaire : `ui.scope` qui règle `widgets.inactive/hovered/active.weak_bg_fill` et `fg_stroke` blanc, puis un `Button` sans `.fill()` : `theme::primary(ui, text) -> Response` (changement de signature, ≈ 25 sites d'appel). Désactivé : régler `widgets.noninteractive` dans `install()` (`weak_bg_fill SURFACE`, `bg_stroke LINE`, `fg_stroke OUTLINE`).
Barres de défilement : `ScrollStyle::floating()`, `bar_width 6`, `foreground_color false` ; comme le curseur prend sa couleur de `widgets.inactive.bg_fill` (= `SURFACE` → invisible), régler globalement `inactive.bg_fill = LINE`, `hovered.bg_fill = OUTLINE` et donner leur fond blanc aux champs/combos explicitement. `animation_time 0.12` conservé.

## 3. Structure de la fenêtre

Ordre d'appel egui : barre d'outils (top) → barre d'état (bottom) → barre latérale (left) → inspecteur (right, si largeur ≥ 1100) → central → modales.

| Région | 1280 × 820 | 760 × 600 |
|---|---|---|
| Barre d'outils `TopBottomPanel::top("toolbar")` | 1280 × 52 | 760 × 52 (sans le nom « Torrent Box », tuile seule < 900) |
| Barre d'état `TopBottomPanel::bottom("status_bar")` | 1280 × 28 | 760 × 28 |
| Barre latérale `SidePanel::left("navigation")` | 200 × 740 | 200 × 520 |
| Inspecteur `SidePanel::right("inspector")` | 320 × 740 | absent → feuille `Modal` 520 × ≤ 504 |
| Central `CentralPanel` | 760 × 740 | 560 × 520 |
| En-tête de vue | 760 × 44 | 560 × 44 |
| Carte liste (marges 0/16/16) | 728 × 680 → 9 lignes de 72 | 528 × 460 → 6 lignes |

- Seul point de rupture : 1100 px de largeur de contenu. En dessous, l'inspecteur devient une feuille (voir § 6) ; au-dessus il est accroché dans **toutes** les vues, donc la largeur centrale ne saute plus entre Téléchargements et Partage (`sharing.png` vs `downloads.png`).
- Barre latérale : `exact_width(200)`, fond `SIDEBAR`, `inner_margin (8, 12)`, corps dans `ScrollArea::vertical()` (filet). Libellé « Bibliothèque » 12 Semibold `MUTED`, inset 12, 8 px dessous. Trois rangées 32 h, radius 6, 4 px entre elles : libellé 15 `INK` à x + 12 (`Label::truncate`), compteur 13 `MUTED` aligné à droite à 12 px du bord (pas de badge) : « Téléchargements  2 », « Partage  2 », « Vidéos du dossier  0 ». Épinglée en bas (`Layout::bottom_up`) : rangée « Télécommande » de même forme avec un point 6 px avant le libellé (`OUTLINE` désactivée, `WARNING` activation…, `ACCENT` active) et le mot d'état 13 `MUTED` à droite : « désactivée » / « activation… » / « active » ; clic = ouvre la feuille Télécommande. Les trois paragraphes d'aide disparaissent. Hauteur nécessaire 164 px : jamais coupée à 600 px (`small.png` corrigé).
- Central : `Frame` fond `BACKGROUND`, `inner_margin 0`. En-tête de vue 44 h (`inner_margin (24, 8)`) : titre 17 Semibold « Téléchargements » / « Partage » / « Vidéos du dossier » à gauche ; à droite un `TextEdit` « Filtrer » (hint, largeur 180, 32 h) — en Vidéos du dossier, un secondaire « Ouvrir le dossier » à la place. Plus de phrase de sous-titre. Dessous, la carte liste (`SURFACE`, radius 8, sans trait) dans `ScrollArea::vertical().auto_shrink([false, false])` prenant toute la hauteur restante. La `ScrollArea` de page et la formule `max_height` du tableau sont supprimées.
- Vue au lancement : Partage si le premier instantané non vide contient un torrent terminé, sinon Téléchargements (décision prise une seule fois).

## 4. Barre d'outils et raccourcis clavier

Barre d'outils 52 h, fond `SURFACE`, hairline `LINE` en bas (`painter.hline`), `inner_margin (16, 8)`.
Gauche : tuile `Icon::Download` 24 px (fond `ACCENT`, trait blanc) + « Torrent Box » 15 Semibold (masqué sous 900 px).
Droite (`Layout::right_to_left`, espacement 8), de droite à gauche :

| Bouton | Type | Tooltip | Activé si |
|---|---|---|---|
| « Réglages » | secondaire, `menu_button` | — | toujours |
| « Infos » | secondaire à bascule (`Button::selectable`, fond `TINT` quand ouvert) | « Afficher les détails (Ctrl+I) » | toujours |
| *16 px* | | | |
| « Retirer… » | secondaire | « Retirer le torrent sélectionné (Suppr) » | sélection && !busy |
| « Suspendre » / « Reprendre » | secondaire | « Suspendre ou reprendre (Espace) » | `can_pause` && !busy |
| « Lire sur la TV » *(< 1100 px, Partage et Vidéos du dossier seulement)* | secondaire | « Lire le fichier sélectionné sur la TV (Entrée) » | sélection ; lit directement si `play_block()` est `None`, sinon ouvre la feuille Infos sur le bloc TV |
| *16 px* | | | |
| « Ajouter un torrent » | primaire 36 h | « Ctrl+O · ou collez un lien magnet (Ctrl+V) » | `view.ready` |

Menu « Réglages », dans l'ordre : « Ouvrir le dossier TorrentBox » ; séparateur ; libellé « Partage » 12 Semibold + bloc `sharing_settings()` existant (port, case UPnP, aide pare-feu) ; séparateur ; « Télécommande Android… » ; séparateur ; caption « La croix garde Torrent Box en arrière-plan. Rouvrez-le avec l’icône près de l’horloge. » ; « Quitter Torrent Box ». L'ancien en-tête (logo 42, slogan, « Mes fichiers », « Application ») et la caption « 2,38 Go sélectionné » disparaissent.

Raccourcis, traités une fois dans `Workspace::show` via `ctx.input`, ignorés si `ctx.wants_keyboard_input()`, si une modale est ouverte (`show_add`, `confirm_remove`, `remote_panel.open`, feuille Infos) ou si `!view.ready` :

| Touche | Effet |
|---|---|
| Ctrl+O | ouvre « Nouveau téléchargement » |
| Ctrl+V | magnet collé (existant) |
| Ctrl+I | bascule l'inspecteur (feuille sous 1100 px) |
| Ctrl+F | focus sur « Filtrer » ; Échap dans le champ le vide et rend le focus |
| Ctrl+1 / 2 / 3 | Téléchargements / Partage / Vidéos du dossier |
| ↑ / ↓ , Début / Fin | sélection précédente / suivante / première / dernière parmi les lignes visibles, `response.scroll_to_me(None)` |
| Espace | `Action::Toggle` si `can_pause` |
| Entrée | Partage / Vidéos : `Action::Play` si jouable, sinon ouvre l'inspecteur sur le bloc TV ; Téléchargements : ouvre l'inspecteur |
| Suppr / Retour arrière | ouvre la feuille de retrait (étape 1) |
| Maj+Suppr | ouvre la feuille de retrait à l'étape 2 |
| F5 | `Action::Scan` |
| Échap | ferme feuille / alerte (egui `Modal`, existant) |

## 5. Liste des transferts

Pas de colonnes, pas de ligne d'en-tête. Une ligne = `allocate_exact_size(vec2(largeur, 72), Sense::click())` peinte au `painter`, insets 16 gauche/droite. Elle ne se réorganise jamais entre 760 et 1280 px.

| Élément | Position | Contenu |
|---|---|---|
| Nom | y 12, gauche, largeur = ligne − 160 | 15 Semibold `INK`, une ligne, `LayoutJob` avec `TextWrapping { max_rows: 1, overflow_character: Some('…') }`, tooltip = nom complet |
| Débit | y 12, aligné à droite | 13 `MUTED` : Téléchargements « 7,9 Mo/s » (`down_speed`), Partage « 371 Ko/s » (`up_speed`) ; « — » si `paused()`, erreur, ou débit < 1 o/s |
| Barre | y 38, pleine largeur, 6 px, radius 3 | piste `LINE` ; remplissage `ACCENT` (actif), `OUTLINE` (pause), `ERROR` (erreur) ; vide si `total == 0` ; Partage : pleine en `TINT` |
| Caption | y 50, gauche | 13 `MUTED` : Téléchargements « 1,12 Go sur 2,38 Go · 47 % · 3 min restantes » (ETA omis si `None` ; « Recherche du contenu… » si `total == 0 && !finished`) ; Partage « 2,38 Go · envoyé 1,1 Go » (« 2,38 Go » seul si rien envoyé) ; Vidéos du dossier « 2,38 Go · <sous-dossier> », sans barre |
| État | y 50, aligné à droite | point 6 px + mot 13 `INK` |
| Hairline | bas | 1 px `LINE` de x+16 à droite−16, sauf sous la dernière ligne |

Pourcentage toujours plancher (`floor`), jamais « 100 % » avant `finished`.

Vocabulaire d'état — source unique `TorrentRow::status_short() -> (&'static str, Color32)` ; `status()` garde la phrase longue pour l'inspecteur :

| Mot | Point | Condition |
|---|---|---|
| « Téléchargement » | `ACCENT` | Active, !finished |
| « En partage » | `ACCENT` | Active, finished |
| « En pause » | `WARNING` | Paused |
| « Vérification » | `OUTLINE` | Checking |
| « Recherche du contenu… » | `OUTLINE` | `total == 0 && !finished` (à valider avec un vrai magnet) |
| « Erreur » | `ERROR` | Error ; tooltip = `status()` |

Le mot est toujours en `INK` ; la couleur ne porte que le point.

- Sélection simple (`self.selected`) : `TINT` + barre gauche 3 px `ACCENT` ; survol `HOVER` ; focus clavier anneau 2 px `ACCENT` quand `response.has_focus()` ; curseur `PointingHand`. `response.widget_info(WidgetInfo::labeled(WidgetType::Button, selected, &row.name))` pour AccessKit.
- Clic : sélectionne. Double-clic : Partage → `Action::Play(id, fichier)` si jouable, sinon ouvre l'inspecteur sur le bloc TV ; Téléchargements → ouvre l'inspecteur ; Vidéos du dossier → lit.
- Clic droit (`response.context_menu`, sélectionne aussi), libellé 15, 28 h, raccourci en 13 `MUTED` à droite : « Suspendre » / « Reprendre » (Espace) · « Lire sur la TV » (Entrée ; Partage et Vidéos seulement, activé si `play_block()` est `None`) · « Ouvrir le dossier » · séparateur · « Retirer… » (Suppr) · « Supprimer définitivement… » texte `ERROR` (Maj+Suppr). Aucune nouvelle variante d'`Action`.
- Tri : aucun (ordre du moteur). Filtre : `name.to_lowercase().contains(filtre)` ; les compteurs de la barre latérale restent non filtrés.
- Vidéos du dossier : même composant de ligne (nom, caption, pas de barre, pas de débit) ; la sélection alimente le bloc TV.

## 6. Panneau Détails (inspecteur)

`SidePanel::right("inspector").exact_width(320).resizable(false)`, fond `SURFACE`, hairline `LINE` à gauche, `inner_margin 16`, `ScrollArea::vertical()` propre. Sous 1100 px : `egui::Modal::new("inspector")`, `set_width(520.min(largeur − 80))`, `ScrollArea max_height(hauteur − 96)`, rangée basse [« Fermer »] ; ouvert par « Infos », Ctrl+I, double-clic, Entrée, la pastille de la barre d'état. État : `inspector_open: bool` (défaut `true`), `tab: Tab { Details, Files, Advanced }` (remplace `peer_details`, `scroll_to_details`, `scroll_to_playback`), `filter_text: String`.

**Bloc 1 — « Lecture sur la TV »** (Partage et Vidéos du dossier toujours ; Téléchargements seulement si `view.casting.is_some()`, carte « en cours » seule) :
1. Tuile `Icon::Tv` 28 px (`TINT`/`ACCENT`) + « Lecture sur la TV » 17 Semibold. Plus de sous-titre « Depuis votre ordinateur ».
2. Carte « en cours » (si casting) : badge « Lecture envoyée » / « En pause » (12 Semibold `ACCENT` sur `TINT`, radius 4), titre 15 Semibold max 2 lignes, « Sur <lecteur> » 13 `MUTED`, rangée [« Pause » ou « Reprendre »] [« Arrêter »] secondaires 36 h (les deux si `paused == None`). Hairline.
3. « Lecteur » 12 Semibold `MUTED` ; rangée 36 h : `ComboBox` (largeur = disponible − 44, chevron maison) + secondaire 36 × 36 « Actualiser » (spinner 14 pendant la recherche, désactivé). Ligne d'état toujours présente dessous, 13 `MUTED`, jamais sur la même ligne (`no-device.png` corrigé) : « Détecté sur le réseau local » / « Recherche sur le réseau… » / « Allumez votre box ou votre TV, puis actualisez. » / `devices_message` (`ERROR` si `devices_error`).
4. « Fichier » 12 Semibold `MUTED` ; nom du torrent 15 Semibold max 2 lignes + tooltip (`long.png` corrigé) ; `ComboBox` des fichiers si `files.len() > 1`, sinon nom du fichier 13 `MUTED` ; caption « 2,38 Go · fichier terminé ». Sans sélection jouable : « Sélectionnez un torrent terminé dans Partage. » (Téléchargements) / « Disponible une fois le téléchargement et la vérification terminés. » (non terminé) / « Choisissez une vidéo dans la liste, puis Lire sur la TV. » (Vidéos du dossier).
5. Primaire pleine largeur 40 h « Lire sur la TV » (« Lire ce fichier à la place » pendant une lecture). Raison de désactivation en caption 13 `MUTED` dessous : textes `play_block()` existants ou « Choisissez un fichier audio ou vidéo terminé. ». Tooltip du bouton : « Le format vidéo doit être accepté par votre lecteur. ».
6. Caption épinglée en bas : « Le PC reste allumé pendant la lecture. » Le cadre gris disparaît.

**Bloc 2 — onglets** « Détails » | « Fichiers » | « Avancé » (« Avancé » en Partage seulement) : trois `Button::selectable(..).frame(false)` 32 h, trait 2 px `ACCENT` peint sous l'actif, actif Semibold `INK`, inactifs `MUTED`.
- « Détails » : nom 15 Semibold (max 3 lignes, tooltip) ; point + `status_short()` ; `status()` en 13 `MUTED` si elle ajoute quelque chose ; `egui::Grid::new("stats").num_columns(2).spacing([16, 6])`, clé 13 `MUTED`, valeur 15 `INK` : « État » / « Reçu » « 1,12 Go sur 2,38 Go » / « Réception » « 7,9 Mo/s » ou « — » / « Envoi » / « Envoyé » / « Temps restant » (omis si `None`) / « Dossier » chemin 13 tronqué + tooltip. Secondaire « Ouvrir le dossier » 36 h. Partage : caption « Le partage peut être suspendu sans empêcher la lecture. ».
- « Fichiers » : une ligne 36 h par `row.files` : nom 15 `INK` tronqué, taille 13 `MUTED` à droite ; en Partage un clic choisit `self.file` (ligne `TINT`). Vide : « Les fichiers apparaissent une fois le téléchargement vérifié. ».
- « Avancé » : titre « Informations PeerID » 15 Semibold puis le contenu actuel de `peer_details::show`, chaque champ = libellé 13 `MUTED` + bouton texte « Copier » (« Copié » 2 s) à droite sur la même ligne, valeur Consolas 13 sélectionnable dessous ; « Afficher » / « Masquer » en bouton texte ; `CollapsingHeader::icon` chevron maison. La ligne « Reçu / Envoyé / Restant » quitte cet onglet (elle est dans Détails).
- Sans sélection : sous le bloc 1, caption centrée « Sélectionnez un torrent dans la liste. ».
- Vidéos du dossier : bloc 1 + « Détails » seul (nom, taille, dossier, « Ouvrir le dossier »).

## 7. Lecture sur la TV

- Le bloc 1 de l'inspecteur est **la** surface de lecture ; une seule primaire 40 h dans la fenêtre.
- Chemins en un clic : ≥ 1100 px → bouton du panneau ; < 1100 px → « Lire sur la TV » de la barre d'outils, Entrée, double-clic, ou menu contextuel ; si aucun lecteur n'est choisi, ces chemins ouvrent la feuille Infos sur le bloc 1 au lieu de rester inertes.
- « En cours de lecture » : carte dans le bloc 1 **et** pastille cliquable dans la barre d'état (voir § 8) visible dans toutes les vues ; cliquer la pastille ouvre l'inspecteur / la feuille sur le bloc 1. Le bouton « Arrêter la lecture » primaire de `now_playing` devient le secondaire « Arrêter ».
- Vidéos du dossier : lignes au format § 5 ; « Lire sur la box » devient « Lire sur la TV » partout ; la caption `library_message` et le chemin passent en 13 `MUTED` sous le titre de l'en-tête de vue.

## 8. Barre d'état

28 h, fond `SURFACE`, hairline `LINE` en haut, `inner_margin (16, 0)`, tout en 13.
- Gauche : point 6 px + « Partage · ouverture du port… » (`OUTLINE`) / « Partage · port 4240 » (`ACCENT`) / « Partage · port 4240 · UPnP » (`ACCENT`) — `sharing_summary()` reformulé.
- Milieu : `Spinner::new().size(14.0)` si `busy || adding`, puis `view.message` en `MUTED` ; `ERROR` seulement sur le message lui-même. En aperçu : « Aperçu · données de démonstration · <message> » (le préfixe n'est jamais rouge ; `error.png` corrigé).
- Droite (`right_to_left`) : « ↓ 7,9 Mo/s   ↑ 371 Ko/s » `MUTED` (sommes de `view.rows`), « ↓ — ↑ — » si tout est nul (repli « Réception … · Envoi … » si le glyphe manque) ; 16 px ; si casting : pastille `TINT` radius 4, 20 h : `Icon::Play` 12 px + « Voyage dans les Alpes · Décodeur TV » tronqué à 260 px, `Sense::click`, tooltip « Afficher la lecture en cours ».

## 9. Dialogues et états

Toutes les feuilles : `egui::Modal`, `SURFACE`, radius 8, `inner_margin 24`, titre 17 Semibold, `item_spacing 12`, Échap / clic extérieur = Annuler, rangée basse `Layout::right_to_left` : primaire à droite, « Annuler » juste à sa gauche. Pas de bouton « Fermer » en haut.

**« Nouveau téléchargement »** — largeur `min(520, largeur − 80)` :
1. Zone de dépôt 96 h : `Frame` fond `BACKGROUND` radius 8, contour en tirets `OUTLINE` (`Shape::dashed_line`, tiret 6, espace 4, quatre côtés) ; centré « Déposez un fichier .torrent ici » 15 `INK`, 8 px, secondaire 36 h « Choisir un fichier… » (activé si `destination.is_dir() && ready && !picking` ; clic = `Action::PickTorrent` + fermeture). Fond `TINT` et tirets `ACCENT` tant que `hovered_files` n'est pas vide.
2. « Lien magnet » 12 Semibold `MUTED` ; `TextEdit` 36 h, hint « magnet:?xt=… », `labelled_by`, Entrée = Démarrer ; erreur 13 `ERROR` dessous.
3. « Destination » 12 Semibold `MUTED` ; rangée : chemin 13 `MUTED` tronqué + tooltip (remplit) + secondaire 36 h « Changer… » ; si `destination != downloads` : bouton texte « Revenir au dossier TorrentBox » + caption « Vidéos du dossier ne liste que le dossier TorrentBox ; ces torrents restent lisibles depuis Partage. » ; si `!is_dir()` : 13 `ERROR` « Dossier introuvable : branchez le disque ou choisissez un autre dossier. ».
4. Rangée basse : [« Démarrer le téléchargement » primaire, activé ssi magnet non vide ET `destination.is_dir()`] [« Annuler »].

**« Retirer ou supprimer ce torrent ? »** — largeur `min(460, largeur − 64)`, deux étapes dans une même modale (`confirm_erase: bool`) :
- Étape 1 : nom 15 Semibold wrap ; 15 `INK` « Retirer de la liste arrête le transfert et garde les fichiers sur le disque. » ; hairline ; 13 `MUTED` « Supprimer définitivement efface aussi les fichiers téléchargés et le fichier .torrent. » ; si lecture en cours : 13 `MUTED` « Arrêtez d’abord la lecture sur la TV. ». Rangée basse : à gauche danger fantôme « Supprimer définitivement… » (désactivé si busy ou casting, tooltip « Arrêtez d’abord la lecture sur la TV. ») ; à droite [« Retirer de la liste » primaire — Entrée le déclenche] [« Annuler »].
- Étape 2, titre « Supprimer définitivement ? » : nom ; 15 `INK` « Efface les fichiers téléchargés (2,38 Go) dans <dossier> et le fichier .torrent « Film.torrent ». » (variante magnet : « … (aucun fichier .torrent d’origine connu : lien magnet ou ajout antérieur). ») ; 13 `ERROR` « Cette action est irréversible. ». Rangée basse : [« Supprimer définitivement » danger plein — clic seul, jamais Entrée] [« Annuler »]. `erase_summary()` est scindé en deux phrases ; son test est mis à jour.

**« Télécommande Android »** — contenu inchangé ; boutons 36 h, `Spinner 14` à côté de « Activation… », QR 240 px max, rangée basse [« Fermer »] à droite et « Réinitialiser l’association… » à gauche ; le « Fermer » de fin de contenu disparaît.

**États de liste** (centrés dans la carte, largeur de texte 420 max, tuile 48 `TINT`/`ACCENT`, titre 17 Semibold, aide 13 `MUTED`, 12 px entre éléments ; l'en-tête de vue reste) :

| Cas | Titre | Aide | Action |
|---|---|---|---|
| Téléchargements, aucun torrent | « Aucun téléchargement » | « Ajoutez un fichier .torrent, collez un lien magnet (Ctrl+V) ou glissez-le ici. » | primaire « Ajouter un torrent » |
| Téléchargements, tout terminé | « Tous vos téléchargements sont terminés » | « Retrouvez vos fichiers dans Partage pour les lire sur la TV. » | primaire « Ouvrir Partage » |
| Partage vide | « Aucun torrent terminé » | « Les téléchargements terminés apparaîtront ici automatiquement. » | secondaire « Voir les téléchargements » si `rows` non vide, sinon primaire « Ajouter un torrent » |
| Vidéos du dossier vide | « Aucune autre vidéo » | « Placez vos vidéos dans le dossier TorrentBox ou ses sous-dossiers. » | secondaire « Ouvrir le dossier » |
| Filtre sans résultat | « Aucun résultat pour « xyz » » | — | secondaire « Effacer le filtre » |
| Chargement (`!ready && !error`) | `Spinner 16` + « Ouverture de la bibliothèque… » | « Vos transferts précédents vont apparaître ici. » | aucun bouton (plus de primaire grisée) |
| Erreur (`!ready && error`) | tuile trait `ERROR` sur `#F9ECEB`, « La session ne peut pas être ouverte » | `view.message` lui-même, 15 `ERROR`, wrap 420 | primaire « Réessayer » (`Action::RetrySession`, à brancher dans `main.rs` ; repli : « Quitter » seul) + secondaire « Quitter » |

**Dépôt sur la fenêtre** : quand `ctx.input(|i| !i.raw.hovered_files.is_empty())`, sur `ctx.layer_painter(LayerId::new(Order::Foreground, Id::new("drop_overlay")))` : rect pleine fenêtre `TINT` alpha 200, cadre tirets `ACCENT` inset 24 radius 12, « Déposez pour ajouter » 20 Semibold `ACCENT` centré.

**Retours** : messages transitoires dans la barre d'état ; erreurs de champ sous le champ ; « Copié » 2 s inline ; aucune notification flottante ; libellé « Suspendre » ↔ « Reprendre » mis à jour dès le `Toggle`.

## 10. Accessibilité

- Contraste ≥ 4,5:1 pour tout texte lisible (`INK` 14:1, `MUTED` 6:1, `ACCENT` 6,5:1, `WARNING` 6,9:1, `ERROR` 7,3:1, blanc sur `ACCENT` 6,5:1) ; `OUTLINE` 4,0:1 réservé aux contrôles désactivés.
- Plus petite taille 12 pt, uniquement pour des libellés Semibold ; tout texte informatif ≥ 13.
- Rien par la couleur seule : point + mot, badge texte, raison écrite sous chaque bouton désactivé, sélection = fond + barre gauche.
- Cibles : boutons 36 h, lignes 72 h, rangées nav 32 h, boutons texte 32 h, icône seule ≥ 36 px de large.
- Clavier : tout contrôle est un widget egui focusable ; les lignes peintes utilisent `Sense::click()` et peignent leur anneau de focus ; ordre Tab = barre d'outils → nav → filtre → lignes → inspecteur ; la feuille rend le focus au bouton qui l'a ouverte.
- AccessKit (eframe Windows) : `widget_info` sur chaque ligne, `labelled_by` sur le magnet et le filtre, tooltips au focus clavier comme au survol.
- Textes tronqués toujours doublés d'un tooltip ; les feuilles et l'onglet Détails montrent les noms en entier.
- Seule animation continue : le spinner ; `animation_time 0.12`.
- Limite : la validation visuelle ne constitue pas une certification (phrase de `DESIGN.md` conservée).

## 11. Plan d'implémentation (par impact / risque croissant)

| Étape | Fichiers | Contenu | Jours |
|---|---|---|---|
| 1. Fondations visuelles | `theme.rs` | palette (+5 constantes), `segoeuisb.ttf` / `consola.ttf`, `semibold()`, `text_styles`, `interact_size 36`, `button_padding`, `noninteractive` désactivé, `primary(ui, text) -> Response` par `ui.scope`, `danger_ghost`, `text_button`, `Icon::Chevron` / `Icon::Play`, `ScrollStyle::floating` + couleurs de curseur, `status_dot()` | 1 |
| 2. Chrome | `mod.rs` | barre d'outils 52, barre d'état 28 (port, débits, pastille), barre latérale 200 (rangées peintes, Télécommande épinglée), suppression de l'en-tête, de la `ScrollArea` de page et des captions ; `Workspace { inspector_open, tab, filter_text, confirm_erase }` ; raccourcis ; vue par défaut Partage | 1,5 |
| 3. Liste | `torrents.rs`, `torrent.rs` (`status_short()`) | lignes 72 px peintes, états vides avec actions, filtre, menu contextuel, double-clic, ↑/↓, suppression du tableau, de `progress()` et de `details()` | 1,5 |
| 4. Inspecteur | `mod.rs`, `playback.rs`, `peer_details.rs` | panneau / feuille, bloc TV (combos, ligne d'état fixe, primaire 40), onglets Détails / Fichiers / Avancé, `Grid` stats, champs PeerID compacts ; Vidéos du dossier sur le composant de ligne | 1,5 |
| 5. Feuilles | `add.rs`, `mod.rs` (`remove_dialog`, `erase_summary`), `remote_panel.rs` | zone de dépôt en tirets, rangées basses, retrait en deux temps, overlay de dépôt | 1 |
| 6. Erreur et vérification | `main.rs` (`Action::RetrySession`), tests, `DESIGN.md`, captures | « Réessayer » ; mettre à jour `rendering_does_not_issue_commands…` (760 × 600 et 1280 × 820, avec et sans sélection, avec casting) et `permanent_deletion_names_what_it_erases` ; ajouter un test `status_short()` et un test du filtre ; régénérer les 11 scènes + « inspector-sheet » et « casting » ; réécrire le tableau de style de `DESIGN.md` | 0,5 |

Conservé tel quel : `reconcile_selection`, `select`, `Filter::matches`, `paste_magnet`, `play_block()`, `reader_choice` (logique), `sharing_settings`, `draw_qr`, toutes les variantes d'`Action` existantes, le contenu de `remote_panel` et de `peer_details`, les noms de scènes de capture. Total ≈ 7 jours, hors mode sombre (différé, nécessite un refactor Palette ≈ 0,5 jour supplémentaire).

Risques connus : `segoeuisb.ttf` absent sur les éditions N (repli Regular) ; `Modal` dans `Modal` quand l'alerte de retrait s'ouvre depuis la feuille Infos (fermer la feuille avant) ; `RetrySession` est le seul changement hors `src/ui` ; « Recherche du contenu… » suppose `total == 0` pour un magnet sans métadonnées, à vérifier en réel ; curseur de défilement invisible si les `bg_fill` ne sont pas réglés.

Non vérifié : les ratios de contraste sont calculés de tête (±0,2), pas mesurés ; la chasse fixe des chiffres de Segoe UI dans egui n'a pas été testée à l'écran.