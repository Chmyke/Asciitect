# Essai dans le navigateur, plan 3 sur 3 : les fichiers en ligne — plan de réalisation

> **For agentic workers:** REQUIRED SUB-SKILL: Use superpowers:subagent-driven-development (recommended) or superpowers:executing-plans to implement this plan task-by-task. Steps use checkbox (`- [ ]`) syntax for tracking.

**But :** dans le navigateur, Asciitect ouvre, enregistre et exporte des fichiers, importe et
exporte des polices, retient ses préférences et avertit avant de quitter un dessin non
enregistré — et `verify.ps1` le prouve dans Edge sans fenêtre, sans intervention humaine.

**Architecture :** des fonctions sans disque communes aux deux mondes (`exchange.rs`) ; une
petite interface `Browser` (« ce que le navigateur sait faire ») contre laquelle les
enchaînements du navigateur sont écrits en code ordinaire, compilé partout et rejoué sur le
bureau par les tests d'interface avec un faux navigateur ; une couche mince réservée à la
cible web (`web_browser.rs`) qui met en œuvre l'interface, sans aucune règle ; l'attente avant
écriture des préférences dans un type sans disque (`Keeper`) servi par le fichier du bureau
comme par la mémoire du navigateur ; trois commandes de plus à `asciitect-cli`, qui servent de
référence au banc Edge.

**Outils :** Rust 1.98, egui/eframe 0.36.2, egui_kittest 0.36.2, `web-sys` et `js-sys` (déjà
dans `Cargo.lock`), Node 22 ou plus récent, Microsoft Edge, Windows PowerShell 5.1. Aucun
paquet nouveau.

**Spec :** `docs/superpowers/specs/2026-10-02-asciitect-design.md`, section « Détail du lot
5 b — essai dans le navigateur ». La lire en entier avant de commencer une tâche, en
particulier « Ouvrir », « Enregistrer », « Exporter », « Polices », « Avant de quitter »,
« Préférences », « Raccourcis et presse-papiers », « Architecture », « Contraintes et
validation ».

**Branche :** `lot5-fichiers`.

## Comment ce plan porte son code

Comme le plan 2 : le code a été écrit et vérifié en entier par deux sondes jetables, puis
découpé. Il n'est pas recopié ici : il est dans dix fichiers suivis par git, un par tâche,
`docs/superpowers/plans/2026-10-14-navigateur-fichiers/lot-1.patch` … `lot-10.patch`. Le
fichier `lots.md` du même dossier décrit les neuf premiers : fichiers, ce que chacun livre
(signatures publiques), tests, commande, total attendu. Chaque tâche pose son lot par
`git apply`, lance ses contrôles et en répond.

**Celui qui pose un lot répond de son contenu comme s'il l'avait écrit.** Avant de commiter,
il lit en entier le code posé et écrit dans son rapport tout ce qu'il ne signerait pas
(erreur, fragilité, commentaire ou nom faux, test qui ne peut pas échouer, phrase de rôle
manquante). Il ne retouche pas le code hors de ce que la tâche demande : la relecture de la
tâche décide. **Ce code n'a été relu par personne : les relectures par tâche sont son premier
examen.** Au plan 2, elles ont trouvé un recul réel et des tests incapables d'échouer dans du
code qui passait tous ses tests.

## Contraintes globales

- Aucun paquet nouveau dans `Cargo.lock` (une ligne s'y ajoute : `js-sys` dans les dépendances
  directes d'`asciitect_app`). Aucun changement des formats `.asciitect`, `.asciifont` et du
  texte des préférences.
- **Sous Windows, le comportement du bureau ne change pas** : mêmes dialogues, mêmes chemins,
  même écriture par fichier temporaire, mêmes tests.
- Rien de ce qui compile pour `wasm32-unknown-unknown` ne dépend d'un fil ni de
  `std::time::Instant`. **Aucune règle dans la couche web** (`web_browser.rs`) : elle demande
  un fichier, télécharge, lit et écrit la mémoire du navigateur, pose l'avertissement de
  fermeture, et rien d'autre. **Aucun témoin d'essai dans le programme.**
- Textes de l'interface en anglais. Fixés par la spec : la fenêtre s'appelle `Save drawing` ;
  le fichier téléchargé s'appelle `<nom>.asciitect` ; les exports `<nom>.png`, `<nom>.gif`,
  `<nom>.txt`, `<nom>.asciifont`. Tranchés par la sonde, à réviser par Mickaël s'il le veut
  (liste complète avec « pour annuler » dans `docs/maquettes/sonde-web/5/NOTES5.md`) :
  boutons `Download` et `Cancel`, champ `Name` ; refus `Enter a name.` et
  `A name cannot contain any of these: \ / : * ? " < > |` ; fichier trop gros
  `{nom}: Project file exceeds the 64 MiB limit.` ; clé de la mémoire du navigateur
  `asciitect-preferences`.
- Limite de 64 Mio pour tout fichier choisi dans le navigateur, refusé avant lecture.
- Dans le navigateur : « Nouveau » sans raccourci annoncé, pas de « Enregistrer sous », pas de
  liste « Your fonts » ; sur Mac, « Cmd » au lieu de « Ctrl ». La table des raccourcis reste
  unique.
- Interface en anglais ; documentation en français ; code et commentaires en anglais, une
  phrase de rôle par élément public.
- Les commits n'ajoutent que des chemins nommés (`git add <fichiers>`), jamais `git add -A` :
  une autre session écrit dans `docs/maquettes/`, qui n'est pas suivi.
- **Le banc Edge n'envoie jamais Ctrl+C, Ctrl+X ni Ctrl+V** ; il ne lit la page que par ce
  qu'une personne verrait, plus ce qu'un navigateur donne de lui-même (fichiers téléchargés,
  requêtes, dialogues) ; un processus Edge par scénario ; rien ne reste derrière lui.
- **Ne jamais lancer seuls, sans le code de leur lot, les tests des lots 3 à 6** : sur le code
  d'avant, ils appellent le sélecteur du bureau, qui ouvre une vraie fenêtre « Ouvrir » ou
  « Enregistrer » de Windows et bloque (c'est arrivé pendant la sonde). Ces tâches n'ont donc
  pas d'étape « le test d'abord ».
- `cargo` ne se lance jamais depuis Git Bash, et jamais directement depuis l'outil
  PowerShell. Toujours par cette forme, depuis l'outil PowerShell, à la racine du dépôt :

  ```powershell
  cmd /c "powershell -NoProfile -ExecutionPolicy Bypass -Command "". .\scripts\toolchain.ps1; cargo test -p asciitect_app --locked --test web_open"" > %TEMP%\asciitect-test.txt 2>&1"; Get-Content "$env:TEMP\asciitect-test.txt" -Tail 25
  ```

  Seule la partie `cargo …` change d'une étape à l'autre. `verify.ps1` se lance ainsi :

  ```powershell
  cmd /c "powershell -NoProfile -ExecutionPolicy Bypass -File C:\Users\micka\Desktop\Asciitect\verify.ps1 > %TEMP%\asciitect-verify.txt 2>&1"; Get-Content "$env:TEMP\asciitect-verify.txt" -Tail 40
  ```

  `git apply` se lance depuis Git Bash ou PowerShell, à la racine du dépôt.

## Les contrôles communs à chaque tâche

Les tâches 1 à 10 se terminent toutes par ces quatre commandes, dans cet ordre, avant le
commit. Le total de tests attendu est donné dans chaque tâche (596 avant ce plan).

1. `cargo fmt --all -- --check` — attendu : aucune sortie.
2. `cargo clippy --workspace --all-targets --locked -- -D warnings` — attendu : aucun
   avertissement.
3. `cargo clippy --locked --target wasm32-unknown-unknown -p asciitect_app -- -D warnings` —
   attendu : aucun avertissement.
4. `cargo test --workspace --locked` — attendu : aucun échec ; additionner les lignes
   `test result: ok. N passed`.

## Ce qui a été essayé en écrivant ce plan, et ce qui ne l'a pas été

- **Essayé pour de vrai** (2026-10-13 et 14, sondes 5 et 6, dans des copies à part ; notes et
  sorties brutes dans `docs/maquettes/sonde-web/5/` et `docs/maquettes/sonde-web/6/`, non
  suivis par git) :
  - les neuf premiers lots posés passent `verify.ps1` : **665 tests**, fabrication web
    (6 065 970 octets), banc Edge ; avec le dixième : 665 tests, banc de 15 scénarios et
    108 lignes `PASS`, 112 s de banc ;
  - chaque lot posé sur le précédent, dans une copie neuve de `main`, passe seul les quatre
    contrôles communs ; totaux relevés : 607, 615, 623, 634, 639, 650, 659, 659, 665 ;
  - le banc lancé cinq fois de suite : cinq passages verts ;
  - dix-huit casses faites à la main (avertissement de fermeture retiré, téléchargement au
    mauvais nom ou amputé d'un octet, mémoire des préférences sous une autre clé, nom vide
    accepté, export à la mauvaise échelle, limite de 64 Mio ignorée, bouton déplacé…) font
    toutes échouer le banc, avec un échec qui nomme ce qui manque
    (`docs/maquettes/sonde-web/6/mutations/`).
- **Refait par moi en écrivant ce plan :** les dix correctifs posés dans l'ordre sur `main`
  redonnent les deux arbres vérifiés par les sondes (empreintes d'arbre git
  `1c994fb2650575e39935296b19d4652643d9975c` après le lot 9,
  `18d7eaa76ffbb63f0b936ebeb7c671a434b6408d` après le lot 10) ; l'état final passe
  `cargo fmt --check`.
- **Pas essayé :** poser un lot dans cet arbre-ci puis commiter ; `verify.ps1 -Installer` ;
  la mémoire refusée dans un vrai Edge, « Cmd » sur un vrai Mac, « Open .asciifont… » dans
  Edge, le sélecteur annulé, Firefox, Safari.
- **Connu et laissé :** deux casses sur dix-huit, côté tests du bureau, ne sont attrapées par
  aucun test (lire les réglages ne les réécrit pas ; un second fichier arrivé après une seule
  demande est ouvert) : `docs/maquettes/sonde-web/5/mutations.md`. Le banc ne lit pas les
  textes (la page n'est qu'un canevas) : les messages sont couverts par les tests du bureau.

## Points de relecture

Conditions que la spec ne détaille pas et qui feraient mal à l'usage, de la plus probable à
la moins probable. Le relecteur de la tâche indiquée vérifie qu'un test les couvre et qu'il
peut échouer ; s'il n'y en a pas, c'est un défaut à corriger dans la tâche.

1. Enregistrer sous un nom avec des espaces autour, ou un nom déjà terminé par
   `.asciitect` : un seul fichier, bien nommé, sans extension doublée (tâche 4).
2. Ouvrir un fichier qui n'est pas un projet (une image, un texte quelconque, un fichier
   vide) : le dessin en cours ne change pas, il reste marqué comme il l'était, l'erreur nomme
   le fichier (tâche 3).
3. Ouvrir un second fichier pendant que la confirmation « dessin modifié » est affichée, ou
   annuler le sélecteur du navigateur puis en rouvrir un : aucune action fantôme, le fichier
   arrivé est celui de la dernière demande (tâche 3).
4. Une mémoire du navigateur qui contient un texte abîmé ou d'une version future : réglages
   par défaut, sans message, et le texte abîmé est remplacé à la prochaine écriture
   (tâche 2).
5. Quitter la page juste après un enregistrement, ou avec une sélection flottante sans autre
   changement : l'avertissement suit exactement la condition de fermeture du bureau
   (tâche 2 pour le drapeau, tâche 10 dans Edge).

---

### Task 1: les fonctions sans disque et l'attente des préférences

**Files:** voir `docs/superpowers/plans/2026-10-14-navigateur-fichiers/lots.md`, « Lot 1 ».
**Patch:** `docs/superpowers/plans/2026-10-14-navigateur-fichiers/lot-1.patch`

**Interfaces:**
- Consumes: rien.
- Produces: celles que `lots.md` liste pour le lot 1 (`Editor::{from_text, from_bytes,
  project_text, png_bytes, mark_saved_as}`, `file_name_problem`, `file_name`,
  `PreferencesStore`, `FileStore`, `Keeper`). Le cycle `layout` ↔ `preferences` et les valeurs
  d'export en double sont réglés ici.

- [ ] **Step 1: poser le lot**

```bash
git apply --check docs/superpowers/plans/2026-10-14-navigateur-fichiers/lot-1.patch && git apply docs/superpowers/plans/2026-10-14-navigateur-fichiers/lot-1.patch && git status --short
```

- [ ] **Step 2: lancer les tests du lot** — la commande et le nombre attendu sont dans
  `lots.md`, « Lot 1 ».

- [ ] **Step 3: lire le code posé**, puis les quatre contrôles communs. Total attendu : **607**.
  Vérifier en plus que les tests existants de `tests/preferences.rs` et de `tests/files.rs`
  n'ont pas été modifiés (`git diff --stat` ne doit montrer, pour eux, que des ajouts ou
  rien) : le bureau ne change pas.

- [ ] **Step 4: commit** — `git add` des fichiers que `git status --short` montre pour ce lot
  (chemins nommés, hors `docs/maquettes/`), message :
  `refactor(app): project and PNG exchange without a disk, and a keeper for the preferences`

---

### Task 2: l'interface du navigateur et le faux navigateur

**Files:** voir `lots.md`, « Lot 2 ».
**Patch:** `docs/superpowers/plans/2026-10-14-navigateur-fichiers/lot-2.patch`

**Interfaces:**
- Consumes: `Keeper`, `PreferencesStore` (tâche 1).
- Produces: le trait `Browser` (`request_file(kind, limit)`, `take_arrival() ->
  Option<Arrival>`, `download(name, bytes)`, `read_preferences()`, `write_preferences(text) ->
  bool`, `warn_before_leaving(bool)`), `FileKind {Project, Font, OutlineFont}`, `PickedFile
  {name, bytes}`, `Arrival {File, TooLarge, Unreadable}`, `MAX_FILE_BYTES`, `BrowserStore`,
  `App::with_browser(Rc<dyn Browser>)`, et le faux navigateur des tests. Les préférences
  passent par le navigateur ; le drapeau « avertir avant de quitter » suit l'état modifié et
  la sélection flottante.

- [ ] **Step 1: poser le lot** (`git apply --check … lot-2.patch && git apply … lot-2.patch`).
- [ ] **Step 2: lancer les tests du lot** (`lots.md`, « Lot 2 »).
- [ ] **Step 3: lire le code posé**, puis les quatre contrôles communs. Total attendu : **615**.
- [ ] **Step 4: commit** — chemins nommés, message :
  `feat(app): what a browser can do, as an interface the tests can fake`

---

### Task 3: ouvrir

**Files:** voir `lots.md`, « Lot 3 ». **Patch:** `…/lot-3.patch`

**Interfaces:**
- Consumes: `Browser`, `Arrival`, `FileKind`, `App::with_browser` (tâche 2) ; `Editor::from_bytes`
  (tâche 1).
- Produces: `App::open` (navigateur ou sélecteur du bureau), `App::receive` (chaque image),
  les messages d'ouverture en ligne.

- [ ] **Step 1: poser le lot** — pas d'étape « le test d'abord » (voir les contraintes : ces
  tests, sans leur code, ouvrent une vraie fenêtre de Windows).
- [ ] **Step 2: lancer les tests du lot** : `cargo test -p asciitect_app --locked --test web_open`
  — attendu : 8 tests réussis.
- [ ] **Step 3: lire le code posé**, puis les quatre contrôles communs. Total attendu : **623**.
- [ ] **Step 4: commit** — message : `feat(app): open a drawing the browser hands over`

---

### Task 4: enregistrer, la fenêtre « Save drawing »

**Files:** voir `lots.md`, « Lot 4 ». **Patch:** `…/lot-4.patch`

**Interfaces:**
- Consumes: `Browser::download` (tâche 2) ; `Editor::project_text`, `mark_saved_as`,
  `file_name_problem`, `file_name` (tâche 1).
- Produces: `Dialog::SaveDrawing`, `Answer::Download`, l'enregistrement en ligne (la fenêtre à
  chaque enregistrement, « enregistrer puis continuer », `Action::SaveAs` ouvrant la même
  fenêtre).

- [ ] **Step 1: poser le lot** — pas d'étape « le test d'abord ».
- [ ] **Step 2: lancer les tests du lot** (`lots.md`, « Lot 4 »).
- [ ] **Step 3: lire le code posé**, puis les quatre contrôles communs. Total attendu : **634**.
- [ ] **Step 4: commit** — message : `feat(app): save a drawing as a named download`

---

### Task 5: exporter PNG, GIF et texte

**Files:** voir `lots.md`, « Lot 5 ». **Patch:** `…/lot-5.patch`

**Interfaces:**
- Consumes: `Browser::download` (tâche 2) ; `Editor::png_bytes` (tâche 1).
- Produces: les trois exports par téléchargement au nom du dessin ; le dialogue d'export sait
  s'il peut enregistrer (`saves_files` posé par la fenêtre, plus de `cfg!`) ; la phrase
  « File export is available in the desktop app. » ne s'affiche plus quand un navigateur est
  branché.

- [ ] **Step 1: poser le lot** — pas d'étape « le test d'abord ».
- [ ] **Step 2: lancer les tests du lot** (`lots.md`, « Lot 5 »).
- [ ] **Step 3: lire le code posé**, puis les quatre contrôles communs. Total attendu : **639**.
- [ ] **Step 4: commit** — message : `feat(app): export PNG, GIF and text as downloads`

---

### Task 6: les polices par fichier

**Files:** voir `lots.md`, « Lot 6 ». **Patch:** `…/lot-6.patch`

**Interfaces:**
- Consumes: `Browser` (tâche 2) ; `FontPanel::import(label, bytes)` (plan 2).
- Produces: `FontPanel::set_browser` ; « Open .asciifont… », « Import TTF / OTF… » et
  « Export .asciifont… » par le navigateur ; ni champ « Name » ni « Add to library » en ligne.

- [ ] **Step 1: poser le lot** — pas d'étape « le test d'abord ».
- [ ] **Step 2: lancer les tests du lot** (`lots.md`, « Lot 6 »).
- [ ] **Step 3: lire le code posé**, puis les quatre contrôles communs. Total attendu : **650**.
- [ ] **Step 4: commit** — message : `feat(app): fonts come and go as files in the browser`

---

### Task 7: les raccourcis annoncés et la barre

**Files:** voir `lots.md`, « Lot 7 ». **Patch:** `…/lot-7.patch`

**Interfaces:**
- Consumes: `App::with_browser` (tâche 2).
- Produces: `Keyboard {browser, mac}` ; dans le navigateur, « Nouveau » sans raccourci annoncé
  et pas de « Enregistrer sous » (ni infobulle ni aide), Ctrl+N et Ctrl+Maj+S laissés au
  navigateur par `belongs_to_page` ; « Cmd » sur Mac ; les quatre boutons de fichier dans la
  barre. Un test existant change de sens et c'est voulu :
  `the_page_keeps_its_shortcuts_from_the_browser` affirmait que la page prenait Ctrl+Maj+S, il
  affirme que le navigateur le garde, comme Ctrl+N.

- [ ] **Step 1: le test d'abord** — poser les seuls fichiers de tests du lot par la commande
  `git apply --include=…` que `lots.md` donne pour le lot 7, lancer sa commande de tests.
  Attendu (observé par la sonde) : 4 échecs sur 5.
- [ ] **Step 2: poser le reste du lot** (la même commande avec `--exclude=…`).
- [ ] **Step 3: lancer les tests du lot** (`lots.md`, « Lot 7 »).
- [ ] **Step 4: lire le code posé**, puis les quatre contrôles communs. Total attendu : **659**.
- [ ] **Step 5: commit** — message :
  `feat(app): the browser announces only the shortcuts it lets through, and Cmd on a Mac`

---

### Task 8: la couche web et son branchement

**Files:** voir `lots.md`, « Lot 8 ». **Patch:** `…/lot-8.patch`

**Interfaces:**
- Consumes: le trait `Browser` (tâche 2) et tout ce qui précède.
- Produces: `WebBrowser::new(ctx)` (cible web seulement), branché par le point d'entrée web de
  `main.rs` ; `js-sys` et des features de `web-sys` dans les dépendances de la cible web ;
  une étape du banc existant adaptée (le rechargement après un trait rencontre maintenant la
  confirmation du navigateur, que le banc attend et accepte).

- [ ] **Step 1: poser le lot.** Les tests du bureau ne changent pas de nombre : cette couche
  ne tourne que dans un navigateur.
- [ ] **Step 2: `Cargo.lock`** — `git diff --stat main -- Cargo.lock` : une seule ligne
  ajoutée (`js-sys` dans la liste de dépendances d'`asciitect_app`), aucun paquet nouveau.
  Tout autre changement est une erreur : s'arrêter.
- [ ] **Step 3: lire le code posé** — en entier, et avec une question en tête pour chaque
  fonction de `web_browser.rs` : y a-t-il ici une décision qui devrait être dans le code
  commun, donc testée sur le bureau ? Puis les quatre contrôles communs. Total attendu : **659**.
- [ ] **Step 4: fabriquer et passer le banc**

```powershell
cmd /c "powershell -NoProfile -ExecutionPolicy Bypass -File packaging\build-web.ps1 > %TEMP%\asciitect-web.txt 2>&1"; Get-Content "$env:TEMP\asciitect-web.txt" -Tail 8
cmd /c "powershell -NoProfile -ExecutionPolicy Bypass -File packaging\test-web.ps1 > %TEMP%\asciitect-bench.txt 2>&1"; Get-Content "$env:TEMP\asciitect-bench.txt" -Tail 12
```

  Attendu : `Web folder: packaging/out/web (…)`, puis `ALL CHECKS PASSED` et
  `Browser bench: passed` (les huit scénarios du plan 1).
- [ ] **Step 5: commit** — message : `feat(web): the page opens, saves, remembers and warns for real`

---

### Task 9: les commandes de référence d'`asciitect-cli`

**Files:** voir `lots.md`, « Lot 9 ». **Patch:** `…/lot-9.patch`

**Interfaces:**
- Consumes: `asciitect_io::{export_gif, export_text, import_ttf}` (existants).
- Produces: `asciitect-cli export-gif <projet> <sortie> [--scale N] [--loop on|off]`,
  `export-text <projet> <sortie> [--frame N]`, `import-font <ttf> <sortie> [--cell-w N]
  [--cell-h N] [--size N] [--threshold N]`, chacune par les fonctions de l'application.

- [ ] **Step 1: le test d'abord** — `git apply --include=…` du lot 9 (`lots.md`), lancer sa
  commande de tests. Attendu (observé) : les 6 nouveaux tests échouent.
- [ ] **Step 2: poser le reste du lot.**
- [ ] **Step 3: lancer les tests du lot** (`lots.md`, « Lot 9 »).
- [ ] **Step 4: lire le code posé**, puis les quatre contrôles communs. Total attendu : **665**.
- [ ] **Step 5: commit** — message : `feat(cli): export a GIF, export text, import a font`

---

### Task 10: le banc Edge des fichiers

**Files:**
- Create: `packaging/web-bench/files.mjs`, `packaging/web-bench/animation.asciitect`
- Modify: `packaging/web-bench/bench.mjs`, `packaging/web-bench/cdp.mjs`, `packaging/test-web.ps1`
  (et ce que `git status --short` montre d'autre après la pose)
- Patch: `docs/superpowers/plans/2026-10-14-navigateur-fichiers/lot-10.patch`

**Interfaces:**
- Consumes: le dossier web fabriqué (tâche 8), `target/debug/asciitect-cli.exe` et ses
  commandes (tâche 9).
- Produces: sept scénarios de plus (le banc passe de 8 à 15 scénarios, 108 lignes `PASS`) :
  étoile, confirmation de fermeture, enregistrement nommé ; fenêtre de nom (nom vide ou
  interdit, Échap, bouton) ; ouvrir puis réenregistrer à l'octet près, export PNG et texte
  identiques au CLI ; export GIF identique au CLI ; polices (mêmes caractères et mêmes pixels
  que `import-font`) ; fichier trop gros refusé ; préférence retrouvée après rechargement.
  Les boutons sans raccourci sont désignés par le focus clavier d'egui (Tab, Maj+Tab, Espace),
  leurs places rassemblées dans un tableau `WINDOWS` ; un seul clic à des coordonnées
  (« Fonts… », tableau `CLICKS`), contrôlé par son effet.

- [ ] **Step 1: poser le lot**, puis vérifier que les fichiers `.mjs` sont en ASCII pur :

```bash
git apply --check docs/superpowers/plans/2026-10-14-navigateur-fichiers/lot-10.patch && git apply docs/superpowers/plans/2026-10-14-navigateur-fichiers/lot-10.patch && grep -nP '[^\x00-\x7F]' packaging/web-bench/*.mjs ; echo "rc=$?"
```

  Attendu : aucune ligne, `rc=1`.

- [ ] **Step 2: donner de la marge au garde-fou du banc.** Le banc dure maintenant environ
  112 s ; son garde-fou est à 4 minutes : une machine deux fois plus lente le toucherait.
  Dans `packaging/web-bench/bench.mjs`, sur la ligne du `setTimeout` de garde, remplacer
  `240000` par `480000` et, dans son message, `4 minutes` par `8 minutes`. Rien d'autre.

- [ ] **Step 3: lire le code posé** — en particulier : chaque contrôle peut-il échouer pour
  le défaut qu'il nomme ; un clic ou une touche est-il toujours suivi du contrôle de son
  effet ; aucune touche de presse-papiers n'est-elle envoyée ; les fichiers téléchargés
  vont-ils dans un dossier propre au scénario, supprimé à la fin.

- [ ] **Step 4: fabriquer et passer le banc trois fois de suite** (commandes de la tâche 8,
  étape 4 ; `asciitect-cli` doit avoir été compilé par `cargo test --workspace --locked`,
  sinon `test-web.ps1` s'arrête en donnant la commande à lancer).
  Attendu, à chaque passage : 15 titres `## …`, 108 lignes `PASS`, aucune `FAIL`,
  `ALL CHECKS PASSED`. Relever la durée. Aucun Edge du banc ni dossier `asciitect-bench-*` ne
  reste dans `%TEMP%`.

- [ ] **Step 5: les quatre contrôles communs.** Total attendu : **665**.

- [ ] **Step 6: commit** — chemins nommés, message :
  `test(web): the bench opens, saves, exports and leaves in a real Edge`

---

### Task 11: les preuves, la vérification du plan et le compte rendu

**Files:**
- Modify: `docs/superpowers/plans/2026-10-14-navigateur-fichiers.md` (section « État », à la fin)

**Interfaces:**
- Consumes: tout ce qui précède.
- Produces: le verdict du plan et du morceau 5 b.

Les preuves modifient un fichier, constatent, puis annulent **sans commit**
(`git checkout -- <fichier>`, puis vérifier que cargo recompile bien : un fichier restauré
avec une vieille date n'est pas recompilé — le toucher au besoin). Avant de commencer :
`git status --short` ne montre que `?? docs/maquettes/`.

- [ ] **Step 1: un avertissement de fermeture retiré fait échouer le banc** (la preuve que la
  spec demande). Dans `crates/asciitect_app/src/web_browser.rs`, rendre sans effet la pose de
  l'avertissement (par exemple ne plus appeler `prevent_default` dans l'écouteur
  `beforeunload`). Fabriquer, lancer le banc. Attendu : `The browser bench failed.`, avec au
  moins une ligne `FAIL` qui nomme la confirmation de fermeture. Copier ces lignes. Annuler.

- [ ] **Step 2: un téléchargement faux fait échouer le banc.** Dans la même couche, tronquer
  d'un octet ce qui est téléchargé. Fabriquer, lancer le banc. Attendu : des `FAIL` sur les
  comparaisons à l'octet près. Copier, annuler, refabriquer, repasser le banc : vert.

- [ ] **Step 3: la vérification qui fait autorité.** `verify.ps1`, sans option. Attendu :
  `Browser bench: passed`, puis `PASS`. Relever le nombre de tests (665 attendus, plus ceux
  que les rondes de correction auront ajoutés), le nombre de scénarios et de lignes `PASS` du
  banc, la taille de `packaging/out/web/asciitect_bg.wasm`.
  Puis, si Asciitect n'est pas installé sur la machine (ni
  `%LOCALAPPDATA%\Programs\Asciitect` ni la clé `HKCU:\Software\Classes\.asciitect`) :
  `verify.ps1 -Installer` — le programme de bureau a changé depuis le dernier passage
  (plans 2 et 3) ; attendu : `PASS`. S'il est installé, ne pas le lancer et le dire.

- [ ] **Step 4: le compte rendu.** Ajouter à la fin de ce fichier une section `## État`, sur
  le modèle de celle de `docs/superpowers/plans/2026-10-13-navigateur-pas-a-pas.md` : date,
  dernier commit de chaque tâche, verdicts et chiffres, ce que les implémenteurs ont écrit
  qu'ils ne signeraient pas et ce que les relectures en ont fait, arbitrages (tableau
  arbitrage · raison · coût si c'est faux), reports. Y porter ces points connus :
  - le banc ne lit aucun texte de la page (messages de refus, raisons de la fenêtre de nom,
    avancement du GIF) : ils sont couverts par les tests du bureau avec le faux navigateur ;
  - le bouton « Fonts… » est désigné par un clic à des coordonnées, dans une fenêtre de
    1280 × 800 ; une mise en page qui bouge donne un échec qui le nomme ;
  - la police exportée après « Apply font » a les mêmes caractères et les mêmes pixels que
    celle du CLI, pas les mêmes identifiants ;
  - Firefox, Safari et macOS ne sont pas essayés ; la mémoire refusée et « Cmd » ne sont
    vérifiés que par les tests du bureau ;
  - une page ne sait pas si le navigateur a vraiment écrit le fichier téléchargé (limite
    assumée de la spec) ; chaque enregistrement dépose un nouveau fichier ;
  - `verify.ps1` dure plus longtemps (le banc est passé d'environ 26 s à environ 112 s).

  Puis la liste **« À regarder à l'œil par Mickaël »**, avec pour chaque geste ce qu'est un
  bon résultat : servir le dossier (`python -m http.server 8765 --bind 127.0.0.1 --directory
  packaging\out\web`, arrêt par Ctrl+C), ouvrir `http://127.0.0.1:8765/` dans Edge ou Chrome
  (et Firefox s'il l'a) ; dessiner, Ctrl+S, donner un nom, Entrée — un fichier arrive dans
  Téléchargements, l'étoile du titre disparaît ; fermer l'onglet avec un dessin modifié — le
  navigateur demande confirmation ; avec un dessin enregistré — rien ; Ctrl+O sur le fichier
  téléchargé — le dessin revient ; exporter en PNG, en GIF (le décompte s'affiche), en texte ;
  « Fonts… », importer une TTF, « Apply font » ; changer la grille, recharger la page — elle
  est retenue ; un copier-coller avec un autre logiciel ; sur le bureau : vérifier que rien
  n'a changé (ouvrir, enregistrer, exporter par les dialogues de Windows).

- [ ] **Step 5: commit**

```bash
git add docs/superpowers/plans/2026-10-14-navigateur-fichiers.md
git commit -m "docs: record the online files verdict"
```

## État

2026-10-14 : les dix tâches de code sont livrées sur la branche `lot5-fichiers` (base de fusion
avec `main` : `d149fff`, commit du plan : `b0cfca3`). Dernier commit de chaque tâche, puis de
ses rondes de correction quand elle en a eu :

| Tâche | Commit | Rondes de correction |
|---|---|---|
| 1, les fonctions sans disque et l'attente des préférences | `24c4724` | aucune |
| 2, l'interface du navigateur et le faux navigateur | `9f5cc45` | `f98c2ca` |
| 3, ouvrir | `edc8c1f` | `e31dfc3`, `c88c1d0` |
| 4, enregistrer, la fenêtre « Save drawing » | `bcaa212` | `0f664e5`, `2317419` |
| 5, exporter PNG, GIF et texte | `5edb1bb` | `7a02aec` |
| 6, les polices par fichier | `97ca04a` | `fcbe10e` |
| 7, les raccourcis annoncés et la barre | `de2f604` | `c462514` |
| 8, la couche web et son branchement | `b5a8756` | `4169a60` |
| 9, les commandes de référence du CLI | `aab5464` | `57681ef` |
| 10, le banc Edge des fichiers | `59feb27` | `611a082`, `9b94e8b` |

Un onzième commit n'appartient à aucune tâche : `6155633`, un commit de spec posé par le
contrôleur (une police vectorielle est refusée à 16 Mio dans le navigateur aussi, voir
l'arbitrage de la tâche 6).

Chaque tâche a été relue par un relecteur indépendant, sur son propre intervalle de commits. La
tâche 1 a été approuvée du premier coup ; la tâche 9 aussi, avec un constat Important traité en
ronde 1 ; les tâches 2, 3, 4, 5, 6, 7, 8 et 10 ont eu « à corriger ». Les rondes ont été relues à
leur tour : celles des tâches 2 à 4, la première, avec 7 constats sur 9 traités, puis la
seconde, dont les défauts ont disparu (le relecteur a tracé chaque cas à la main) ; celle des
tâches 5 à 7, tous les constats traités et aucun nouveau Critique ni Important ; celle des
tâches 8 à 10, tous traités sauf un, 11(a), que le relecteur jugeait non prouvé (le scénario de
la grosse TTF prouvait la valeur de la limite, pas que la page refuse avant de lire), traité par
la ronde 2 de la tâche 10 (`9b94e8b`). Le verdict de la relecture de `9b94e8b` : « constat traité,
aucun nouveau Critique ni Important » ; il reste un point mineur, le compteur de lectures du banc
filtre par nom de fichier (reporté). Ce compte rendu n'a pas de relecture de tâche à lui : il est
jugé par la relecture d'ensemble de la branche, rapportée plus bas (« Relecture d'ensemble »).

**Ce qui a été posé.** Sur le bureau, rien ne change de comportement (seul l'outil de
développement `asciitect-cli render` écrit maintenant son fichier de façon atomique, par
fichier temporaire puis renommage, comme l'application : ce n'est pas le programme de bureau) ;
le code commun gagne de
quoi faire sans disque (`exchange.rs` : lire et écrire un projet, un PNG, un GIF, un texte, une
police en mémoire ; `Keeper` pour l'attente d'une seconde des préférences ; `PreferencesStore`).
Une interface `Browser` (`browser.rs`) dit ce qu'un navigateur sait faire (demander un fichier,
télécharger, lire et écrire la mémoire du navigateur, poser l'avertissement de fermeture) et un
faux navigateur la tient dans les tests ; on y trouve aussi les règles qui ne doivent pas vivre
dans la page (`FileKind::limit()`, `exceeds`, `Requests` et `Ticket`, les textes de refus). Dans
l'application : ouvrir un fichier que le navigateur remet (`online.rs`), enregistrer par une
fenêtre « Save drawing » qui télécharge `<nom>.asciitect`, exporter PNG, GIF et texte comme
téléchargements, importer et exporter une police par fichier, des raccourcis annoncés d'après
une seule table (`Keyboard`) avec « Cmd » sur Mac et sans « Nouveau » ni « Enregistrer sous »
dans la page. La couche web (`web_browser.rs`) relaie sans règle : un champ de fichier caché par
demande, un Blob et un lien cliqué, `localStorage`, un écouteur `beforeunload`. Le CLI gagne
`export-gif`, `export-text` et `import-font`, qui servent de référence au banc ; `GifOptions` et
`ImportOptions` ont un `Default` commun au dialogue, au panneau, au CLI et aux tests. Le banc
Edge passe de 8 à 20 scénarios (`packaging/web-bench/files.mjs`, `animation.asciitect`).

**Vérification.** *Étapes 1 et 2, les preuves que le banc mord* (chaque fois : fichier modifié,
dossier web refabriqué par `build-web.ps1`, banc lancé, fichier annulé par `git checkout --`,
puis daté de nouveau pour que cargo le recompile ; `git status --short` n'a jamais montré que
`?? docs/maquettes/` avant et après, et aucun commit n'a été fait).

- *Avertissement de fermeture retiré.* **Premier essai, celui que le plan propose** : l'appel à
  `event.prevent_default()` retiré de l'écouteur `beforeunload`. **Le banc est resté vert** :
  20 scénarios, 150 lignes `PASS`, aucune `FAIL`, `Browser bench: passed`. L'écouteur pose aussi
  `set_return_value("Asciitect has unsaved changes.")`, et Edge a montré sa confirmation avec
  cette seule ligne (cause non vérifiée dans la documentation ; très probablement le navigateur
  traite une valeur de retour non vide comme une annulation). Ce n'est donc pas une faiblesse du
  banc : la modification ne rendait pas l'avertissement sans effet. **Second essai** : le corps
  de l'écouteur vidé (ni `prevent_default`, ni `set_return_value`) : **`9 CHECK(S) FAILED`,
  `The browser bench failed.`**, avec ces lignes, parmi 140 `PASS` :
  - `FAIL reloading a drawing with a star shows the confirmation of the browser  none`
  - `FAIL leaving a page with a star shows the confirmation of the browser  []`
  - `FAIL answering "stay" keeps the page and its star  about:blank`
  - `FAIL with the selection floating, leaving shows the confirmation of the browser  {"asked":[],"left":true}`
  - `FAIL answering "stay" keeps the page  about:blank`
  - et quatre échecs en cascade, parce que la page avait été quittée (`Ctrl+S opens the name
    window`, `Enter downloads castle.asciitect, typed over the selected name`, `the title is the
    new name without a star`, `putting the selection down on empty cells left the drawing as
    saved`).
- *Téléchargement tronqué d'un octet* (`start_download` ne donne au Blob que
  `bytes[..len - 1]`) : **`6 CHECK(S) FAILED`, `The browser bench failed.`**, 144 `PASS`, avec
  des `FAIL` à l'octet près :
  - `sample saved again is the same file, byte for byte  27914 bytes against 27915`
  - `the PNG is identical to asciitect-cli render --frame 0 --scale 4  20170 bytes against 20171`
  - `the text is identical to asciitect-cli export-text --frame 0  2127 bytes against 2128`
  - `animation saved again is the same file, byte for byte  15442 bytes against 15443`
  - `the GIF is identical to asciitect-cli export-gif --scale 4 --loop on  1325 bytes against 1326`
  - `the font has the characters and pixels of asciitect-cli import-font at the same settings
    (so Apply font applied it)  4218 lines against 4219`

*Étape 3, la vérification qui fait autorité.* `verify.ps1` sans option, sur le commit `9b94e8b`
(arbre propre, fichier annulé et daté de nouveau, dossier web refabriqué par ce passage même) :
**`ALL CHECKS PASSED`, `Browser bench: passed`, puis `PASS`** observés. Les chiffres qui suivent
sont ceux de ce passage ; la vague de corrections après la relecture d'ensemble (voir plus bas) ne
les a changés que sur un point, noté à chaque fois, et n'a pas relancé `verify.ps1` en entier :
elle a relancé les quatre contrôles communs et le banc (résultats dans « Relecture d'ensemble »).
- **694 tests réussis** (somme des 52 lignes `test result: ok. N passed`), aucun échec, aucun
  test ignoré. Le plan en attendait 665 : les rondes de correction en ont ajouté 29. Avant ce
  plan : 596.
- Banc d'Edge : **20 scénarios, 150 lignes `PASS`, aucune `FAIL`** (8 scénarios et 43 lignes
  avant ce plan ; 15 et 108 au premier jet du plan ; 20 et 150 après les rondes de la tâche 10), la somme
  des durées affichées par scénario est de **158,2 s**.
- `Third-party notices are current: 165 crates` ; `No user profile path in` suivi de
  `asciitect_bg.wasm`, `asciitect.js` et `index.html` ; `Web folder: packaging/out/web (5.79 MiB
  program)`.
- `packaging/out/web/asciitect_bg.wasm` : **6 068 898 octets**, sous la limite de 8 Mio de
  `build-web.ps1` (5 975 020 relevés à la fin du plan précédent : +93 878 octets, +1,6 %).
- Durée de `verify.ps1` tout entier, relevée au chronomètre autour de la commande, avec les
  caches de compilation chauds : environ 266 s (le banc seul en fait 158).
- `Cargo.lock` : une ligne ajoutée par rapport à `main` (`js-sys` parmi les dépendances
  directes d'`asciitect_app`), aucun paquet nouveau (`git diff main..HEAD -- Cargo.lock` : une
  seule ligne ajoutée, ` "js-sys",`). `git diff --stat main..HEAD -- crates` :
  32 fichiers, 4041 insertions, 285 suppressions.
- *Installateur.* Asciitect n'était installé ni dans `%LOCALAPPDATA%\Programs\Asciitect` ni
  sous `HKCU:\Software\Classes\.asciitect` (les deux testés avant : `False`). `verify.ps1
  -Installer` a donc été lancé (le programme de bureau a changé depuis le passage des plans 2
  et 3 ; Mickaël a accepté le 2026-10-11 qu'il s'installe pour de bon puis se désinstalle) :
  les mêmes 694 tests et le même banc, puis `Installer: packaging/out/Asciitect-Setup-0.1.0.exe`,
  `SHA256: A92543D8B2946296E95D07E280B970BB80B0B0FF431DBB079352956B47B40791`, `Program
  identity: Asciitect 0.1.0, Mickael Mancini`, `Installer: install, reinstall, association,
  drawing opened by its file, uninstall: PASS`, puis **`PASS`** (environ 257 s). Après lui, les
  deux chemins sont de nouveau absents. L'installateur reste dans `packaging/out/`, dossier
  ignoré par git.
- Les quatre contrôles communs ont tourné à chaque tâche et chaque ronde chez les
  implémenteurs ; `verify.ps1` en contient trois (`fmt`, clippy natif, clippy `wasm32`) plus les
  tests. Ils n'ont pas été relancés à part pour les preuves ni pour ce passage ; ils l'ont été
  pour la vague finale (voir « Relecture d'ensemble »).
- **La couche web n'est couverte que par les scénarios du banc.** Aucun test du bureau ne
  l'atteint (`web_browser.rs` ne compile que pour `wasm32`) : les chiffres ci-dessus (20
  scénarios, 150 lignes `PASS`) sont donc toute sa couverture, hors clippy `wasm32`.
- Les commandes du protocole de lancement (`cmd /c "... > %TEMP%\asciitect-*.txt"`) ont laissé
  environ 90 fichiers `asciitect-*.txt` dans le dossier temporaire de Mickaël (89 comptés à
  l'écriture de la vague finale, ceux de tous les implémenteurs et de cette tâche). Ils sont
  sans danger ; on peut les effacer à la main, par leurs noms exacts (`asciitect-test.txt`,
  `asciitect-verify.txt`, `asciitect-chk1.txt`, etc., et non par un motif qui attraperait autre
  chose).

**Relecture d'ensemble.** Faite le 2026-10-14 sur toute la branche. Verdict : **« prête après
corrections »**, aucun défaut Critique. Son seul constat Important : ce compte rendu était
périmé (il disait la relecture de `9b94e8b` et la sienne encore à venir) ; il est mis à jour par
la présente vague, avec ce paragraphe. Sa liste de corrections, faite dans le commit
`db41469` (code, tests et banc) :

- une phrase de doc de `FileKind::too_large` était fausse : elle disait les mots « du bureau »
  pour tout fichier, alors que le bureau n'a aucune limite de taille pour un projet (les 64 Mio
  sont ceux de la page) et que seules les limites des polices sont celles du bureau ; elle dit
  maintenant ce qui est vrai ;
- l'en-tête de `files.rs` disait encore que le navigateur aurait ses fichiers « avec la version
  web (lot 5) » ; il dit maintenant ce qu'est le module (les dialogues du système et le disque,
  pour le bureau seulement) et renvoie à `browser::Browser` et à `exchange` ;
- le message d'une assertion de `web_open.rs` disait le contraire de ce que signifie son échec ;
  il dit : « the app left the file nobody asked for in the browser's queue » ;
- phrases de rôle ajoutées aux constantes d'extension de `exchange.rs`, à `FileStore::new`, aux
  champs de `PickedFile` et d'`Arrival` (variantes `File`, `TooLarge`, `Unreadable`) ;
- l'export de police du bureau écrit `FONT_EXTENSION` au lieu du littéral `"asciifont"` ;
- **le banc vérifie maintenant que la page elle-même annule une fermeture** : dans le scénario
  du dessin modifié, il envoie à `window` un `beforeunload` synthétique annulable et lit
  `defaultPrevented` (vrai tant que le dessin n'est pas enregistré, faux une fois enregistré).
  C'est la suite de la preuve de la tâche 11, où retirer le seul `prevent_default` laissait le
  banc vert. **Preuve que ce contrôle mord** : avec le seul `prevent_default` retiré de
  l'écouteur, dossier web refabriqué, le scénario donne `FAIL the page itself cancels a leave
  when the drawing is unsaved (a synthetic beforeunload is defaultPrevented)  false` (un seul
  échec : les contrôles de la confirmation réelle d'Edge restent verts, comme avant). Fichier
  annulé, daté de nouveau, refabriqué.

Chiffres après la vague (sur l'arbre devenu `db41469`) : `cargo fmt --all -- --check` sans sortie,
clippy de l'espace de travail et clippy `wasm32` sans avertissement, `cargo test --workspace
--locked` **694** réussis (inchangé : aucun test n'a été ajouté ni retiré), aucune ligne
`FAILED` ; dossier web refabriqué (`packaging/out/web/asciitect_bg.wasm`, 6 068 898 octets, le
même nombre qu'avant) ; banc d'Edge : **20 scénarios, 152 lignes `PASS`** (150 + les deux
nouveaux contrôles), aucune `FAIL`, `Browser bench: passed`, somme des durées par scénario
158,1 s. `verify.ps1` en entier n'a pas été relancé après cette vague.

Son tri : aucun point reporté ne demande d'être corrigé avant la fusion. Ceux qu'elle a marqués
« à corriger plus tard » et que la vague n'a pas traités sont dans « Reporté » ci-dessous.

**Ce que chaque implémenteur a écrit qu'il ne signerait pas, et ce que les relectures en ont
fait.**

- Tâche 1 : trois constantes d'extension et `FileStore::new` sans phrase de rôle ; un test de
  temps des préférences qui tombe juste au seuil de 1,0 s ; le booléen rendu par `store.write`
  que personne ne lit côté `Keeper`. Approuvée ; la relecture a ajouté trois assertions qui ne
  peuvent pas échouer (le texte figé fait le travail). Tout est reporté.
- Tâche 2 : une phrase de doc maladroite sur `FileKind`, un littéral `".asciitect"` en double,
  des champs publics non documentés, un test de mémoire refusée dont l'assertion
  (`query_by_label_contains("fail")`) ne peut pas échouer. Le relecteur a classé Importants deux
  points que l'implémenteur n'avait notés qu'en passant ou pas du tout : le texte abîmé n'était pas vu remplacé à l'écriture
  suivante (et aucun cas « version future »), et les gardes de `current_preferences` pour une
  page (aucune taille de fenêtre, aucun dernier dossier écrits en ligne) n'étaient pas testées.
  Corrigés en ronde 1 avec des preuves que chaque garde mord.
- Tâche 3 : une arrivée tardive qui remplace un dessin modifié sans redemander ; une limite de
  taille qui ne repose que sur la couche web ; deux tests manquants (fichier vide, deux
  demandes). Le relecteur a retenu les deux tests (Important), pas les deux autres points (le
  premier est conforme à la spec : la confirmation vient avant le sélecteur). Corrigés en
  ronde 1 ; la ronde 2 a ensuite fermé un trou que la ronde 1 avait ouvert (le faux navigateur
  jetait les arrivées non prises, et le second volet du test « fichier non demandé » ne vérifiait
  plus rien).
- Tâche 4 : **un défaut de comportement que l'implémenteur avait vu mais pas traité** : un nom
  tapé `x.asciitect` téléchargeait `x.asciitect.asciitect` et se répétait à chaque
  enregistrement ; plus l'absence de test pour les espaces autour du nom. Le relecteur l'a classé
  Important ; corrigé en ronde 1 (un seul `.asciitect` retiré), puis le relecteur a trouvé que
  la doc de `Answer::Download` restait fausse pour `x.asciitect.asciitect` : ronde 2, tous les
  `.asciitect` finaux. Les noms réservés de Windows, les caractères de contrôle et le point final
  restent acceptés (la liste de neuf caractères est fixée par la spec).
- Tâche 5 : le drapeau « peut enregistrer » qui valait `false` par défaut (un oubli aurait
  grisé Export sur le bureau) ; le triplet « finir le trait, poser la sélection, finir la
  couleur » copié une cinquième fois ; l'export PNG testé sur l'image 0 seulement ; l'absence de
  test natif du terme « navigateur » de `can_save_files()`. Le relecteur a retenu les quatre ;
  trois corrigés en ronde 1 (le drapeau devient obligatoire, `Editor::settle`, test de l'image
  montrée), le dernier accepté comme couvert par le banc (arbitrage).
- Tâche 6 : **la limite de 16 Mio d'une police vectorielle**, que l'implémenteur avait vue (le
  navigateur demandait 64 Mio pour tout), et un test qui ne pouvait pas échouer (rouvrir le
  panneau remet tout à zéro). Le relecteur a retenu les deux ; arbitrages et ronde 1.
- Tâche 7 : l'implémenteur avait vu que deux textes sous le dessin (`Ctrl+C / Ctrl+V`,
  `Ctrl+Z`) restaient en dur ; le relecteur l'a classé Important (sur un Mac, la barre dit
  « Cmd+Z » et le dessin « Ctrl+Z »). Corrigé en ronde 1 : les indices viennent de la table, avec
  un test sur Mac.
- Tâche 8 : l'implémenteur avait signalé qu'aucun test n'atteint la garde « la dernière demande
  gagne » de la couche web ; le relecteur l'a classée Important parce que ce serait une règle à
  état dans la couche web, hors de portée des tests. Corrigé en ronde 1 : la boîte aux lettres
  vit dans `browser.rs` (arbitrage). Le test de la taille (`>` et conversion en `f64`), le texte
  « could not read » en dur dans la couche web et la libération du Blob (une erreur tardive
  rapportée comme un téléchargement raté) ont été traités dans la même ronde.
- Tâche 9 : « rien de bloquant ». Le relecteur a trouvé un Important : les valeurs par défaut du
  CLI étaient des littéraux copiés, donc un banc qui compare à une référence changée sans qu'on
  le voie. Corrigé en ronde 1 (arbitrage).
- Tâche 10 : l'implémenteur avait signalé les clics à coordonnées fixes, l'angle mort de la
  tolérance des comparaisons d'images, et l'absence de scénario pour la grosse TTF, la
  demande remplacée et l'extension tapée ; le relecteur a ajouté qu'il manquait le scénario de la
  sélection flottante (Important), que deux contrôles de la fenêtre de nom ne pouvaient pas
  échouer pour ce qu'ils nommaient, et que « une page où personne n'a dessiné se quitte sans
  question » était vide de sens faute d'activation de la page. Corrigé en ronde 1 (cinq
  scénarios, contrôles renommés, une vraie activation par un clic sur la barre d'état), puis la
  ronde 2 a donné un compteur de lectures qui prouve que la TTF trop grosse est refusée avant
  d'être lue. Le relecteur de la ronde 1 avait relevé que, sans cela, « la page refuse avant de
  lire » n'était pas prouvé.

Ce qui reste, de l'avis des implémenteurs après les rondes (rien d'autre n'a été ajouté par
les relectures) : le bouton « Fonts… » est cliqué à des coordonnées fixes ; le banc compare des
images avec une tolérance (6 pixels, 16 niveaux), donc un effet plus petit passerait inaperçu ;
l'export de police et `project_text` ne posent pas la sélection flottante ; `download_export`
pose les modifications une seconde fois (redondance non prouvée) ; une fermeture volontairement
gardée par demande dans la couche web (« fine pour des demandes faites à la main, pas pour une boucle ») ;
le compteur de lectures du banc ne voit que les lectures de `Blob`, `File` et `FileReader`, pas
une lecture qui contournerait ces objets ; `FontPanel` porte un `#[allow(clippy::derivable_impls)]`
qui ne se justifie que par la compilation `wasm32`.

**Arbitrages pris en route.**

| Arbitrage | Raison | Coût si c'est faux |
|---|---|---|
| Pour les lots 3 à 6, l'interdiction du plan l'emporte sur les lignes « Tests d'abord » de `lots.md` : ces tâches n'ont pas d'étape « le test d'abord » | Les règles des implémenteurs l'écrivent en majuscules : la machine de Mickaël ne doit pas recevoir une fenêtre Windows « Ouvrir » qui bloque (c'est arrivé pendant la sonde) | La preuve « rouge » de quatre lots manque ; la sonde l'avait observée dans une copie neutralisée (`apply-fresh.log`) |
| Les tâches sont confiées à un seul implémenteur à la fois, en trois lots (1 à 4 : cœur côté bureau ; 5 à 7 : exports, polices, raccourcis ; 8 à 10 : couche web, CLI, banc), puis relues une par une, en parallèle, chacune sur son intervalle de commits | Même forme de travail (poser un correctif vérifié, lancer les mêmes contrôles, commiter) ; les relectures, première vraie lecture de ce code, restent séparées | Des commits de correction posés par-dessus les tâches suivantes (arrivé : toutes les rondes) |
| Tâche 3 : la doc de `Browser::request_file` dit qu'une nouvelle demande jette toute arrivée non prise d'une demande précédente, et le faux navigateur la suit ; la couche web (tâche 8) doit l'honorer | Ferme le cas « la demande 1 se lit lentement, la demande 2 est faite, la réponse de 1 est prise pour celle de 2 » | Une ligne de doc et un changement du faux |
| Tâche 4 : un nom tapé `x.asciitect` ne devient pas `x.asciitect.asciitect` ; la correction est dans le code partagé (`exchange.rs`) : le radical est coupé des espaces, puis le `.asciitect` final est retiré (insensible à la casse ASCII), puis recoupé ; `.asciitect` seul donne « Enter a name. » | Même résultat que le dialogue du bureau pour un nom qui a déjà l'extension ; avant, le doublon se répétait à chaque enregistrement | Quelques lignes et leurs tests |
| Tâche 5 : l'absence de test natif du terme « navigateur » de `can_save_files()` est acceptée, le banc de la tâche 10 le couvre (ses exports GIF et texte dans une page ne se téléchargent que si Export y est actif) ; en revanche le PNG est testé sur l'image montrée (pas la première), les trois appels « finir le trait, poser la sélection, finir la couleur » sont réunis dans `Editor::settle`, et le drapeau `saves_files` devient un argument obligatoire du constructeur du dialogue d'export | Un test natif ne voit pas un terme réservé à wasm ; oublier le drapeau devient une erreur de compilation | Rien si le banc garde ces scénarios ; quelques signatures |
| Tâche 6 : un fichier TTF/OTF est refusé à 16 Mio dans le navigateur comme sur le bureau (`FileKind::limit()`), avec le texte du bureau précédé du nom du fichier ; la phrase de la spec « 64 Mio pour tout fichier » devient « 64 Mio au plus, 16 Mio pour un TTF/OTF, comme sur le bureau » (commit de spec `6155633`) | La spec dit aussi que les deux ouvertures passent par les contrôles du bureau, et ceux du bureau pour une police vectorielle sont à 16 Mio ; aucune règle ne passe dans la couche web (elle applique la limite qu'on lui donne) | Quelques lignes ; pour annuler, rendre `MAX_FILE_BYTES` pour tous les types |
| Tâche 6 : la règle « le panneau doit être ouvert » passe dans `FontPanel` (une arrivée ou une erreur pour un panneau fermé y est jetée), testée dans `fonts.rs` ; la chute silencieuse est gardée et documentée | Le test de fenêtre qui voulait la prouver ne pouvait pas échouer (rouvrir le panneau remet tout à zéro) | Quelques lignes ; la personne qui a fermé le panneau ne voit rien arriver |
| Tâche 4 : on retire tous les `.asciitect` finaux, pas un seul | Le nom prérempli au prochain enregistrement est celui sous lequel on a enregistré (idempotent), et la doc d'`Answer::Download` devient vraie | Une boucle et un test |
| Tâche 4 : la ronde 2 est acceptée sans troisième ronde | Le code est juste de l'avis du relecteur, qui l'a tracé à la main ; la première ligne du test unitaire a montré qu'il peut échouer ; les lignes suivantes et le test de fenêtre affirment des valeurs que le relecteur a recalculées | Il manque la preuve « rouge » de ces lignes-là seulement |
| Tâche 8 : la boîte aux lettres des demandes (commencer une demande, billet, livrer avec un billet, prendre) passe dans `browser.rs`, du Rust ordinaire compilé partout, avec des tests du bureau qui rejouent les courses ; `WebBrowser` ne fait que relayer ; le test de taille devient une aide de `browser.rs` avec un test de frontière ; le texte « could not read » est à côté de `too_large()` | « Aucune règle dans la couche web » et « vérifiable sans moi » : la garde « la dernière demande gagne » était une règle à état que rien ne pouvait atteindre | Un petit type et ses tests |
| Tâche 9 : `GifOptions` et `ImportOptions` reçoivent un `Default` dans `asciitect_io`, utilisé par le dialogue d'export, le panneau de police, le CLI et les tests ; le CLI écrit par `save_bytes_atomic` comme l'application | Les valeurs par défaut du CLI étaient des littéraux copiés : un changement de celles du dialogue aurait laissé le banc comparer à une autre référence sans que personne le voie | Quelques lignes |
| Tâche 10 : dans la même ronde, quatre scénarios bon marché sont ajoutés (TTF au-dessus de 16 Mio refusée dans la page, puis une normale importée ; une seconde demande qui remplace une demande en attente, de bout en bout avec la vraie boîte aux lettres ; ouvrir avec un dessin modifié demande d'abord ; un nom tapé avec `.asciitect` et des espaces) | Ce sont les corrections des tâches 3, 4, 6 et 8 que seul le banc peut voir dans un vrai navigateur | Environ une demi-minute de banc de plus |
| Tâche 8 : le choix de l'implémenteur est accepté : un champ de fichier caché par demande, chacun avec une petite fermeture volontairement gardée (`forget`), le champ retiré au choix ou à la demande suivante | Un seul champ partagé ne distingue pas une réponse tardive de la plus récente | Quelques centaines d'octets par Ctrl+O ; pour annuler, revenir à un seul champ et perdre la garde de la réponse tardive au niveau de la page |

**Notes.**

- Tâche 5 : l'implémenteur a tenu le drapeau « peut enregistrer » une seule fois, dans
  `Dialog::Export`, et il grise aussi le PNG (une page sans navigateur grise maintenant le PNG
  comme elle grisait le GIF et le texte) ; la phrase est dans une constante ; `can_save` est
  devenu `is_ready`. `download_export` pose encore les modifications (redondance non prouvée).
- Tâche 8 : le patch du contrôleur n'honorait pas le contrat corrigé « une nouvelle demande jette
  les arrivées précédentes » ; l'implémenteur a ajouté un compteur de demandes dans la couche
  web, seul écart au patch. La relecture l'a remplacé par la boîte aux lettres de `browser.rs`
  (arbitrage), si bien que le compteur n'existe plus.
- Tâche 10 : le scénario de la réponse tardive répond au premier sélecteur avant le second
  (c'est le seul moment où une réponse périmée pourrait être prise pour la nouvelle) ; deux
  scénarios visent des positions fixes dans la fenêtre fixe de 1280 × 800 ; la preuve de morsure
  d'un implémenteur a une fois laissé un dossier web périmé (fichier restauré avec sa vieille
  date, cargo n'a pas recompilé) et le banc l'a vu. **Même piège évité ici** : après chaque
  `git checkout --`, le fichier a été daté de nouveau et le dossier web refabriqué.
- Le premier essai de la preuve de l'avertissement de fermeture (voir « Vérification ») ne
  rendait pas l'avertissement sans effet : à retenir pour toute preuve de ce genre, la
  modification doit être contrôlée avant d'en conclure quoi que ce soit.
- **Incident 1.** Pendant la sonde, une vraie fenêtre « Ouvrir » de Windows s'est ouverte une
  fois sur la machine de Mickaël et a bloqué (des tests des lots 3 à 6 appelant le sélecteur du
  bureau) ; c'est la raison de l'interdiction de lancer ces tests sans leur code.
- **Incident 2.** Pour nettoyer ses sauvegardes temporaires, l'implémenteur des tâches 1 à 4 a
  lancé `rm /tmp/*.bak` dans Git Bash. Le motif pouvait attraper des fichiers `.bak` d'autres
  programmes dans le dossier temporaire de Mickaël ; `rm` n'a protesté que pour deux dossiers
  (`core.bak`, `rules.bak`), qu'il n'a pas supprimés. **On ne sait pas si des `.bak` d'autrui ont
  disparu.** Rien dans le dépôt n'est touché. Mickaël a été prévenu. Aucune suppression générique
  hors du dépôt n'a été faite ensuite. **Geste pour Mickaël** : regarder dans son dossier
  temporaire (`%TEMP%`) s'il y manque des fichiers `.bak` qu'il attendait ; nous ne pouvons rien
  récupérer de notre côté.
- L'implémenteur de la ronde 2 des tâches 3 et 4 a noté que le fichier de spec apparaissait
  modifié dans `git status` sans qu'il y ait touché ; c'était la modification du contrôleur,
  devenue le commit `6155633`.
- Lignes de fin de fichier : la copie de travail est en CRLF, le dépôt stocke LF (avertissement
  de git à chaque commit) ; ce fichier de plan est resté en LF.

**Reporté, sans urgence** (mineurs relevés par les relectures, non traités ; regroupés par
tâche).

- Tâche 1 : trois assertions de `the_default_export_settings_are_those_of_the_export_dialog` ne
  peuvent pas échouer (le texte figé fait le travail) ; rôles manquants sur les constantes
  `*_EXTENSION` et sur `FileStore::new` ; `project_text` promet de finir un trait de glyphe, non
  testé ; le test du PNG n'a qu'une image ; `preferences::store` n'a plus d'appelant de
  production (gardé pour un test qu'on ne peut pas changer) ; `PreferencesStore::write -> bool`
  n'est lu que par des tests ; le nom `remembering` est vague.
- Tâche 2 : le contrat d'arrivée de `take_arrival` (file ou remplacement) n'est pas dit et le
  faux est une file ; le faux de la mémoire refuse la lecture et l'écriture ensemble ; une phrase
  de doc embrouillée (« What a file asked of the person is for. ») ; la doc du module nomme
  `web_browser` avant son existence ; champs publics de `PickedFile` et `Arrival` sans doc ; deux
  tests de `browser.rs` ne font qu'épingler des constantes.
- Tâche 3 : une réponse qui arrive tard remplace un dessin modifié sans redemander (conforme à la
  spec : la confirmation précède le sélecteur ; seulement atteignable pendant la lecture d'un gros
  fichier) ; une fenêtre ouverte dans cet intervalle reste ouverte sur le nouveau document ;
  commentaire de `awaiting` en anglais peu clair ; un test d'erreur ne vérifie pas que le dessin
  est inchangé ; une assertion de constante redondante ; les réponses périmées ne sont garanties
  que par le contrat du navigateur (la couche réelle est celle de la tâche 8, revérifiée là) ;
  `open_picked` ne revérifie pas le travail non enregistré à l'arrivée ; `file_name_problem` laisse
  passer les noms réservés de Windows, les caractères de contrôle et le point final (antérieur,
  liste de la spec) ; un second message d'erreur écrase l'unique `queued` ; message d'assertion
  inversé à `web_open.rs:118-121` (proposé : « the app left the file nobody asked for in the
  browser's queue »).
- Tâche 4 : « garde le focus » après un Entrée refusé n'est pas prouvé ; le trio finir le trait /
  poser la sélection / finir la couleur apparaît trois fois ; `Action::SaveAs` non testée ;
  `file_name` est un nom large ; `file_name_problem` (voir tâche 3) ; `ask_for_name` écrase une
  fenêtre ouverte sans vérifier (inatteignable aujourd'hui).
- Tâche 5 : le radical de téléchargement d'un dessin ouvert depuis un fichier aux caractères
  interdits sous Windows n'est pas revérifié (les navigateurs nettoient les noms) ; le drapeau est
  tenu deux fois (GIF, texte) alors que le PNG l'ignore (la ronde 1 l'a ramené à un seul endroit,
  `Dialog::Export`) ; assertions de phrases vides sur la page PNG ; `export_with(…, saves_files:
  bool)` est un booléen positionnel (un appelant) ; `project_text` et `mark_saved` ne posent que
  le trait de glyphe. Le commentaire périmé de `app.rs:811` et le littéral « gif » du bureau
  figuraient dans la liste du relecteur ; le rapport de la ronde 1 dit les avoir corrigés
  (relu dans ce rapport, non revérifié dans le code ici).
- Tâche 6 : l'expression radical-du-fichier-vers-étiquette est répétée dans `online.rs` et
  `fonts.rs` ; la doc de `accept` met la précondition « panneau ouvert » sur ses deux branches ;
  « Add to library » est affirmé absent alors qu'il n'a jamais été dans l'arbre ; le test
  d'export ne prévisualise pas d'abord une autre police ; pas de test d'import avec un fichier qui
  n'est pas une police ; le texte de refus de `read_bounded` du bureau n'a plus de test ; les
  affirmations « document inchangé » et « la prochaine ouverture repart de zéro » du test de
  fenêtre supprimé ne sont plus testées ; « refusé avant lecture » pour une police vectorielle est
  un contrat de la couche web, que le compteur du banc (tâche 10, ronde 2) prouve maintenant dans
  Edge.
- Tâche 7 : le littéral d'Id egui du drapeau de page était écrit deux fois (traité en ronde 1) ;
  `describe`, `resolve` et `Action::tip` libres ne servent plus qu'à des tests unitaires ; la
  règle « pris par le navigateur » est coupée entre `offers` (SaveAs) et `binding` (New) ;
  `unwrap_or_default()` ferait d'un binding manquant une étiquette de touche vide dans un indice
  du dessin (aucun cas aujourd'hui) ; le texte de la police exportée écrit encore le littéral
  « asciifont » ; deux assertions de test qui ne peuvent pas échouer.
- Tâche 8 : le texte de `beforeunload` est en dur dans la couche web (les navigateurs montrent le
  leur) ; `FakeBrowser::deliver` ne peut viser que le dernier billet (la course est couverte au
  niveau de `Requests` et dans Edge) ; une réponse périmée arrivant après la plus récente prise
  n'est couverte qu'au niveau unitaire.
- Tâche 9 : les erreurs d'intervalle disent « is not a number » ; deux aiguilles de test
  correspondent aussi au texte d'usage ; quelques cas d'échec manquants ; le refus d'écraser du
  CLI est plus étroit que celui de l'application (comme `render`) ; `import-font` lit avant de
  vérifier les 16 Mio ; le CLI ne rapporte pas `timing_adjusted` ni `without_character`.
- Tâche 10 : pas de mineur reporté par la relecture (tous traités en ronde 1).
- Relecture d'ensemble (points « à corriger plus tard », non traités par la dernière vague) :
  - revérifier le travail non enregistré quand un fichier lent arrive, et fermer une fenêtre
    « Save drawing » restée ouverte au-dessus d'un dessin remplacé (reprend les reports de
    la tâche 3 ; atteignable seulement pendant la lecture d'un gros fichier) ;
  - une aide commune pour l'étiquette d'une police (radical du nom de fichier vers étiquette),
    aujourd'hui répétée dans `online.rs` et `fonts.rs` ;
  - retirer les enveloppes du bureau qui ne servent plus qu'aux tests (`describe`, `resolve`,
    `Action::tip`) et mettre la règle « Nouveau et Enregistrer sous pris par le navigateur » en
    un seul endroit (aujourd'hui coupée entre `offers` et `binding`) ;
  - `import-font` vérifie la taille avant de lire le fichier, comme le fait le bureau (il lit
    d'abord, puis refuse) ;
  - faire filtrer le compteur de lectures du banc par taille plutôt que par nom (aujourd'hui il
    ne retient que les fichiers appelés `font.ttf` : une lecture d'un morceau, ou sous un autre
    nom, lui échapperait) ;
  - les phrases de rôle qui manqueraient encore sur des éléments publics, s'il en reste (la
    dernière vague a traité celles que la relecture nommait).

**Points connus, tels quels.**

- le banc ne lit aucun texte de la page (messages de refus, raisons de la fenêtre de nom,
  avancement du GIF) : ils sont couverts par les tests du bureau avec le faux navigateur ;
- le bouton « Fonts… » est désigné par un clic à des coordonnées, dans une fenêtre de
  1280 × 800 ; une mise en page qui bouge donne un échec qui le nomme (de même pour deux
  scénarios qui visent le dessin) ;
- la police exportée après « Apply font » a les mêmes caractères et les mêmes pixels que celle
  du CLI, pas les mêmes identifiants ;
- Firefox, Safari et macOS ne sont pas essayés ; la mémoire refusée et « Cmd » ne sont vérifiés
  que par les tests du bureau ;
- une page ne sait pas si le navigateur a vraiment écrit le fichier téléchargé (limite assumée
  de la spec) ; chaque enregistrement dépose un nouveau fichier ;
- `verify.ps1` dure plus longtemps : le banc est passé d'environ 26 s avant le plan 1 à environ
  112 s à la fin du premier jet de ce plan, puis à environ 158 s avec les rondes de correction ;
  `verify.ps1` tout entier a pris environ 266 s à la dernière mesure ;
- le banc n'envoie jamais Ctrl+C, Ctrl+X ni Ctrl+V : le copier-coller avec un autre logiciel
  n'est donc essayé par aucune machine ;
- la couche web n'a que le banc pour tests : aucune de ses lignes n'est exécutée par un test du
  bureau, seul le banc Edge et clippy `wasm32` la touchent ;
- le niveau du contrôle de la fermeture : le banc voit le navigateur demander confirmation dans
  Edge, et, depuis la vague finale, que la page elle-même annule une fermeture (un
  `beforeunload` synthétique annulable est `defaultPrevented` quand le dessin n'est pas
  enregistré, et ne l'est pas une fois enregistré) ; Firefox et Safari ne sont pas essayés.

**À regarder à l'œil par Mickaël.** Ce que la machine ne contrôle pas : l'impression d'ensemble
dans une vraie fenêtre de navigateur avec de vrais fichiers, et le presse-papiers. Servir le
dossier fabriqué (`python -m http.server 8765 --bind 127.0.0.1 --directory packaging\out\web`
à la racine du dépôt, arrêt par Ctrl+C), puis ouvrir `http://127.0.0.1:8765/` dans Edge ou
Chrome (et Firefox s'il l'a, ce que personne n'a essayé) :

1. Dessiner quelque chose. Bon résultat : une étoile apparaît dans le titre de l'onglet
   (« Untitled * — Asciitect »).
2. Ctrl+S, donner un nom, Entrée. Bon résultat : une fenêtre « Save drawing » avec un champ
   « Name » et deux boutons « Download » et « Cancel » ; Entrée télécharge `<nom>.asciitect`
   (un fichier arrive dans Téléchargements, sous ce nom exactement) ; l'étoile du titre disparaît
   et le titre prend le nom. Un nom vide dit « Enter a name. », un nom avec `\ / : * ? " < > |`
   le refuse avec la liste de ces caractères ; un nom tapé avec `.asciitect` à la fin ne le
   double pas.
3. Fermer l'onglet avec un dessin modifié. Bon résultat : le navigateur demande confirmation
   (avec son propre texte) et « rester » garde la page et son étoile. Avec un dessin enregistré,
   ou sur une page où l'on n'a rien dessiné : rien ne s'affiche, l'onglet se ferme.
4. Ctrl+O sur le fichier téléchargé. Bon résultat : le sélecteur de fichiers du navigateur
   s'ouvre, le dessin revient, le titre est le nom du fichier, sans étoile. Avec un dessin
   modifié, une fenêtre demande d'abord (« Discard changes »), puis le sélecteur s'ouvre.
5. Exporter en PNG, en GIF et en texte. Bon résultat : trois fichiers `<nom>.png`, `<nom>.gif`
   et `<nom>.txt` dans Téléchargements ; pour le GIF, un décompte « Preparing GIF… » qui avance
   (jusqu'à N − 1 dans le navigateur), puis l'aperçu avec sa taille en octets et « Export »
   cliquable ; un export ne met pas d'étoile au titre.
6. La sensation d'un gros export GIF (un dessin de plusieurs dizaines d'images, ou grand).
   Bon résultat : le décompte « Preparing GIF… » avance pas à pas, la page reste utilisable entre
   deux pas (la souris, un survol, le défilement répondent sans à-coup, même si un pas peut
   durer plus de 200 ms sur un gros dessin), puis le fichier arrive dans Téléchargements et
   s'ouvre comme un GIF animé.
7. « Fonts… », importer une TTF, « Apply font ». Bon résultat : pas de liste « Your fonts »
   ni de « Save document font » dans la page ; la TTF est convertie et un aperçu apparaît, « Apply
   font » est actif et change les caractères du dessin ; « Export .asciifont… » télécharge
   `<nom>.asciifont`. Une TTF de plus de 16 Mio est refusée par un message de la forme
   `<nom>.ttf: Font file exceeds the 16 MiB limit.` et l'aperçu précédent reste.
8. Changer la grille, recharger la page. Bon résultat : la grille est retenue au rechargement
   (la mémoire du navigateur `asciitect-preferences`) ; si le dessin est modifié, le navigateur
   demande d'abord confirmation de recharger.
9. Un copier-coller avec un autre logiciel (copier du texte dans un éditeur, le coller dans
   Asciitect, et l'inverse avec une sélection). Bon résultat : le texte passe dans les deux sens
   sans fenêtre d'erreur. C'est le seul geste qu'aucune machine n'a essayé (le banc n'envoie pas
   Ctrl+C, Ctrl+X ni Ctrl+V).
10. Sur le bureau (`cargo run -p asciitect_app --release` à la racine du dépôt, ou le programme
   installé après une nouvelle fabrication) : ouvrir, enregistrer, exporter par les dialogues de
   Windows. Bon résultat : rien n'a changé ; les mêmes fenêtres « Ouvrir » et « Enregistrer sous »
   de Windows, les mêmes chemins, Ctrl+N et Ctrl+Shift+S annoncés dans l'aide (F1) et dans les
   bulles, les mêmes exports.

Pas à regarder : « Cmd » à la place de « Ctrl » sur un Mac (aucun Mac sous la main : vérifié par
les tests du bureau seulement).
