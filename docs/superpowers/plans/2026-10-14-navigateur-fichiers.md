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
