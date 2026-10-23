# R3a : placement des outils, plan d'implémentation

> **For agentic workers:** REQUIRED SUB-SKILL: Use superpowers:subagent-driven-development (recommended) or superpowers:executing-plans to implement this plan task-by-task. Steps use checkbox (`- [ ]`) syntax for tracking.

**Goal:** La colonne des outils descend jusqu'à la barre d'état, la timeline commence à sa droite, et à 880x560 les 10 outils sont entiers avec la place de 12 ; la limite du wasm passe à 12 Mio.

**Architecture:** Changement d'ordre des panneaux dans `asciitect_app` (`layout.rs`) ; aucun changement de cœur. Tests de mesure kittest, recalage des tests et du banc Edge qui visent la timeline par coordonnées.

**Tech Stack:** Rust 2024, egui/eframe 0.36, egui_kittest, `verify.ps1`, banc Edge (`packaging/test-web.ps1`).

**Spec:** `docs/superpowers/specs/2026-10-23-r3-outils-design.md`, partie « R3a ». Maquette `docs/maquettes/r3/maquette-r3.png` (en haut à droite).

## Global Constraints

- **Rien ne bouge** hors de la colonne et de la timeline : barre du haut, ligne des réglages (2 rangées à 880x560, 1 à 1280x800), dessin (98 pt de haut à 880x560, plancher de test 95), panneaux de droite gardent positions et tailles.
- Textes : aucun nouveau texte visible attendu ; sinon par `asciitect_text`, jamais de tiret long.
- Bureau et web : clippy wasm propre, banc Edge vert.
- Code et commentaires en anglais, style des voisins, fins de ligne LF.
- Cargo et `verify.ps1` : voir `implementer-rules.md` (PowerShell + `scripts/toolchain.ps1`, jamais depuis Bash).

## Review Focus

1. **Fenêtre minimale avec la timeline agrandie** (poignée tirée au maximum) : la colonne garde ses boutons entiers ou le test le dit ; rien ne chevauche.
2. **Timeline plus étroite** : le glisser-déposer d'images, le clic droit, la sélection de plusieurs images visent toujours la bonne image (tests existants recalés, pas affaiblis).
3. **Version web** : mêmes mesures dans Edge à 1280x800 (banc), clics de la timeline recalés.

---

### Task 1: Colonne pleine hauteur

**Files:**
- Modify: `crates/asciitect_app/src/layout.rs` (ordre des panneaux), éventuellement `crates/asciitect_app/src/tools.rs`.
- Test: `crates/asciitect_app/tests/ui/layout.rs` (nouveau test de mesure), tests de la timeline et `steady.rs` à recaler, `packaging/web-bench/*.mjs`.

- [ ] **Step 1: Test** `every_tool_button_is_whole_beside_the_timeline` : à 880x560, 1024x700 et 1280x800, pour chaque bouton d'outil (nom accessible de `tests/ui/common/mod.rs` `TOOLS`), son rectangle est dans la fenêtre, au-dessus de la barre d'état, et ne coupe pas le rectangle de la timeline (le panneau du bas ou sa poignée) ; et la hauteur libre de la colonne à 880x560 est d'au moins `12 × 32 + 11 × 6` pt. Le lancer : FAIL (Select, Text, Reference sous la timeline).
- [ ] **Step 2:** Poser le panneau des outils avant celui de la timeline. PASS.
- [ ] **Step 3:** Faire passer toute la suite UI : recaler les tests qui visent la timeline par coordonnées (décalage de la largeur de la colonne), sans en affaiblir aucun ; vérifier que les tests de la ligne des réglages et du plancher du dessin passent sans changement de seuil. `cargo test --workspace`, clippy, clippy wasm.
- [ ] **Step 4:** Banc Edge : recaler les coordonnées de la timeline (`CLICKS` ou équivalent), `packaging/test-web.ps1` vert.
- [ ] **Step 5:** Commit `fix(ui): the tools column reaches the status bar, every tool shows at 880x560`.

### Task 2: Limite du wasm et fin du lot

- [ ] **Step 1:** `packaging/build-web.ps1` : limite à 12 Mio (`12MB` en PowerShell = 12 582 912 octets) ; affiche la taille du wasm et la marge. Commit `build(web): the wasm may weigh up to 12 MiB, size and margin printed`.
- [ ] **Step 2:** `verify.ps1` : PASS ; noter le nombre de tests, la taille du wasm et la marge.
- [ ] **Step 3 (contrôleur):** État de ce plan et ligne dans la feuille de route ; commit `docs: R3a done`.

## État

- 2026-10-23 : plan écrit.
- 2026-10-23 : lot R3a fait (`37333ca`, `dbaabd5`), relu sans défaut. `verify.ps1` : PASS, 2 423 tests, banc Edge compris ; wasm 8 182 841 octets, marge 4 400 071 octets sous 12 Mio. Le test `every_tool_button_is_whole_beside_the_timeline` mesure les panneaux d'egui (kittest donne le rectangle entier d'un bouton rogné) ; il échouait avant la correction (Select, Text, Reference sous la timeline) et échouerait pour un 13e outil à 880x560 (environ 36 pt de marge pour le 12e). Aucun test existant recalé ; seules les coordonnées de la timeline du banc ont bougé de 48 pt.
- Reports (mineurs) : la hauteur libre est mesurée jusqu'à la barre d'état sans la marge intérieure du panneau ; le message d'erreur de `build-web.ps1` écrit « 12 MiB » en dur ; un outil hors de la liste `TOOLS` des tests échapperait au contrôle.
- À regarder à l'œil sur le PC : à 880x560, les 10 outils visibles, la timeline qui commence à droite de la colonne ; rien d'autre n'a bougé ; même chose dans Edge.
