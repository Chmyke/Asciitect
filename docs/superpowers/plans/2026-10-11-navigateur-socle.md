# Essai dans le navigateur, plan 1 sur 3 : le socle — plan de réalisation

> **For agentic workers:** REQUIRED SUB-SKILL: Use superpowers:subagent-driven-development (recommended) or superpowers:executing-plans to implement this plan task-by-task. Steps use checkbox (`- [ ]`) syntax for tracking.

**But :** Asciitect démarre dans un onglet. `verify.ps1` fabrique le dossier à poser sur un
site, l'ouvre dans Edge sans fenêtre et prouve, sans intervention humaine, qu'il s'affiche,
qu'on y dessine, qu'il dit clairement quand il ne peut pas tourner ou qu'il s'est arrêté, et
que ses raccourcis ne partent plus au navigateur.

**Architecture :** un point d'entrée web dans `main.rs` qui ne fait que piloter le canevas et
écrire un état sur la page (`<body data-state="loading|running|unsupported|stopped">`) ; la
page `packaging/web/index.html` possède tous les textes et décide de ce qui se montre. Une
règle pure dans `shortcuts.rs` dit quelles touches reprendre au navigateur ; un écouteur mince
réservé à la cible web l'applique. Le reste est de l'outillage : `packaging/build-web.ps1`
fabrique le dossier, `packaging/web-bench/` le met à l'épreuve dans Edge par son port de
débogage, depuis Node, sans rien installer.

**Outils :** Rust 1.98, egui/eframe 0.36.2 (feature `glow`), `wasm-bindgen` en ligne de
commande **0.2.129** (déjà installé dans `~/.cargo/bin`), Node 22 ou plus récent (24.19.0 sur
cette machine), Microsoft Edge, Windows PowerShell 5.1.

**Spec :** `docs/superpowers/specs/2026-10-02-asciitect-design.md`, section « Détail du lot
5 b — essai dans le navigateur ». La lire avant de commencer une tâche.

**Branche :** `lot5-navigateur`.

**Ce plan et les deux suivants.** La spec du morceau 5 b est réalisée en trois plans, chacun
avec son verdict : **1. le socle** (ce plan), **2. le calcul pas à pas** (GIF, import TTF),
**3. les fichiers et les préférences en ligne** (ouvrir, enregistrer, exporter, polices,
avertissement avant de quitter, préférences, raccourcis annoncés, « Cmd » sur Mac, banc des
fichiers). Les plans 2 et 3 s'écrivent sur le code livré par le précédent. À la fin de ce
plan, le logiciel tourne dans le navigateur **sans fichiers** : seul « Nouveau » est dans la
barre, comme aujourd'hui sur la cible web.

## Contraintes globales

- Aucun paquet nouveau dans `Cargo.lock`. Les seules dépendances directes ajoutées sont
  `log`, `wasm-bindgen`, `wasm-bindgen-futures` et `web-sys`, pour la cible web seulement.
- Aucun changement des formats `.asciitect`, `.asciifont` et des préférences. Sous Windows,
  le comportement du programme ne change pas dans ce plan.
- Textes de la page, à la lettre : `Loading Asciitect…` ; `This browser cannot run Asciitect.
  The desktop app can.` ; `Asciitect stopped. Unsaved changes are lost.` ; bouton `Reload`.
  Fond `#0d1117`, texte `#e6edf3`.
- WebGL 2 exigé, sans repli sur l'ancien WebGL.
- Après ses trois fichiers (`index.html`, `asciitect.js`, `asciitect_bg.wasm`), la page ne
  demande rien à personne. Le dossier ne contient que des chemins relatifs.
- Le fichier `asciitect_bg.wasm` de plus de 8 Mio arrête la fabrication. Aucun fichier publié
  ne contient le chemin du profil de l'utilisateur.
- **Le banc n'envoie jamais Ctrl+C, Ctrl+X ni Ctrl+V** : Edge sans fenêtre écrit dans le vrai
  presse-papiers de la machine (la seconde sonde a écrasé celui de Mickaël).
- Le banc ne lit la page que par ce qu'une personne verrait : l'état de la page, le titre de
  l'onglet, la console, l'image. **Aucun témoin d'essai n'est ajouté au programme.**
- Interface et page en anglais ; documentation en français ; code et commentaires en anglais.
  Commenter comme le code voisin : une phrase de rôle par fonction publique.
- Les fichiers `.ps1` sont en **ASCII pur** (pas d'accent, pas de tiret long). Ne jamais lire
  ni écrire un fichier source avec une cmdlet de texte (`Get-Content`, `Set-Content`) : passer
  par `[IO.File]` en UTF-8 sans BOM.
- Les commits n'ajoutent que des chemins nommés (`git add <fichiers>`), jamais `git add -A` :
  une autre session écrit dans `docs/maquettes/`, qui n'est pas suivi.
- `cargo` ne se lance jamais depuis Git Bash, et jamais directement depuis l'outil
  PowerShell. Toujours par cette forme, depuis l'outil PowerShell, à la racine du dépôt :

  ```powershell
  cmd /c "powershell -NoProfile -ExecutionPolicy Bypass -Command "". .\scripts\toolchain.ps1; cargo test -p asciitect_app --locked shortcuts"" > %TEMP%\asciitect-test.txt 2>&1"; Get-Content "$env:TEMP\asciitect-test.txt" -Tail 25
  ```

  Seule la partie `cargo …` change d'une étape à l'autre ; les étapes ci-dessous ne donnent
  que cette partie. Un script `.ps1` du dépôt se lance de la même façon, avec
  `-File <script>` à la place de `-Command …`. `verify.ps1` se lance ainsi :

  ```powershell
  cmd /c "powershell -NoProfile -ExecutionPolicy Bypass -File C:\Users\micka\Desktop\Asciitect\verify.ps1 > %TEMP%\asciitect-verify.txt 2>&1"; Get-Content "$env:TEMP\asciitect-verify.txt" -Tail 40
  ```

  Avant chaque commit qui touche du Rust : `cargo fmt --all` puis
  `cargo clippy -p asciitect_app --all-targets --locked -- -D warnings`.

## Ce qui a été essayé en écrivant ce plan, et ce qui ne l'a pas été

Deux sondes jetables ont précédé ce plan. Leurs fichiers, tels qu'ils ont tourné, sont dans
`docs/maquettes/sonde-web/` (première sonde) et `docs/maquettes/sonde-web/2/` (seconde :
`NOTES2.md`, `sonde2.diff`, journaux). Ces dossiers ne sont pas suivis par git ; en cas de
doute sur un morceau de code de ce plan, la version qui a tourné est là.

- **Essayé pour de vrai** (2026-10-11, seconde sonde, dans une copie à part) :
  - le drapeau de la tâche 1 : 374 occurrences du chemin du profil dans `asciitect.exe` et
    237 dans le fichier web avant, **0 et 0 après** ; `verify.ps1` passe avec lui ;
  - `scripts/notices.ps1` étendu aux deux cibles (tâche 2), par moi sur une copie : **165
    crates** (148 aujourd'hui), aucune entrée à ajouter à `$textless` ;
  - le point d'entrée, `index.html` et `build-web.ps1` de la tâche 3, y compris ses refus
    (mauvaise version de `wasm-bindgen`, limite de taille, chemin du profil présent) ; 15 s à
    chaud, 2,5 s sans changement ;
  - sur le dossier fabriqué, sans code de sonde : démarrage en ~275 ms, console vide, trait
    de crayon, message sans WebGL 2 (`--disable-webgl2`), JavaScript coupé, fichier du
    programme absent, arrêt provoqué puis panneau ; règle des touches et son écouteur, F1,
    Ctrl+E, Ctrl+Z, Ctrl+Y, lettres d'outils.
- **Assemblé à partir de ce qui a tourné, mais pas exécuté tel quel :** `packaging/web-bench/`
  (`cdp.mjs`, `bench.mjs`) et `packaging/test-web.ps1`. Les sondes avaient leurs propres
  scripts de démonstration ; le banc de la tâche 4 en reprend les gestes. Quatre contrôles y
  sont **nouveaux et jamais essayés** : le relevé des requêtes de la page, le dossier servi
  sous un sous-chemin, l'écran à 150 %, le redimensionnement. Écrire ce banc n'est pas le
  réussir : la tâche 4 le lance, et c'est lui qui tranche. Si l'un de ces quatre contrôles
  échoue pour une raison de pilotage (et non du logiciel), corriger le pilotage, jamais
  affaiblir le contrôle, et le noter dans la section « État ».
- **Pas essayé :** les deux `cfg_attr(…, allow(clippy::derivable_impls))` de la tâche 3 (la
  sonde avait désactivé cette règle en ligne de commande) ; `clippy` pour la cible web dans
  `verify.ps1` ; le cas où `wasm-bindgen` est absent (branche lue seulement).

**Écart assumé avec la spec.** Elle demande de prouver « une fois, à la manière du lot 5 a
(un commit qui casse, un commit qui l'annule) ». La fabrication web ne refuse pas un arbre
modifié : la tâche 6 casse, constate, puis annule **sans commit**, et consigne les sorties
dans « État ». Même preuve, pas de bruit dans l'historique.

## Points de relecture

Conditions que la spec ne détaille pas et qui feraient mal à l'usage, de la plus probable à
la moins probable. Chacune a son contrôle dans la tâche indiquée.

1. Un écran réglé à 150 % (la plupart des portables) : le logiciel démarre, la console reste
   vide, un trait se trace au bon endroit (tâche 4, scénario « 150 % »).
2. Le dossier posé dans un sous-dossier du site (`/asciitect/try/`) et non à la racine : tout
   se charge par chemins relatifs (tâche 4 : le banc sert le dossier sous un sous-chemin et
   répond 404 à la racine).
3. La page rechargée (F5) : le logiciel redémarre proprement, sans rien écrire dans la
   console (tâche 4, fin du scénario de démarrage).
4. La fenêtre redimensionnée en cours d'usage : le logiciel continue, la console reste vide
   (tâche 4, fin du scénario de démarrage).
5. Un nom d'utilisateur Windows avec une espace (« Jean Dupont ») : le drapeau qui efface le
   chemin du profil reste un seul argument (tâche 1, étape 5).

---

### Task 1: aucun chemin du profil dans ce qui est publié

**Files:**
- Create: `scripts/check-no-profile-path.ps1`
- Modify: `scripts/toolchain.ps1` (fin du fichier)
- Modify: `packaging/build-installer.ps1:14` (après le contrôle du programme approuvé)

**Interfaces:**
- Consumes: rien.
- Produces: `scripts/check-no-profile-path.ps1 -Path <fichier>` — échoue (`throw`) quand le
  fichier contient le chemin de `$env:USERPROFILE`, sinon écrit `No user profile path in
  <nom>`. Toute compilation lancée après `. scripts/toolchain.ps1` remplace ce chemin par `~`.

- [ ] **Step 1: écrire le contrôle**

`scripts/check-no-profile-path.ps1` :

```powershell
# Fails when the file at -Path still contains the path of the user profile (C:\Users\<name>), as text
# or as UTF-16, with either kind of slash. A published file must not tell where its author keeps things.
# The builds map the profile to "~" (scripts/toolchain.ps1); this is the check that it worked.
param([Parameter(Mandatory = $true)][string]$Path)
$ErrorActionPreference = 'Stop'
if (-not $env:USERPROFILE) { throw 'USERPROFILE is not set.' }
# One character per byte, so that a byte pattern is a string pattern.
$bytes = [Text.Encoding]::GetEncoding(28591)
$content = $bytes.GetString([IO.File]::ReadAllBytes($Path))
$forms = @($env:USERPROFILE, $env:USERPROFILE.Replace('\', '/'), $env:USERPROFILE.Replace('\', '\\')) | Select-Object -Unique
$found = 0
foreach ($form in $forms) {
    $needles = @(
        $bytes.GetString([Text.Encoding]::UTF8.GetBytes($form)),
        $bytes.GetString([Text.Encoding]::Unicode.GetBytes($form))
    )
    foreach ($needle in $needles) {
        $at = $content.IndexOf($needle, [StringComparison]::OrdinalIgnoreCase)
        while ($at -ge 0) {
            $found++
            $at = $content.IndexOf($needle, $at + $needle.Length, [StringComparison]::OrdinalIgnoreCase)
        }
    }
}
if ($found -gt 0) { throw "$Path contains the user profile path $found time(s)." }
Write-Output "No user profile path in $(Split-Path -Leaf $Path)"
```

- [ ] **Step 2: prouver qu'il mord, puis qu'il laisse passer**

Depuis l'outil PowerShell, à la racine du dépôt :

```powershell
$t = Join-Path $env:TEMP 'asciitect-path-probe.bin'
[IO.File]::WriteAllBytes($t, [Text.Encoding]::UTF8.GetBytes("x $env:USERPROFILE\.cargo y") + [Text.Encoding]::Unicode.GetBytes($env:USERPROFILE.Replace('\', '/')))
cmd /c "powershell -NoProfile -ExecutionPolicy Bypass -File scripts\check-no-profile-path.ps1 -Path `"$t`" 2>&1"
[IO.File]::WriteAllBytes($t, [Text.Encoding]::UTF8.GetBytes('x ~\.cargo y'))
cmd /c "powershell -NoProfile -ExecutionPolicy Bypass -File scripts\check-no-profile-path.ps1 -Path `"$t`" 2>&1"
Remove-Item $t
```

Attendu : la première fois une erreur `… contains the user profile path 2 time(s).`, la
seconde `No user profile path in asciitect-path-probe.bin`.

- [ ] **Step 3: constater le défaut sur le vrai programme**

`cargo build --release --locked -p asciitect_app`, puis :

```powershell
cmd /c "powershell -NoProfile -ExecutionPolicy Bypass -File scripts\check-no-profile-path.ps1 -Path target\release\asciitect.exe 2>&1"
```

Attendu : une erreur, avec plusieurs centaines d'occurrences (374 lors de la sonde).

- [ ] **Step 4: poser le drapeau**

Ajouter à la fin de `scripts/toolchain.ps1` :

```powershell
# No file we ship may tell where its author keeps things: every build started from a shell that
# loaded this file maps the profile folder to "~" (check-no-profile-path.ps1 proves it worked).
# cargo keys its cache on this setting, so every build of verify.ps1 must get the same one: it is
# set here, once, for the whole shell. A cargo command typed in another shell rebuilds everything.
$remap = "--remap-path-prefix=$env:USERPROFILE=~"
$flags = @($env:CARGO_ENCODED_RUSTFLAGS -split [char]0x1f | Where-Object { $_ })
if ($flags -notcontains $remap) { $env:CARGO_ENCODED_RUSTFLAGS = ($flags + $remap) -join [char]0x1f }
```

`CARGO_ENCODED_RUSTFLAGS` et non `RUSTFLAGS` : ses arguments sont séparés par le caractère
0x1F, donc un chemin de profil qui contient une espace reste un seul argument.

- [ ] **Step 5: un profil avec une espace reste un seul argument**

Depuis l'outil PowerShell, à la racine du dépôt (un processus à part : le faux profil n'en
sort pas) :

```powershell
powershell -NoProfile -ExecutionPolicy Bypass -Command { $env:USERPROFILE = 'C:\Users\Jean Dupont'; Remove-Item Env:CARGO_ENCODED_RUSTFLAGS -ErrorAction SilentlyContinue; . .\scripts\toolchain.ps1; . .\scripts\toolchain.ps1; if ($env:CARGO_ENCODED_RUSTFLAGS -ceq '--remap-path-prefix=C:\Users\Jean Dupont=~') { 'OK one argument, set once' } else { 'WRONG: ' + $env:CARGO_ENCODED_RUSTFLAGS } }
```

Attendu : `OK one argument, set once` (le fichier chargé deux fois ne double pas le drapeau).
Une ligne `'vswhere.exe' n'est pas reconnu…` peut précéder : elle vient du reste de
`toolchain.ps1` et ne compte pas. Commande essayée telle quelle en écrivant ce plan.

- [ ] **Step 6: le vrai programme est propre**

`cargo build --release --locked -p asciitect_app` (tout se recompile une fois : le réglage a
changé), puis le contrôle de l'étape 3.
Attendu : `No user profile path in asciitect.exe`.

- [ ] **Step 7: l'installateur refuse un programme qui garde le chemin**

Dans `packaging/build-installer.ps1`, juste après le bloc qui se termine par
`throw 'This release program was not approved: run verify.ps1 -Installer.'` et son `}` :

```powershell
# Nothing in the installer may tell where its author keeps things.
& (Join-Path $root 'scripts/check-no-profile-path.ps1') -Path $exe
```

- [ ] **Step 8: vérifier**

`verify.ps1` (sans option). Attendu : `PASS`. La première exécution recompile tout (compter
6 à 8 minutes), les suivantes retrouvent leur cache.

- [ ] **Step 9: commit**

```bash
git add scripts/check-no-profile-path.ps1 scripts/toolchain.ps1 packaging/build-installer.ps1
git commit -m "build: no published file carries the path of the user profile"
```

---

### Task 2: les crédits couvrent aussi la version web

**Files:**
- Modify: `scripts/notices.ps1:1`, `:131-147`, `:155`
- Modify: `packaging/THIRD-PARTY-NOTICES.txt` (régénéré)

**Interfaces:**
- Consumes: rien.
- Produces: `packaging/THIRD-PARTY-NOTICES.txt` crédite toute crate embarquée dans le
  programme Windows **ou** dans la version web ; `scripts/notices.ps1 -Check` le contrôle.

- [ ] **Step 1: constater le manque**

```bash
grep -a -c "^=== " packaging/THIRD-PARTY-NOTICES.txt; grep -a -c "^=== web-sys " packaging/THIRD-PARTY-NOTICES.txt
```

Attendu : `148` puis `0` — `web-sys`, embarquée dans la version web, n'est pas créditée.

- [ ] **Step 2: traiter les deux cibles**

Dans `scripts/notices.ps1`, la première ligne devient :

```powershell
# Builds packaging/THIRD-PARTY-NOTICES.txt from what the Windows program and the browser build embed.
```

Le bloc qui va de `$metadata = cargo metadata …` jusqu'à la fin de la boucle
`while ($queue.Count -gt 0) { … }` (17 lignes) est remplacé par :

```powershell
    # One list for the two programs that are published: a crate built into either is credited.
    $packages = @{}
    $visited = New-Object 'System.Collections.Generic.HashSet[string]'
    foreach ($platform in 'x86_64-pc-windows-msvc', 'wasm32-unknown-unknown') {
        $metadata = cargo metadata --locked --format-version 1 --filter-platform $platform | ConvertFrom-Json
        if ($LASTEXITCODE -ne 0) { throw 'Cannot inspect dependency licenses' }
        $nodes = @{}
        foreach ($package in $metadata.packages) { $packages[$package.id] = $package }
        foreach ($node in $metadata.resolve.nodes) { $nodes[$node.id] = $node }
        $app = $metadata.packages | Where-Object { $_.name -eq 'asciitect_app' }
        $queue = New-Object 'System.Collections.Generic.Queue[string]'
        $queue.Enqueue($app.id)
        $reached = New-Object 'System.Collections.Generic.HashSet[string]'
        while ($queue.Count -gt 0) {
            $id = $queue.Dequeue()
            if (-not $reached.Add($id)) { continue }
            [void]$visited.Add($id)
            foreach ($dep in $nodes[$id].deps) {
                if (@($dep.dep_kinds | Where-Object { $_.kind -ne 'dev' }).Count -gt 0) { $queue.Enqueue($dep.pkg) }
            }
        }
    }
```

Et la ligne du titre de section devient :

```powershell
    [void]$text.Append("Rust crates built into the Windows program or into the browser build`n")
```

Rien d'autre ne change : le tri, les textes, la liste `$textless` et ses deux garde-fous
restent tels quels.

- [ ] **Step 3: régénérer**

```powershell
cmd /c "powershell -NoProfile -ExecutionPolicy Bypass -File scripts\notices.ps1 2>&1"
```

Attendu : `Third-party notices written: 165 crates`. Si la commande s'arrête sur
`Crate ships no license text: …`, suivre son message (lire la licence de la crate, l'ajouter
à `$textless`) ; ce n'était pas nécessaire lors de l'essai.

- [ ] **Step 4: contrôler**

```powershell
cmd /c "powershell -NoProfile -ExecutionPolicy Bypass -File scripts\notices.ps1 -Check 2>&1"
```

```bash
grep -a -c "^=== web-sys \|^=== wasm-bindgen \|^=== js-sys " packaging/THIRD-PARTY-NOTICES.txt
```

Attendu : `Third-party notices are current: 165 crates`, puis `3`.

- [ ] **Step 5: commit**

```bash
git add scripts/notices.ps1 packaging/THIRD-PARTY-NOTICES.txt
git commit -m "build(notices): credit what the browser build embeds too"
```

---

### Task 3: le logiciel démarre dans une page

**Files:**
- Modify: `crates/asciitect_app/Cargo.toml` (après le bloc `rfd`), `Cargo.lock`
- Modify: `crates/asciitect_app/src/main.rs:52-54` (le `main` vide de la cible web)
- Modify: `crates/asciitect_app/src/app.rs:51` et `:264`
- Modify: `crates/asciitect_app/src/fonts.rs:43`
- Create: `packaging/web/index.html`
- Create: `packaging/build-web.ps1`
- Modify: `verify.ps1:21-27`

**Interfaces:**
- Consumes: `scripts/check-no-profile-path.ps1 -Path <fichier>` (tâche 1) ;
  `packaging/THIRD-PARTY-NOTICES.txt` (tâche 2) ; `asciitect_app::App::new()`,
  `App::window_title(&self) -> &str`, `asciitect_app::theme::apply(&egui::Context)`.
- Produces: `packaging/build-web.ps1` fabrique `packaging/out/web/` (`index.html`,
  `asciitect.js`, `asciitect_bg.wasm`, `LICENSE`, `THIRD-PARTY-NOTICES.txt`). La page porte
  `<body data-state="…">` avec les valeurs `loading`, `running`, `unsupported`, `stopped` ;
  le canevas a l'identifiant `asciitect_canvas`, les panneaux la classe `panel` et les
  identifiants `loading`, `unsupported`, `stopped`, le bouton l'identifiant `reload`. Le
  titre de l'onglet est `App::window_title()`. Dans `main.rs`, module privé `web` avec
  `pub fn start()` et `fn set_state(state: &str)`.

- [ ] **Step 1: constater l'état de départ**

`cargo clippy --locked --target wasm32-unknown-unknown -p asciitect_app -- -D warnings`

Attendu : deux erreurs `clippy::derivable_impls` (`app.rs:51`, `fonts.rs:43`) — le code de la
cible web n'a jamais été relu par `clippy`.

- [ ] **Step 2: rendre la cible web propre pour `clippy`**

Sur la cible web, les champs réservés au bureau disparaissent et ces deux `impl Default`
deviennent dérivables ; sur le bureau ils ne le sont pas. Dans
`crates/asciitect_app/src/app.rs`, juste au-dessus de `impl Default for App {` :

```rust
// Derivable only in the browser build, where the desktop-only fields are absent.
#[cfg_attr(target_arch = "wasm32", allow(clippy::derivable_impls))]
```

Les deux mêmes lignes dans `crates/asciitect_app/src/fonts.rs`, juste au-dessus de
`impl Default for FontPanel {`.

Relancer la commande de l'étape 1. Attendu : aucun avertissement.

- [ ] **Step 3: déclarer les dépendances de la cible web**

Dans `crates/asciitect_app/Cargo.toml`, après le bloc
`[target.'cfg(not(target_arch = "wasm32"))'.dependencies]` et sa ligne `rfd` :

```toml
# The browser build (lot 5 b): talks to the page through the browser's own interfaces.
# All four are already in Cargo.lock through eframe.
[target.'cfg(target_arch = "wasm32")'.dependencies]
log = "0.4"
wasm-bindgen = "0.2.129"
wasm-bindgen-futures = "0.4"
web-sys = { version = "0.3", features = ["Document", "Element", "EventTarget", "HtmlCanvasElement", "HtmlElement", "KeyboardEvent", "Navigator", "Window"] }
```

(`wasm-bindgen`, `EventTarget`, `KeyboardEvent` et `Navigator` servent à la tâche 5.)

Mettre `Cargo.lock` à jour : `cargo metadata --format-version 1 > $null` (sans `--locked`),
puis `git diff --stat Cargo.lock`.
Attendu : `1 file changed, 4 insertions(+)` — quatre noms ajoutés à la liste de dépendances
d'`asciitect_app`, aucun paquet nouveau. Tout autre changement de `Cargo.lock` est une
erreur : l'annuler et s'arrêter.

- [ ] **Step 4: ne plus envoyer le titre à une fenêtre qui n'existe pas**

Dans `crates/asciitect_app/src/app.rs`, fonction `window`, la ligne
`ctx.send_viewport_cmd(ViewportCommand::Title(title.clone()));` devient :

```rust
            // The browser build sets the tab title itself: eframe's web backend only warns here.
            #[cfg(not(target_arch = "wasm32"))]
            ctx.send_viewport_cmd(ViewportCommand::Title(title.clone()));
```

- [ ] **Step 5: le point d'entrée**

Dans `crates/asciitect_app/src/main.rs`, remplacer la fin du fichier (le commentaire
`/// The browser build gets its entry point with the web release (lot 5).` et le
`fn main() {}` de la cible web) par :

```rust
// ---- Browser build (lot 5 b) -------------------------------------------------------------
// The page `index.html` owns the canvas and every message; this code only drives the canvas
// and tells the page in which state it is (`<body data-state="...">`).

#[cfg(target_arch = "wasm32")]
fn main() {
    web::start();
}

#[cfg(target_arch = "wasm32")]
mod web {
    use asciitect_app::{App, theme};
    use eframe::wasm_bindgen::{JsCast as _, JsValue};
    use eframe::{WebGlContextOption, WebOptions, WebRunner, egui};

    const CANVAS_ID: &str = "asciitect_canvas";

    pub fn start() {
        // Before eframe installs its own hook (it chains to this one), so that even a panic
        // during start-up replaces the canvas with the stop panel.
        std::panic::set_hook(Box::new(chain_panic_hook(std::panic::take_hook())));
        eframe::WebLogger::init(log::LevelFilter::Warn).ok();
        wasm_bindgen_futures::spawn_local(async {
            if let Err(error) = run().await {
                // No WebGL 2 (or no WebGL at all): there is no degraded rendering to fall back on.
                log::warn!("Asciitect cannot start: {error:?}");
                set_state("unsupported");
            }
        });
    }

    async fn run() -> Result<(), JsValue> {
        let canvas = web_sys::window()
            .and_then(|window| window.document())
            .and_then(|document| document.get_element_by_id(CANVAS_ID))
            .and_then(|element| element.dyn_into::<web_sys::HtmlCanvasElement>().ok())
            .ok_or_else(|| JsValue::from_str("the page has no canvas"))?;
        let options = WebOptions {
            webgl_context_option: WebGlContextOption::WebGl2,
            ..Default::default()
        };
        WebRunner::new()
            .start(
                canvas,
                options,
                Box::new(|creation| {
                    // The tab has no window theme to follow: without this, egui sends `SetTheme`
                    // and eframe's web backend logs a warning.
                    creation
                        .egui_ctx
                        .options_mut(|o| o.sync_window_theme = false);
                    theme::apply(&creation.egui_ctx);
                    Ok(Box::new(WebApp {
                        app: App::new(),
                        tab_title: String::new(),
                        first_frame: true,
                    }))
                }),
            )
            .await
    }

    /// The desktop application, plus what only a page has: a tab title and a loading state.
    struct WebApp {
        app: App,
        tab_title: String,
        first_frame: bool,
    }

    impl eframe::App for WebApp {
        fn ui(&mut self, ui: &mut egui::Ui, frame: &mut eframe::Frame) {
            eframe::App::ui(&mut self.app, ui, frame);
            let title = self.app.window_title();
            if title != self.tab_title {
                if let Some(document) = web_sys::window().and_then(|window| window.document()) {
                    document.set_title(title);
                }
                self.tab_title = title.to_owned();
            }
            if std::mem::take(&mut self.first_frame) {
                // The page drops its loading text.
                set_state("running");
            }
        }
    }

    /// Tells the page which of its panels to show (the markup and style live in `index.html`).
    fn set_state(state: &str) {
        let body = web_sys::window()
            .and_then(|window| window.document())
            .and_then(|document| document.body());
        if let Some(body) = body {
            let _ = body.set_attribute("data-state", state);
        }
    }

    type PanicHook = Box<dyn Fn(&std::panic::PanicHookInfo<'_>) + Sync + Send + 'static>;

    /// A hook that shows the stop panel, then lets the previous hook do its work.
    fn chain_panic_hook(
        previous: PanicHook,
    ) -> impl Fn(&std::panic::PanicHookInfo<'_>) + Sync + Send + 'static {
        move |info| {
            set_state("stopped");
            previous(info);
        }
    }
}
```

`cargo fmt --all`, puis la commande `clippy` de l'étape 1. Attendu : aucun avertissement.

- [ ] **Step 6: la page**

`packaging/web/index.html` (UTF-8 sans BOM, fins de ligne LF) :

```html
<!doctype html>
<html lang="en">
<head>
  <meta charset="utf-8">
  <link rel="icon" href="data:,">
  <meta name="viewport" content="width=device-width, initial-scale=1">
  <title>Asciitect</title>
  <style>
    html, body { margin: 0; height: 100%; overflow: hidden; background: #0d1117; color: #e6edf3;
                 font: 16px/1.4 system-ui, sans-serif; }
    canvas { display: block; width: 100%; height: 100%; }
    .panel { position: fixed; inset: 0; display: none; flex-direction: column; align-items: center;
             justify-content: center; gap: 16px; padding: 16px; text-align: center; }
    button { font: inherit; color: inherit; background: #1c232c; border: 1px solid #3d4856;
             border-radius: 6px; padding: 8px 20px; cursor: pointer; }
    /* The program (main.rs) sets data-state; this is the only place that decides what shows. */
    body[data-state="loading"] #loading { display: flex; }
    body[data-state="unsupported"] #unsupported { display: flex; }
    body[data-state="stopped"] #stopped { display: flex; }
    body[data-state="unsupported"] canvas, body[data-state="stopped"] canvas { display: none; }
  </style>
  <noscript>
    <style>
      #loading { display: none !important; }
      #unsupported { display: flex !important; }
      canvas { display: none; }
    </style>
  </noscript>
</head>
<body data-state="loading">
  <canvas id="asciitect_canvas"></canvas>
  <div id="loading" class="panel">Loading Asciitect…</div>
  <div id="unsupported" class="panel">This browser cannot run Asciitect. The desktop app can.</div>
  <div id="stopped" class="panel">
    <div>Asciitect stopped. Unsaved changes are lost.</div>
    <button type="button" id="reload">Reload</button>
  </div>
  <script type="module">
    import init from './asciitect.js';
    document.getElementById('reload').addEventListener('click', () => location.reload());
    // A trap that is not a panic (abort, out of memory) never reaches the program's panic hook:
    // the browser reports it as an uncaught WebAssembly.RuntimeError, which stops the page too.
    const stop = () => { document.body.dataset.state = 'stopped'; };
    addEventListener('error', (event) => { if (event.error instanceof WebAssembly.RuntimeError) stop(); });
    addEventListener('unhandledrejection', (event) => { if (event.reason instanceof WebAssembly.RuntimeError) stop(); });
    try {
      // Runs the program's main(): it starts the application and returns at once.
      await init();
    } catch (error) {
      // The program could not even be loaded (no WebAssembly, file missing), unless it stopped by itself.
      console.warn('Asciitect could not be loaded:', error);
      if (document.body.dataset.state === 'loading') document.body.dataset.state = 'unsupported';
    }
  </script>
</body>
</html>
```

`<link rel="icon" href="data:,">` n'est pas décoratif : sans lui le navigateur demande
`/favicon.ico`, reçoit une erreur 404 et l'écrit dans la console.

- [ ] **Step 7: la fabrication**

`packaging/build-web.ps1` :

```powershell
# Builds packaging/out/web/, the folder that goes on a web server: the page, the program and its
# credits, with relative paths only. Needs wasm-bindgen at the version of Cargo.lock.
$ErrorActionPreference = 'Stop'
$root = Split-Path -Parent $PSScriptRoot
# PITFALL: never run cargo from Git Bash on Windows; its link.exe shadows MSVC.
. (Join-Path $root 'scripts/toolchain.ps1')
# The tool that cuts the program for the browser must be the version of the library inside it.
$lock = [IO.File]::ReadAllText((Join-Path $root 'Cargo.lock'))
$entry = [regex]::Match($lock, '(?m)^name = "wasm-bindgen"\r?\nversion = "([^"]+)"')
if (-not $entry.Success) { throw 'wasm-bindgen is not in Cargo.lock.' }
$wanted = $entry.Groups[1].Value
$install = "cargo install wasm-bindgen-cli --version $wanted --locked --force"
if (-not (Get-Command wasm-bindgen -ErrorAction SilentlyContinue)) { throw "wasm-bindgen $wanted is required: run $install" }
$have = [regex]::Match((wasm-bindgen --version | Out-String), '\d+\.\d+\.\d+').Value
if ($have -ne $wanted) { throw "wasm-bindgen $have is installed, Cargo.lock needs $wanted : run $install" }
if ((rustup target list --installed) -notcontains 'wasm32-unknown-unknown') {
    throw 'Missing Rust target: run rustup target add wasm32-unknown-unknown'
}
# A failed build leaves no folder behind that could be published by mistake.
$out = Join-Path $PSScriptRoot 'out/web'
if (Test-Path -LiteralPath $out) { Remove-Item -LiteralPath $out -Recurse -Force }
try {
    cargo build --locked --release --target wasm32-unknown-unknown -p asciitect_app --bin asciitect
    if ($LASTEXITCODE -ne 0) { throw 'Web build failed' }
    $work = Join-Path $root 'target/web-bindgen'
    if (Test-Path -LiteralPath $work) { Remove-Item -LiteralPath $work -Recurse -Force }
    wasm-bindgen --target web --no-typescript --out-dir $work --out-name asciitect (Join-Path $root 'target/wasm32-unknown-unknown/release/asciitect.wasm')
    if ($LASTEXITCODE -ne 0) { throw 'wasm-bindgen failed' }
    [void](New-Item -ItemType Directory -Force $out)
    Copy-Item -LiteralPath (Join-Path $PSScriptRoot 'web/index.html') $out
    Copy-Item -LiteralPath (Join-Path $work 'asciitect.js') $out
    Copy-Item -LiteralPath (Join-Path $work 'asciitect_bg.wasm') $out
    Copy-Item -LiteralPath (Join-Path $root 'LICENSE') $out
    Copy-Item -LiteralPath (Join-Path $PSScriptRoot 'THIRD-PARTY-NOTICES.txt') $out
    # A debug build is about 29 MiB: this is the sign that the wrong one was built.
    $size = (Get-Item -LiteralPath (Join-Path $out 'asciitect_bg.wasm')).Length
    if ($size -gt 8MB) { throw "asciitect_bg.wasm is $([math]::Round($size / 1MB, 1)) MiB, over the 8 MiB limit: is it a debug build?" }
    foreach ($file in 'asciitect_bg.wasm', 'asciitect.js', 'index.html') {
        & (Join-Path $root 'scripts/check-no-profile-path.ps1') -Path (Join-Path $out $file)
    }
} catch {
    if (Test-Path -LiteralPath $out) { Remove-Item -LiteralPath $out -Recurse -Force }
    throw
}
Write-Output "Web folder: packaging/out/web ($([math]::Round($size / 1MB, 2)) MiB program)"
```

- [ ] **Step 8: fabriquer**

```powershell
cmd /c "powershell -NoProfile -ExecutionPolicy Bypass -File packaging\build-web.ps1 > %TEMP%\asciitect-web.txt 2>&1"; Get-Content "$env:TEMP\asciitect-web.txt" -Tail 12; Get-ChildItem packaging\out\web | Select-Object Name, Length
```

Attendu : trois lignes `No user profile path in …`, puis
`Web folder: packaging/out/web (5.5x MiB program)`, et les cinq fichiers (`asciitect.js`
~75 Ko, `asciitect_bg.wasm` ~5,8 Mo, `index.html`, `LICENSE`, `THIRD-PARTY-NOTICES.txt`).

- [ ] **Step 9: rattacher à `verify.ps1`**

Dans `verify.ps1`, remplacer les lignes 21 à 27 (du commentaire
`# Everything but the command line must stay portable to the browser.` jusqu'au
`if ($LASTEXITCODE -ne 0) { exit 1 }` qui suit `cargo build --locked --target wasm32-…`) par :

```powershell
    # The browser build: its own code is linted for its own target, then the folder that goes
    # online is built (packaging/out/web).
    cargo clippy --locked --target wasm32-unknown-unknown -p asciitect_app -- -D warnings
    if ($LASTEXITCODE -ne 0) { exit 1 }
    & (Join-Path $PSScriptRoot 'packaging/build-web.ps1')
```

`build-web.ps1` contrôle lui-même la cible `wasm32-unknown-unknown` ; sa compilation
`--release` remplace l'ancienne compilation de mise au point des quatre crates.

- [ ] **Step 10: vérifier, puis commit**

`verify.ps1`. Attendu : `PASS`, précédé de la ligne `Web folder: packaging/out/web (…)`.

```bash
git add Cargo.lock crates/asciitect_app/Cargo.toml crates/asciitect_app/src/main.rs crates/asciitect_app/src/app.rs crates/asciitect_app/src/fonts.rs packaging/web/index.html packaging/build-web.ps1 verify.ps1
git commit -m "feat(web): Asciitect starts in a browser tab, built by verify.ps1"
```

- [ ] **Step 11: le garde-fou de taille mord**

Dans `packaging/build-web.ps1`, remplacer provisoirement `8MB` par `1MB` (la condition
seule ; le texte du message ne change pas), relancer la commande de l'étape 8.
Attendu : une erreur `asciitect_bg.wasm is 5.5 MiB, over the 8 MiB limit: is it a debug
build?`, et `packaging\out\web` n'existe plus. Puis `git checkout -- packaging/build-web.ps1` et
relancer l'étape 8 pour retrouver le dossier.

---

### Task 4: le banc d'essai dans Edge

**Files:**
- Create: `packaging/web-bench/cdp.mjs`
- Create: `packaging/web-bench/bench.mjs`
- Create: `packaging/test-web.ps1`
- Modify: `verify.ps1` (après l'appel de `build-web.ps1`)

**Interfaces:**
- Consumes: le dossier `packaging/out/web/` et les repères de la page (tâche 3) :
  `document.body.dataset.state`, `#asciitect_canvas`, `.panel`, `#reload`, `document.title`.
- Produces: `packaging/test-web.ps1` (échoue si un contrôle échoue). Dans `cdp.mjs` : classe
  `Browser` (`Browser.launch({flags})`, `openPage()`, `goto(url)`, `eval(expression)`,
  `send(method, params)`, `waitFor(method, timeout)`, `screenshot(path, {clip})`,
  `close()`, champs `console`, `requests`, `targetId`) et `sleep(ms)`. Dans `bench.mjs` :
  `scenario(name, options, run)`, `check(name, ok, detail)`, `waitState(b, wanted)`,
  `panels(b)`, `noisy(b)`, `strays(b)`, `settled(b)`, `press(b, key, code, vk, modifiers,
  text)`, `letter(b, ch, modifiers)`, `stroke(b)`, constantes `CTRL`, `MESSAGE`, `STOPPED`,
  `main` (le serveur). La tâche 5 ajoute un scénario avec ces noms.

- [ ] **Step 1: le client du port de débogage**

`packaging/web-bench/cdp.mjs` :

```js
// A dependency-free Chrome DevTools Protocol client for Node 22 or later (built-in WebSocket).
// Launches a headless Edge with a throwaway profile, attaches to one page, and records what the
// page writes to the console and which addresses it asks for.
import { spawn } from 'node:child_process';
import { existsSync, mkdtempSync, readFileSync, rmSync, writeFileSync } from 'node:fs';
import { tmpdir } from 'node:os';
import { join } from 'node:path';

export const sleep = (ms) => new Promise((r) => setTimeout(r, ms));

const EDGE_CANDIDATES = [
  'C:\\Program Files (x86)\\Microsoft\\Edge\\Application\\msedge.exe',
  'C:\\Program Files\\Microsoft\\Edge\\Application\\msedge.exe',
];

export class Browser {
  static async launch({ flags = [] } = {}) {
    const exe = EDGE_CANDIDATES.find(existsSync);
    if (!exe) throw new Error('Microsoft Edge is required for the browser bench.');
    const profile = mkdtempSync(join(tmpdir(), 'asciitect-bench-'));
    const args = [
      '--headless=new', '--remote-debugging-port=0', `--user-data-dir=${profile}`,
      '--no-first-run', '--no-default-browser-check', '--window-size=1280,800', ...flags, 'about:blank',
    ];
    const child = spawn(exe, args, { stdio: 'ignore' });
    const portFile = join(profile, 'DevToolsActivePort');
    for (let i = 0; i < 100 && !existsSync(portFile); i++) await sleep(100);
    if (!existsSync(portFile)) throw new Error('Edge did not open a debugging port');
    const [port, path] = readFileSync(portFile, 'utf8').trim().split(/\r?\n/);
    const browser = new Browser(child, profile);
    await browser.connect(`ws://127.0.0.1:${port}${path}`);
    return browser;
  }

  constructor(child, profile) {
    this.child = child; this.profile = profile;
    this.nextId = 1; this.pending = new Map(); this.handlers = [];
    /** Console entries of the page: { level, text }. Graphics errors come as warnings. */
    this.console = [];
    /** Every address the page asked for. */
    this.requests = [];
  }

  connect(url) {
    return new Promise((resolve, reject) => {
      this.ws = new WebSocket(url);
      this.ws.onopen = resolve;
      this.ws.onerror = () => reject(new Error('websocket error'));
      this.ws.onmessage = (event) => {
        const msg = JSON.parse(event.data);
        if (msg.id) {
          const p = this.pending.get(msg.id); this.pending.delete(msg.id);
          if (msg.error) p.reject(new Error(`${p.method}: ${msg.error.message}`)); else p.resolve(msg.result);
        } else {
          this.record(msg);
          for (const h of this.handlers) h(msg);
        }
      };
    });
  }

  record(msg) {
    const p = msg.params;
    if (msg.method === 'Runtime.consoleAPICalled') {
      this.console.push({ level: p.type, text: p.args.map((a) => a.value ?? a.description ?? '').join(' ') });
    } else if (msg.method === 'Runtime.exceptionThrown') {
      const d = p.exceptionDetails;
      this.console.push({ level: 'exception', text: d.exception?.description ?? d.text });
    } else if (msg.method === 'Log.entryAdded') {
      this.console.push({ level: 'log:' + p.entry.level, text: p.entry.text + (p.entry.url ? ` (${p.entry.url})` : '') });
    } else if (msg.method === 'Network.requestWillBeSent') {
      this.requests.push(p.request.url);
    }
  }

  send(method, params = {}, sessionId = this.sessionId) {
    const id = this.nextId++;
    return new Promise((resolve, reject) => {
      this.pending.set(id, { resolve, reject, method });
      this.ws.send(JSON.stringify({ id, method, params, ...(sessionId ? { sessionId } : {}) }));
    });
  }

  /** Waits for the first event named `method` after this call. */
  waitFor(method, timeout = 10000) {
    return new Promise((resolve, reject) => {
      const t = setTimeout(() => reject(new Error(`timeout waiting for ${method}`)), timeout);
      const h = (msg) => {
        if (msg.method !== method) return;
        clearTimeout(t); this.handlers = this.handlers.filter((x) => x !== h); resolve(msg.params);
      };
      this.handlers.push(h);
    });
  }

  async openPage() {
    const { targetId } = await this.send('Target.createTarget', { url: 'about:blank' }, undefined);
    const { sessionId } = await this.send('Target.attachToTarget', { targetId, flatten: true }, undefined);
    this.sessionId = sessionId; this.targetId = targetId;
    await Promise.all([this.send('Runtime.enable'), this.send('Log.enable'), this.send('Page.enable'), this.send('Network.enable')]);
    // A background target reports a hidden, unfocused document: eframe then skips its frames and ignores keys.
    await this.send('Emulation.setFocusEmulationEnabled', { enabled: true });
    await this.send('Page.bringToFront');
  }

  async goto(url) {
    const loaded = this.waitFor('Page.loadEventFired', 30000).catch(() => {});
    const nav = await this.send('Page.navigate', { url });
    if (nav.errorText) throw new Error(`cannot open ${url}: ${nav.errorText}`);
    await loaded;
  }

  /** Evaluates an expression in the page, awaits a promise, returns the value. */
  async eval(expression) {
    const r = await this.send('Runtime.evaluate', { expression, returnByValue: true, awaitPromise: true });
    if (r.exceptionDetails) throw new Error('eval: ' + (r.exceptionDetails.exception?.description ?? r.exceptionDetails.text));
    return r.result.value;
  }

  /** A PNG of the page (or of `clip`), written to `path` when one is given. */
  async screenshot(path, { clip } = {}) {
    const { data } = await this.send('Page.captureScreenshot', { format: 'png', ...(clip ? { clip: { scale: 1, ...clip } } : {}) });
    const png = Buffer.from(data, 'base64');
    if (path) writeFileSync(path, png);
    return png;
  }

  async close() {
    try { await this.send('Browser.close', {}, undefined); } catch { /* already gone */ }
    try { this.ws.close(); } catch { /* ignore */ }
    await sleep(500);
    try { this.child.kill(); } catch { /* ignore */ }
    await sleep(500);
    try { rmSync(this.profile, { recursive: true, force: true }); } catch { /* a locked profile is harmless */ }
  }
}
```

- [ ] **Step 2: le banc et ses scénarios**

`packaging/web-bench/bench.mjs` :

```js
// Tries the folder built by packaging/build-web.ps1 in a headless Edge.
// Usage: node bench.mjs <site-dir>. Exit code 0 when every check passes.
//
// The page is read only through what a person could see: its state, the tab title, the console,
// the picture. Nothing in the program exists for this bench.
// Never send Ctrl+C, Ctrl+X or Ctrl+V here: a headless Edge writes to the real clipboard.
import { createHash } from 'node:crypto';
import { existsSync, readFileSync, statSync } from 'node:fs';
import { createServer } from 'node:http';
import { extname, join, resolve } from 'node:path';
import { Browser, sleep } from './cdp.mjs';

const site = resolve(process.argv[2] ?? '.');
if (!existsSync(join(site, 'asciitect_bg.wasm'))) {
  console.error('usage: node bench.mjs <folder built by packaging/build-web.ps1>');
  process.exit(2);
}
// A hung browser must not hang verify.ps1.
setTimeout(() => { console.error('FAIL the bench did not finish in 4 minutes'); process.exit(1); }, 240000).unref();

export const MESSAGE = 'This browser cannot run Asciitect. The desktop app can.';
export const STOPPED = 'Asciitect stopped. Unsaved changes are lost. Reload';
export const CTRL = 2;
const VIEW = { x: 0, y: 0, width: 1280, height: 800 };
const TYPES = { '.html': 'text/html; charset=utf-8', '.js': 'text/javascript', '.wasm': 'application/wasm', '.txt': 'text/plain' };

/**
 * Serves `dir` on 127.0.0.1 under `prefix` only: a page that asks for an absolute path gets a 404,
 * as it would in a sub-folder of a real site. `hidden` names files that answer 404.
 */
function serve(dir, { prefix = '', hidden = [] } = {}) {
  const server = createServer((req, res) => {
    const path = decodeURIComponent(new URL(req.url, 'http://x').pathname);
    const inside = path.startsWith(prefix + '/') ? path.slice(prefix.length + 1) : null;
    const file = inside === null ? null : join(dir, inside === '' ? 'index.html' : inside);
    if (!file || !file.startsWith(dir) || hidden.includes(inside) || !existsSync(file) || !statSync(file).isFile()) {
      res.writeHead(404); res.end('not found'); return;
    }
    res.writeHead(200, { 'content-type': TYPES[extname(file)] ?? 'application/octet-stream', 'cache-control': 'no-store' });
    res.end(readFileSync(file));
  });
  return new Promise((ok) => server.listen(0, '127.0.0.1', () => {
    const origin = `http://127.0.0.1:${server.address().port}`;
    ok({ origin, url: origin + prefix, close: () => server.close() });
  }));
}

let failures = 0;
export function check(name, ok, detail = '') {
  if (!ok) failures++;
  console.log(`${ok ? 'PASS' : 'FAIL'} ${name}${detail ? '  ' + detail : ''}`);
}

/** Console entries that are not silence: warnings, errors, exceptions (graphics errors come as warnings). */
export const noisy = (b) => b.console.filter((m) => /warn|error|exception/.test(m.level)).map((m) => `${m.level}: ${m.text.slice(0, 160)}`);

/** Waits for body[data-state] to be one of `wanted`; the error tells what the page was instead. */
export async function waitState(b, wanted, timeout = 15000) {
  const list = [].concat(wanted);
  const t0 = Date.now();
  let seen;
  while (Date.now() - t0 < timeout) {
    try { seen = await b.eval('document.body.dataset.state'); } catch { /* page not ready */ }
    if (list.includes(seen)) return seen;
    await sleep(100);
  }
  throw new Error(`the page is "${seen}" after ${timeout} ms, expected ${list.join(' or ')}`);
}

/** The text of every message panel the page shows. */
export const panels = (b) => b.eval(`[...document.querySelectorAll('.panel')].filter((p) => getComputedStyle(p).display !== 'none').map((p) => p.innerText.replace(/\\s+/g, ' ').trim())`);
const canvasDisplay = (b) => b.eval(`getComputedStyle(document.getElementById('asciitect_canvas')).display`);

/** Tabs other than the bench's own: a browser shortcut that was not taken back opens one. */
export async function strays(b) {
  const { targetInfos } = await b.send('Target.getTargets', {}, undefined);
  return targetInfos.filter((t) => t.type === 'page' && t.targetId !== b.targetId && t.url !== 'about:blank').map((t) => t.url.slice(0, 60));
}

const picture = async (b) => createHash('sha1').update(await b.screenshot(null, { clip: { ...VIEW, scale: 0.5 } })).digest('hex');
/** The picture once it stopped changing (egui repaints on demand and animates). */
export async function settled(b) {
  let last = await picture(b);
  for (let i = 0; i < 25; i++) {
    await sleep(120);
    const now = await picture(b);
    if (now === last) return now;
    last = now;
  }
  return last;
}

export async function press(b, key, code, vk, modifiers = 0, text) {
  const base = { key, code, windowsVirtualKeyCode: vk, nativeVirtualKeyCode: vk, modifiers };
  await b.send('Input.dispatchKeyEvent', { type: text ? 'keyDown' : 'rawKeyDown', ...(text ? { text } : {}), ...base });
  await b.send('Input.dispatchKeyEvent', { type: 'keyUp', ...base });
}
/** A letter key; with a modifier it carries no text, as on a real keyboard. */
export const letter = (b, ch, modifiers = 0) => press(b, ch, 'Key' + ch.toUpperCase(), ch.toUpperCase().charCodeAt(0), modifiers, modifiers ? undefined : ch);

/** A pencil stroke across the canvas. */
export async function stroke(b) {
  await b.send('Input.dispatchMouseEvent', { type: 'mouseMoved', x: 330, y: 250, button: 'none' });
  await sleep(300);
  await b.send('Input.dispatchMouseEvent', { type: 'mousePressed', x: 330, y: 250, button: 'left', buttons: 1, clickCount: 1 });
  for (let i = 1; i <= 12; i++) await b.send('Input.dispatchMouseEvent', { type: 'mouseMoved', x: 330 + i * 15, y: 250 + i * 4, button: 'left', buttons: 1 });
  await b.send('Input.dispatchMouseEvent', { type: 'mouseReleased', x: 510, y: 298, button: 'left', clickCount: 1 });
  await sleep(500);
}

/** The folder as a site would hold it: in a sub-folder, never at the root. */
export const main = await serve(site, { prefix: '/some/sub-folder' });
const withoutProgram = await serve(site, { prefix: '/some/sub-folder', hidden: ['asciitect_bg.wasm'] });

/** Records every change of body[data-state] with what is displayed then, from before the page runs. */
const RECORDER = `(() => {
  window.__states = [];
  const snap = () => {
    const d = (id) => { const e = document.getElementById(id); return e ? getComputedStyle(e).display : 'absent'; };
    window.__states.push({ state: document.body && document.body.dataset.state, loading: d('loading'), canvas: d('asciitect_canvas') });
  };
  new MutationObserver(snap).observe(document, { attributes: true, subtree: true, attributeFilter: ['data-state'] });
  document.addEventListener('DOMContentLoaded', snap);
})()`;

/**
 * One Edge process per scenario: a stray tab or a dead page cannot spoil the next one.
 * `run` receives the browser once the page is loaded; an exception fails the scenario.
 */
export async function scenario(name, { flags = [], inject = [], scriptsOff = false, server = main } = {}, run) {
  console.log(`\n## ${name}`);
  let b;
  try {
    b = await Browser.launch({ flags });
    await b.openPage();
    for (const source of inject) await b.send('Page.addScriptToEvaluateOnNewDocument', { source });
    if (scriptsOff) await b.send('Emulation.setScriptExecutionDisabled', { value: true });
    await b.goto(`${server.url}/index.html`);
    await run(b);
  } catch (error) {
    check(`${name}: ran to the end`, false, String(error));
    if (b) console.log('   console:', JSON.stringify(noisy(b)));
  } finally {
    if (b) await b.close();
  }
}

await scenario('starts, draws, survives a reload and a resize', { inject: [RECORDER] }, async (b) => {
  await waitState(b, 'running');
  const states = await b.eval('window.__states');
  const first = states[0], last = states.at(-1);
  check('the loading text shows before the first frame', first.state === 'loading' && first.loading === 'flex', JSON.stringify(first));
  check('the loading text is gone once running', last.state === 'running' && last.loading === 'none', JSON.stringify(last));
  check('no message panel shows', (await panels(b)).length === 0, JSON.stringify(await panels(b)));
  check('the tab title is the window title', (await b.eval('document.title')) === 'Untitled \u2014 Asciitect', await b.eval('document.title'));
  check('the canvas shows and holds a WebGL 2 context', (await canvasDisplay(b)) === 'block' && (await b.eval(`document.getElementById('asciitect_canvas').getContext('webgl2') instanceof WebGL2RenderingContext`)));
  check('the console is silent: no error, no warning', noisy(b).length === 0, JSON.stringify(noisy(b)));
  const foreign = b.requests.filter((url) => !url.startsWith(main.url + '/') && !url.startsWith('data:'));
  check('the page asked only for its own files', foreign.length === 0 && b.requests.some((url) => url.endsWith('/asciitect_bg.wasm')), JSON.stringify(foreign));
  await stroke(b);
  check('a stroke puts the star in the tab title', (await b.eval('document.title')) === 'Untitled * \u2014 Asciitect', await b.eval('document.title'));
  // A smaller window: the software goes on.
  await b.send('Emulation.setDeviceMetricsOverride', { width: 900, height: 600, deviceScaleFactor: 1, mobile: false });
  await sleep(800);
  check('still running after a resize, console still silent', (await b.eval('document.body.dataset.state')) === 'running' && noisy(b).length === 0, JSON.stringify(noisy(b)));
  await b.send('Emulation.clearDeviceMetricsOverride');
  // F5: a clean new start, the drawing is gone (nothing guards it in this plan).
  const loaded = b.waitFor('Page.loadEventFired', 15000);
  await b.send('Page.reload');
  await loaded;
  await waitState(b, 'running');
  check('a reload starts again', (await b.eval('document.title')) === 'Untitled \u2014 Asciitect', await b.eval('document.title'));
  check('the console is still silent after the reload', noisy(b).length === 0, JSON.stringify(noisy(b)));
});

await scenario('a 150 % screen', { flags: ['--force-device-scale-factor=1.5'] }, async (b) => {
  await waitState(b, 'running');
  check('the screen really is at 150 %', (await b.eval('devicePixelRatio')) === 1.5, String(await b.eval('devicePixelRatio')));
  await stroke(b);
  check('a stroke lands on the canvas', (await b.eval('document.title')) === 'Untitled * \u2014 Asciitect', await b.eval('document.title'));
  check('the console is silent', noisy(b).length === 0, JSON.stringify(noisy(b)));
});

/** The page says it cannot run, instead of the software. */
async function unsupported(b) {
  check('the message replaces the software', JSON.stringify(await panels(b)) === JSON.stringify([MESSAGE]), JSON.stringify(await panels(b)));
  check('the canvas is hidden', (await canvasDisplay(b)) === 'none');
  check('nothing was thrown', !b.console.some((m) => m.level === 'exception'), JSON.stringify(noisy(b)));
}

// --disable-webgl2 removes WebGL 2 and leaves the older WebGL: this proves there is no fallback.
await scenario('a browser without WebGL 2', { flags: ['--disable-webgl2'] }, async (b) => {
  check('the older WebGL is there', await b.eval(`!!document.createElement('canvas').getContext('webgl')`));
  await waitState(b, 'unsupported');
  await unsupported(b);
});

await scenario('JavaScript switched off', { scriptsOff: true }, async (b) => {
  await sleep(800);
  await unsupported(b);
});

await scenario('the program file is missing', { server: withoutProgram }, async (b) => {
  await waitState(b, 'unsupported');
  check('the message replaces the software', JSON.stringify(await panels(b)) === JSON.stringify([MESSAGE]), JSON.stringify(await panels(b)));
  check('the canvas is hidden', (await canvasDisplay(b)) === 'none');
});

// No input makes the shipped program fail. Its glue does hand over the module's exports when
// init() is called again: an impossible allocation (4 GiB) then aborts it. That is a trap, not a
// panic; the panic hook itself is proved once, by hand (plan, task 6).
await scenario('the program stops: the panel shows, Reload starts again', {}, async (b) => {
  await waitState(b, 'running');
  await b.eval(`import('./asciitect.js').then(async (m) => { const wasm = await m.default(); setTimeout(() => { wasm.__wbindgen_malloc(0xffffff00, 1); }, 0); return true; })`);
  await waitState(b, 'stopped');
  check('the stop panel replaces the software', JSON.stringify(await panels(b)) === JSON.stringify([STOPPED]), JSON.stringify(await panels(b)));
  check('the canvas is hidden', (await canvasDisplay(b)) === 'none');
  const loaded = b.waitFor('Page.loadEventFired', 15000);
  await b.eval(`document.getElementById('reload').click()`).catch(() => { /* the page went away under the call */ });
  await loaded;
  await waitState(b, 'running');
  check('Reload starts the software again', (await panels(b)).length === 0);
});

main.close(); withoutProgram.close();
console.log(`\n${failures === 0 ? 'ALL CHECKS PASSED' : failures + ' CHECK(S) FAILED'}`);
process.exit(failures === 0 ? 0 : 1);
```

Les trois dernières lignes (`main.close()` … `process.exit`) restent **les dernières du
fichier** : la tâche 5 insère son scénario juste au-dessus.

- [ ] **Step 3: la commande**

`packaging/test-web.ps1` :

```powershell
# Tries the folder built by build-web.ps1 in a headless Edge, driven through its debugging port.
# Needs Node 22 or later (built-in WebSocket) and Microsoft Edge. Nothing is installed or downloaded.
$ErrorActionPreference = 'Stop'
$site = Join-Path $PSScriptRoot 'out/web'
if (-not (Test-Path -LiteralPath (Join-Path $site 'asciitect_bg.wasm'))) { throw 'No web folder: run packaging/build-web.ps1 first.' }
if (-not (Get-Command node -ErrorAction SilentlyContinue)) { throw 'Node.js 22 or later is required for the browser bench: install it from https://nodejs.org' }
$major = [int]([regex]::Match((node --version | Out-String), '\d+').Value)
if ($major -lt 22) { throw "Node.js $major is installed, the browser bench needs 22 or later." }
node (Join-Path $PSScriptRoot 'web-bench/bench.mjs') $site
if ($LASTEXITCODE -ne 0) { throw 'The browser bench failed.' }
Write-Output 'Browser bench: passed'
```

- [ ] **Step 4: lancer le banc**

```powershell
cmd /c "powershell -NoProfile -ExecutionPolicy Bypass -File packaging\test-web.ps1 > %TEMP%\asciitect-bench.txt 2>&1"; Get-Content "$env:TEMP\asciitect-bench.txt"
```

Attendu : six titres `## …`, que des lignes `PASS`, `ALL CHECKS PASSED`, puis
`Browser bench: passed`. Durée attendue : moins d'une minute.

Si une ligne dit `FAIL` : lire son détail. Les gestes repris des sondes (démarrage, trait,
`--disable-webgl2`, JavaScript coupé, fichier absent, arrêt provoqué) ont tourné tels quels :
leur échec désigne d'abord le logiciel ou la page. Les quatre contrôles nouveaux (requêtes de
la page, sous-chemin, 150 %, redimensionnement) n'ont jamais tourné : leur échec peut venir
du pilotage. Dans ce cas, corriger le pilotage sans affaiblir ce qui est contrôlé, et noter
la correction pour la section « État ». Ne jamais supprimer un contrôle pour faire passer le
banc.

- [ ] **Step 5: rattacher à `verify.ps1`**

Dans `verify.ps1`, juste après la ligne `& (Join-Path $PSScriptRoot 'packaging/build-web.ps1')` :

```powershell
    # The folder is tried for real in a headless Edge.
    & (Join-Path $PSScriptRoot 'packaging/test-web.ps1')
```

Et la deuxième ligne du fichier devient deux lignes :

```powershell
# It builds the browser folder and tries it in a headless Edge (needs wasm-bindgen, Node 22+, Edge).
# With -Installer, also builds the release program and its installer, and tests it for real.
```

- [ ] **Step 6: vérifier, puis commit**

`verify.ps1`. Attendu : `Browser bench: passed`, puis `PASS`.

```bash
git add packaging/web-bench/cdp.mjs packaging/web-bench/bench.mjs packaging/test-web.ps1 verify.ps1
git commit -m "test(web): verify.ps1 tries the browser folder in a headless Edge"
```

---

### Task 5: les raccourcis ne partent plus au navigateur

**Files:**
- Modify: `crates/asciitect_app/src/shortcuts.rs` (après `pub fn resolve`, et dans `mod tests`)
- Create: `crates/asciitect_app/src/web_keys.rs`
- Modify: `crates/asciitect_app/src/lib.rs` (liste des modules)
- Modify: `crates/asciitect_app/src/main.rs` (module `web`)
- Modify: `packaging/web-bench/bench.mjs` (un scénario, avant les trois dernières lignes)

**Interfaces:**
- Consumes: `shortcuts::resolve(key: Key, modifiers: Modifiers) -> Option<Action>` (existant) ;
  de la tâche 4 : `scenario`, `check`, `waitState`, `noisy`, `strays`, `settled`, `press`,
  `letter`, `stroke`, `CTRL` ; de la tâche 3 : le module `web` de `main.rs`.
- Produces: `shortcuts::belongs_to_page(key: Key, modifiers: Modifiers, names_a_character:
  bool) -> bool` ; `asciitect_app::web_keys::install()` et `web_keys::stop()` (cible web
  seulement).

- [ ] **Step 1: écrire le test de la règle**

Dans `crates/asciitect_app/src/shortcuts.rs`, à la fin de `mod tests` :

```rust
    #[test]
    fn the_page_keeps_its_shortcuts_from_the_browser() {
        // F1 and Ctrl+E are the browser's own (help site, address-bar search).
        assert!(belongs_to_page(Key::F1, Modifiers::NONE, false));
        assert!(belongs_to_page(Key::E, Modifiers::COMMAND, true));
        assert!(belongs_to_page(Key::Z, Modifiers::COMMAND, true));
        assert!(belongs_to_page(
            Key::S,
            Modifiers::COMMAND | Modifiers::SHIFT,
            true
        ));
        // Named keys of the table without a modifier.
        assert!(belongs_to_page(Key::Delete, Modifiers::NONE, false));
        assert!(belongs_to_page(Key::Escape, Modifiers::NONE, false));
        // Clipboard keys stay with the browser so that copy, cut and paste events are born.
        for key in [Key::C, Key::X, Key::V] {
            assert!(!belongs_to_page(key, Modifiers::COMMAND, true), "{key:?}");
        }
        // Plain characters stay with the browser: a text field needs the text they produce.
        for key in [Key::B, Key::E, Key::L, Key::X, Key::Equals, Key::Minus] {
            assert!(!belongs_to_page(key, Modifiers::NONE, true), "{key:?}");
        }
        // Keys outside the table are never taken.
        assert!(!belongs_to_page(Key::Q, Modifiers::COMMAND, true));
        assert!(!belongs_to_page(Key::F5, Modifiers::NONE, false));
        assert!(!belongs_to_page(Key::F1, Modifiers::ALT, false));
    }
```

- [ ] **Step 2: le voir échouer**

`cargo test -p asciitect_app --locked the_page_keeps_its_shortcuts`
Attendu : erreur de compilation, `cannot find function belongs_to_page`.

- [ ] **Step 3: la règle**

Dans `crates/asciitect_app/src/shortcuts.rs`, juste après la fonction `resolve` :

```rust
/// Whether the browser must be kept from acting on this key press: the table owns the key and
/// the browser has no business with it (F1 opens its help, Ctrl+E searches from the address bar).
///
/// Copy, cut and paste stay with the browser: it turns them into the clipboard events that
/// carry the text. A plain character key stays with it too: stopping its default action would
/// also stop the text the browser derives from it, which a text field needs. `names_a_character`
/// tells those keys (`"e"`) from the named ones (`"F1"`, `"Delete"`).
pub fn belongs_to_page(key: Key, modifiers: Modifiers, names_a_character: bool) -> bool {
    match resolve(key, modifiers) {
        None | Some(Action::Cut | Action::Copy | Action::Paste) => false,
        Some(_) => modifiers.command || !names_a_character,
    }
}
```

- [ ] **Step 4: le voir passer**

`cargo test -p asciitect_app --locked the_page_keeps_its_shortcuts`
Attendu : `test result: ok. 1 passed`.

- [ ] **Step 5: le banc d'abord — constater que F1 part au navigateur**

Dans `packaging/web-bench/bench.mjs`, juste au-dessus de la ligne
`main.close(); withoutProgram.close();` :

```js
// The shortcuts of the table reach Asciitect and nothing else: without the page's key listener,
// F1 opens the browser's help site in a new tab and Ctrl+E goes to the address bar.
await scenario('the shortcuts stay in the page', {}, async (b) => {
  await waitState(b, 'running');
  await sleep(500);
  const initial = await settled(b);
  await press(b, 'F1', 'F1', 112);
  check('F1 opens the help of Asciitect (the picture changes)', (await settled(b)) !== initial);
  check('F1 opened no browser tab', (await strays(b)).length === 0, JSON.stringify(await strays(b)));
  await press(b, 'Escape', 'Escape', 27);
  let back = false;
  for (let i = 0; i < 10 && !back; i++) { await sleep(300); back = (await settled(b)) === initial; }
  check('Escape closes it (the first picture is back)', back);
  await letter(b, 'e', CTRL);
  check('Ctrl+E opens the export dialog (the picture changes)', (await settled(b)) !== initial);
  check('Ctrl+E opened no browser tab', (await strays(b)).length === 0, JSON.stringify(await strays(b)));
  await press(b, 'Escape', 'Escape', 27);
  await settled(b);
  await stroke(b);
  check('a stroke puts the star in the tab title', (await b.eval('document.title')) === 'Untitled * \u2014 Asciitect', await b.eval('document.title'));
  await letter(b, 'z', CTRL); await sleep(400);
  check('Ctrl+Z undoes it (no star)', (await b.eval('document.title')) === 'Untitled \u2014 Asciitect', await b.eval('document.title'));
  await letter(b, 'y', CTRL); await sleep(400);
  check('Ctrl+Y redoes it (star)', (await b.eval('document.title')) === 'Untitled * \u2014 Asciitect', await b.eval('document.title'));
  // Plain letters still choose a tool: each of the eight gives its own picture.
  const seen = new Set();
  for (const ch of ['b', 'e', 'l', 'u', 'g', 'i', 'm', 't']) { await letter(b, ch); await sleep(300); seen.add(await settled(b)); }
  check('the eight tool letters give eight pictures', seen.size === 8, String(seen.size));
  check('the console is silent', noisy(b).length === 0, JSON.stringify(noisy(b)));
});
```

Relancer le banc (commande de la tâche 4, étape 4 ; le dossier `packaging/out/web` de la
tâche 3 suffit, rien n'est à recompiler).
Attendu : dans le nouveau scénario, `FAIL F1 opened no browser tab` avec l'adresse d'aide de
Microsoft, et `The browser bench failed.` — c'est le défaut à corriger.

- [ ] **Step 6: l'écouteur**

`crates/asciitect_app/src/web_keys.rs` :

```rust
//! Browser build only: takes the shortcuts of `shortcuts.rs` back from the browser.
//!
//! eframe calls `preventDefault` for a short fixed list of keys, so F1 (the browser's help
//! site) and Ctrl+E (address-bar search) would still reach the browser. One listener on the
//! window asks the shortcut table instead of keeping a second list.

use std::sync::atomic::{AtomicBool, Ordering};

use eframe::egui::{Key, Modifiers, os::OperatingSystem};
use wasm_bindgen::{JsCast as _, closure::Closure};
use web_sys::KeyboardEvent;

use crate::shortcuts::belongs_to_page;

/// Set by the panic hook: the page is dead, its listener must do nothing more.
static STOPPED: AtomicBool = AtomicBool::new(false);

/// Listens to every key press, before any element sees it (capture phase on the window).
///
/// The window, not the canvas: eframe stops the propagation of the keys it handles, so a
/// bubbling listener on the document would never hear them. The capture phase runs first
/// whichever element has the focus (canvas, eframe's hidden text field, a dialog layer).
pub fn install() {
    let Some(window) = web_sys::window() else {
        return;
    };
    let user_agent = window.navigator().user_agent().unwrap_or_default();
    let mac = OperatingSystem::from_user_agent(&user_agent).is_mac();
    let listener = Closure::<dyn FnMut(KeyboardEvent)>::new(move |event: KeyboardEvent| {
        if STOPPED.load(Ordering::Relaxed) {
            return;
        }
        let key = event.key();
        let Some(egui_key) = Key::from_name(&key) else {
            return;
        };
        let command = if mac {
            event.meta_key()
        } else {
            event.ctrl_key()
        };
        let modifiers = Modifiers {
            alt: event.alt_key(),
            ctrl: event.ctrl_key(),
            shift: event.shift_key(),
            mac_cmd: mac && event.meta_key(),
            command,
        };
        if belongs_to_page(egui_key, modifiers, key.chars().count() == 1) {
            event.prevent_default();
        }
    });
    // The listener lives as long as the page.
    let _ = window.add_event_listener_with_callback_and_bool(
        "keydown",
        listener.as_ref().unchecked_ref(),
        true,
    );
    listener.forget();
}

/// After a panic: the listener stays registered but does nothing.
pub fn stop() {
    STOPPED.store(true, Ordering::Relaxed);
}
```

Dans `crates/asciitect_app/src/lib.rs`, après la ligne `pub mod view;` :

```rust
#[cfg(target_arch = "wasm32")]
pub mod web_keys;
```

Dans `crates/asciitect_app/src/main.rs`, module `web`, trois retouches :

```rust
    use asciitect_app::{App, theme, web_keys};
```

à la place de `use asciitect_app::{App, theme};` ; dans `start`, juste après la ligne
`eframe::WebLogger::init(log::LevelFilter::Warn).ok();` :

```rust
        web_keys::install();
```

et dans `chain_panic_hook`, juste avant `set_state("stopped");` :

```rust
            web_keys::stop();
```

`cargo fmt --all`, puis
`cargo clippy --locked --target wasm32-unknown-unknown -p asciitect_app -- -D warnings`.
Attendu : aucun avertissement.

- [ ] **Step 7: refabriquer et relancer le banc**

Commande de la tâche 3, étape 8, puis celle de la tâche 4, étape 4.
Attendu : sept titres `## …`, que des `PASS`, `ALL CHECKS PASSED`.

- [ ] **Step 8: vérifier, puis commit**

`verify.ps1`. Attendu : `PASS`.

```bash
git add crates/asciitect_app/src/shortcuts.rs crates/asciitect_app/src/web_keys.rs crates/asciitect_app/src/lib.rs crates/asciitect_app/src/main.rs packaging/web-bench/bench.mjs
git commit -m "feat(web): the shortcuts of the table no longer reach the browser"
```

---

### Task 6: la preuve que le banc mord, la vérification du plan, le compte rendu

**Files:**
- Modify: `docs/superpowers/plans/2026-10-11-navigateur-socle.md` (section « État », à la fin)

**Interfaces:**
- Consumes: tout ce qui précède.
- Produces: le verdict du plan.

Ces deux preuves modifient un fichier, constatent, puis annulent **sans commit**. Avant de
commencer : `git status --short` ne doit montrer que `?? docs/maquettes/`.

- [ ] **Step 1: une panne au démarrage fait échouer le banc et montre le panneau**

Dans `crates/asciitect_app/src/main.rs`, première ligne de `async fn run()` :

```rust
        panic!("proof: the bench must notice a failure at start-up");
```

Fabriquer (tâche 3, étape 8), lancer le banc (tâche 4, étape 4).
Attendu : `The browser bench failed.` ; les scénarios qui attendent `running` échouent avec
`the page is "stopped" after 15000 ms, expected running` (le crochet de panique a montré le
panneau) et la console citée contient `panicked at` et `proof: the bench must notice`.
Copier ces lignes pour la section « État ».

Annuler : `git checkout -- crates/asciitect_app/src/main.rs`.

- [ ] **Step 2: l'écouteur de touches retiré fait échouer le banc**

Dans `crates/asciitect_app/src/main.rs`, supprimer la ligne `web_keys::install();`.
Fabriquer, lancer le banc.
Attendu : `FAIL F1 opened no browser tab`, avec une adresse `support.microsoft.com`, et
`The browser bench failed.` Copier la ligne pour « État ».

Annuler : `git checkout -- crates/asciitect_app/src/main.rs`, puis `git status --short`
(attendu : seulement `?? docs/maquettes/`).

- [ ] **Step 3: la vérification qui fait autorité**

`verify.ps1`, sans option. Attendu : `Browser bench: passed`, puis `PASS`. Relever : le
nombre de tests réussis (530 avant ce plan, 531 attendus), la durée, la taille de
`packaging/out/web/asciitect_bg.wasm`.

`verify.ps1 -Installer` n'est **pas** relancé ici si Asciitect est installé sur la machine
(il refuse alors de tourner, c'est voulu). S'il ne l'est pas, le lancer : la ligne
`No user profile path in asciitect.exe` doit précéder la fabrication de l'installateur.

- [ ] **Step 4: le compte rendu**

Ajouter à la fin de ce fichier une section `## État`, sur le modèle de celle de
`docs/superpowers/plans/2026-10-11-installateur.md` : date, commits, verdict de `verify.ps1`
avec ses chiffres, sorties des deux preuves, ce que les relectures ont changé, corrections
de pilotage du banc (tâche 4, étape 4), arbitrages pris en route (tableau arbitrage · raison ·
coût si c'est faux), reports. Y reporter aussi, tels quels, ces points connus :

- le dialogue d'aide et l'infobulle de « Nouveau » annoncent encore Ctrl+N et Ctrl+Maj+S dans
  le navigateur (plan 3) ;
- la barre n'a que « Nouveau » dans le navigateur (plan 3) ;
- `verify.ps1` cherche `target/` dans le dépôt et ignore `CARGO_TARGET_DIR` (antérieur) ;
- chaque reliage de `asciitect.exe` change son empreinte : aucune compilation `--release`
  ne doit s'intercaler entre `verify.ps1 -Installer` et `build-installer.ps1` (antérieur) ;
- le banc ne pilote qu'Edge ; Firefox, Safari et macOS ne sont pas essayés ;
- la perte du contexte graphique en cours d'usage (`webglcontextlost`) n'est ni traitée ni
  essayée ;
- `scripts/toolchain.ps1` ne trouve pas `vswhere` dans certaines sessions : une compilation C
  échoue alors (vu en installant `wasm-bindgen-cli`) ; `verify.ps1` n'est pas touché.

Puis la liste **« À regarder à l'œil par Mickaël »** : servir le dossier par
`python -m http.server 8765 --bind 127.0.0.1 --directory packaging\out\web`, ouvrir
`http://127.0.0.1:8765/` dans Edge ou Chrome, et dans Firefox s'il l'a ; dessiner ; F1 ;
redimensionner la fenêtre. Le panneau d'arrêt ne peut pas être provoqué à la main : sa
capture est `docs/maquettes/sonde-web/2/captures/q2-p3-panic-frame.png`.

- [ ] **Step 5: commit**

```bash
git add docs/superpowers/plans/2026-10-11-navigateur-socle.md
git commit -m "docs: record the browser groundwork verdict"
```

## État

2026-10-13 : les cinq tâches de code sont livrées sur la branche `lot5-navigateur` (le dernier
commit de chaque tâche et de chaque ronde de correction : `8c520a1`, `c09a01a`, `31a99cc`,
`8d05101`, `6d4b39d`, `ac8f196`, `2c46591`), chacune relue par un relecteur indépendant ; les tâches 4 et 5 ont eu chacune une ronde de correction (`6d4b39d`,
`2c46591`), puis une vague de correction finale après la relecture d'ensemble (commit
« fix(web): a dead page gives the keys back, a script that cannot load says so, no Edge left on
interrupt »).

**Relecture d'ensemble.** Faite le 2026-10-13 sur toute la branche ; verdict « prête après
corrections », aucun défaut bloquant. La vague de correction finale a réglé :
(A) une page dont le script `asciitect.js` ne peut pas se charger restait sur « Loading
Asciitect… » pour toujours, parce que l'import statique empêchait le module de s'exécuter ; le
script est maintenant chargé par un import dynamique dans le `try`, et la page dit « cannot run »
comme pour un programme absent ; le banc a un huitième scénario pour ce cas ; (B) l'écouteur de
touches suivait un drapeau interne que seuls le crochet de panique et le chemin `unsupported`
posaient, de sorte qu'une page arrêtée par un piège (le cas de l'allocation impossible) gardait
les touches ; l'écouteur lit désormais l'état de la page elle-même (`data-state`) et ne fait rien
hors de `loading` et `running` ; le drapeau et `stop()` sont supprimés, et le banc vérifie la
reprise de Ctrl+E dans deux cas de page morte ; (C) le banc ne laisse plus ni Edge ni dossier de
profil quand il est interrompu, `abort()` ne lance `taskkill` que si le lanceur tourne encore, et
les contrôles Ctrl+Z et Ctrl+Y attendent le titre au lieu de dormir 400 ms ; (D1) la spec dit
que le premier plan déclare quatre dépendances web et que `js-sys` reste disponible pour les
suivants. Pour (C) : la sortie du processus du banc par l'écouteur `exit` a été éprouvée (un
Edge et son dossier existaient, plus rien après ; sans l'écouteur, le dossier restait) ; le
chemin du signal `SIGINT` (Ctrl+C dans la console) n'a pas été exercé, il est vérifié par la
lecture seule.
`verify.ps1` sans option → **PASS** observé sur le contenu du commit de correction finale :
**531 tests réussis** (530 avant le plan), aucun échec, aucun ignoré, `Third-party notices are
current: 165 crates`, puis les lignes `No user profile path in asciitect_bg.wasm`, `No user
profile path in asciitect.js` et `No user profile path in index.html`, dossier web fabriqué
(`Web folder: packaging/out/web (5.54 MiB program)`), banc d'Edge : 8 scénarios, 43 lignes
`PASS`, `ALL CHECKS PASSED`, `Browser bench: passed`, puis `PASS`. 59,8 secondes. (Le clippy
natif et le clippy `wasm32-unknown-unknown` sans avertissement ont été lancés à part dans cette
vague, avant la fabrication ; `verify.ps1` ne les montre pas.) `packaging/out/web/asciitect_bg.wasm` :
5 812 899 octets (5,54 Mio, limite 8 Mio) ; le dossier contient `index.html`, `asciitect.js`,
`asciitect_bg.wasm`, `LICENSE` et `THIRD-PARTY-NOTICES.txt`.
`verify.ps1 -Installer` → **PASS** aussi, sur `2c46591` (non relancé dans la vague finale,
qui ne touche pas à l'installateur) : Asciitect n'était pas installé
(ni `%LOCALAPPDATA%\Programs\Asciitect`, ni `HKCU:\Software\Classes\.asciitect`), la commande
a donc tourné pour de vrai ; les lignes `No user profile path in` suivies de `asciitect_bg.wasm`, `asciitect.js`,
`index.html` puis `asciitect.exe` sont apparues **avant**
`Installer: packaging/out/Asciitect-Setup-0.1.0.exe`, puis `Installer: install, reinstall,
association, drawing opened by its file, uninstall: PASS`. 79 secondes. Installateur de
4 736 191 octets, SHA-256 `AF9E9A8A4FD32D838BB9FECF9491C44201DAD646FB812A2B4A4112E61722B048`
(il change à chaque fabrication). Après le test, ni dossier d'installation ni association.
Cela donne enfin son essai de bout en bout à la ligne ajoutée à `packaging/build-installer.ps1`
par la tâche 1, qui n'avait tourné qu'en lecture jusque-là.

**Les deux preuves que le banc mord** (modifications faites puis annulées par
`git checkout -- crates/asciitect_app/src/main.rs`, sans commit ; l'arbre est revenu à
`?? docs/maquettes/` seulement).

*Preuve 1, une panne au démarrage.* La ligne
`panic!("proof: the bench must notice a failure at start-up");` en tête de `async fn run()`,
comme le plan l'écrit. Le banc échoue : `5 CHECK(S) FAILED`, `The browser bench failed.`. Les
cinq scénarios qui attendent `running` ou `unsupported` donnent
`the page is "stopped" after 15000 ms, expected running` (ou `expected unsupported` pour le
scénario sans WebGL 2), donc le crochet de panique a bien montré le panneau d'arrêt. Les
deux scénarios sans démarrage du programme (JavaScript coupé, programme absent) restent `PASS`.
**Écart avec ce que le plan annonçait :** la console citée ne contient alors ni `panicked at`
ni `proof:`, seulement
`exception: RuntimeError: unreachable at …rust_panic (…/asciitect_bg.wasm`. Cause relevée dans
le code d'eframe 0.36.2 (`src/web/web_runner.rs` ligne 43, `src/web/panic_handler.rs`) : le
crochet qui écrit le message dans la console est installé par `WebRunner::new()`, appelé
**après** cette ligne ; avant lui, le crochet que notre `start()` enchaîne est celui par
défaut de `std`, muet sur cette cible. La panne est vue, le panneau est montré, mais le message
de la panique n'est pas dans la console. Le dossier fabriqué dans cet état pèse 0,08 Mio
(presque tout le programme a disparu ; le compilateur signale `unreachable statement`).
*Preuve 1 bis, même panne mais plus loin.* La même ligne, mise en tête de la fermeture de
création de l'application (après `WebRunner::new()`), derrière un `if true`, pour que le reste du
code reste atteignable. `4 CHECK(S) FAILED` (le scénario sans WebGL 2 passe, puisque le
contexte graphique est déjà obtenu quand la panique arrive) et la console citée est :
`error: panicked at crates\asciitect_app\src\main.rs:101:25:\nproof: the bench must notice a
failure at start-up\n\nStack:\n\nError\n    at __wbg_new_9090cad7737fef55 (http:/`, suivie de
`exception: RuntimeError: unreachable …`. C'est la version qui montre ce que le plan voulait
montrer. Le texte de l'étape 1 du plan reste inexact sur l'emplacement ; la preuve est refaite
au bon endroit ici plutôt que de réécrire le plan.

*Preuve 2, l'écouteur de touches retiré.* La ligne `web_keys::install();` supprimée de
`start()`. Le banc échoue : `4 CHECK(S) FAILED`, `The browser bench failed.`, avec

```
FAIL the page took F1 back from the browser (default action prevented)  {"key":"F1","ctrl":false,"prevented":false}
FAIL F1 opened no browser tab  ["https://support.microsoft.com/fr-fr/edge/?ocid=EdgeUI-F1"]
FAIL the page took Ctrl+E back from the browser (default action prevented)  {"key":"e","ctrl":true,"prevented":false}
FAIL Ctrl+Z undoes it (no star)  Untitled * — Asciitect
```

Les trois premières sont les preuves attendues (depuis la tâche 5, le banc voit aussi
`prevented: false` pour F1 et pour Ctrl+E, ce que le plan d'origine ne prévoyait pas). La
quatrième est le même effet qu'en tâche 5, où il fut attribué à l'onglet d'aide ouvert par F1 qui
prend le focus (cause non vérifiée ici). Après annulation, `git checkout` laisse au fichier une date ancienne : cargo ne
recompile pas de lui-même, donc le fichier a été touché, le dossier refabriqué (la
recompilation d'`asciitect_app` a été vue dans la sortie) et le banc relancé jusqu'à
`ALL CHECKS PASSED` avant la vérification finale.

**Ce que les relectures ont changé.**

- Tâche 4 : le plan laissait Edge et son dossier de profil derrière lui quand le lancement
  échoue après le démarrage du processus, et à l'expiration des 4 minutes ; `verify.ps1` aurait
  empilé des Edge cachés à chaque échec. `Browser.abort()` tue l'arbre de processus
  (`taskkill /T /F`, tuer le seul lanceur ne suffit pas sous Windows) et retire le profil par
  une boucle d'essais (le `rmSync` avec reprises intégrées répondait EPERM juste après
  l'arrêt) ; un ensemble de navigateurs vivants et `abortAll()` couvrent le délai de 4 minutes.
  Éprouvé : lancement raté et délai abrégé à 8 s, zéro processus et zéro dossier après.
  `press()` refuse Ctrl+C, Ctrl+X, Ctrl+V (et avec Maj) : la contrainte globale, née d'un vrai
  incident de presse-papiers, devient un contrôle avant que la tâche 5 n'ajoute des touches.
  Les quatre contrôles de titre d'onglet retrouvent la séquence d'échappement du plan (la
  première version avait écrit le tiret long en clair, une dérive non annoncée).
- Tâche 5 : le contrôle « Ctrl+E n'a pas ouvert d'onglet » ne pouvait pas échouer pour le
  défaut qu'il nomme (Ctrl+E mène à la barre d'adresse, pas à un onglet). Il est remplacé par
  un contrôle qui témoigne de la branche Ctrl de l'écouteur : un enregistreur injecté par le
  banc lit `defaultPrevented` de la touche (`true` pour F1 et Ctrl+E). Un contrôle du même
  genre est ajouté pour F1. Une page qui ne peut pas démarrer (`unsupported`) rend maintenant
  les touches au navigateur ; `strays(b)` n'est lu qu'une fois par contrôle. Dans le code
  final, l'écouteur suit l'état de la page (`data-state`) au lieu d'un drapeau : toute façon
  qu'a la page de mourir (panique, piège, démarrage impossible) rend les touches, et le banc en
  contrôle deux (sans WebGL 2, et l'arrêt par un piège).

**Corrections de pilotage du banc (tâche 4, étape 4).** Aucune : les quatre contrôles jamais
essayés avant (relevé des requêtes, dossier servi sous un sous-chemin, écran à 150 %,
redimensionnement) et la suite de clics de « Reload » ont passé du premier coup.

**Ce que le banc fait de différent du texte du plan.**

- Scénario « le fichier du programme manque » : appelle `unsupported(b)` au lieu de répéter
  deux de ses lignes (arbitrage ci-dessous) ; il passe.
- `cdp.mjs` : `Browser.abort()`, `abortAll()` et l'ensemble des navigateurs vivants sont
  nouveaux ; `bench.mjs` : garde de `press()`, enregistreur de touches injecté par le banc
  (`Page.addScriptToEvaluateOnNewDocument`, rien n'est ajouté au programme), contrôles
  `prevented` de F1 et de Ctrl+E à la place du contrôle d'onglet de Ctrl+E.
- Le banc compte huit scénarios (le huitième : « the glue script is missing », un troisième
  serveur qui cache `asciitect.js`) et la contrainte « le banc ne lit la page que par ce
  qu'une personne verrait » cède ici sur un seul point : ce que le navigateur a fait de la
  touche (`defaultPrevented`) est lu par un script du banc, parce que l'exigence de la spec
  (« Ctrl+E est repris au navigateur ») ne se voit autrement pas dans une fenêtre sans barre
  d'adresse.
- La sortie du banc, vue dans une console `cmd`, montre `â€”` pour le tiret long : seul
  l'affichage de la page de code ; la comparaison porte sur le vrai caractère.

**Arbitrages pris en route.**

| Arbitrage | Raison | Coût si c'est faux |
|---|---|---|
| Tâche 4, le scénario « le fichier du programme manque » appelle `unsupported(b)` au lieu de répéter ses deux lignes | Supprime une duplication textuelle écrite par le plan ; un 404 est consigné en `log:error`, pas en exception, donc le troisième contrôle tient | Rien : le banc a tranché à l'étape 4, le scénario passe |
| Tâche 4, la fuite d'Edge et de son profil (lancement raté, délai de 4 minutes) est corrigée tout de suite, bien que le plan l'ait écrite ainsi | Une vérification qui échoue ne doit pas empiler des Edge cachés ; la spec ne dit rien contre le nettoyage | Une ronde de correction |
| Tâche 4, deux mineurs partent dans la même ronde : garde du presse-papiers dans `press()`, séquences d'échappement des titres | Même fichier, quelques lignes, ne rajoute pas de ronde ; la garde protège avant que la tâche 5 n'ajoute des touches | Rien |
| Tâche 5, le contrôle d'onglet de Ctrl+E est remplacé par la lecture de `defaultPrevented` via un enregistreur du banc | L'ancien contrôle ne pouvait pas échouer pour le défaut qu'il nomme ; la spec exige que le banc prouve la reprise de Ctrl+E | Une ronde de correction ; si l'enregistreur se révélait instable, repli : renommer le contrôle |
| Tâche 5, deux mineurs dans la même ronde : `web_keys::stop()` sur le chemin `unsupported`, `strays(b)` lu une fois | Une page morte ne doit pas continuer à avaler les touches ; quelques lignes dans des fichiers déjà touchés | Rien |
| Tâche 6, la preuve 1 est refaite avec la panique dans la fermeture de création (preuve 1 bis), en plus de l'emplacement écrit par le plan | À l'emplacement du plan, la console ne montre pas le message de la panique (le crochet d'eframe n'est pas encore installé) ; la preuve voulue demande ce message | Un build et un banc de plus ; le plan garde un texte inexact sur l'emplacement |
| Tâche 6, `verify.ps1 -Installer` est lancé, car Asciitect n'était pas installé | L'étape 3 de la tâche 6 demande de le lancer quand Asciitect n'est pas installé (constaté : il ne l'était pas) ; Mickaël a accepté le 2026-10-11, au lot 5 a, qu'il installe puis désinstalle le programme sur ce compte ; cette acceptation n'est consignée que dans la mémoire de l'assistant pour ce projet (datée du 2026-10-11, lot 5 a), pas dans le dépôt ; il fait enfin tourner la ligne ajoutée en tâche 1 | Une installation passagère, retirée par le test lui-même (constatée) |

**Reporté, sans urgence.**

- Tâche 1 : `toolchain.ps1` fixe `CARGO_ENCODED_RUSTFLAGS`, donc un `RUSTFLAGS` exporté dans la
  session est ignoré en silence par cargo (aucun `rustflags` dans le dépôt aujourd'hui) ;
  `check-no-profile-path.ps1` résout un `-Path` relatif depuis le dossier du processus et non
  `$PWD` (les deux appelants réels sont sûrs) ; le contrôle est un préfixe simple (un nom plus
  long qui commence par les mêmes lettres compterait, les noms courts 8.3 ne sont pas couverts),
  il ne peut qu'échouer trop tôt, jamais passer à tort.
- Tâche 2 : `notices.ps1` teste `$LASTEXITCODE` après un tube vers `ConvertFrom-Json` (forme
  antérieure : un échec de cargo donnerait un message moins clair) ; les crates de construction
  (`wasm-bindgen-macro*`, `syn`, `quote`) sont créditées comme « embarquées », en cohérence avec
  le côté Windows mais un peu large.
- Tâche 3 : `index.html` montre « cannot run » pour tout échec de `init()`, y compris une
  coupure réseau pendant le chargement du programme, où « Reload » serait la bonne réponse
  (le texte est fixé par la spec) ; les gestionnaires JavaScript de `stop()` posent `stopped`
  sans condition sur toute `WebAssembly.RuntimeError`, ce qui peut écraser `unsupported`
  (inoffensif aujourd'hui) ; aucune règle `eol=lf` pour `packaging/web/index.html` (la page
  tolère CRLF).
- Tâche 4 : « nothing was thrown » imprime la console bruyante même en `PASS` (avertissements
  attendus sous une ligne verte) ; `serve()` accepte par `startsWith` un dossier frère de même
  préfixe et une séquence `%` mal formée lèverait dans le gestionnaire (hors de portée du
  trafic du banc) ; le contrôle WebGL 2 créerait un contexte sur un canevas qui n'en a pas ;
  `cdp.mjs` lit `DevToolsActivePort` dès son apparition et `waitFor` garde son gestionnaire
  après un délai ; la garde du presse-papiers ne regarde que `code`
  (ni Ctrl+Inser, ni Maj+Inser, ni Maj+Suppr ; un `Input.dispatchKeyEvent` brut la contourne) ;
  `close()` retire le profil par un seul `rmSync` après 500 ms, le processus lancé n'a pas
  d'écouteur `error`, `connect()` n'a pas de délai propre.
- Tâche 5 : le test unitaire de `belongs_to_page` est une liste choisie à la main (une boucle sur
  toutes les actions liées protégerait de la dérive) ; `lastKey` du banc attend 100 ms fixes
  avant de lire `prevented` (une page occupée donnerait un faux échec, jamais un faux succès) ;
  rien ne lie `packaging/out/web` aux sources
  courantes : `test-web.ps1` lancé seul peut essayer un dossier périmé (`verify.ps1` refabrique
  toujours d'abord).
- Tâche 6 : le message de la panique n'arrive pas dans la console quand elle survient avant
  `WebRunner::new()` (vu en preuve 1) ; en pratique le panneau est montré, mais la cause n'est
  pas lisible pour qui ouvre la console. À traiter si ce cas devient plausible.
- Relecture d'ensemble (2026-10-13), laissé pour plus tard :
  - vérifier les quatre outils (cible wasm, `wasm-bindgen`, Node, Edge) en tête de `verify.ps1`
    au lieu d'après les tests ;
  - un dossier qui a échoué au banc reste dans `packaging/out/web` (à trancher au 5 c, quand le
    dossier devient déployable) ;
  - le crochet de panique est prouvé une fois à la main, pas par le banc (l'écouteur
    JavaScript montre aussi le panneau) ;
  - pas de contournement de cache pour `asciitect.js` et `asciitect_bg.wasm` (5 c) ;
  - le quatrième échec de la preuve 2 (Ctrl+Z sans l'écouteur) n'est pas expliqué ;
  - `CARGO_ENCODED_RUSTFLAGS` écrase aussi les `rustflags` d'un fichier de configuration cargo ;
  - la garde du presse-papiers ne couvre pas Ctrl+Inser, Maj+Inser et Maj+Suppr ;
  - `close()` pourrait réutiliser la boucle d'essais d'`abort()` ;
  - une boucle sur toutes les actions liées dans le test unitaire de `belongs_to_page`.

**Points connus, tels quels.**

- le dialogue d'aide et l'infobulle de « Nouveau » annoncent encore Ctrl+N et Ctrl+Maj+S dans
  le navigateur (plan 3) ;
- la barre n'a que « Nouveau » dans le navigateur (plan 3) ;
- `verify.ps1` cherche `target/` dans le dépôt et ignore `CARGO_TARGET_DIR` (antérieur) ;
- chaque reliage de `asciitect.exe` change son empreinte : aucune compilation `--release`
  ne doit s'intercaler entre `verify.ps1 -Installer` et `build-installer.ps1` (antérieur) ;
- le banc ne pilote qu'Edge ; Firefox, Safari et macOS ne sont pas essayés ;
- la perte du contexte graphique en cours d'usage (`webglcontextlost`) n'est ni traitée ni
  essayée ;
- `scripts/toolchain.ps1` ne trouve pas `vswhere` dans certaines sessions : une compilation C
  échoue alors (vu en installant `wasm-bindgen-cli`) ; `verify.ps1` n'est pas touché. Le message
  `'vswhere.exe' n'est pas reconnu` s'affiche en tête des lancements par `cmd /c` ; il n'a
  empêché aucun des résultats ci-dessus.

**À regarder à l'œil par Mickaël.** Ce que la machine ne contrôle pas : Firefox, Safari, macOS
et la perte du contexte graphique en cours d'usage (voir les points connus), et l'impression
d'ensemble d'une vraie fenêtre. Pour le voir :

1. Dans une fenêtre PowerShell, à la racine du dépôt, lancer le petit serveur :
   `python -m http.server 8765 --bind 127.0.0.1 --directory packaging\out\web`. Il reste
   ouvert tant que la fenêtre l'est ; pour l'arrêter, `Ctrl+C` dans cette fenêtre.
2. Ouvrir `http://127.0.0.1:8765/` dans Edge ou Chrome, et dans Firefox s'il l'a. Bon résultat :
   « Loading Asciitect… » pendant un court instant, puis le logiciel apparaît.
3. Dessiner un trait de crayon. Bon résultat : le trait s'affiche, et le titre de l'onglet gagne
   une étoile (`Untitled * — Asciitect`).
4. Appuyer sur F1. Bon résultat : l'aide d'Asciitect s'ouvre dans la page, et aucun nouvel onglet
   du navigateur ne s'ouvre ; Échap la ferme.
5. Redimensionner la fenêtre. Bon résultat : la zone de dessin suit la taille de la fenêtre.

Le panneau d'arrêt (« Asciitect stopped. Unsaved changes are lost. » et le bouton « Reload »)
ne peut pas être provoqué à la main sans la console du navigateur : le banc le provoque (une
allocation impossible, scénario « the program stops »), mais Mickaël ne le peut pas sans y
taper du code. Sa capture est le fichier
`docs/maquettes/sonde-web/2/captures/q2-p3-panic-frame.png`, qui n'existe que sur cette machine :
le dossier `docs/maquettes/` n'est pas dans le dépôt.
