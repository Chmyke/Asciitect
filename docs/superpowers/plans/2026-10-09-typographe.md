# Typographe — plan d’implémentation

> **For agentic workers:** REQUIRED SUB-SKILL: Use superpowers:executing-plans. Exécution dans la session déjà autorisée ; domaines indépendants délégués conformément à dispatching-parallel-agents.

**Goal:** Éditer les glyphes dans le dessin et réutiliser des polices bitmap, y compris issues de TTF.

**Architecture:** Le moteur porte les gestes et leur historique. L’IO convertit les polices sans modifier le document. L’interface garde la planche complète au-dessus de l’éditeur de pixels et propose une fenêtre de polices avec aperçu avant application.

**Tech Stack:** Rust 2024, egui 0.36.2, rendu CPU, import TTF local.

**Spec:** `docs/superpowers/specs/2026-10-02-asciitect-design.md` (lot 2), `docs/superpowers/specs/2026-10-03-atelier-evolution.md`.

## Contraintes

- Interface en anglais, documentation en français, aucun réseau à l’exécution.
- Tous les glyphes restent accessibles ; aucun filtre All/Recent/Favorites, ni recherche imposée.
- Un geste de pixels = une annulation ; dessin mis à jour pendant le geste.
- Formats textuels existants conservés, IDs stables, historique sans limite arbitraire.
- Toute police embarquée possède une licence de redistribution documentée.
- Branche et modifications existantes préservées ; pas de nouveau worktree.

## Points de revue

1. Une police importée possède des IDs différents : conserver les références du dessin par caractère.
2. Des glyphes personnalisés n’ont pas de caractère : les conserver lors du changement de police.
3. Une sauvegarde ou un changement d’outil intervient pendant un geste : terminer le groupe sans perdre de pixels.
4. Une police contient des milliers de glyphes : dessiner seulement les rangées visibles sans atlas géant obligatoire.
5. Un fichier TTF est invalide ou trop volumineux : afficher l’erreur sans modifier le projet.

## 1. Moteur des glyphes

Fichiers : `crates/asciitect_core/src/font.rs`, `op.rs`, `session.rs`, nouveau `session/fonts.rs`.

- [x] Tester modification partagée, geste annulé/rétabli en une étape, duplication indépendante, remplacement conservant IDs et glyphes non appariés.
- [x] Ajouter les opérations réversibles de police, bitmaps partagés pour éviter leur copie complète à chaque pixel.
- [x] Exposer `begin_glyph_stroke(id, x, y, ink)`, `drag_glyph_stroke(x, y)`, `finish_glyph_stroke()`, `duplicate_glyph(id)`, `add_glyph(ch)`, `use_font(font)` et `glyph_usage(id)`.
- [x] Finir les gestes lors des autres mutations, de l’annulation et des sauvegardes ; conserver le contrat de récupération.
- [x] Exécuter les tests du cœur et ceux des rendus existants.

## 2. Import et bibliothèque

Fichiers : `crates/asciitect_io/src/import_font.rs`, `builtin.rs`, `lib.rs`, `Cargo.toml`, `CREDITS.md`.

- [x] Vérifier la bibliothèque de conversion dans ses sources primaires et sa compilation WebAssembly.
- [x] Fournir `import_ttf(bytes, options) -> Result<Font, …>` avec dimensions, hauteur de rasterisation et seuil explicites ; couverture de tous les caractères graphiques pris en charge.
- [x] Tester fichier invalide, limites des options, rasterisation déterministe avec fonte de test redistribuable et roundtrip `.asciifont`.
- [x] Proposer les variantes de la fonte publique déjà embarquée avec une dénomination fidèle ; vérifier les crédits.

## 3. Interface Typographe

Fichiers : `crates/asciitect_app/src/glyph_editor.rs`, `fonts.rs`, `glyphs.rs`, `layout.rs`, `app.rs`, `lib.rs`, `files.rs`.

- [x] Garder une zone de planche défilante et réserver la moitié inférieure au glyphe courant, à son nombre d’utilisations et aux actions New/Duplicate.
- [x] Dessiner la grille bitmap, interpoler les déplacements et permettre dessin/effacement par bouton principal/secondaire.
- [x] Ajouter la bibliothèque : fontes embarquées, ouverture `.asciifont`, import TTF et export `.asciifont`, aperçu local puis Apply.
- [x] Maintenir une collection locale de fontes enregistrées et afficher les échecs de lecture/écriture sans popup de réussite.
- [x] Tester les gestes de l’interface, le changement de document, les raccourcis dans les dialogues et la sélection après annulation d’une duplication.

## 4. Intégration et vérification

- [x] Exécuter `verify.ps1` : formatage, clippy, tests, compilation WebAssembly.
- [x] Revue indépendante des changements et correction des problèmes avérés.
- [x] Vérifier l’interface native à taille confortable et un vrai import ; vérifier la taille minimale et l’aller-retour de police par tests egui.
- [x] Documenter les résultats, reconstruire l’exécutable et committer les changements cohérents.

## Réalisation et choix techniques

- Un pixel modifié invalide seulement les régions contenant son glyphe, avec comparaison
  du rendu partiel au rendu complet. Un glyphe inutilisé reste une modification sauvegardable
  et annulable même si aucun pixel du canevas ne doit être rafraîchi.
- Les bitmaps sont partagés entre instantanés. L’historique d’un trait ne conserve que les
  pixels inverses, et la planche charge les pages visibles (256 glyphes au maximum par page).
  Une retouche isolée envoie seulement l’image du glyphe modifié à la carte graphique.
- L’import utilise `ttf-parser` et `ab_glyph_rasterizer`, contour par contour avec budgets
  explicites, dans un worker natif. Changer ses réglages impose de recalculer l’aperçu avant
  Apply. Aucun service réseau n’est utilisé à l’exécution.
- La bibliothèque personnelle réside dans le sous-dossier `fonts` du répertoire de données
  Asciitect. Les ajouts homonymes reçoivent un suffixe ; aucune variante existante n’est écrasée.
- Le format `.asciifont` et les projets gardent leur version et leur encodage existants.
  Les fontes embarquées sont Font8x8 et sa variante verticale 8×16, créditées comme dérivée.
- L’animation et ses exports restent le lot suivant. Ce lot livre le Typographe.

## Revue indépendante

Deux cas importants ont été reproduits : réappliquer une police contenant des glyphes
sans caractère ajoutait des doublons ; copier une variante puis annuler sa création pouvait
faire disparaître le collage ou le faire pointer vers un autre glyphe réutilisant son ID.

Le rapprochement des symboles sans caractère consomme désormais un multiensemble de
bitmaps, conservant leur multiplicité sans duplication à chaque Apply. Pour le presse-papiers,
la correction retient les masques copiés : les glyphes nécessaires à un collage ne rejoignent
le document qu’à sa validation, dans le même groupe d’annulation que les cellules. Échap
abandonne aussi ces ajouts temporaires. Les IDs restent locaux à chaque police.

La revue a exclu explicitement les fonctions refusées par Mickaël, l’animation des lots
suivants et les parcours fichiers Web du lot 5. La validation visuelle native reste séparée.

## Vérification finale — 2026-10-09

- `verify.ps1` : **PASS**, **409 tests**, Clippy avec avertissements interdits,
  formatage et compilation WebAssembly. Journal local :
  `target/atelier-check/verify-typographe-final.log`.
- Exécutable normal reconstruit par `cargo build -p asciitect_app --bin asciitect --locked` :
  `target/debug/asciitect.exe`.
- Interface native et import d’Abel observés. Une action rognée en bas du panneau et un
  aperçu trop petit ont été corrigés ; test avec thème réel à 880 × 560 réussi.
- La dernière ouverture pour inspection visuelle a été interrompue par la touche Échap
  physique de l’utilisateur. Aucun autre contrôle de fenêtre n’a été effectué ensuite :
  la dernière disposition corrigée est vérifiée par tests, pas par une nouvelle capture native.
- Les deux problèmes de revue disposent de tests de régression, y compris caractères
  copiés, annulation groupée des glyphes/cellules, annulation d’aperçu et collage hors canevas.
- Branche existante conservée ; pas de publication ni de changement de format de document.
