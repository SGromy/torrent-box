# Interface de Torrent Box

## Organisation retenue

Application Windows native egui : barre d'outils, navigation à gauche, une liste de transferts, un inspecteur à droite (grande fenêtre) ou en feuille (petite fenêtre). La spécification complète de la refonte est dans `docs/REFONTE.md` ; les skills `redesign-existing-projects`, `design-system` et `accessibility` ont servi à la première version et leurs recommandations web ont été adaptées aux composants natifs.

- **Téléchargements** : torrents non terminés, y compris en pause, en vérification ou en erreur.
- **Partage** : torrents dont le moteur confirme la fin, y compris lorsque le partage est suspendu. Il s'agit d'un changement de vue, pas d'un déplacement sur disque.
- **Vidéos du dossier** : vidéos du dossier TorrentBox qui ne viennent pas d'un torrent, lisibles sur la TV de la même façon.
- Les listes et compteurs sont recalculés sur chaque instantané du moteur. Un pourcentage arrondi à 100 % ne suffit pas à changer de vue. Au lancement, la vue est Partage si un torrent terminé existe, sinon Téléchargements.
- Chaque ligne montre le nom, le débit, l'avancement, la taille, le temps restant et un état (point coloré + mot). Il n'y a ni colonnes ni tri ; un champ « Filtrer » réduit la liste.
- La sélection pilote Suspendre/Reprendre/Retirer, l'inspecteur et le fichier destiné à la TV. Retirer se fait en deux temps dans une même feuille : retrait de la liste (fichiers conservés), puis suppression définitive (danger plein, jamais déclenché par Entrée).
- **Ajouter un torrent** ouvre une feuille dédiée : zone de dépôt, lien magnet, destination.
- L'inspecteur porte le bloc « Lecture sur la TV » puis les onglets Détails, Fichiers et, en Partage, Avancé (informations PeerID, clé affichée à la demande, copies par clic explicite).
- Une lecture en cours reste visible dans toutes les vues : carte dans l'inspecteur et pastille cliquable dans la barre d'état.

## Style

Les constantes se trouvent dans `src/ui/theme.rs` ; l'accent ne sert qu'aux actions et à la sélection, jamais à un mot d'état.

### Palette

| Constante | Valeur | Usage |
|---|---|---|
| `BACKGROUND` | `#F3F6F5` | fond de fenêtre, panneau central |
| `SURFACE` | `#FFFFFF` | barres, cartes, inspecteur, feuilles |
| `SIDEBAR` | `#EEF2F1` | fond de la barre latérale |
| `HOVER` | `#EEF3F1` | survol des lignes et rangées de navigation |
| `TINT` | `#E5F2ED` | sélection, badges, fonds doux |
| `LINE` | `#D6E1DC` | hairlines, piste de progression, trait désactivé |
| `OUTLINE` | `#788E87` | trait secondaire, pause, points neutres, texte désactivé |
| `MUTED` | `#536768` | captions, libellés |
| `INK` | `#1B2F30` | texte |
| `ACCENT` / `ACCENT_HOVER` / `ACCENT_PRESSED` | `#126B5E` / `#0E5649` / `#0B463C` | primaire, barre de sélection, points actifs |
| `ERROR` / `ERROR_HOVER` | `#9E302D` / `#86261F` | erreurs, action irréversible |
| `WARNING` | `#7D5119` | point « En pause » |

Désactivé, tous types : fond `SURFACE`, trait 1 px `LINE`, texte `OUTLINE`, sans fondu.

### Typographie

Segoe UI installée sous Windows (`segoeui.ttf` Regular, `segoeuisb.ttf` Semibold, repli Regular si absente) et Consolas pour les valeurs PeerID ; repli sur les polices egui. Aucun fichier de police n'est distribué.

| Taille | Graisse | Rôle |
|---|---|---|
| 12 | Semibold `MUTED`, interlettrage 1 | libellés de section et de champ |
| 13 | Regular `MUTED` ou `INK` | captions, ligne 2 des lignes, barre d'état |
| 15 | Regular `INK` ; Semibold pour les noms et les boutons | corps, boutons, champs |
| 17 | Semibold `INK` | titres de vue, d'inspecteur, de feuille, d'état vide |
| 20 | Semibold | overlay de dépôt |
| 13 mono | Consolas | valeurs PeerID |

### Dimensions

| Élément | Valeur |
|---|---|
| Barre d'outils / barre d'état | 52 / 28 |
| Barre latérale / inspecteur | 200 / 320 de large ; rangées de navigation 32 |
| Lignes de liste / lignes de fichiers / onglets | 72 / 36 / 32 |
| Boutons, champs, combos | 36 ; « Lire sur la TV » 40 ; boutons texte 32 |
| Feuilles | 520 (ajout, inspecteur), 460 (retrait), 510 (télécommande) |
| Rayons | 6 boutons et champs ; 8 cartes et feuilles ; 4 badges ; 3 barre de progression |
| Espacements | échelle 4 / 8 / 16 / 24 ; marges de panneau 16, de feuille 24 |
| Point de rupture | 1100 px : en dessous l'inspecteur devient une feuille |

### Raccourcis clavier

Ctrl+O ajouter · Ctrl+V coller un magnet · Ctrl+I inspecteur · Ctrl+F filtrer · Ctrl+1/2/3 vues · ↑/↓, Début/Fin sélection · Espace suspendre/reprendre · Entrée lire ou ouvrir l'inspecteur · Suppr retirer · Maj+Suppr supprimer définitivement · F5 rechercher les lecteurs · Échap fermer. Les raccourcis sont rappelés dans les tooltips et le menu contextuel ; ils sont ignorés quand un champ ou une feuille a le clavier.

Les boutons ont des libellés, les états sont exprimés par un point et un mot, les désactivations sont expliquées près du bouton et les textes tronqués ont un tooltip. Les formulaires utilisent les widgets egui, leur navigation clavier et les modales avec fermeture Échap. La validation visuelle ne constitue pas une certification d'accessibilité.

## Captures reproductibles

Compiler `cargo build --locked --features ui-capture`. Définir `TORRENT_BOX_PREVIEW` sur `downloads`, `sharing`, `peerid`, `small`, `inspector-sheet`, `casting`, `empty`, `add` (non versionnée : le chemin temporaire contient le nom d'utilisateur), `long`, `no-device`, `remove`, `loading` ou `error`, et `TORRENT_BOX_CAPTURE_TO` sur un chemin PNG, puis lancer `target/debug/torrent-box.exe`. Les scènes `small` et `inspector-sheet` ouvrent une fenêtre de 760 × 650 (l'inspecteur y est une feuille), les autres 1280 × 820 ; `casting` montre une lecture en cours.

Le mode aperçu emploie un dossier temporaire isolé et des données synthétiques, sans session torrent, recherche réseau ou commande de lecture. La fonction de capture et les jeux de données sont absents de la compilation distribuée par défaut. Une capture sans mode aperçu peut contenir les données de la véritable session et ne doit pas être publiée.
