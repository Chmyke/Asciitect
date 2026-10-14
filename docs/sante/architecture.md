# Asciitect — l'architecture telle qu'elle est

État au 14 octobre 2026 (branche `main` après la session cloud). Ce document décrit le code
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
| `grid.rs` | `Cell` (glyphe + couleur de trait, fond), `Grid` (une grille rectangulaire), `MAX_CANVAS` = 1024 |
| `font.rs` | `Font` : glyphes masques de pixels, partagés derrière un `Arc` (copier une police ne copie rien) ; `MAX_CELL_SIZE` = 64 |
| `color.rs` | `Rgb`, `Palette` (sans limite de taille) |
| `document.rs` | `Document` : taille, palette, police, calques, frames, une grille par couple calque × frame, tags ; la superposition des calques (`stack`, `compose_cell`, `flatten*`) ; `validate` |
| `document/timeline.rs` | les éditions de structure (frame, calque, déplacement, durée, propriétés) et leurs inverses |
| `op.rs` | `Op` : chaque modification nommée ; `apply` la valide d'abord, puis l'applique et rend l'inverse et la zone touchée (`Dirty`) |
| `history.rs` | `History` : groupes d'inverses, identifiants d'état (`state_id`) jamais réutilisés, ce qui décide de l'astérisque « modifié » |
| `dirty.rs` | `Dirty` : ce qu'il faut redessiner (rien, des rectangles, des tuiles, tout), borné et sans allocation |
| `session.rs` + `session/*` | `Session` : le document, son historique et l'état des outils ; c'est la seule porte que l'interface utilise |
| `shape.rs`, `anchor.rs`, `plain_text.rs` | lignes, rectangles et remplissage ; ancrage d'un redimensionnement ; la règle du caractère pour la copie et l'export texte |

**Trajet d'un geste.** L'interface appelle `pointer_down`, `pointer_drag`, `pointer_up`, ou une
commande (`insert_frame`, `set_palette_color`…). La session en fait une `Op`. `History::apply`
l'applique en gardant son inverse. La session accumule la zone touchée, que l'interface
récupère avec `take_dirty`.

**Groupes d'annulation.** Un trait de crayon ou de gomme, un trait de glyphe, une suite de
réglages de durée et un collage de texte forment chacun une seule étape. La session ouvre un
groupe au début et le ferme à la fin. Toute modification étrangère faite pendant un trait
(`commit`) coupe le trait autour d'elle, pour rester une étape à part ; les cases du trait
lui-même passent par `record`.

## 3. Le rendu (`asciitect_render`)

`render_grid` peint chaque case : le fond, puis les pixels allumés du glyphe dans la couleur de
trait. Chaque rangée de glyphe est peinte une fois, puis recopiée pour l'échelle. Un fond
transparent laisse alpha à 0. `render_frame` et `render_region` passent par la superposition
des calques du cœur ; `render_thumbnail` échantillonne sans jamais allouer l'image entière.
Limites : `MAX_SCALE` = 64, `MAX_PIXELS` = 2²⁶.

## 4. Les fichiers et les exports (`asciitect_io`)

| Module | Rôle |
|---|---|
| `text.rs` | lecteur de lignes commun (BOM et CRLF acceptés), `FormatError` avec numéro de ligne, en-tête `<format> <version>` |
| `project.rs`, `fontblock.rs`, `fontfile.rs` | `.asciitect` et `.asciifont` : écrire puis relire redonne le même document |
| `save.rs` | `save_atomic` : fichier temporaire puis remplacement ; `Recovery` : les copies de secours et leur verrou |
| `export.rs`, `export_text.rs` | PNG et texte brut |
| `gif_export.rs` + `gif_export/*` | `GifJob` : export exact, image par image (palette globale ou locales, zones de différence, durées par pas de 10 ms) ; `GifPlayback` : relecture pour l'aperçu |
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
`shortcuts.rs` (la seule table des raccourcis), `preferences.rs`, `recovery*`, `theme.rs`,
`icons.rs`, `icon.rs`.

**Bureau et navigateur.** Un seul code. Ce que la page fait pour l'éditeur passe par
l'interface `Browser` (`browser.rs`). Le vrai navigateur est `web_browser.rs` (compilé pour
wasm seulement) ; les tests du bureau utilisent un faux navigateur (`tests/common/fake_browser.rs`),
si bien que tout le chemin web est testé sur le bureau. `files.rs` (dialogues natifs) n'existe
que sur le bureau. `exchange.rs` produit les octets des deux côtés : mêmes fichiers, mêmes
messages.

**Les calculs longs.** `work.rs` fait avancer un `Job` de deux façons : sur un fil de travail
(bureau) ou par petits morceaux dans l'image (navigateur, et tests du bureau qui rejouent son
rythme). Le résultat ne dépend jamais de la façon. L'export GIF et l'import TTF passent par là ;
la sauvegarde de secours a son propre fil (`recovery/worker.rs`), qui n'écrit que si sa
génération est encore vivante.

## 6. Les tests

- **Cœur, rendu, io, CLI.** Les tests unitaires vivent dans le module `tests` de chaque fichier,
  les tests de comportement dans `tests/*.rs`.
- **Tests de modèle.** `core/tests/model.rs` joue 2 000 sessions au hasard (graine fixe) et
  vérifie :
  - le document reste valide ;
  - tout changement à l'écran est signalé ;
  - annuler tout redonne le dessin ;
  - un même identifiant d'état désigne toujours le même document ;
  - une action d'une étape s'annule seule.
- **Fuzzing maison.** `io/tests/fuzz.rs` envoie des fichiers abîmés à tous les lecteurs.
- **Interface.** Les tests passent par egui_kittest : ils cliquent et tapent comme une personne,
  avec les aides de `tests/common/`.
- **Couverture mesurée le 14 octobre 2026.** Voir le rapport de santé pour les chiffres.

## 7. Points faibles connus

Le détail, les options et les questions sont dans `docs/sante/2026-10-cloud.md` (parties 4, 5
et 8). En bref :

- **Session.** Trois indicateurs se partagent le « groupe d'annulation ouvert » (le trait en
  cours, le trait de glyphe, la suite de durées). Un seul état de geste en cours serait plus
  sûr.
- **API trop ouverte.** Des champs publics (`Session::tool`, `brush`, `Document::cel_mut`,
  `font`, `palette`, `tags`) et des types publics (`Op`, `History`, `apply`) permettent de
  contourner les règles du cœur.
- **Un seul lecteur des zones modifiées.** `take_dirty` vide le signal. Les autres vues se
  rattrapent par l'ordre des panneaux, et la pelure d'oignon comme l'aperçu redessinent des
  images entières à chaque mouvement.
- **Mémoire.** Une case fait 20 octets, une grille 1024² fait 20 Mio. Rien n'est partagé
  entre le document, l'historique et la copie de secours, et l'historique n'a pas de limite.
- **Erreurs textuelles.** Les erreurs GIF sont des phrases (`GifError(String)`), et le rendu
  renvoie `None` pour quatre causes différentes.
- **Règles métier dans l'interface.** On en trouve encore dans le caractère d'un nouveau
  glyphe, les conditions de suppression d'un calque ou d'une frame, la position d'un collage,
  le refus d'écraser un projet (écrit trois fois) et les noms de la bibliothèque de polices.
