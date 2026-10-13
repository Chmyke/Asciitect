# Essai dans le navigateur, plan 2 sur 3 : le calcul pas à pas — plan de réalisation

> **For agentic workers:** REQUIRED SUB-SKILL: Use superpowers:subagent-driven-development (recommended) or superpowers:executing-plans to implement this plan task-by-task. Steps use checkbox (`- [ ]`) syntax for tracking.

**But :** l'export GIF et l'import TTF deviennent des calculs reprenables, un pas à la fois.
Le bureau continue de les mener en coulisses, dans un fil de travail ; le navigateur les fait
avancer entre deux affichages. Les fichiers produits ne changent pas d'un octet, et le
dialogue GIF affiche son avancement.

**Architecture :** dans `asciitect_io`, un contrat `Job` (un pas, son coût, l'avancement) et
deux calculs qui le remplissent, `GifJob` et `FontImportJob` ; `export_gif` et `import_ttf`
deviennent des boucles dessus. Dans `asciitect_app`, un pilote `Runner` avec deux façons de
faire avancer un `Job` : `Pilot::Background` (un fil, bureau seulement) et
`Pilot::InFrame { budget }` (dans la boucle d'affichage, compilé partout, sans horloge). Le
dialogue GIF et le panneau des polices passent par ce pilote ; les tests d'interface du bureau
rejouent la façon de faire du navigateur en forçant `InFrame`.

**Outils :** Rust 1.98, egui/eframe 0.36.2, egui_kittest 0.36.2, crate `gif` (déjà là),
Windows PowerShell 5.1. Aucun paquet nouveau.

**Spec :** `docs/superpowers/specs/2026-10-02-asciitect-design.md`, section « Détail du lot
5 b — essai dans le navigateur », paragraphe **« Calculs longs »** (amendé le 2026-10-13 : le
bureau garde ses fils, l'avancement s'affiche). Le lire avant de commencer une tâche.

**Branche :** `lot5-pas-a-pas`.

## Comment ce plan porte son code

Le code de ce plan a été écrit et essayé en entier par deux sondes jetables avant d'être
découpé. Il n'est pas recopié ici : il est dans six fichiers suivis par git, un par tâche,
`docs/superpowers/plans/2026-10-13-navigateur-pas-a-pas/lot-1.patch` … `lot-6.patch`. Chaque
tâche pose le sien avec `git apply`, lance ses contrôles et en répond.

**Celui qui pose un lot répond de son contenu comme s'il l'avait écrit.** Avant de commiter,
il lit en entier le code posé, et écrit dans son rapport tout ce qu'il ne signerait pas
(erreur, fragilité, commentaire faux, nom trompeur). Il ne retouche pas le code hors de ce que
la tâche demande : la relecture de la tâche décide.

## Contraintes globales

- Aucun paquet nouveau dans `Cargo.lock`, aucun changement des formats `.asciitect`,
  `.asciifont` et des préférences.
- **Mêmes octets qu'aujourd'hui** pour tout GIF exporté et tout `.asciifont` issu d'un import
  TTF. Aucun test existant d'`asciitect_io` n'est modifié, sauf les deux qui portaient sur
  `export_gif_cancellable`, réécrits à la tâche 5.
- **Sur le bureau, le pilotage par défaut reste un fil de travail** (`Pilot::Background`) ;
  dans le navigateur, c'est la boucle d'affichage (`Pilot::InFrame`). Rien de ce qui compile
  pour `wasm32-unknown-unknown` ne dépend de `std::time::Instant` ni d'un fil.
- `FRAME_BUDGET = 650_000` unités de coût par affichage. Le budget est compté, jamais
  chronométré : au moins un pas par affichage, puis d'autres tant qu'il n'est pas dépensé.
- Textes, à la lettre : `Preparing GIF… {faits} / {total}` pendant la préparation (pas faits
  sur pas au total) ; dans le navigateur, `File export is available in the desktop app.` reste,
  bouton d'export grisé, tant que l'enregistrement n'existe pas (plan 3).
- Changer un réglage du GIF ou fermer le dialogue abandonne le calcul au pas suivant. Pour
  l'import TTF, le comportement d'aujourd'hui est gardé : l'import en cours se termine,
  l'aperçu est marqué périmé, un nouvel import part.
- Les `cfg(target_arch = "wasm32")` qui tiennent aux fichiers (sélecteur, disque, bibliothèque
  « Your fonts ») ne sont pas touchés : c'est le plan 3. Le fil de la copie de secours
  (`recovery`) non plus.
- Interface en anglais ; documentation en français ; code et commentaires en anglais.
- Les commits n'ajoutent que des chemins nommés (`git add <fichiers>`), jamais `git add -A` :
  une autre session écrit dans `docs/maquettes/`, qui n'est pas suivi.
- Le banc Edge (`packaging/web-bench/`) n'envoie jamais Ctrl+C, Ctrl+X ni Ctrl+V. Ce plan n'y
  ajoute aucun scénario.
- `cargo` ne se lance jamais depuis Git Bash, et jamais directement depuis l'outil
  PowerShell. Toujours par cette forme, depuis l'outil PowerShell, à la racine du dépôt :

  ```powershell
  cmd /c "powershell -NoProfile -ExecutionPolicy Bypass -Command "". .\scripts\toolchain.ps1; cargo test -p asciitect_io --locked --lib job::"" > %TEMP%\asciitect-test.txt 2>&1"; Get-Content "$env:TEMP\asciitect-test.txt" -Tail 25
  ```

  Seule la partie `cargo …` change d'une étape à l'autre ; les étapes ci-dessous ne donnent
  que cette partie. `verify.ps1` se lance ainsi :

  ```powershell
  cmd /c "powershell -NoProfile -ExecutionPolicy Bypass -File C:\Users\micka\Desktop\Asciitect\verify.ps1 > %TEMP%\asciitect-verify.txt 2>&1"; Get-Content "$env:TEMP\asciitect-verify.txt" -Tail 40
  ```

  `git apply` se lance depuis Git Bash ou PowerShell, à la racine du dépôt.

## Les contrôles communs à chaque tâche

Les tâches 1 à 6 se terminent toutes par ces quatre commandes, dans cet ordre, avant le
commit. Le nombre total de tests attendu est donné dans chaque tâche.

1. `cargo fmt --all -- --check` — attendu : aucune sortie.
2. `cargo clippy --workspace --all-targets --locked -- -D warnings` — attendu : aucun
   avertissement.
3. `cargo clippy --locked --target wasm32-unknown-unknown -p asciitect_app -- -D warnings` —
   attendu : aucun avertissement.
4. `cargo test --workspace --locked` — attendu : aucun échec ; compter les tests réussis en
   additionnant les lignes `test result: ok. N passed` (531 avant ce plan).

## Ce qui a été essayé en écrivant ce plan, et ce qui ne l'a pas été

- **Essayé pour de vrai** (2026-10-13, sondes 3 et 4, dans des copies à part ; notes et sorties
  brutes dans `docs/maquettes/sonde-web/3/` et `docs/maquettes/sonde-web/4/`, non suivis par
  git) :
  - l'arbre final (les six lots posés) passe `verify.ps1` : fmt, clippy natif et `wasm32`,
    **575 tests**, fabrication web, banc Edge ;
  - chaque lot posé sur le précédent passe seul ses quatre contrôles communs et sa commande ;
    totaux relevés : 533, 540, 545, 550, 566, 575 ;
  - les 18 tests du pilotage en coulisses, lancés 3 fois machine libre puis 3 fois tous cœurs
    occupés : 6 passages sur 6 ;
  - les mesures : sur le bureau en coulisses, l'image d'interface la plus longue reste entre
    0,7 et 1,3 ms pendant un gros export ; dans Edge, un dessin de 512 × 512 cases affiche
    « Preparing GIF… 4 / 26 », puis 10, 14, 18, 22, puis l'aperçu, bouton grisé et phrase
    présents.
- **Refait par moi en écrivant ce plan :** les six fichiers `lot-N.patch` ont été régénérés
  avec le script de la sonde ; l'arbre obtenu en les posant dans l'ordre est **identique** à
  l'arbre vérifié (même empreinte d'arbre git). Les commandes `git apply --check` des étapes
  « le test d'abord » (tâches 2, 5, 6) et de la tâche 1 ont été essayées sur cette branche.
- **Pas essayé :** poser un lot dans cet arbre-ci puis commiter (les sondes travaillaient dans
  des copies) ; les messages d'erreur exacts des étapes « le test d'abord » sont ceux relevés
  par la sonde 4 (tâches 2, 5, 6). Pour les tâches 1, 3 et 4, les tests sont dans le fichier du
  code : il n'y a pas d'étape « le test d'abord », et c'est dit.
- **Non couvert par le banc Edge :** atteindre l'onglet GIF du dialogue demande un clic à des
  coordonnées qui dépendent du dessin. Le chemin du navigateur est couvert par les tests
  d'interface du bureau en pilotage `InFrame` ; le plan 3, qui doit de toute façon savoir
  désigner un bouton, ajoutera le scénario.

## Points de relecture

Conditions que la spec ne détaille pas et qui feraient mal à l'usage, de la plus probable à
la moins probable. Chacune a son test dans le lot indiqué ; le relecteur de la tâche vérifie
que ce test existe et qu'il peut échouer.

1. Changer un réglage du GIF puis revenir au réglage d'origine pendant le calcul : le résultat
   affiché est celui du réglage courant, jamais celui d'un calcul abandonné (tâche 5,
   `in_frames_changing_settings_and_returning_to_the_original_cannot_publish_stale_work`).
2. Fermer le dialogue en plein calcul : rien ne continue de tourner et le dessin n'est plus
   retenu, dans les deux pilotages (tâche 4,
   `dropping_the_runner_stops_the_worker_at_its_next_step_and_frees_the_job` ; tâche 5,
   `in_frames_closing_the_dialog_in_the_middle_of_the_work_leaves_nothing_to_finish`).
3. Un fil de travail qui panique : le dialogue reçoit un échec, pas une attente sans fin
   (tâche 4, `a_worker_reports_its_failure_and_a_panic_is_not_mistaken_for_a_result`).
4. Une animation dont les couleurs ne tiennent pas dans un GIF : une erreur s'affiche et
   l'export reste grisé, aussi en pilotage `InFrame` (tâche 5,
   `in_frames_unrepresentable_colors_show_an_error_and_disable_export`).
5. Une police que l'import ne peut pas convertir (réglages hors bornes, fichier qui n'est pas
   une police) : refusée avant le premier pas (tâche 3,
   `a_doomed_import_is_refused_before_the_first_step`).

---

### Task 1: le contrat d'un calcul reprenable

**Files:**
- Create: `crates/asciitect_io/src/job.rs`
- Modify: `crates/asciitect_io/src/lib.rs` (déclaration du module et ré-export)
- Patch: `docs/superpowers/plans/2026-10-13-navigateur-pas-a-pas/lot-1.patch`

**Interfaces:**
- Consumes: rien.
- Produces (ré-exportés par `asciitect_io`) :
  `pub enum Step<T> { Pending { cost: u64 }, Done { cost: u64, output: T } }` ;
  `pub struct Progress { pub done: u32, pub total: u32 }` ;
  `pub trait Job { type Output; type Error; fn step(&mut self) -> Result<Step<Self::Output>, Self::Error>; fn progress(&self) -> Progress; }` ;
  `pub fn advance<J: Job>(job: &mut J, budget: u64) -> Result<Step<J::Output>, J::Error>` —
  au moins un pas, puis d'autres tant que le coût dépensé est inférieur au budget.

- [ ] **Step 1: poser le lot**

```bash
git apply --check docs/superpowers/plans/2026-10-13-navigateur-pas-a-pas/lot-1.patch && git apply docs/superpowers/plans/2026-10-13-navigateur-pas-a-pas/lot-1.patch && git status --short
```

Attendu : `M crates/asciitect_io/src/lib.rs`, `?? crates/asciitect_io/src/job.rs` (plus
`?? docs/maquettes/`). Les tests sont dans `job.rs` : pas d'étape « le test d'abord ».

- [ ] **Step 2: lancer les tests du lot**

`cargo test -p asciitect_io --locked --lib job::`
Attendu : 2 tests réussis
(`a_budget_always_buys_one_step_and_then_stops_once_spent`,
`progress_counts_the_steps_a_call_ran_and_the_call_that_ends_reaches_the_total`).

- [ ] **Step 3: lire le code posé**, puis les quatre contrôles communs. Total attendu : **533**.

- [ ] **Step 4: commit**

```bash
git add crates/asciitect_io/src/job.rs crates/asciitect_io/src/lib.rs
git commit -m "feat(io): a resumable job, one step at a time, with its cost and progress"
```

---

### Task 2: l'export GIF reprenable

**Files:**
- Modify: `crates/asciitect_io/src/gif_export.rs`, `crates/asciitect_io/src/lib.rs`
- Create: `crates/asciitect_io/tests/gif_job.rs`, `crates/asciitect_io/tests/support/mod.rs`
- Patch: `docs/superpowers/plans/2026-10-13-navigateur-pas-a-pas/lot-2.patch`

**Interfaces:**
- Consumes: `Job`, `Step`, `Progress` (tâche 1).
- Produces: `asciitect_io::GifJob`, avec
  `GifJob::new(doc: Arc<Document>, options: GifOptions) -> Result<GifJob, GifError>` et
  `impl Job for GifJob` (`Output = GifExport`, `Error = GifError`) : 2 N + 1 pas pour N images
  (N pas de balayage des couleurs, N pas d'encodage, un pas final), coût en pixels,
  avancement connu dès la création. `export_gif(doc, options)` garde sa signature et boucle
  sur le job. `export_gif_cancellable` garde sa signature jusqu'à la tâche 5.

- [ ] **Step 1: le test d'abord**

```bash
git apply --include='crates/asciitect_io/tests/*' docs/superpowers/plans/2026-10-13-navigateur-pas-a-pas/lot-2.patch
```

`cargo test -p asciitect_io --locked --test gif_job`
Attendu : échec de compilation, `unresolved import asciitect_io::GifJob`.

- [ ] **Step 2: poser le reste du lot**

```bash
git apply --exclude='crates/asciitect_io/tests/*' docs/superpowers/plans/2026-10-13-navigateur-pas-a-pas/lot-2.patch
```

- [ ] **Step 3: lancer les tests du lot**

`cargo test -p asciitect_io --locked --test gif_job --test gif_export --test golden --test gif_windows`
Attendu : aucun échec ; 7 tests dans `gif_job` (dont
`the_files_are_the_ones_the_one_shot_export_used_to_write`, qui fige longueur et empreinte de
sept GIF produits par le code d'avant) ; les tests existants de `gif_export`, `golden` et
`gif_windows` passent **sans avoir été modifiés** (`git diff --stat` ne les montre pas).

- [ ] **Step 4: lire le code posé**, puis les quatre contrôles communs. Total attendu : **540**.

- [ ] **Step 5: commit**

```bash
git add crates/asciitect_io/src/gif_export.rs crates/asciitect_io/src/lib.rs crates/asciitect_io/tests/gif_job.rs crates/asciitect_io/tests/support/mod.rs
git commit -m "feat(io): GIF export as a resumable job, same bytes as before"
```

---

### Task 3: l'import TTF reprenable

**Files:**
- Modify: `crates/asciitect_io/src/import_font.rs`, `crates/asciitect_io/src/lib.rs`
- Patch: `docs/superpowers/plans/2026-10-13-navigateur-pas-a-pas/lot-3.patch`

**Interfaces:**
- Consumes: `Job`, `Step`, `Progress` (tâche 1).
- Produces: `asciitect_io::FontImportJob`, avec
  `FontImportJob::new(bytes: Arc<[u8]>, options: ImportOptions) -> Result<FontImportJob, ImportError>`
  et `impl Job for FontImportJob` (`Output = Font`, `Error = ImportError`) : 68 pas de recherche
  des caractères, puis un pas par paquet de 64 glyphes. `import_ttf(bytes, options)` garde sa
  signature et boucle sur le job. **Le total de l'avancement est une borne basse tant que la
  recherche n'est pas finie** (le nombre de glyphes n'est connu qu'alors) ; il ne diminue
  jamais ; le contrat est écrit dans la documentation de `Job::progress`.

- [ ] **Step 1: poser le lot**

```bash
git apply --check docs/superpowers/plans/2026-10-13-navigateur-pas-a-pas/lot-3.patch && git apply docs/superpowers/plans/2026-10-13-navigateur-pas-a-pas/lot-3.patch
```

Les tests sont dans `import_font.rs` : pas d'étape « le test d'abord ».

- [ ] **Step 2: lancer les tests du lot**

`cargo test -p asciitect_io --locked --lib import_font::`
Attendu : 12 tests réussis, les 7 d'avant inchangés plus 5 :
`the_font_file_is_the_one_the_one_shot_import_used_to_write`,
`the_size_of_a_step_never_changes_the_font_and_the_total_cost_is_a_count`,
`a_finished_or_failed_job_refuses_steps_and_a_dropped_one_leaves_nothing`,
`a_doomed_import_is_refused_before_the_first_step`,
`progress_counts_every_step_and_learns_the_drawing_steps_when_the_lookup_ends`.

- [ ] **Step 3: lire le code posé**, puis les quatre contrôles communs. Total attendu : **545**.

- [ ] **Step 4: commit**

```bash
git add crates/asciitect_io/src/import_font.rs crates/asciitect_io/src/lib.rs
git commit -m "feat(io): TTF import as a resumable job, same font as before"
```

---

### Task 4: le pilote, en coulisses ou dans la boucle d'affichage

**Files:**
- Create: `crates/asciitect_app/src/work.rs`
- Modify: `crates/asciitect_app/src/lib.rs` (`pub mod work;`)
- Patch: `docs/superpowers/plans/2026-10-13-navigateur-pas-a-pas/lot-4.patch`

**Interfaces:**
- Consumes: `Job`, `Step`, `Progress`, `advance` (tâche 1).
- Produces, dans `asciitect_app::work` :
  `pub const FRAME_BUDGET: u64 = 650_000;` ;
  `pub enum Pilot { Background /* cfg(not(target_arch = "wasm32")) */, InFrame { budget: u64 } }`,
  dont `Default` est `Background` sur le bureau et `InFrame { budget: FRAME_BUDGET }` sur le
  web ;
  `pub enum Poll<T, E> { Running, Done(T), Failed(E), Lost }` (`Lost` : le fil a disparu sans
  rendre de résultat) ;
  `pub struct Runner<J: Job>` avec `Runner::start(job: J, pilot: Pilot) -> std::io::Result<Self>`,
  `poll(&mut self, ctx: &egui::Context) -> Poll<J::Output, J::Error>` (ne bloque jamais ;
  demande un nouvel affichage tant qu'il reste du travail) et `progress(&self) -> Progress`.
  Lâcher le `Runner` annule : le fil s'arrête à son pas suivant, le job est libéré.

- [ ] **Step 1: poser le lot**

```bash
git apply --check docs/superpowers/plans/2026-10-13-navigateur-pas-a-pas/lot-4.patch && git apply docs/superpowers/plans/2026-10-13-navigateur-pas-a-pas/lot-4.patch
```

Les tests sont dans `work.rs` : pas d'étape « le test d'abord ».

- [ ] **Step 2: lancer les tests du lot, trois fois de suite**

`cargo test -p asciitect_app --locked --lib work::`
Attendu, à chaque fois : 5 tests réussis
(`a_frame_runs_one_step_then_more_while_the_budget_is_not_spent`,
`an_in_frame_failure_is_reported_once_and_dropping_the_runner_drops_the_job`,
`a_worker_publishes_each_step_and_never_runs_ahead_of_what_it_was_allowed`,
`dropping_the_runner_stops_the_worker_at_its_next_step_and_frees_the_job`,
`a_worker_reports_its_failure_and_a_panic_is_not_mistaken_for_a_result`). Les trois tests du
fil ne dépendent ni d'une durée fixe ni de la vitesse de la machine (le fil attend une
permission à chaque pas ; seule borne : 20 s avant d'abandonner). Un échec sur trois passages
est un défaut à rapporter, pas à relancer.

- [ ] **Step 3: lire le code posé**, puis les quatre contrôles communs. Total attendu : **550**.

- [ ] **Step 4: commit**

```bash
git add crates/asciitect_app/src/work.rs crates/asciitect_app/src/lib.rs
git commit -m "feat(app): a runner that advances a job on a worker thread or between frames"
```

---

### Task 5: le dialogue GIF sur le pilote, avec l'avancement

**Files:**
- Modify: `crates/asciitect_app/src/dialogs/gif_export.rs` (réécrit), `crates/asciitect_app/src/dialogs.rs` (une ligne), `crates/asciitect_app/src/dialogs/gif_preview.rs` (un `cfg` retiré)
- Modify: `crates/asciitect_app/tests/gif_export.rs` (les 4 tests existants inchangés, 10 ajoutés)
- Modify: `crates/asciitect_io/src/gif_export.rs` et `crates/asciitect_io/src/lib.rs` (suppression de `export_gif_cancellable`), `crates/asciitect_io/tests/gif_export.rs` (ses deux tests réécrits sur le job)
- Patch: `docs/superpowers/plans/2026-10-13-navigateur-pas-a-pas/lot-5.patch`

**Interfaces:**
- Consumes: `GifJob` (tâche 2) ; `Runner`, `Pilot`, `Poll`, `FRAME_BUDGET` (tâche 4).
- Produces: `GifExportDialog::set_pilot(&mut self, pilot: Pilot)` (pour les tests : forcer
  `InFrame` sur le bureau) ; le texte `Preparing GIF… {faits} / {total}` (le total est celui
  du job, 2 N + 1, plus un pas pour la première image de l'aperçu) ; plus aucun fil ni `cfg`
  de fil dans le dialogue ; `asciitect_io::export_gif_cancellable` n'existe plus.

- [ ] **Step 1: le test d'abord**

```bash
git apply --include='crates/asciitect_app/tests/gif_export.rs' docs/superpowers/plans/2026-10-13-navigateur-pas-a-pas/lot-5.patch
```

`cargo test -p asciitect_app --locked --test gif_export`
Attendu : échec de compilation, `no method named set_pilot found` (deux fois).

- [ ] **Step 2: poser le reste du lot**

```bash
git apply --exclude='crates/asciitect_app/tests/gif_export.rs' docs/superpowers/plans/2026-10-13-navigateur-pas-a-pas/lot-5.patch
```

- [ ] **Step 3: lancer les tests du lot**

`cargo test -p asciitect_io --locked --test gif_export` — attendu : 10 tests réussis, dont les
deux réécrits (`an_abandoned_export_holds_nothing_and_oversized_images_fail_before_encoding`
et celui qui lâche le job après le début de l'encodage).
`cargo test -p asciitect_app --locked --lib dialogs::gif_export` — attendu : 7 tests réussis
(le test d'avant inchangé, plus 6).
`cargo test -p asciitect_app --locked --test gif_export` — attendu : 14 tests réussis : les 4
d'avant **inchangés** (ils couvrent le pilotage en coulisses) et 10 nouveaux, dont ceux
préfixés `in_frames_` et `a_worker_and_the_frames_prepare_the_same_bytes`.

- [ ] **Step 4: vérifier ce que la suppression laisse**

```bash
grep -rn "export_gif_cancellable\|check_cancel" crates/ ; echo "rc=$?"
```

Attendu : aucune ligne, `rc=1`.

- [ ] **Step 5: lire le code posé**, puis les quatre contrôles communs. Total attendu : **566**.

- [ ] **Step 6: commit**

```bash
git add crates/asciitect_app/src/dialogs/gif_export.rs crates/asciitect_app/src/dialogs.rs crates/asciitect_app/src/dialogs/gif_preview.rs crates/asciitect_app/tests/gif_export.rs crates/asciitect_io/src/gif_export.rs crates/asciitect_io/src/lib.rs crates/asciitect_io/tests/gif_export.rs
git commit -m "feat(app): the GIF dialog prepares through the runner and shows its progress"
```

---

### Task 6: le panneau des polices sur le pilote

**Files:**
- Modify: `crates/asciitect_app/src/fonts.rs`, `crates/asciitect_app/tests/typographer.rs`
- Patch: `docs/superpowers/plans/2026-10-13-navigateur-pas-a-pas/lot-6.patch`

**Interfaces:**
- Consumes: `FontImportJob` (tâche 3) ; `Runner`, `Pilot`, `Poll` (tâche 4).
- Produces: `FontPanel::set_pilot(&mut self, pilot: Pilot)` ;
  `FontPanel::import(&mut self, label: String, bytes: Arc<[u8]>)` — le point d'entrée dont le
  plan 3 se servira pour une police arrivée du navigateur ; plus aucun fil ni `cfg` de fil dans
  le panneau (ceux des fichiers restent). Un réglage changé en cours d'import n'arrête pas
  l'import : il se termine, l'aperçu est marqué périmé, un nouvel import part.

- [ ] **Step 1: le test d'abord**

```bash
git apply --include='crates/asciitect_app/tests/typographer.rs' docs/superpowers/plans/2026-10-13-navigateur-pas-a-pas/lot-6.patch
```

`cargo test -p asciitect_app --locked --test typographer`
Attendu : échec de compilation, `no method named set_pilot` ou `import found for struct FontPanel`.

- [ ] **Step 2: poser le reste du lot**

```bash
git apply --exclude='crates/asciitect_app/tests/typographer.rs' docs/superpowers/plans/2026-10-13-navigateur-pas-a-pas/lot-6.patch
```

- [ ] **Step 3: lancer les tests du lot**

`cargo test -p asciitect_app --locked --lib fonts::` — attendu : 7 tests réussis (les 3 d'avant
inchangés, dont `an_import_finishes_in_the_background_and_changed_settings_need_a_new_preview`,
plus 4).
`cargo test -p asciitect_app --locked --test typographer` — attendu : 11 tests réussis (les 6
d'avant inchangés, plus 5).

- [ ] **Step 4: compter ce qui reste de la cible web dans le code**

```bash
grep -rn "target_arch" crates/asciitect_app/src | wc -l
grep -rn "thread::\|mpsc" crates/asciitect_app/src --include=*.rs | grep -v "^crates/asciitect_app/src/work.rs\|^crates/asciitect_app/src/recovery"
```

Attendu : le premier nombre a baissé par rapport à `main` (le relever, et relever celui de
`main` par `git grep -c target_arch main -- crates/asciitect_app/src`) ; la seconde commande
ne rend rien — plus de fil hors du pilote et de la copie de secours. Tout `cfg` restant dans
`fonts.rs` et `dialogs/` doit tenir aux fichiers ; en lister un qui tiendrait encore à un fil
est un défaut à rapporter.

- [ ] **Step 5: lire le code posé**, puis les quatre contrôles communs. Total attendu : **575**.

- [ ] **Step 6: commit**

```bash
git add crates/asciitect_app/src/fonts.rs crates/asciitect_app/tests/typographer.rs
git commit -m "feat(app): the font panel imports through the runner"
```

---

### Task 7: la vérification du plan et le compte rendu

**Files:**
- Modify: `docs/superpowers/plans/2026-10-13-navigateur-pas-a-pas.md` (section « État », à la fin)

**Interfaces:**
- Consumes: tout ce qui précède.
- Produces: le verdict du plan.

- [ ] **Step 1: l'arbre est celui qui a été vérifié**

```bash
git status --short
git diff --stat main -- crates | tail -1
```

Attendu : seulement `?? docs/maquettes/` ; 15 fichiers changés sous `crates/`.

- [ ] **Step 2: la vérification qui fait autorité**

`verify.ps1`, sans option. Attendu : `Browser bench: passed`, puis `PASS`. Relever le nombre
de tests réussis (575 attendus), la durée, la taille de
`packaging/out/web/asciitect_bg.wasm` (5 812 899 octets avant ce plan).

- [ ] **Step 3: le pilotage en coulisses est stable**

Lancer trois fois de suite :
`cargo test -p asciitect_app --locked --lib work:: ` puis
`cargo test -p asciitect_app --locked --test gif_export --test typographer`.
Attendu : aucun échec sur les trois passages. Relever les résultats.

- [ ] **Step 4: le compte rendu**

Ajouter à la fin de ce fichier une section `## État`, sur le modèle de celle de
`docs/superpowers/plans/2026-10-11-navigateur-socle.md` : date, dernier commit de chaque
tâche, verdict de `verify.ps1` avec ses chiffres, ce que chaque implémenteur a écrit qu'il ne
signerait pas dans le code posé et ce que les relectures en ont fait, arbitrages pris en route
(tableau arbitrage · raison · coût si c'est faux), reports. Y reporter aussi ces points
connus :

- dans le navigateur, un pas de GIF dépasse 200 ms à partir d'environ 110 × 110 cases à
  l'échelle 4 (jusqu'à 842 ms pour le plus gros GIF accepté) : accepté par Mickaël le
  2026-10-13, l'avancement montre que la page travaille ; mesuré sur une seule machine,
  rapide ;
- l'aperçu GIF décode sur le fil d'interface, jusqu'à 8 images par affichage (78 ms par image
  pour le plus gros GIF sur le bureau) : antérieur à ce plan, inchangé ;
- le total de l'avancement de l'import TTF est une borne basse pendant la recherche des
  caractères ; le panneau n'affiche aucun nombre ;
- le banc Edge n'atteint pas l'onglet GIF (plan 3) ;
- `gif_dimensions` n'a plus d'appelant dans l'application ;
- un test existant, `export_saves_the_previewed_animation_bytes_and_exact_size`, dépend de
  l'instant où le dialogue se recentre (le bouton d'export bouge de 47 pixels une image après
  l'apparition du résultat) : antérieur, non corrigé.

Puis la liste **« À regarder à l'œil par Mickaël »**, avec pour chaque geste ce qu'est un bon
résultat : sur le bureau (`cargo run -p asciitect_app --release`, ou le programme installé
après une nouvelle fabrication), exporter en GIF un dessin de plusieurs images — le texte
« Preparing GIF… » compte ses pas, l'interface reste fluide pendant qu'il compte, l'aperçu
apparaît ; changer l'échelle pendant le décompte — il repart ; importer une police TTF et
faire glisser un réglage — l'aperçu suit comme avant.

- [ ] **Step 5: commit**

```bash
git add docs/superpowers/plans/2026-10-13-navigateur-pas-a-pas.md
git commit -m "docs: record the step-by-step work verdict"
```
