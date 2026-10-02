# Lot 1a — suites et reports

Lot 1a livré le 2026-10-03 (branche `lot1a-socle`, 13 tâches, relecture par tâche, relecture finale,
une vague de correction). `verify.ps1` rend `PASS`. Ce document garde ce que le registre d'exécution
contenait d'utile pour les lots suivants ; le registre lui-même a été supprimé après fusion.

## Décisions de Mickaël (2026-10-03)

- **API de `Session` pour l'application** : traitée comme **première tâche du plan 1b**. Constat de la
  relecture finale : `Session` jette la zone modifiée (`Dirty`) rendue par `History` et ne garde que
  `revision()` ; l'état du geste en cours (`Drag`, sélection élastique, déplacement de sélection) est
  privé et `preview()` ne couvre que la ligne et le rectangle. Sans correction, l'application devrait
  re-rendre toute la frame à chaque mouvement de souris et dupliquer la règle « clic dans la
  sélection = déplacement » (contraire à « aucune règle métier hors de `asciitect_core` »). Piste du
  relecteur : `take_dirty()` (ou `Dirty` rendu par `undo`/`redo`), un aperçu du geste exposé, un
  point d'entrée de rendu ou d'aplatissement borné à une région, et une erreur de rendu typée à la
  place de `Option`.
- **Fusion** de `lot1a-socle` dans `main` en avance rapide.

## Corrigé par la vague de correction finale (commit `fa1c770`)

- `asciitect-cli render a.asciitect a.asciitect` écrasait le projet par un PNG : refus désormais.
- Un `pointer_down` sans `pointer_up` préalable laissait le groupe d'annulation ouvert : fermé.
- `ASCIITECT_BLESS` avec n'importe quelle valeur neutralisait l'image de référence : seule la valeur
  `1` régénère, et `verify.ps1` efface la variable.
- Deux tests renforcés (exclusion des `.tmp` de la récupération, gestes hors canevas).

## Arbitrages pris pendant l'exécution

| Sujet | Décision | Coût si elle est mauvaise |
|---|---|---|
| Espace de travail | Branche `lot1a-socle` sur place, sans worktree | Aucun |
| Test « gestes hors canevas » (tâche 6) | Gardé tel qu'écrit, puis renforcé à la relecture finale | Aucun |
| Fonction `decode` dupliquée (tests de `export.rs` et `tests/golden.rs`) | Duplication de 6 lignes acceptée : la partager demanderait une API publique réservée aux tests | Une fonction à déplacer |
| `History::replay` avale les erreurs d'`apply` (tâche 4) | Signatures `-> Dirty` gardées ; `debug_assert` sur l'erreur, jamais de groupe inverse vide | En version finale, l'historique pourrait se désynchroniser en silence après une mutation hors `Op` ; aucun chemin de code ne le fait aujourd'hui. **Lot 2 : l'édition et la suppression de glyphes doivent passer par un `Op`.** |
| Outil changé en plein geste (tâche 6) | `Drag` mémorise l'outil du `pointer_down` ; fait en tâche 7 | Petit écart au texte du plan |
| Littéral d'en-tête de `fontfile.rs` (tâche 9) | Corrigé en tâche 10 | Aucun |
| Relecture finale sur sonnet | Consigne de Mickaël, et non le modèle le plus capable que préconise la méthode | Une relecture d'architecture moins profonde |
| Reports mineurs de la relecture finale | Laissés aux lots suivants, selon le tri ci-dessous | Chacun est un petit changement isolé |

## Points à confirmer par Mickaël

- **Licence de `default.asciifont`** : `CREDITS.md` affirme le domaine public d'après l'en-tête de la
  source amont ; non vérifié.
- **Spec §6, ordre des blocs** : la spec place la taille de cellule avant la palette ; le plan la met
  dans le bloc `font`, après la palette. Le code suit le plan. Aligner le texte de la spec.
- **`--frame` du CLI** : indexé à partir de 0, non dit dans le message d'usage.
- Comportements sur lesquels la spec est muette : le crayon avec un fond « aucun » efface le fond
  existant ; on peut peindre sur un calque masqué ; chaque caractère tapé est une étape d'annulation.

## Reports, par lot

### À prendre avec le plan 1b (API de `Session`, application)

- `Session::commit` avale `OpError` et `set_palette_color` rend `()` : l'interface aura besoin de la
  raison d'un refus (calque verrouillé).
- Coller ou taper sur un calque verrouillé déplace quand même la sélection ou le curseur ; non testé.
- `revision()` après annuler, rétablir et `add_color` : non testé. Aucun test ne change d'outil avant
  `pointer_drag`.
- `pointer_up` ignore ses coordonnées pour le crayon et la gomme : documenter le contrat.
- `locked()` indexe `layers[self.layer]` : une future suppression de calque doit borner `self.layer`.
- Message `TooLarge` (« lower the scale ») faux à l'échelle 1 ; `render_frame` et `render_grid`
  confondent trois échecs dans un `Option`.
- Regrouper ou non la frappe de texte en une seule étape d'annulation.
- Sauvegardes automatiques : `<chemin>.tmp` est un nom fixe, deux enregistrements simultanés du même
  nom se marchent dessus ; les sérialiser. `Recovery::list` confond « dossier illisible » et « rien à
  récupérer ».
- `rust-version = "1.98"` absent de `Cargo.toml` ; `verify.ps1` suppose la cible
  `wasm32-unknown-unknown` installée sans le vérifier.
- `History` sans plafond : un « tout sélectionner + supprimer » sur 1024 × 1024 pèse environ 56 Mo par
  étape.
- Pas de documentation utilisateur des formats de fichier (`docs/format.md`).

### Lot 2 (polices)

- `Font::get`, `by_char` et `contains` sont des parcours linéaires, appelés par cellule : ajouter un
  index identifiant → position avant l'import de grandes polices.
- `Font::push` à `GlyphId(u32::MAX)` non testé ; aucun test ne lie `assets/default.asciifont` à sa
  source ni à sa forme canonique ; branche d'échec de `Font::insert` dans `read_font` non testée ;
  l'indentation des lignes de glyphe est acceptée quelle qu'elle soit, sans que ce soit documenté.
- Champs publics `font` et `tags` de `Document` : un document peut rester incohérent jusqu'à
  `validate()` ; `add_frame` ne revérifie pas les étiquettes.

### Lot 3 (calques et frames)

- `from_parts` et plusieurs branches de `validate` sans test ; pas de test d'aplatissement à trois
  calques ; l'aplatissement recharge le cel à chaque cellule.
- `Grid::new` sans borne : sûr tant que tout passe par `Document` ou `read_project`.
- `History` jamais exercé avec `SetPaletteColor` ni `Dirty::All` ; `Dirty::union` additionne sans
  saturer ; `History` sans `Debug`.
- La doc de `Op` dit « toute modification passe par un `Op` » : faux pour `add_layer`, `add_frame`,
  `layer_mut` et les champs publics. L'énoncer comme invariant quand ces opérations auront leur `Op`.

### Sans échéance (cosmétique ou risque très faible)

- `scripts/toolchain.ps1` affiche « vswhere.exe n'est pas reconnu » à chaque lancement.
- `verify.ps1` casse si l'appelant redirige la sortie d'erreur sous PowerShell 5.1 : le documenter.
- Tests manquants : remplissage de zéros et hexadécimal majuscule de `to_hex`, pentes mixtes de
  `line_cells`, remplissage sur grille uniforme, bornes exactes du rendu (`MAX_SCALE`, `MAX_PIXELS`),
  borne exacte du canevas (1024 accepté, 1025 refusé), compteurs géants déclarés dans un fichier,
  troncature au milieu d'un cel, `TooLarge` et fichier étranger en texte valide à travers le CLI.
- `line_cells` déborde sur des `i32` extrêmes ; seule `Session` la protège en bornant à ±4096.
- Erreurs de `Document::from_parts` signalées en fin de fichier plutôt qu'à la ligne fautive.
- En-tête `asciitect 99999999999` ou `asciitect 2.0` : « pas un fichier Asciitect » au lieu de
  « version plus récente ».
- Noms réservés de Windows (`con`, `nul`…) acceptés comme noms de récupération ; pas de `fsync` du
  dossier après le renommage.
- Le test de succès du CLI fige « 95 glyph(s), 16 color(s) ».
- L'arborescence du plan dit `png.rs`, le code dit `export.rs`.
