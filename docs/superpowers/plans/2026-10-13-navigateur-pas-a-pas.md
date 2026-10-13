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
  l'aperçu est marqué périmé, un nouvel import part quand la personne clique « Update preview ».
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
2. Fermer le dialogue en plein calcul : rien ne continue au-delà du pas en cours, et le dessin
   n'est plus retenu une fois ce pas fini, dans les deux pilotages (tâche 4,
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

## État

2026-10-13 : les six tâches de code sont livrées sur la branche `lot5-pas-a-pas`. Dernier commit
de chaque tâche, puis de sa ronde de correction quand elle en a eu une :

| Tâche | Commit | Ronde de correction |
|---|---|---|
| 1, le contrat d'un travail repris pas à pas | `afc52c5` | `6479bc2` |
| 2, l'export GIF en travail repris | `c8adbe9` | aucune |
| 3, l'import TTF en travail repris | `60c8a70` | aucune |
| 4, le pilote (fil de travail ou images d'affichage) | `7ae9a26` | `d920202` |
| 5, le dialogue GIF sur le pilote | `4186434` | `5514beb` |
| 6, le panneau de police sur le pilote | `730bcb3` | `563028b` |

Chaque tâche a été relue par un relecteur indépendant. Les tâches 2 et 3 ont été approuvées du
premier coup ; les tâches 1, 4, 5 et 6 ont eu une ronde de correction. Les deux dernières rondes
(`5514beb` et `563028b`) ont été relues à leur tour par un relecteur en lecture seule : tous les
constats des tâches 5 et 6 sont traités. Une relecture d'ensemble de la branche a suivi (voir
« Relecture d'ensemble » plus bas) ; elle a donné lieu à une dernière vague de corrections,
décrite là (code et tests : `021f0c3`), qui n'est pas dans le tableau ci-dessus.

**Ce qui a été posé.** Le contrat d'un travail repris (`Job`, `Step`, `Progress`, `advance`) et
deux travaux qui l'implémentent (`GifJob`, `FontImportJob`), dans `asciitect_io` ; un pilote
(`Runner`, `Pilot`, `Poll`, `FRAME_BUDGET`) dans `asciitect_app::work` ; le dialogue d'export GIF
et le panneau de police qui passent par lui. Sur le bureau, le travail tourne sur un fil
(`Pilot::Background`) ; dans le navigateur, il avance entre deux images d'affichage
(`Pilot::InFrame`), à `FRAME_BUDGET = 650_000` unités de coût par image, au moins un pas par
image. `export_gif_cancellable` et `check_cancel` n'existent plus (`grep` sur `crates/` : aucune
ligne).

Le chemin du navigateur, c'est-à-dire un calcul qui avance entre deux affichages, est rejoué par
les tests d'interface du bureau en forçant `Pilot::InFrame`. **Aucun test ne l'exécute dans un
navigateur** : dans le navigateur, seuls clippy `wasm32` et le banc Edge (qui démarre la page
sans atteindre l'onglet GIF) passent. Le scénario Edge qui atteint cet onglet vient avec le plan
suivant.

**Vérification.** *Étape 1.* `git status --short` : seulement `?? docs/maquettes/`. `git diff
--stat main -- crates` : **16 fichiers changés** sous `crates/` (3706 insertions, 439
suppressions) ; les rondes de correction n'ont touché que des fichiers déjà dans la liste, et
la dernière vague (voir « Relecture d'ensemble ») y a ajouté `dialogs/text_export.rs`. *Étape 2.*
`verify.ps1` sans option, relancé à la fin de la dernière vague, sur l'arbre qui devint le
commit `021f0c3` : **PASS** observé. La fin de la sortie est `ALL CHECKS PASSED`, `Browser bench:
passed`, puis `PASS`. (Un premier passage, sur `563028b`, avait donné le même verdict ; les
chiffres ci-dessous sont ceux du dernier.)
- **596 tests réussis** (somme des 46 lignes `test result: ok. N passed`), aucun échec, aucun
  test ignoré (0 ignoré partout). Le plan en attendait 575 : les rondes de correction ont
  ajouté 12 tests (1 en tâche 1, 5 en tâche 4, 4 en tâche 5, 2 en tâche 6) et la dernière vague
  9 (4 de `Runner::cancel`, dont un dans les images, 4 du dialogue GIF, 1 des pas à coût nul
  dans `asciitect_io`) ; l'arbre n'est donc plus octet pour octet celui que les sondes avaient
  vérifié, et c'est ce `verify.ps1` qui le couvre.
- `Third-party notices are current: 165 crates` ; `No user profile path in` suivi de
  `asciitect_bg.wasm`, `asciitect.js` et `index.html` ; dossier web fabriqué
  (`Web folder: packaging/out/web (5.7 MiB program)`).
- Banc d'Edge : les 8 scénarios habituels (démarrage, écran à 150 %, sans WebGL 2, JavaScript
  coupé, programme absent, script de liaison absent, arrêt, raccourcis), 43 lignes `PASS`, aucune
  ligne `FAIL` (comptées de nouveau à la fin de la dernière vague : mêmes nombres).
- `packaging/out/web/asciitect_bg.wasm` : **5 975 020 octets** (5 812 899 avant ce plan : +162 121
  octets, +2,8 %), sous la limite de 8 Mio de `packaging/build-web.ps1`.
- Durée : non relevée (`verify.ps1` ne l'affiche pas et je ne l'ai pas chronométrée). Plusieurs
  minutes, banc compris.
- Non lancé : `verify.ps1 -Installer` (ce plan ne touche ni l'installateur ni le paquet).
  Les quatre contrôles communs ont tourné à part à la fin de la dernière vague, avant
  `verify.ps1` : `cargo fmt --all -- --check` sans sortie, clippy natif et `wasm32` sans
  avertissement, `cargo test --workspace --locked` 596 réussis.

*Étape 3, le pilotage en coulisses est stable.* Trois passages de suite de
`cargo test -p asciitect_app --locked --lib work::`, puis de
`cargo test -p asciitect_app --locked --test gif_export --test typographer`, relevés à la fin de
la dernière vague : les trois passages donnent chacun 14 réussis (`work::`, 10 avant la dernière
vague), 14 réussis (`gif_export`, 2,8 à 2,9 s) et 12 réussis (`typographer`, 6,8 à 7,0 s), zéro
échec. Ces tests utilisent de vrais fils de travail avec des bornes de temps (10 s, 20 s, 60 s) ;
ils n'ont pas varié ici. Les tests du dialogue GIF qui tiennent un fil dans son pas
(`dialogs::gif_export::`) ne dépendent pas de la vitesse de la machine : une barrière les
décide, les bornes de temps ne servent qu'à échouer au lieu d'attendre sans fin. Pas essayé : une
machine chargée, ni les tests tous cœurs occupés des sondes.

**Relecture d'ensemble.** Faite le 2026-10-13 sur toute la branche. Verdict : **« prête après
corrections »**, aucun défaut Critique. Un seul constat Important : sur le bureau, plusieurs fils
de préparation GIF pouvaient s'empiler pendant un glissé lent d'un réglage. Chaque pause de plus
d'une image lançait un nouveau fil, et chaque fil annulé finissait encore le pas qu'il avait en
cours (des centaines de millisecondes sur un gros dessin) : le dialogue d'avant la branche, lui,
n'avait jamais plus d'un fil vivant dans un dialogue ouvert. **La borne de deux fils écrite plus haut par la tâche 5, dans
son commentaire, dans ce compte rendu et dans la liste à regarder à l'œil, était fausse.** Corrigé
à sa cause par la dernière vague :

- `Runner::cancel` abandonne un travail sans lâcher l'exécuteur ; un fil annulé répond `Running`
  tant qu'il est dans son pas, puis `Lost`, jamais son résultat (documenté sur `cancel`, `poll`
  et `Lost`) ; sous `InFrame` le travail est lâché aussitôt. Lâcher un exécuteur annule toujours,
  sans attendre. Le fil lâche son travail (et le dessin qu'il tient) avant d'envoyer sa réponse,
  résultat, échec ou fin d'un fil annulé ou paniqué (commit `b1be787`) : pour l'interface,
  « le fil a répondu » veut dire « son travail est libéré » ; sans cela, la réponse pouvait
  arriver quelques instructions avant la libération, et un test, ou un nouveau fil, voir
  l'ancien travail encore vivant.
- Le dialogue GIF garde le calcul annulé à part (`retiring`), l'interroge à chaque image, ne
  démarre aucun autre calcul tant qu'il n'a pas fini, et jette toujours son issue. Quitter la page
  du GIF puis y revenir attend aussi le fil de la page quittée. Fermer le dialogue lâche tout sans
  attendre (comme avant la branche) : rouvrir aussitôt un dialogue, dont la première préparation
  part tout de suite, peut recouvrir pour la durée d'un pas le fil qu'on vient d'abandonner.
- En attendant, le dialogue montre « Preparing GIF… » sans chiffres au lieu de rien (l'étiquette
  disparaissait pendant tout un glissé et le dialogue se recentrait au départ du calcul).
- Les tests de cette correction ont été écrits avant et vus échouer sur l'ancien code (trois
  tests du dialogue : deux fois « 2 workers alive », une fois le texte nu absent) ; le test des
  images (`in_frames_a_cancelled_preparation_is_gone_at_once_and_nothing_waits_for_it`) passait
  déjà : c'est une garde, le calcul annulé sous `InFrame` n'attendant rien. Les tests de
  `Runner::cancel` ne compilaient pas avant la correction (la méthode n'existait pas).

Petites corrections de la même vague : la doc de `Pilot::Background` ne dit plus « quoi que fasse
l'interface » (lâcher ou annuler arrête le fil à son pas suivant) et dit qu'un travail qui panique
donne `Lost` sur un fil et remonte à travers `poll` dans les images ; la doc d'`advance` est
juste pour un budget de 0, avec son test ; le commentaire « (lot 5 brings them to the browser) »
de `text_export.rs` est reformulé comme celui du dialogue GIF ; deux tests de `typographer.rs`
finissaient sur une assertion toujours vraie (le texte « Apply font » est dessiné même bouton
grisé) et vérifient maintenant que le bouton est actif ; les tests de fenêtre du GIF disent
exactement quel texte est à l'écran (le texte nu pendant l'attente, plus d'alternative « nu ou
chiffré » qui ne se produit jamais). Relecture des tâches 5 et 6, une fois leurs rondes faites :
tous les constats sont traités.

**Ce que chaque implémenteur a écrit qu'il ne signerait pas, et ce que les relectures en ont
fait.**

- Tâche 1 : l'intervalle de budget d'`advance` (un pas qui dépense exactement le budget) n'était
  pas testé : un `>` à la place de `>=` laissait deux tests verts, et le test « l'appel qui
  termine atteint le total » ne terminait jamais. Corrigé en ronde 1, avec une preuve que le
  nouveau test mord. La doc ne disait pas que `Done` rapporte le coût de l'appel entier ni qu'un
  pas à coût nul ne dépense pas le budget : ajouté, mais la phrase sur les pas à coût nul était
  fausse pour un budget de 0 : corrigée, avec son test, par la dernière vague.
- Tâche 2 : des branches inatteignables après l'écriture finale, des affirmations de mesure que
  le dépôt ne permet pas de refaire, deux tests plus faibles que leur nom. Approuvée ; tout est
  reporté. L'implémenteur a rejoué les sept valeurs figées contre l'ancien code : ce sont celles
  de l'ancien code, et le relecteur l'a refait.
- Tâche 3 : un travail fini répond `InvalidFont` (« not a valid supported outline font ») au lieu
  de dire qu'il est fini ; pendant la recherche des caractères le total est une borne basse, de
  sorte que le rapport fait/total retombe d'environ 98 % à environ 6 % quand la borne saute.
  Approuvée : l'exception est cohérente avec le contrat et testée, le panneau n'affiche aucun
  nombre ; le message reste reporté (une nouvelle variante est une décision d'énumération
  publique).
- Tâche 4 : après un résultat final, les deux pilotes répondaient différemment à un nouvel appel
  (refus du travail dans les images, `Lost` ou `Running` sur le fil, selon une course), et la doc
  disait le contraire ; un test titré « signalé une seule fois » n'interrogeait qu'une fois ; rien
  ne vérifiait que `poll` demande une nouvelle image. Corrigé en ronde 1 (voir l'arbitrage), avec
  les tests manquants dont les tests de réaffichage ont une preuve qu'ils mordent.
- Tâche 5 : l'implémenteur a écrit « rien que je considère comme un défaut de comportement » ;
  **le relecteur en a trouvé un** : le dialogue ne sérialisait plus les fils, un réglage glissé
  pouvait laisser plusieurs calculs annulés vivants à la fois, chacun finissant un pas lourd, et
  le commentaire de `poll` affirmait l'inverse. Corrigé en ronde 1 (voir l'arbitrage) en bornant
  à deux le nombre de fils : **cette borne était fausse** (voir « Relecture d'ensemble »). Sa liste
  contenait aussi la phrase « (lot 5 brings them to the browser) » et la phrase web qui
  n'apparaissait qu'avec l'aperçu : corrigées dans la même ronde. La constante « une demi-unité
  par pixel » de l'étape d'aperçu, citée sans mesure, reste (reporté).
- Tâche 6 : un test qui ne pouvait pas échouer (si l'on ne lâchait plus la conversion à la
  fermeture du panneau ou au choix d'une police intégrée, rien ne cassait). Corrigé en ronde 1 :
  supprimer chacun des trois `self.job = None` fait maintenant échouer un test, et avec le clic
  sur une police intégrée retiré, la conversion périmée atterrissait bien sur la police
  intégrée. Le reste (état `pending_options` qui survit à un échec, `import` sur un panneau
  fermé) est reporté.

**Arbitrages pris en route.**

| Arbitrage | Raison | Coût si c'est faux |
|---|---|---|
| Les tâches 1 à 4 sont confiées à un seul implémenteur, puis relues une par une sur leur propre intervalle de commits ; de même les tâches 5 et 6 | Même forme (poser un correctif vérifié, lancer les mêmes contrôles, commiter) ; les relectures, première vraie lecture de ce code, restent séparées | Des commits de correction posés par-dessus les tâches suivantes si une relecture trouve quelque chose (arrivé : les rondes des tâches 1 et 4 sont tombées après la tâche 6) |
| Tâche 4 : un exécuteur fini répond pareil sous les deux pilotes (le poll terminal le laisse dans un état fini ; tout poll suivant rend un résultat fixe et documenté, `Lost`, sans rien avancer), plutôt qu'une simple documentation | Les appelants des tâches 5 et 6 ne doivent pas pouvoir montrer « worker lost » sur le bureau et un refus dans le navigateur pour la même erreur | Quelques lignes dans `work.rs` et leurs tests ; repli : le contrat documenté « lâcher l'exécuteur après un poll terminal » |
| Tâche 5 : le travail ne démarre qu'une fois les réglages voulus restés les mêmes pendant une image entière (une image comptée, pas d'horloge), sous les deux pilotages | Un glissé ne lance rien jusqu'à ce qu'il s'arrête : un calcul pour la valeur où il s'arrête, pas un par valeur traversée | Une image (16 ms) avant le début du calcul |
| Tâche 5, corrigé par la relecture d'ensemble : sur le bureau, un même dialogue ouvert ne démarre jamais un calcul tant que le fil annulé n'a pas fini son pas (`Runner::cancel`, puis on l'interroge jusqu'à `Lost`) ; en attendant, le texte « Preparing GIF… » sans chiffres | L'arbitrage d'origine (tolérer un fil annulé encore vivant, « on ne cherche pas la sérialisation stricte ») reposait sur une borne de deux fils qui était fausse : une pause de plus d'une image à chaque valeur d'un glissé lent lançait un fil de plus, chacun finissant un pas lourd. Le dialogue d'avant la branche n'avait jamais plus d'un fil | Au plus un pas lourd (quelques centaines de millisecondes sur un gros dessin) d'attente avant le nouveau décompte ; pour revenir : lâcher l'exécuteur au lieu de l'annuler |
| Tâche 5 : deux mineurs partent dans la même ronde : la phrase « File export is available in the desktop app. » s'affiche dès la première image de l'onglet GIF dans le navigateur ; le commentaire « (lot 5 brings them to the browser) » devient exact | La spec dit que la phrase reste ; aujourd'hui elle n'apparaît qu'avec l'aperçu | Rien |
| Tâche 5 : les premiers réglages que montre le dialogue ou la page GIF démarrent tout de suite ; seuls les réglages qui en remplacent d'autres attendent une image | Différer le premier démarrage faisait échouer `export_saves_the_previewed_animation_bytes_and_exact_size` (il clique « Export » juste après l'aperçu, avant que le dialogue se recentre), et les anciens tests ne doivent pas changer. Un glissé démarre quand même un seul calcul, ce que le relecteur demandait | Rien pour la personne ; pour revenir : mettre `just_changed = true` dans `request`, corriger l'ancien test et quelques nombres d'images |
| Tâche 7, ce compte rendu : il n'a pas de relecture de tâche à lui, il est jugé par la relecture d'ensemble de la branche | Il décrit la branche entière, et seule une lecture de la branche entière peut en vérifier les affirmations | Une affirmation fausse du compte rendu passe jusqu'à la fin de la branche (arrivé : la borne de deux fils, écrite à la tâche 5 puis reprise ici, était fausse ; la relecture d'ensemble l'a trouvée) |

**Notes.**

- Le premier envoi de la tâche 1 a été bloqué à `cargo fmt` par une faute de mise en forme dans
  les fichiers de correctif du contrôleur : une ligne de réexportation coupée à 101 caractères
  (le script de la sonde joint les noms sur une ligne ; la sonde mettait chaque lot en forme, pas
  la régénération du contrôleur). Les correctifs ont été régénérés avec `cargo fmt` après chaque
  lot, donc chaque état intermédiaire est propre ; l'arbre final était resté identique à celui qui
  avait été vérifié.
- Tâche 6, le comportement TTF gardé est exactement celui d'aujourd'hui : quand un réglage change
  pendant un import, l'import se termine, l'aperçu est marqué périmé (« Update the preview to
  apply these settings. », « Apply font » grisé), et le nouvel import part quand la personne
  clique « Update preview », pas de lui-même comme la phrase de la spec le laisse entendre.
- Le `grep` du plan pour les fils (`thread::`, `mpsc`, hors `work.rs` et `recovery`) ne rend pas
  rien comme le plan le disait : il rend six lignes `std::thread::sleep`, toutes dans du code de
  test (`dialogs/gif_export.rs` cinq fois, `fonts.rs` une fois) ; ce sont des attentes bornées
  d'un fil, et aucun test n'affirme la durée d'une attente. Aucun `thread::spawn` ni `mpsc` de production hors du pilote et de `recovery`. Les
  lignes `target_arch` de `crates/asciitect_app/src` (`grep -rn target_arch`) sont passées de 77
  sur `main` à 68 à la fin de la dernière vague (49 sans `work.rs`, qui en porte 19, tous liés
  aux fils ; la tâche 7 avait écrit 67, 50 et 17) ; ceux qui restent tiennent aux fichiers, à la
  bibliothèque « Your fonts » et au disque (plan 3), plus un module de tests.
- Tâche 5 : deux tests existants ont changé leurs numéros d'images attendus à cause de l'image
  d'attente (`a_new_setting_restarts_from_that_setting_and_a_dragged_value_starts_nothing`,
  `in_frames_a_setting_changed_in_the_middle_of_the_work_restarts_from_that_setting`) ; avant et
  après dans `tasks-5-6-report.md`. Les quatre anciens tests de `tests/gif_export.rs` passent
  sans modification ; les deux tests d'`asciitect_io` portant sur `export_gif_cancellable` ont été
  réécrits en tâche 5, comme le plan le prévoit.
- Dernière vague : quatre tests existants ont changé parce que le texte nu existe désormais ou
  parce qu'un calcul attend le fil annulé ; aucun nombre d'images attendu n'a changé (dans les
  images, le calcul annulé est lâché aussitôt et rien n'attend) :
  `in_frames_a_setting_changed_in_the_middle_of_the_work_restarts_from_that_setting` (après le
  changement, le texte nu est à l'écran, alors qu'il n'y avait plus aucun texte) ;
  `a_value_dragged_for_a_worker_starts_nothing_until_it_stops` (le départ du nouveau fil n'est
  plus affirmé à l'image qui suit l'arrêt de la valeur, mais une fois l'ancien fil fini) ;
  `in_frames_the_progress_never_goes_back_and_its_total_is_the_same_all_along` et
  `a_worker_and_the_frames_prepare_the_same_bytes` (l'alternative « texte nu ou chiffres » est
  retirée : le compte est toujours à l'écran, les premiers réglages démarrant tout de suite). Les
  quatre anciens tests de `tests/gif_export.rs` n'ont pas bougé.
- `.gitattributes` a gagné la ligne `*.patch text eol=lf` (les fichiers de correctif gardent
  leurs fins de ligne, sans quoi `git apply` les refuse). Les six fichiers `lot-N.patch` du
  dossier du plan dupliquent désormais du code qui est dans l'arbre : à effacer ou à garder, c'est
  à Mickaël de le dire au moment de fusionner.
- Aucun octet n'a changé : les valeurs figées (sept GIF, quatre polices) viennent de l'ancien
  code, rejouées contre lui par l'implémenteur (tâches 2 et 3) et par le relecteur (tâche 2).

**Reporté, sans urgence.**

- Tâche 2 : une branche de récupération inatteignable après l'écriture finale (« export lost its
  state ») et une branche `cost = 0` morte ; `export_gif` répète la boucle d'`export_gif_cancellable`
  (disparue à la tâche 5) et clone tout le document dans un `Arc` ; assertions lâches dans le test
  de coût (`== 0 || == write`) ; le test « l'allure ne change jamais la progression » ne termine
  jamais un appel en `Pending` ; `GifJob: Send` n'est pas affirmé à la compilation ; le total de
  progression sature à `u32::MAX` sans `debug_assert` ; commentaire de coût mal écrit (« une unité
  vaut 7 à 10 ms par million »).
- Tâche 3 : un `FontImportJob` fini répond `ImportError::InvalidFont`, faux pour un travail qui a
  simplement fini (une nouvelle variante est une décision d'énumération publique) ; la moitié
  « travail lâché » d'un test n'affirme rien (pas de `Arc::strong_count`) ; `import_ttf` copie les
  octets dans un `Arc` avant que `FileTooLarge` puisse se produire ; un commentaire « environ
  8 ns, mesuré » sans source ; la ligne de doc d'`import_ttf` est collée à un paragraphe d'un
  autre sujet.
- Tâche 4 : un lancement de fil raté consomme le travail (dit dans la doc de `start` depuis la
  ronde 1) ; une mesure de `FRAME_BUDGET` non reproductible ; chemins `std::sync`
  écrits en entier dans les tests. Depuis la ronde 1 : les tests « le fil répond `Lost` après son
  résultat » passaient aussi sur l'ancien code (garde de régression, la course est fermée par
  construction, non prouvée par un test) ; les deux tests de réaffichage reposent sur
  `has_requested_repaint` d'egui 0.36.2 et sur un `settle` qui panique après 10 passes ; le
  pilote par défaut du navigateur et l'état `Finished` côté web ne sont gardés que par clippy
  `wasm32`.
- Tâche 5 : les tests de fermeture au niveau de la fenêtre n'affirment que « le dialogue a
  disparu et la fenêtre est au repos » (les tests unitaires avec un `Weak` portent la garantie) ;
  pas de test, au niveau du dialogue, des messages `Lost` et « impossible de démarrer » ; « une
  demi-unité par pixel » pour l'étape d'aperçu est une constante non citée ; un test
  d'`asciitect_io` fixe N = 2 en dur. Après la ronde 1 : le test de fermeture de la fenêtre a une première affirmation
  lâche (`work.is_some() || prepared_bytes().is_some()`), seule la boucle « dessin libéré en 20 s »
  peut échouer ; `dialogs.rs` lit `gif.bytes()` au clic séparément de `can_save()` : les deux lisent `ready`, mais
  rien ne les lie par un type (liste de l'implémenteur, non traité).
- Tâche 6 : `FontPanel::import` sur un panneau fermé lance un exécuteur que personne n'interroge
  et la prochaine ouverture le jette (aucun appelant aujourd'hui ; la doc de `import` le dit
  depuis la ronde 1, le plan 3 devra ouvrir le panneau) ; `pending_options` survit à un lancement
  raté ; la mise en place ouvrir/`set_pilot`/importer est répétée cinq fois dans `typographer.rs` ;
  les tests sur fil dépendent d'échéances d'horloge (10 s, 60 s) ; `Arc::from(bytes)` copie le
  fichier de police une fois sur le fil d'interface ; après la ronde 1, un fil qui n'aurait pas
  été annulé à la fermeture ne s'observe pas depuis un test (seuls le chemin dans les images et
  l'état du panneau le sont) ; `import` ne remet pas `rendered_options` à zéro, de sorte que
  l'indication « Update the preview… » ne s'affiche pas pour une police refusée après une police
  importée avec les mêmes réglages (antérieur, aucun risque : « Apply font » reste grisé sans
  aperçu).
- Ajoutés par la relecture d'ensemble : `gif_dimensions` n'a plus d'appelant dans l'application ;
  le pilote par défaut du navigateur (`InFrame` avec `FRAME_BUDGET`) et la valeur par défaut
  `cfg!` de « ce programme peut-il enregistrer des fichiers » ne sont contrôlés que par clippy
  `wasm32` (aucun test ne peut les lancer). Trois points restants de la relecture de la dernière
  vague : une préparation annulée sur une page quittée garde son résultat terminé en mémoire
  jusqu'à ce que la page soit montrée de nouveau ou que le dialogue soit fermé ; un pas qui ne
  reviendrait jamais laisserait « Preparing GIF… » à l'écran jusqu'à la fermeture du dialogue
  (pas de délai maximal ; les pas sont du calcul pur) ; le test dans les images de la dernière
  vague est une garde contre une régression (il passait déjà sur l'ancien code) et non un test
  vu échouer d'abord, parce que, entre deux images, une valeur au repos lance légitimement une
  préparation. Le panneau des polices garde son comportement : ses
  conversions durent un quart de seconde au plus et partent d'un clic, il n'utilise donc pas
  `Runner::cancel`.

**Points connus, tels quels.**

- dans le navigateur, un pas de GIF dépasse 200 ms à partir d'environ 110 × 110 cases à l'échelle
  4 (jusqu'à 842 ms pour le plus gros GIF accepté) : accepté par Mickaël le 2026-10-13,
  l'avancement montre que la page travaille ; mesuré sur une seule machine, rapide ;
- l'aperçu GIF décode sur le fil d'interface, jusqu'à 8 images par affichage (78 ms par image
  pour le plus gros GIF sur le bureau) : antérieur à ce plan, inchangé ;
- le total de l'avancement de l'import TTF est une borne basse pendant la recherche des
  caractères ; le panneau n'affiche aucun nombre ;
- le banc Edge n'atteint pas l'onglet GIF (plan 3) ; le chemin du navigateur n'est donc exercé
  que par les tests d'interface du bureau en pilotage `InFrame` et par clippy `wasm32` : aucune
  exécution de ce chemin dans un vrai navigateur dans ce plan ;
- un test existant, `export_saves_the_previewed_animation_bytes_and_exact_size`, dépend de
  l'instant où le dialogue se recentre (le bouton d'export bouge de 47 pixels une image après
  l'apparition du résultat) : antérieur, non corrigé ;
- sur le bureau, un même dialogue GIF ouvert n'a jamais plus d'un fil de préparation vivant,
  comme avant la branche : un nouveau réglage annule le fil, et le calcul suivant attend que ce fil ait fini
  son pas en cours (quelques centaines de millisecondes sur un gros dessin) ; pendant l'attente
  le dialogue montre « Preparing GIF… » sans chiffres ;
- les premiers réglages d'un dialogue qui apparaît démarrent sans image d'attente : un glissé
  qui commence dès l'image suivante annule ce premier calcul, et le suivant l'attend (arbitrage
  de la tâche 5) ;
- un fil annulé garde en mémoire son document et son encodeur jusqu'à la fin de son pas en cours ;
  un panic dans un fil ne laisse à l'interface que `Lost`, sans raison (le message va sur stderr).

**À regarder à l'œil par Mickaël.** Ce que la machine ne contrôle pas : la fluidité réelle de
l'interface pendant un calcul, et l'impression d'ensemble d'une vraie fenêtre. Sur le bureau
(`cargo run -p asciitect_app --release` à la racine du dépôt, ou le programme installé après une
nouvelle fabrication) :

1. Exporter en GIF un dessin de plusieurs images. Bon résultat : le texte « Preparing GIF… »
   compte ses pas (« Preparing GIF… 0 / N », puis 1, 2, …), l'interface reste fluide pendant
   qu'il compte (la souris, le déplacement de la fenêtre, un survol de bouton répondent sans
   à-coup), puis l'aperçu apparaît, avec le nombre d'octets, et « Export » devient cliquable.
   Sur le bureau, le dernier chiffre (N / N) peut s'afficher pendant une image avant que
   l'aperçu le remplace ; dans le navigateur le compteur s'arrête à N − 1, puis l'aperçu le
   remplace (le dernier pas est celui qui fabrique l'aperçu).
2. Changer l'échelle pendant le décompte. Bon résultat : le décompte de l'ancien calcul
   disparaît, « Preparing GIF… » reste sans chiffres le temps que l'ancien calcul finisse son pas,
   puis le compteur repart de « 0 / N » ; jamais un aperçu pour l'ancien réglage ; l'aperçu final
   est celui du nouveau réglage.
3. Faire glisser la valeur « Scale » rapidement d'avant en arrière pendant une préparation de
   GIF. Bon résultat : tant que la valeur bouge, le dialogue montre « Preparing GIF… » sans
   chiffres ; le décompte ne commence que lorsque la valeur s'arrête et que la préparation
   précédente a fini son pas (jamais plusieurs préparations en même temps dans ce dialogue, pas un nouveau
   décompte à chaque valeur traversée) ; l'interface reste fluide pendant tout le glissé, et
   l'aperçu final correspond à la valeur où le glissé s'est arrêté.
4. Importer une police TTF et faire glisser un réglage (taille de cellule, par exemple) pendant
   la conversion. Bon résultat : « Converting font… » avec son indicateur d'attente reste à
   l'écran ; l'import en cours se termine ; l'aperçu apparaît marqué comme périmé (« Update the
   preview to apply these settings. », « Apply font » grisé) ; un clic sur « Update preview »
   lance la conversion avec les nouveaux réglages, puis l'aperçu suit, comme avant ce plan.

Le navigateur n'a pas de geste à regarder pour ce plan : le banc n'atteint pas l'onglet GIF, et
l'export de fichier y reste grisé avec la phrase « File export is available in the desktop app. »
tant que le plan 3 n'a pas apporté l'enregistrement.
