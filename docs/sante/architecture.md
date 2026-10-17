# Asciitect — l'architecture telle qu'elle est

État au 14 octobre 2026 (branche `main` après la session cloud et l'application de tes
décisions, partie 9 du rapport). Ce document décrit le code
tel qu'il est, pas tel qu'il devrait être : la spec (`docs/superpowers/specs/`) dit ce qui est
voulu, ce document dit où chaque chose se trouve aujourd'hui et comment les morceaux
s'emboîtent. Les points faibles connus sont à la fin, avec un renvoi au rapport de santé.

## 1. Les cinq crates

```
asciitect_core      document, opérations, annuler/rétablir, session d'édition      (aucune dépendance)
asciitect_render    une frame → des pixels, au pixel près                           (core)
asciitect_io        fichiers .asciitect / .asciifont, import TTF, PNG, GIF, texte   (core, render, png, gif, ttf-parser, ab_glyph_rasterizer)
asciitect_app       la fenêtre egui, bureau et navigateur                           (les trois, eframe)
asciitect_cli       les mêmes exports sans fenêtre                                 (core, io)
```

Les frontières de la spec tiennent : le cœur ne lit ni n'écrit aucun fichier, ne connaît ni
egui, ni l'heure, ni les fils ; le rendu n'utilise ni flottants ni tables de hachage ; la
couche web ne fait que relayer. Quelques règles métier vivent encore dans l'interface (voir 7).

## 2. Le cœur (`asciitect_core`)

| Module | Rôle |
|---|---|
| `grid.rs` | `Cell` (glyphe + couleur de trait, fond), `Grid` (une grille rectangulaire, ses cases partagées derrière un `Arc` jusqu'à la première écriture), `MAX_CANVAS` = 1024 |
| `font.rs` | `Font` : glyphes masques de pixels, partagés derrière un `Arc` (copier une police ne copie rien) ; `MAX_CELL_SIZE` = 64, `MAX_GLYPHS` = 65 536 |
| `color.rs` | `Rgb`, `Palette` (sans limite de taille) |
| `document.rs` | `Document` : taille, palette, police, calques, frames, une grille par couple calque × frame, tags ; la superposition des calques (`stack`, `compose_cell`, `flatten*`) ; `validate` |
| `document/timeline.rs` | les éditions de structure (frame, calque, déplacement, durée, propriétés) et leurs inverses |
| `op.rs` | `Op` : chaque modification nommée ; `apply` la valide d'abord, puis l'applique et rend l'inverse et la zone touchée (`Dirty`) |
| `history.rs` | `History` : groupes d'inverses, identifiants d'état (`state_id`) jamais réutilisés, ce qui décide de l'astérisque « modifié » ; au plus `MAX_HISTORY_BYTES` (512 Mio), les plus vieilles étapes partent d'abord ; où une étape écrit (`Spot`), pour qu'annuler y aille |
| `dirty.rs` | `Dirty` : ce qu'il faut redessiner (rien, des rectangles, des tuiles, tout), borné et sans allocation |
| `session.rs` + `session/*` | `Session` : le document, son historique et l'état des outils ; c'est la seule porte que l'interface utilise. Un seul geste en cours (`Gesture`) ; chaque vue lit ses propres changements (`take_changes(ViewId)`) |
| `shape.rs`, `anchor.rs`, `plain_text.rs` | lignes, rectangles et remplissage ; ancrage d'un redimensionnement ; la règle du caractère pour la copie, l'export texte et un nouveau glyphe (`stands_alone`) |

**Trajet d'un geste.** L'interface appelle `pointer_down`, `pointer_drag`, `pointer_up`, ou une
commande (`insert_frame`, `set_palette_color`…). La session en fait une `Op`. `History::apply`
l'applique en gardant son inverse. La session ajoute la zone touchée au compte de chaque vue,
que chacune récupère avec `take_changes` (le canevas avec `take_dirty`).

**Groupes d'annulation.** Un trait de crayon ou de gomme, un trait de glyphe et une suite de
réglages de durée sont un `Gesture` : `begin_gesture` ouvre son groupe, `end_gesture` le ferme,
nulle part ailleurs. Une modification à part passe par `one_step` (directement, ou par
`commit`) : elle termine un trait de glyphe, et elle est coupée autour d'un trait de crayon ou
d'une suite de durées, qui continue dans une nouvelle étape. Un collage de texte ou d'une
sélection est un seul `one_step`. Les cases d'un trait passent par `record`.

**Ce qui ne sert qu'aux tests** (`add_layer`, `layer_mut`, `into_document`, `history_bytes`,
`vga_16`, `Anchor::TOP_LEFT`, `History::with_limit`) n'existe qu'avec l'option `testing`, que seules les dépendances
de test activent.

## 3. Le rendu (`asciitect_render`)

`render_grid` peint chaque case : le fond, puis les pixels allumés du glyphe dans la couleur de
trait. Chaque rangée de glyphe est peinte une fois, puis recopiée pour l'échelle. Un fond
transparent laisse alpha à 0. `render_frame` et `render_region` passent par la superposition
des calques du cœur ; `render_thumbnail` échantillonne sans jamais allouer l'image entière ;
`render_reduced` montre une image réduite d'un pas entier, où un bloc prend l'encre s'il en
contient (un trait fin ne disparaît pas), par blocs entiers pour qu'une zone recolle
exactement. Chaque échec dit sa cause (`RenderError`). Limites : `MAX_SCALE` = 64,
`MAX_PIXELS` = 2²⁶.

## 4. Les fichiers et les exports (`asciitect_io`)

| Module | Rôle |
|---|---|
| `text.rs` | lecteur de lignes commun (BOM et CRLF acceptés) sur un index des lignes (`LineIndex`), qui permet de s'arrêter et de reprendre ; `FormatError` avec numéro de ligne, en-tête `<format> <version>` |
| `project.rs`, `fontblock.rs`, `fontfile.rs` | `.asciitect` et `.asciifont` : écrire puis relire redonne le même document ; la lecture se fait par étapes ; `is_project_path`, la seule règle « ne jamais écrire sur un projet » |
| `reading.rs` | `ProjectJob`, `FontFileJob` : la même lecture, environ 512 Kio par pas |
| `save.rs` | `save_atomic` : fichier temporaire court à côté de la cible (lien suivi, permissions gardées), puis remplacement, puis ménage des temporaires orphelins ; `Recovery` : les copies de secours et leur verrou, qui part avec la dernière copie (`forget`) |
| `export.rs`, `export_text.rs` | PNG (`PngJob`, par bandes de rangées, sans jamais tenir l'image entière) et texte brut |
| `gif_export.rs` + `gif_export/*` | `GifJob` : export exact, image par image (palette globale ou locales, zones de différence, durées additionnées puis arrondies à 10 ms, au moins 20 ms, l'écart reporté sur l'image suivante) ; `GifPlayback` : relecture pour l'aperçu ; `GifError` dit chaque cause |
| `import_font.rs` + `import_font/*` | `FontImportJob` : TTF/OTF → police de pixels ; `components.rs` chiffre le parcours des glyphes composites avant que ttf-parser le fasse (garde contre les polices piégées) |
| `job.rs` | `Job`, `Progress`, `Step` : un long calcul avance par petits pas, chacun avec un coût en unités de travail, sans horloge ni fil |
| `builtin.rs` | les polices fournies |

## 5. L'interface (`asciitect_app`)

**La fenêtre.** `app.rs` tient l'enchaînement d'une image : réception des fichiers du
navigateur, fenêtre, raccourcis, dialogues, panneaux, sauvegarde de secours, préférences. Il
est découpé en modules :

| Module | Rôle |
|---|---|
| `app/online.rs` | le chemin du navigateur : demander un fichier, l'ouvrir à son arrivée, télécharger |
| `app/desktop.rs` | le chemin du bureau : dialogues du système, disque, copies de secours |
| `app/keyboard.rs` | les touches au-delà de la table des raccourcis (texte, flèches, presse-papiers) |
| `app/settings.rs` | les préférences au lancement et leur mise à jour |

**Le reste.** `editor.rs` (le document ouvert, son nom, son chemin, `settle`), `layout.rs` (la
place des panneaux), `canvas.rs` + `frame.rs` (la texture du dessin, mise à jour par zones),
`animation*` (timeline, lecture, pelure d'oignon, aperçu), `glyphs.rs` + `glyph_editor.rs`
(planche et éditeur de glyphes), `colors.rs` + `picker.rs`, `fonts.rs` (polices, import,
bibliothèque de l'utilisateur), `dialogs*` (un dialogue ne fait que recueillir une réponse),
`shortcuts.rs` (la seule table des raccourcis, vivante : `rebind` change une touche pour la
fenêtre comme pour l'écouteur de la page), `preferences.rs`, `recovery*`, `theme.rs`,
`icons.rs`, `icon.rs`. Un long calcul que la fenêtre attend (PNG, ouverture d'un gros projet)
s'affiche dans `Dialog::Working` (`dialogs/working.rs`), avec son avancement et Annuler. Au-delà
de 32 Mpx, ou d'un côté plus long que la plus grande texture, le canevas, la pelure et
l'aperçu montrent l'image réduite (`frame::display`).

**Bureau et navigateur.** Un seul code. Ce que la page fait pour l'éditeur passe par
l'interface `Browser` (`browser.rs`). Le vrai navigateur est `web_browser.rs` (compilé pour
wasm seulement) ; les tests du bureau utilisent un faux navigateur (`tests/ui/common/fake_browser.rs`),
si bien que tout le chemin web est testé sur le bureau. `files.rs` (dialogues natifs) n'existe
que sur le bureau. `exchange.rs` produit les octets des deux côtés : mêmes fichiers, mêmes
messages.

**Les calculs longs.** `work.rs` fait avancer un `Job` de deux façons : sur un fil de travail
(bureau) ou par petits morceaux dans l'image (navigateur, et tests du bureau qui rejouent son
rythme). Le résultat ne dépend jamais de la façon. L'export GIF et PNG, l'import TTF, la
lecture d'un projet ouvert depuis la fenêtre ou d'un `.asciifont` passent par là (le projet
reçu au lancement et une copie de secours se lisent d'un bloc) ;
la sauvegarde de secours a son propre fil (`recovery/worker.rs`), qui n'écrit que si sa
génération est encore vivante.

## 6. Les tests

- **Cœur, rendu, io, CLI.** Les tests unitaires vivent dans le module `tests` de chaque fichier,
  les tests de comportement dans `tests/*.rs`.
- **Tests de modèle.** `core/tests/model.rs` joue 2 000 sessions au hasard (graine fixe) et
  vérifie :
  - le document reste valide ;
  - tout changement à l'écran est signalé, dans la frame vue et dans ses deux voisines ;
  - annuler tout redonne le dessin ;
  - un même identifiant d'état désigne toujours le même document ;
  - une action d'une étape s'annule seule.
- **Fuzzing maison.** `io/tests/fuzz.rs` envoie des fichiers abîmés à tous les lecteurs.
- **Interface.** Les tests passent par egui_kittest : ils cliquent et tapent comme une personne,
  avec les aides de `tests/ui/common/`. Tous les fichiers de `tests/ui/` forment un seul
  programme (`cargo test -p asciitect_app --test ui`).
- **Couverture mesurée le 14 octobre 2026.** Voir le rapport de santé pour les chiffres.

## 7. Points faibles connus

Le détail est dans `docs/sante/2026-10-cloud.md` (parties 4, 5, 8 et 9). Ce qui reste :

- **API encore ouverte.** Les champs publics `Session::tool`, `brush`, `Document::cel_mut`,
  `font`, `palette`, `tags`, et les types `Op`, `History`, `apply` permettent toujours de
  contourner les règles du cœur (ta décision : ne cacher que ce qui sert aux tests).
- **Règles métier dans l'interface.** Il en reste dans les conditions de suppression d'un calque
  ou d'une frame, la position d'un collage et les noms de la bibliothèque de polices.
- **Polices CFF.** Des sous-programmes imbriqués pourraient multiplier le travail de ttf-parser
  comme le faisaient les composites (soupçonné, non construit).
- **Un rendu réduit complet** d'un canevas maximal prend environ 0,6 s (bureau) : un changement
  de frame ou de couleur de palette sur un tel canevas se sent.
