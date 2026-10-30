# R3e : grandes lettres, plan d'implémentation

> **For agentic workers:** REQUIRED SUB-SKILL: Use superpowers:subagent-driven-development (recommended) or superpowers:executing-plans to implement this plan task-by-task. Steps use checkbox (`- [ ]`) syntax for tracking.

**Goal:** Deux variantes de l'outil Texte, Big letters (dix-huit polices FIGlet libres) et Big pixels (la police du document agrandie), dont le résultat, montré en direct, devient une sélection flottante à poser.

**Architecture:** Un lecteur `flf2a`/`tlf2a` et un moteur de disposition horizontale purs (crate `asciitect_io` pour la lecture et les fichiers embarqués, rendu pur testable), un agrandisseur pur de glyphes dans `asciitect_core`, puis la session réutilise le collage de texte (`paste_system_text`) pour la sélection flottante. L'application ajoute les variantes de Texte, le panneau à droite et les préférences.

**Tech Stack:** Rust 2024, egui/eframe 0.36, egui_kittest, `verify.ps1`, banc Edge.

**Spec:** `docs/superpowers/specs/2026-10-30-r3e-grandes-lettres-design.md` ; licences : `research_notes/Polices FIGlet/licences.md`. Les lire avant toute tâche.

## Global Constraints

- **Seules les dix-huit polices de la spec** entrent dans le dépôt, prises aux sources nommées par la recherche (figlet 2.2.5 de `github.com/cmatsuoka/figlet`, dossier `fonts/` ; TOIlet : dépôt officiel de toilet, fichiers `.tlf` décompressés). Fichiers **identiques octet pour octet** à la source ; leur empreinte SHA-256 et l'URL notées dans `crates/asciitect_io/assets/CREDITS.md` (ou le fichier de crédits voisin qui convient), avec la notice BSD-3 de figlet et le texte WTFPL.
- **Outil Texte case par case inchangé** ; rien ne bouge (`steady.rs`).
- Pas de changement de format de fichier, pas de nouvelle dépendance.
- **Textes** : `asciitect_text` (domaine `tools` ou un domaine voisin existant) ; noms de polices en donnée (`// text-ok`) ; jamais de tiret long.
- Bureau et web : clippy wasm propre, banc Edge vert ; taille du wasm et marge notées.
- Code et commentaires en anglais, style voisin (`//! ROLE:` / `INVARIANTS:`), LF (les fichiers de polices gardent leurs octets d'origine : régler `.gitattributes` pour qu'ils ne soient pas convertis).
- Cargo : **jamais depuis Git Bash**. Outil PowerShell : `cmd /c "powershell -NoProfile -Command "". C:\Users\micka\Desktop\Asciitect\.claude\worktrees\r3e\scripts\toolchain.ps1; Set-Location C:\Users\micka\Desktop\Asciitect\.claude\worktrees\r3e; cargo …"" > %TEMP%\r3e-out.txt 2>&1"`. Ne pas lancer `verify.ps1`.
- Travailler dans `C:\Users\micka\Desktop\Asciitect\.claude\worktrees\r3e` (branche `r3e-grandes-lettres`).

## Review Focus

1. **Fichier FIGlet mal formé ou tronqué**, hauteur nulle, ligne trop courte, caractère à code invalide : erreur, jamais de panique (Task 1).
2. **Fusion universelle et hardblank** : un hardblank ne fusionne jamais en dehors de la règle 6 ; résultats égaux aux rendus de référence (Task 1).
3. **Texte très long ou à beaucoup de lignes** : coupe à 1024 colonnes et lignes, message de coupe, pas de gel (Task 3).
4. **Police du document sans le caractère des pixels** (`█` absent) : repli `#` ; caractère tapé absent : sauté (Task 2).
5. **Aperçu en direct puis Échap** : le dessin et l'historique reviennent exactement à l'état d'avant (Task 3).

---

### Task 1: Lecteur et moteur FIGlet, polices embarquées, crédits

**Files:**
- Create: `crates/asciitect_io/src/figlet.rs` (lecture `flf2a`/`tlf2a`, polices embarquées par `include_bytes!`) et un module pur de disposition (même crate ou `asciitect_core::figlet_layout`, au choix), `crates/asciitect_io/assets/figlet/*.flf|*.tlf`, tests de référence dans `crates/asciitect_io/tests/figlet.rs` avec leurs attendus dans `crates/asciitect_io/tests/figlet/`
- Modify: crédits (`crates/asciitect_io/assets/CREDITS.md`), `.gitattributes`

**Interfaces:**
- Produces :
  - `pub struct FigFont` ; `pub fn FigFont::parse(bytes: &[u8]) -> Result<FigFont, FigError>` ; `pub enum FigError` (message par une clé `asciitect_text`).
  - `pub fn bundled() -> &'static [BundledFig]` où `BundledFig { name: &'static str, bytes: &'static [u8] }`, dans l'ordre de la liste (standard, big, slant, small, block, banner, puis les autres).
  - `pub fn render(font: &FigFont, text: &str) -> Vec<String>` : lignes du rendu (hardblank devenu espace, lignes de texte empilées, droite à gauche respecté).
- [ ] **Step 1:** Récupérer les dix-huit fichiers aux sources de la recherche, vérifier qu'ils sont identiques à la source (empreinte), les ranger, écrire les crédits.
- [ ] **Step 2: Tests** : en-tête de chaque police livrée lu ; chaque règle de fusion 1 à 6 et la fusion universelle sur des cas écrits à la main ; pleine largeur et ajustement ; « Hello » et « Asciitect » égaux aux attendus pour chaque police livrée (attendus produits par `figlet`/`toilet` si installés, sinon écrits à la main pour standard, slant et une police à fusion universelle, les autres en test de non-régression du premier rendu, noté dans l'État) ; fichiers tronqués et mal formés refusés ; caractère absent sauté ; plusieurs lignes ; crédits : chaque police de `bundled()` a sa ligne et son empreinte égale au fichier.
- [ ] **Step 3: Échec**, **Step 4: Implémenter**, **Step 5: Verts** (`cargo test -p asciitect_io`).
- [ ] **Step 6: Commit** `feat(r3e): FIGlet reader and layout, eighteen free fonts`.

### Task 2: Police du document agrandie

**Files:**
- Create: `crates/asciitect_core/src/big_pixels.rs` (+ `mod`, réexport)
- Test: unitaires dans le module

**Interfaces:**
- Produces : `pub fn big_pixels(font: &Font, geometry: CellGeometry, text: &str, ink: char) -> Vec<String>` : lignes du rendu (case vide = espace), proportions corrigées selon la spec, lettres collées, caractères absents sautés, lignes de texte empilées. Le choix de `ink` (défaut `█`, sinon `#`) se fait dans la session.
- [ ] **Step 1: Tests** : un glyphe de test 3×3 en cases 8×8 (une case par pixel) ; en cases 8×16 (deux lignes de pixels par ligne de case, allumée si l'une l'est) ; pas carré ; deux lettres collées ; caractère absent sauté ; deux lignes.
- [ ] **Step 2: Échec**, **Step 3: Implémenter**, **Step 4: Verts**.
- [ ] **Step 5: Commit** `feat(r3e): big pixels from the document font`.

### Task 3: Session et interface

**Files:**
- Modify: session (variante de Texte sur le modèle de `select_shape` / `rect_shape` : `TextShape { Cells, Big, Pixels }`, réglages FIGlet choisie et caractère des pixels, passés à un nouveau dessin), aperçu en direct par une sélection flottante qu'Échap retire sans trace ; `crates/asciitect_app/src/tools.rs` (variantes de Texte), `shortcuts.rs` (`J` pour Big letters si libre), un module de panneau (sur le modèle du panneau des polices, collé à droite, sans assombrir), `icons.rs`, `preferences.rs`, `asciitect_text`
- Test: `crates/asciitect_core/tests/big_letters.rs`, `crates/asciitect_app/tests/ui/big_letters.rs` (déclaré dans `ui/main.rs`), `steady.rs`, `layout.rs`, `preferences.rs`

- [ ] **Step 1: Tests** : cœur : rendu flottant au point cliqué, mis à jour à chaque frappe, Place puis pose = une étape, Échap = état et historique d'avant ; coupe à 1024 avec message ; couleurs du pinceau, cases vides transparentes. UI : variantes et touches ; panneau, champ, liste des polices avec exemple, caractère des pixels (repli `#`), aperçu en direct sur le dessin, Place, Échap, Cancel ; rien ne bouge ; panneau entier à 880x560 ; préférences relues (police inconnue → standard).
- [ ] **Step 2: Échec**, **Step 3: Implémenter**, **Step 4: Verts** (`cargo test --workspace`, clippy espace de travail et wasm).
- [ ] **Step 5: Commit** `feat(r3e): big letters and big pixels in the Text tool`.

### Task 4: Banc Edge, journal, fin

- [ ] **Step 1:** Banc Edge (style des scénarios boîte et dégradé de `packaging/web-bench/files.mjs`) : `J`, clic, taper « Hi », Place, poser, enregistrer, lire les cases : le rendu FIGlet standard de « Hi ».
- [ ] **Step 2:** `changelog.json` **0.1.10** (`en`, `fr`, détendu, sans tiret long : grandes lettres FIGlet et ta propre police en géant) ; `Cargo.toml`, `cargo update -w`, `node scripts/changelog.mjs write` et `check`.
- [ ] **Step 3: Commit** `release: 0.1.10, big letters`.

## État

2026-10-30 : lot fait sur la branche `r3e-grandes-lettres` (Tasks 1 à 4), relu par un relecteur
indépendant, version 0.1.10.

- **FIGlet** : `asciitect_io::figlet` (`FigFont::parse`, `bundled`, `render`, `FigError` par clés) ;
  dix-huit polices (quinze de figlet 2.2.5, `cmatsuoka/figlet`, BSD-3 ; trois TOIlet de
  `cacalabs/toilet`, WTFPL, non compressées), 307 735 octets, identiques à la source, URL, SHA-256
  et licence dans `crates/asciitect_io/assets/CREDITS.md`, notices dans `assets/library/NOTICES.txt`
  et `packaging/THIRD-PARTY-NOTICES.txt`. La disposition suit `figlet.c` 2.2.5 ligne à ligne
  (vérifié par le relecteur).
- **Rendus de référence** : `figlet` et `toilet` absents de la machine ; standard, slant et mini
  (fusion universelle) recalculés à la main d'après `figlet.c` (`tests/figlet/hand/`), les quinze
  autres en non-régression du premier rendu (`tests/figlet/first/`, `ASCIITECT_BLESS=1`). Un
  contrôle par `pyfiglet` a été refusé (exécution de code venu de l'extérieur) : à faire si Mickaël
  l'autorise.
- **Police agrandie** : `asciitect_core::big_pixels`, groupement sur le côté long de la case
  (rapport arrondi), pas carré compris.
- **Session et interface** : `TextShape { Cells, Big, Pixels }`, touche `J` ; panneau `big_text.rs`
  à droite, aperçu en direct par le collage de texte, Place puis pose, Échap et Cancel sans trace ;
  préférences `text-shape`, `big-font`, `pixel-ink`.
- **Relecture** : un défaut, corrigé (`f1957c1`) : une couleur libre s'affichait dans l'ancienne
  couleur pendant l'aperçu ; la palette d'aperçu (`selection_preview_palette`) la montre sans la
  faire entrer dans la palette.
- **Banc Edge** : « big letters write "Hi" in the FIGlet font Standard » vert.
- `verify.ps1` PASS (2 961 tests, banc Edge compris) ; wasm 9 007 737 octets, marge 3 575 175 sous
  12 Mio.

### À regarder à l'œil

Le panneau des grandes lettres à 880x560 ; quelques polices FIGlet (script, bubble, future) ; Big
pixels sur une police 8×16 ; une couleur libre pendant l'aperçu.
