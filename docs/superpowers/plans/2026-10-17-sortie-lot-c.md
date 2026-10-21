# Lot C — Web, emballage, vérification Linux : plan détaillé

> **For agentic workers:** REQUIRED SUB-SKILL: Use superpowers:subagent-driven-development (recommended) or superpowers:executing-plans to implement this plan task-by-task. Steps use checkbox (`- [ ]`) syntax for tracking.

**Goal :** corriger tout ce que l'audit de pré-sortie confie au lot C : version web solide (noms à empreinte, échec de chargement, mémoire, copie de secours), installateur Windows mieux contrôlé, programme Linux vérifié sur le Raspberry et livré en archive.

**Architecture :** on copie la façon de faire de Shotoshot (`C:\Users\micka\Desktop\Shotshot`), sur décision de Mickaël. Rien n'est compilé sur le Pi : le PC fabrique les tests Linux ARM avec cargo-zigbuild, les envoie par `scp` et les lance sur le Pi en `nice -n 19`. Les programmes livrés (x86-64 et ARM64) sont fabriqués sur le PC et mis dans des archives `.tar.gz` avec un script d'installation. Les deux archives sont installées pour de vrai sur le Pi, dans un dossier personnel factice. Côté web, les règles restent en Rust, essayées sur le bureau avec le faux navigateur. La page garde seule ce qui ne peut vivre qu'au navigateur : IndexedDB, verrous Web, l'alerte de mémoire.

**Tech Stack :** Rust 1.98 (edition 2024), eframe/egui 0.36 (glow), wasm-bindgen 0.2.129, PowerShell 5.1, Inno Setup 6, cargo-zigbuild avec Zig (paquet pip `ziglang`, déjà installé sur le PC), Node 22 avec Edge sans fenêtre (banc web), sh POSIX sur le Pi.

**Spec :** `docs/superpowers/plans/2026-10-17-sortie-propre.md` (section « Lot C ») et `docs/sante/2026-10-17-audit-sortie.md` (I6, I8, I9, M11, M12, M13). Modèle : les fichiers de Shotoshot cités dans chaque tâche (à lire, jamais à modifier).

## Décisions de Mickaël (2026-10-17, questions à choix)

- **Étape Linux en option `-Linux`**, comme `-Installer` (A1). `-Installer` l'impose : aucune version ne sort sans Linux vérifié.
- **« Fais exactement comme Shotoshot, arrête de poser des questions »** (réponse aux questions sur le binaire Linux et les outils). Ce que ça donne :
  - aucune compilation sur le Pi, donc pas de rustup ni de Rust sur le Pi ;
  - binaires Linux fabriqués sur le PC par cargo-zigbuild et le Zig du paquet pip `ziglang` (déjà là) ;
  - deux archives, `x86_64` et `arm64`, avec un plancher glibc 2.31 ;
  - archive `.tar.gz` avec `install.sh`, `uninstall.sh` et `README.txt` ; le `.desktop` et le type MIME sont écrits à l'installation ;
  - `strip = true` dans le profil de sortie ;
  - Clippy Linux à chaque `verify.ps1`, sur le PC ;
  - aucun nouvel outil installé : ni cargo-audit, ni cargo-deny, ni wasm-opt, ni toolchain figée ;
  - installateur Windows : fiche de version, `UninstallDisplayName`, et une section `[Code]` qui ferme le programme avant l'installation et la désinstallation (à la place d'`AppMutex`) ; les données de l'utilisateur sont gardées ;
  - `test-installer.ps1` vérifie la clé de désinstallation, la version, et une désinstallation pendant que le programme tourne.
- Paquet Linux : « pas de préférence » → archive et script, comme Shotoshot.

## Global Constraints

- **Le Pi fait tourner le bot de trading de Mickaël.** Sur `pi`, jamais de `sudo`, jamais d'`apt`. On n'arrête, ne tue ni ne redémarre aucun processus. Seule exception : `timeout`, qui arrête un test qu'il a lui-même lancé. On n'écrit rien hors de `~/asciitect-dev/`. On ne compile rien. Tout tourne en `nice -n 19`, avec `--test-threads=2`. `HOME` et `TMPDIR` pointent dans le dossier de la passe. `DISPLAY`, `WAYLAND_DISPLAY` et `XDG_RUNTIME_DIR` sont retirés : aucune fenêtre ne s'ouvre sur l'écran du Pi.
- `verify.ps1` reste la seule commande qui fait autorité. Tout nouveau contrôle y est rattaché, soit toujours, soit par `-Linux` ou `-Installer`. La lancer depuis l'outil PowerShell : `cmd /c "powershell -NoProfile -ExecutionPolicy Bypass -File <copie>\verify.ps1 > %TEMP%\verify-lot-c.txt 2>&1"`, puis lire la fin du fichier. La dernière ligne est `PASS`.
- `verify.ps1 -Installer` installe pour de vrai sur le compte de Mickaël. **Ne jamais le lancer sans son accord, donné dans la conversation.**
- Jamais cargo depuis Git Bash : le `link.exe` de Git masque MSVC. Cargo passe par l'outil PowerShell, après `. scripts/toolchain.ps1`.
- `.ps1` en ASCII pur, PowerShell 5.1. Jamais `Get-Content -Raw` ni `Set-Content` sur un fichier source : lire et écrire par `[IO.File]` avec `New-Object Text.UTF8Encoding($false)`.
- `.sh` : sh POSIX, ASCII, fins de ligne LF (garanties par `.gitattributes`, Tâche 1).
- Code et commentaires en anglais ; documentation en français.
- Aucune nouvelle dépendance Rust. Aucune fonction web-sys nouvelle : les liaisons vers la page passent par `#[wasm_bindgen] extern "C"`.
- Le banc Edge n'envoie jamais Ctrl+C, Ctrl+X ni Ctrl+V. Le programme ne contient rien qui n'existe que pour le banc.
- Aucun `rm` hors de ses propres dossiers ; jamais de `rm /tmp/*`.
- Fichiers des lots A et B : n'y toucher que là où une tâche le dit (Tâche 8), par des ajouts. Tout autre besoin va dans la section « État ».
- Ne rien fusionner dans `main`, ne rien pousser, ne rien déployer. Le tag `v0.1.0` reste local.
- Programmes Linux livrés : `asciitect-<version>-linux-x86_64.tar.gz` et `asciitect-<version>-linux-arm64.tar.gz`, plancher glibc 2.31, dans `packaging/out/linux/`. La carte Linux du site reste « coming soon » : `build-site.ps1` ne les publie pas.

## Review Focus

1. **Un onglet resté ouvert en arrière-plan** (il ne dessine plus d'image) pendant qu'un second s'ouvre. Le second ne doit pas proposer la copie du premier, qui est vivant. Testé par le scénario « second onglet » (Tâche 9).
2. **Un navigateur qui refuse le stockage** (fenêtre privée, IndexedDB absent, quota plein). L'éditeur continue. Tant que le dessin a des modifications non enregistrées, la barre d'état dit « Automatic backup failed: … ». Rien ne plante. Testé par le faux navigateur (Tâche 8) et par le scénario « sans IndexedDB » (Tâche 9).
3. **Une copie de travail Windows en CRLF** (autocrlf). Les `.sh` et la page publiée doivent sortir en LF, ou la fabrication échoue. Testé dans `build-linux.ps1` (Tâche 5) et `build-web.ps1` (Tâche 6).
4. **Un dossier personnel Linux avec espace, guillemets, `$` et barre oblique inverse.** L'entrée de menu doit lancer le bon fichier. Testé par `test-install.sh` (Tâche 5).
5. **Un test Linux qui ne rend jamais la main** (dialogue de fichiers, absence d'écran) ne doit pas bloquer `verify.ps1`. On met un `timeout` par binaire de test sur le Pi et un `ConnectTimeout` sur SSH. Testé par la Tâche 4 : un Pi injoignable fait échouer vite, avec un message clair.

---

## Fichiers

| Fichier | Rôle | Tâche |
|---|---|---|
| `.gitignore` | ajoute `.claude/`, `node_modules/`, `__pycache__/` (M13) | 1 |
| `.gitattributes` (nouveau) | `*.sh text eol=lf` | 1 |
| `Cargo.toml` (racine) | `strip = true` (M11) | 1 |
| `scripts/check-rust-version.ps1` (nouveau) | refuse un Rust autre que celui de `rust-version` (I8) | 1 |
| `verify.ps1` | garde de version, Clippy Linux, `-Linux`, tests Node du banc | 1, 4, 6 |
| `packaging/asciitect.iss` | fiche de version, nom affiché, fermeture du programme, message sur les données (M12) | 2 |
| `packaging/test-installer.ps1` | clé de désinstallation, versions, désinstallation pendant que le programme tourne (I8) | 2 |
| `scripts/notices.ps1`, `packaging/THIRD-PARTY-NOTICES.txt` | crédits des deux cibles Linux (I9) | 3 |
| `scripts/zig.ps1` (nouveau) | trouve Zig (variable d'environnement, puis `ziglang` de pip) | 4 |
| `scripts/check-linux.ps1` (nouveau) | fabrique les tests ARM, les envoie au Pi, lance, rend le verdict | 4 |
| `scripts/linux/run-tests.sh` (nouveau) | ce que le Pi exécute dans le dossier de la passe | 4, 5 |
| `packaging/build-linux.ps1` (nouveau) | les deux programmes et leurs archives | 5 |
| `packaging/linux/install.sh`, `uninstall.sh`, `README.txt`, `test-install.sh` (nouveaux) | le paquet et son essai | 5 |
| `packaging/build-web.ps1`, `packaging/web/index.html` | empreinte, échec de chargement, mémoire, copie de secours | 6, 7, 9 |
| `packaging/web-bench/web-folder.mjs` + `.test.mjs` (nouveaux) | trouver le programme d'un dossier web | 6 |
| `packaging/web-bench/bench.mjs`, `packaging/site/capture-online.mjs` | noms à empreinte, nouveaux écrans | 6, 7 |
| `packaging/web-bench/backup.mjs` (nouveau) | scénarios de la copie de secours | 9 |
| `crates/asciitect_app/src/browser.rs` | trait `Browser` : sept méthodes de copie | 8 |
| `crates/asciitect_app/src/browser/memory.rs` (nouveau) | allocateur qui annonce un refus de mémoire | 7 |
| `crates/asciitect_app/src/browser/backup.rs` (nouveau) | règles de la copie en ligne (`OnlineBackup`) | 8 |
| `crates/asciitect_app/src/web_browser.rs` | allocateur global, sortie sans confirmation après l'arrêt, liaisons vers la page | 7, 9 |
| `crates/asciitect_app/src/app/online.rs` | branchement de la copie en ligne dans la fenêtre | 8 |
| `crates/asciitect_app/src/app.rs` | ajouts : le champ `online_backup` et sa ligne dans `Default`, une ligne dans `show()`, deux bras dans `answer()` | 8 |
| `crates/asciitect_app/src/dialogs.rs` + `dialogs/recover_online.rs` (nouveau) | la fenêtre « Recover » de la page | 8 |
| `crates/asciitect_app/tests/ui/common/fake_browser.rs`, `tests/ui/web_backup.rs` (nouveau), `tests/ui/main.rs` | essais sur le bureau | 8 |

---

### Task 1: Hygiène du dépôt, profil de sortie, garde de version, Clippy Linux

Couvre M13, M11 (première moitié) et I8 (toolchain). Mesure déjà faite le 2026-10-17 sur `f234ed6` : avec `strip`, le `.exe` Windows gagne 0 octet (8 241 152 contre 8 241 664) ; le wasm publié passe de 6 135 447 à 5 560 758 octets, soit −9,4 %.

**Files:**
- Modify: `.gitignore`, `Cargo.toml:15-17`, `verify.ps1`
- Create: `.gitattributes`, `scripts/check-rust-version.ps1`

**Interfaces:**
- Produces: `scripts/check-rust-version.ps1` (sans paramètre, lève une exception si la version ne va pas) ; dans `verify.ps1`, l'étape Clippy Linux, placée juste après le Clippy Windows.

- [ ] **Step 1: Constater l'état d'avant.** Lancer `git check-ignore -v .claude/settings.json node_modules/x a/__pycache__/x.pyc`. Attendu : aucune ligne pour au moins un des trois. `git ls-files .claude` doit rester vide (rien n'y est suivi).
- [ ] **Step 2:** Ajouter à `.gitignore` les lignes `/.claude/` (elle remplace `/.claude/worktrees/`), `node_modules/` et `__pycache__/`. Créer `.gitattributes` avec `*.sh text eol=lf`. Relancer la commande du Step 1 : les trois chemins sont ignorés.
- [ ] **Step 3: Écrire `scripts/check-rust-version.ps1` avec son auto-test**, comme `notices.ps1` le fait pour ses licences.
  - La fonction `Test-RustVersion([string]$Rustc, [string]$Wanted)` renvoie vrai si la ligne `rustc X.Y.Z (...)` a le même `X.Y` que `$Wanted`.
  - Les cas sont vérifiés à chaque lancement : `('rustc 1.98.0 (88d9e12ae 2026-08-18)','1.98')` → vrai ; `('rustc 1.98.3 (x)','1.98')` → vrai ; `('rustc 1.99.0 (x)','1.98')` → faux ; `('rustc 1.9.8 (x)','1.98')` → faux ; `('nonsense','1.98')` → faux.
  - Le script lit ensuite `rust-version` dans `Cargo.toml`, par regex sur `(?m)^rust-version = "([^"]+)"`, et compare avec `rustc --version`.
  - Message d'échec, mot pour mot : `"verify.ps1 checks with Rust $wanted (rust-version in Cargo.toml), but $have is installed: install Rust $wanted, or raise rust-version once the new Clippy passes."`
- [ ] **Step 4: Prouver que l'échec marche**, en lançant une fois avec une fausse valeur. Ajouter au script un paramètre `[string]$Wanted` (par défaut celui de `Cargo.toml`). Lancer `powershell -NoProfile -File scripts/check-rust-version.ps1 -Wanted 1.97` : attendu, exit ≠ 0 avec le message. Sans paramètre : attendu, `Rust 1.98.0 matches rust-version 1.98`.
- [ ] **Step 5:** Dans `verify.ps1`, juste après `. scripts/toolchain.ps1`, appeler `& (Join-Path $PSScriptRoot 'scripts/check-rust-version.ps1')`. Après le Clippy Windows, ajouter `cargo clippy --workspace --all-targets --locked --target x86_64-unknown-linux-gnu -- -D warnings`, suivi de `if ($LASTEXITCODE -ne 0) { exit 1 }`. Ajouter un commentaire : « Linux code is linted on every run, as Shotoshot does; linking it needs Zig and runs only with -Linux. » Dans `Cargo.toml`, ajouter `strip = true` sous `[profile.release]`.
- [ ] **Step 6: Vérifier.** Lancer `verify.ps1` comme le disent les Global Constraints. Attendu : `PASS`. Ce passage reconstruit tout le profil de sortie, compter environ 10 min. Relever la taille du wasm affichée par `build-web.ps1` : environ 5,3 Mio.
- [ ] **Step 7: Commit** `chore: ignore tool folders, keep shell scripts LF, strip release builds, check the Rust version, lint Linux on every run`.

### Task 2: Installateur Windows — fiche de version, fermeture du programme, contrôle de la clé (I8, M12)

Modèle : `C:\Users\micka\Desktop\Shotshot\packaging\shotoshot.iss` (lignes 20-24, 38-39, 47-53, 142-280) et `packaging\test-installer.ps1` (lignes 163-165, 187-200, 138-143, 258).

**Files:**
- Modify: `packaging/asciitect.iss`, `packaging/test-installer.ps1`

**Interfaces:**
- Produces: la ligne `Closing running Asciitect processes` dans le journal de l'installateur et du désinstallateur. Le test la cherche.

- [ ] **Step 1: Écrire d'abord les contrôles de `test-installer.ps1`** (ils échoueraient sur l'installateur actuel, qui n'a ni fiche de version ni `UninstallDisplayName`).
  - **Avant l'installation**, sur `$setup` : `(Get-Item $setup).VersionInfo.ProductName -ceq 'Asciitect'`, `.CompanyName -ceq 'Mickael Mancini'`, `.LegalCopyright -ceq 'Copyright (c) 2026 Mickael Mancini'`, et `.ProductVersion` commence par `$version`. En cas d'échec : `throw "Setup version info mismatch: <champ> is '<valeur>'"`.
  - **Après chaque passe d'installation** : `$entry = Get-ItemProperty -LiteralPath $uninstallKey -ErrorAction SilentlyContinue`. On exige `$entry`, `$entry.DisplayName -ceq 'Asciitect'`, `$entry.DisplayVersion -ceq $version` et `$entry.Publisher -ceq 'Mickael Mancini'`. Messages : `'The uninstall entry is missing'` ou `"Uninstall entry mismatch: <champ> is '<valeur>'"`.
  - **Désinstallation pendant que le programme tourne**, juste avant la désinstallation :
    - copier `target/release/asciitect.exe` dans `target/installer-test/decoy/asciitect.exe` ;
    - lancer l'exe installé et la copie, chacun avec le faux `APPDATA` ;
    - attendre que la fenêtre de l'exe installé ait un titre (au plus 30 s) ;
    - désinstaller avec `$silent + "/LOG=`"$log`""` ;
    - exiger que `$log` contienne `Closing running Asciitect processes`, que le processus installé soit fini, et que la copie tourne encore ;
    - arrêter la copie dans le bloc `finally` (on ne l'arrête que par son chemin, comme le bloc `finally` actuel).
- [ ] **Step 2: Contrôler la syntaxe du script.** Lancer `[System.Management.Automation.Language.Parser]::ParseFile('<chemin>', [ref]$null, [ref]$errors)` ; attendu : `$errors.Count -eq 0`. Ne pas lancer le test : il installe pour de vrai (Tâche 10, avec l'accord de Mickaël).
- [ ] **Step 3: `asciitect.iss`.**
  - Ajouter `AppCopyright=Copyright (c) 2026 Mickael Mancini` (même texte que `build.rs:12`), `VersionInfoVersion={#AppVersion}`, `VersionInfoProductName=Asciitect`, `VersionInfoCompany=Mickael Mancini` et `UninstallDisplayName=Asciitect`.
  - Écrire un commentaire qui dit pourquoi il n'y a pas d'`AppMutex` : le programme n'en crée pas, et la section `[Code]` le ferme elle-même.
  - Section `[Code]`, adaptée de Shotoshot (lignes 142-280) :
    - une procédure `CloseRunningAsciitect` cherche par WMI les processus `asciitect.exe` dont `ExecutablePath` vaut `ExpandConstant('{app}\asciitect.exe')` (sans tenir compte de la casse), et seulement ceux-là ;
    - elle écrit `Log('Closing running Asciitect processes')`, envoie `taskkill /PID <n>` sans `/F` (Windows envoie `WM_CLOSE` à ses fenêtres), attend jusqu'à 10 s, puis `taskkill /F /PID <n>` pour ce qui reste ;
    - elle est appelée depuis `PrepareToInstall` et `InitializeUninstall` ;
    - dans `CurUninstallStepChanged(usPostUninstall)`, quand `not UninstallSilent`, afficher par `MsgBox(..., mbInformation, MB_OK)` : `Asciitect is removed. Your drawings are untouched. Its settings, font library and backups stay in %APPDATA%\Asciitect: delete that folder to remove them.`
- [ ] **Step 4: Compiler sans installer.**
  - Lancer `cargo build --release --locked -p asciitect_app` (outil PowerShell, après `toolchain.ps1`).
  - Puis lancer ISCC avec `ISCC.exe /Q /DAppVersion=0.1.0 /O<dossier temporaire du scratchpad> packaging/asciitect.iss`. ISCC se trouve comme dans `build-installer.ps1`.
  - Attendu : exit 0 et un `Asciitect-Setup-0.1.0.exe`. Sur ce fichier : `(Get-Item …).VersionInfo` montre `ProductName Asciitect`, `ProductVersion 0.1.0` et le copyright.
  - Supprimer ensuite ce dossier temporaire.
- [ ] **Step 5: Commit** `feat(installer): version info, uninstall entry checked, the running program closed before install and uninstall, kept data said`.

### Task 3: Crédits des programmes Linux (I9)

**Files:**
- Modify: `scripts/notices.ps1:1,151,192` (plates-formes et titre), `packaging/THIRD-PARTY-NOTICES.txt` (régénéré)

- [ ] **Step 1:** Mettre `'x86_64-unknown-linux-gnu'` et `'aarch64-unknown-linux-gnu'` dans la boucle `foreach ($platform in ...)`. Commentaire de tête : `from what the Windows program, the Linux programs and the browser build embed`. Titre de la liste : `Rust crates built into the Windows program, the Linux programs or the browser build`.
- [ ] **Step 2: Vérifier que le contrôle échoue.** `powershell -NoProfile -File scripts/notices.ps1 -Check` (outil PowerShell). Attendu : échec, car le fichier commité est dépassé. Ou bien le script s'arrête sur une crate sans texte de licence qui manque à `$copyright`.
- [ ] **Step 3:** Pour chaque crate sans texte signalée, lire son `Cargo.toml` (`authors`, `repository`) dans `~/.cargo/registry/src/*/<crate>-<version>/`, puis ajouter l'entrée à `$copyright`, triée comme la table. Lancer `scripts/notices.ps1` (sans `-Check`) pour régénérer.
- [ ] **Step 4:** `scripts/notices.ps1 -Check` → passe. Vérifier que le fichier contient au moins `wayland-client`, `x11-dl` et `xkbcommon-dl`.
- [ ] **Step 5: Commit** `feat(credits): credit the crates of the Linux programs`.

> Note pour le rassemblement : le lot B ajoute la fonction `wayland-csd-adwaita` à eframe, avec de nouvelles crates. Celui qui fusionne en second relance `scripts/notices.ps1`.

### Task 4: Tests Linux sur le Pi (`verify.ps1 -Linux`)

Modèle : `C:\Users\micka\Desktop\Shotshot\check-linux.ps1` (en entier) et `check.ps1:31-36,92-100`. **Trois écarts voulus** par rapport à Shotoshot :
- un dossier distant par copie de travail, plus un verrou `flock` qui fait passer les essais l'un après l'autre (chez Shotoshot, deux passes s'effaçaient) ;
- `ConnectTimeout` sur SSH, et `timeout` par binaire de test ;
- plancher 2.31, celui des programmes livrés, et non 2.36.

**Le piège propre à Asciitect :** une dizaine de tests lisent des fichiers par `env!("CARGO_MANIFEST_DIR")`, et lancent des programmes par `env!("CARGO_BIN_EXE_…")` (`asciitect_io/tests/golden.rs`, `asciitect_cli/tests/cli.rs`, `asciitect_app/tests/ui/{startup,typographer,web_fonts,failure}.rs`, `asciitect_app/src/fonts.rs`). Compilés sur Windows, ces chemins valent `C:\Users\…\crates\asciitect_io`. Sous Linux, une telle chaîne ne contient aucun `/` : c'est **un seul nom de fichier**, relatif au dossier courant.
- Le Pi reçoit donc, dans le dossier de chaque crate copiée, **un lien symbolique de ce nom exact** vers la crate (ou vers le binaire).
- Chaque binaire de test tourne dans le dossier de sa crate, comme le fait `cargo test`.
- Les tests restent intacts, et cela vaut aussi pour les tests à venir.
- Un `..` derrière un lien remonte depuis la cible du lien : `startup.rs` trouve donc `../../packaging/sample.asciitect`.

**Files:**
- Create: `scripts/zig.ps1`, `scripts/check-linux.ps1`, `scripts/linux/run-tests.sh`
- Modify: `verify.ps1` (paramètre `-Linux`)

**Interfaces:**
- Produces:
  - `scripts/zig.ps1`, chargé par `.`. Il fixe `$env:CARGO_ZIGBUILD_ZIG_PATH` (la variable d'abord, sinon `python -c "import ziglang, os; print(os.path.join(os.path.dirname(ziglang.__file__), 'zig.exe'))"`). Sinon : `throw 'Zig not found: python -m pip install --user ziglang'`.
  - `scripts/check-linux.ps1 [-RemoteHost pi] [-Packages <string[]>]`. Les archives passées en `-Packages` partent dans `packages/` et sont essayées par `run-tests.sh` (Tâche 5).
  - Dossier distant : `~/asciitect-dev/<copie>`, où `<copie>` est le nom du dossier racine, réduit à `[A-Za-z0-9._-]`.

- [ ] **Step 1: Écrire `scripts/linux/run-tests.sh`** (sh POSIX). Il tourne dans le dossier `$RUN` qu'il habite. Dans l'ordre :
  - `export HOME="$RUN/home" TMPDIR="$RUN/tmp"` ; `unset XDG_DATA_HOME XDG_CONFIG_HOME XDG_RUNTIME_DIR WAYLAND_DISPLAY DISPLAY DBUS_SESSION_BUS_ADDRESS` ; `chmod +x bin/tests/* bin/exe/*`.
  - Pour chaque ligne `<nom Windows>\t<cible relative à $RUN>\t<dossier de crate relatif>` de `links.tsv` : `ln -s "$RUN/<cible>" "$RUN/<dossier>/<nom Windows>"`.
  - Pour chaque ligne `<binaire>\t<dossier de crate>` de `tests.tsv` : `(cd "$RUN/<dossier>" && timeout 1200 nice -n 19 "$RUN/bin/tests/<binaire>" -q --test-threads=2) > "$RUN/logs/<binaire>.log" 2>&1`. En cas d'échec : `FAILED: <binaire>`, `tail -n 40` du journal, et `status=1`. Additionner les `test result: ok. N passed` dans `passed`.
  - Pour chaque `packages/*.tar.gz` : `nice -n 19 sh "$RUN/src/packaging/linux/test-install.sh" "$archive" "$RUN/install"`, sinon `status=1` (la Tâche 5 écrit ce script).
  - Dernière ligne `LINUX passed=<passed> status=<status>`, puis `exit $status`.
- [ ] **Step 2: Écrire `scripts/check-linux.ps1`**. Dans l'ordre :
  - Charger `. toolchain.ps1` et `. zig.ps1`. Vérifier que `rustup target list --installed` contient `aarch64-unknown-linux-gnu` ; sinon `throw 'Missing Rust target: run rustup target add aarch64-unknown-linux-gnu'`.
  - Lancer `cargo zigbuild --target aarch64-unknown-linux-gnu.2.31 --workspace --tests --locked --message-format json-render-diagnostics`, avec `$env:CARGO_PROFILE_DEV_DEBUG = 'line-tables-only'` (des binaires bien plus petits à envoyer). Garder les lignes qui commencent par `{` et faire `ConvertFrom-Json`.
  - Retenir :
    - les tests : `reason -eq 'compiler-artifact'`, `profile.test`, `executable` ;
    - les programmes : `target.kind` contient `bin`, et `executable` ;
    - le dossier de chaque paquet du workspace : `manifest_path` sans le `\Cargo.toml` final.
  - Préparer `target/linux-run/` (vidé d'abord) :
    - `bin/tests/<nom>` pour chaque test, et `bin/exe/<nom>` pour chaque programme ;
    - `src/`, la copie de `git ls-files -co --exclude-standard crates packaging` ;
    - `links.tsv` : chaque dossier de paquet vers `src/crates/<nom>`, et chaque `executable` de programme vers `bin/exe/<nom>`, le tout répété dans chaque `src/crates/<nom>` ;
    - `tests.tsv` ;
    - `run.sh`, copie de `scripts/linux/run-tests.sh` ;
    - `packages/`, avec les archives de `-Packages`.
    - Les `.tsv` et `.sh` sont écrits en LF, en ASCII.
  - Faire `tar -czf target/linux-run.tar.gz -C target/linux-run .` avec le `tar.exe` de Windows (`$env:SystemRoot\System32\tar.exe`, jamais celui de Git).
  - Envoyer par `scp -B -o ConnectTimeout=10 <archive> "${RemoteHost}:asciitect-dev/<copie>.tar.gz"`, après un `ssh` qui fait `mkdir -p ~/asciitect-dev`.
  - Lancer `ssh -o BatchMode=yes -o ConnectTimeout=10 -o ServerAliveInterval=15 -o ServerAliveCountMax=8 $RemoteHost "<commande>"`. La commande :
    - fait `D=~/asciitect-dev/<copie>`, `rm -rf "$D"`, `mkdir -p "$D"` et `tar -xzf "$D.tar.gz" -C "$D"` ;
    - supprime l'archive par `rm -f "$D.tar.gz"` ;
    - lance `flock ~/asciitect-dev/.lock sh "$D/run.sh"`.
  - Le verdict vient du code de sortie. S'il n'est pas nul : `throw "Linux checks failed on $RemoteHost (see FAILED lines above). If $RemoteHost is unreachable, run verify.ps1 without -Linux and say so."` Sinon, écrire `Linux: <passed> tests passed on $RemoteHost (aarch64, glibc 2.31 floor)`, en lisant la ligne `LINUX passed=`.
- [ ] **Step 3: Constater l'échec d'un Pi injoignable.** Lancer `scripts/check-linux.ps1 -RemoteHost pi-absent.invalid`. Attendu : arrêt en moins de 20 s après la compilation, avec le message ci-dessus.
- [ ] **Step 4: Premier vrai passage.** Lancer `scripts/check-linux.ps1` (outil PowerShell, en arrière-plan : la première compilation ARM dure de 10 à 15 min). Relever les `FAILED`.
  - Un échec qui vient de l'environnement de la passe (lien, dossier courant, `HOME`) se corrige dans les scripts.
  - Un échec qui vient d'un test ou du code des lots A et B (par exemple un test qui veut une fenêtre) se note dans l'« État », avec son nom et son message. Le binaire en cause s'écarte alors par une liste `$Skip` nommée et commentée dans `check-linux.ps1`, qu'un test raye quand son lot l'a corrigé. **Ne jamais modifier le test.**
  - Attendu à la fin : exit 0, et la ligne `Linux: N tests passed`.
- [ ] **Step 5: `verify.ps1`.**
  - Écrire `param([switch]$Installer, [switch]$Linux)`, puis `if ($Installer) { $Linux = $true }`.
  - Après `test-web.ps1` : `if ($Linux) { & (Join-Path $PSScriptRoot 'scripts/check-linux.ps1') }`.
  - L'en-tête du fichier décrit `-Linux`.
  - Juste avant `PASS`, écrire `Linux: not run on the Pi (verify.ps1 -Linux runs it)` quand `-not $Linux`.
- [ ] **Step 6: Commit** `feat(linux): verify.ps1 -Linux runs the workspace tests on the Raspberry, cross-built like Shotoshot`.

### Task 5: Paquet Linux : programmes, archives et leur essai sur le Pi (I9)

Modèle : `C:\Users\micka\Desktop\Shotshot\packaging\build-linux.ps1`, `packaging\linux\install.sh`, `uninstall.sh`, `README.txt` et `packaging\test-linux-install.sh`. **Écarts voulus** par rapport à Shotoshot :
- l'essai porte sur la vraie archive, non sur le dépôt ;
- les droits d'exécution sont dans l'archive, par une description mtree que lit le `tar.exe` de Windows (bsdtar) ;
- le plancher glibc, l'absence de symboles et la machine sont vérifiés par `readelf` sur le Pi (`readelf` lit toutes les architectures) ;
- les icônes sont tirées de `crates/asciitect_app/assets/asciitect.ico`, qu'un test compare déjà au dessin de `icon.rs`. On ne commite aucune copie PNG.

**Files:**
- Create: `packaging/build-linux.ps1`, `packaging/linux/install.sh`, `packaging/linux/uninstall.sh`, `packaging/linux/README.txt`, `packaging/linux/test-install.sh`
- Modify: `scripts/check-linux.ps1` (fabrique et envoie les archives), `scripts/linux/run-tests.sh` (déjà prêt), `.gitignore` (rien : `packaging/out/` y est)

**Interfaces:**
- Consumes: `scripts/zig.ps1`, `scripts/check-linux.ps1 -Packages` (Tâche 4).
- Produces:
  - `packaging/build-linux.ps1` écrit `packaging/out/linux/asciitect-<version>-linux-{x86_64,arm64}.tar.gz` et `packaging/out/linux/SHA256.txt`, et renvoie (`Write-Output`) les chemins des deux archives.
  - Dans chaque archive, un dossier `asciitect-<version>-linux-<arch>/` qui contient :
    - `asciitect` (mode 0755), `install.sh` (0755), `uninstall.sh` (0755) ;
    - `README.txt`, `LICENSE.txt`, `THIRD-PARTY-NOTICES.txt` (0644) ;
    - `icons/asciitect-{16,24,32,48,256}.png` (0644).
  - Noms à l'installation : `asciitect.desktop`, type `application/x-asciitect`, icône `asciitect`, `StartupWMClass=asciitect`.

- [ ] **Step 1: Écrire d'abord `packaging/linux/test-install.sh <archive.tar.gz> <dossier de travail>`** (sh POSIX), d'après `test-linux-install.sh` de Shotoshot. Toute erreur sort avec `FAIL <ce qui manque>` et un code ≠ 0. Les contrôles, dans l'ordre :
  - **Modes de l'archive** : `tar -tvzf` montre `-rwxr-xr-x` pour `asciitect`, `install.sh` et `uninstall.sh`, `-rw-r--r--` pour le reste, et la liste exacte des entrées de l'Interfaces.
  - **Le programme**, une fois l'archive extraite :
    - `readelf -h` donne `X86-64` pour `x86_64`, `AArch64` pour `arm64` ;
    - le plus haut `GLIBC_2.x` de `readelf -V` est au plus `2.31` ;
    - `readelf -S` ne montre aucune section `.symtab` (le programme est bien dépouillé) ;
    - pour `arm64` seulement (le Pi peut le charger), `ldd` ne montre aucun `not found`.
  - **Installation** dans un `HOME` factice `"$2/home sp'ace \"q\" \$d \\b"`, après `unset XDG_DATA_HOME XDG_CONFIG_HOME`. On crée d'abord `~/.local/share/asciitect/recovery/keep.asciitect`, qui figure les données de l'utilisateur. Puis `sh install.sh`.
  - **Ce que l'installation doit avoir posé** :
    - `~/.local/bin/asciitect` : 0755, mêmes octets que l'archive ;
    - les cinq PNG sous `~/.local/share/icons/hicolor/<n>x<n>/apps/asciitect.png` ;
    - `~/.local/share/applications/asciitect.desktop`, validé par `desktop-file-validate` ;
    - son `Exec=`, décodé par l'awk de Shotoshot, vaut le chemin installé suivi de ` %f` ;
    - `Icon=asciitect`, `MimeType=application/x-asciitect;`, `StartupWMClass=asciitect` ;
    - `~/.local/share/mime/packages/asciitect.xml` ;
    - `gio info -a standard::content-type <src>/packaging/sample.asciitect` donne `application/x-asciitect` ;
    - `gio mime application/x-asciitect` cite `asciitect.desktop`.
  - **Désinstallation** : `sh uninstall.sh`. Chaque fichier posé a disparu, `keep.asciitect` est intact, et la sortie contient `are kept`.
  - Dernière ligne : `PACKAGE <arch> PASS`.
- [ ] **Step 2: Écrire `install.sh`, `uninstall.sh` et `README.txt`**, d'après Shotoshot, dans l'arborescence de l'utilisateur seulement.
  - **`install.sh`** :
    - copie `asciitect` par `install -m 755` dans `~/.local/bin/`, et les icônes par `install -m 644` ;
    - écrit, par heredoc, le `.desktop` (`Type=Application`, `Name=Asciitect`, `GenericName=ASCII art editor`, `Comment=Draw and animate ASCII art`, `Exec=<chemin échappé> %f`, `Icon=asciitect`, `Terminal=false`, `Categories=Graphics;2DGraphics;RasterGraphics;`, `MimeType=application/x-asciitect;`, `StartupWMClass=asciitect`) ;
    - écrit le XML MIME (`sub-class-of text/plain`, `glob *.asciitect`, `icon name="asciitect"`, commentaire `Asciitect drawing`) ;
    - lance `update-mime-database` et `update-desktop-database`, s'ils existent, `|| true` ;
    - affiche où il a posé chaque chose, et prévient si `~/.local/bin` n'est pas dans `PATH`.
  - **`uninstall.sh`** retire tout cela, rafraîchit les mêmes caches, et affiche : `Your drawings, and Asciitect's settings, font library and backups in ${XDG_DATA_HOME:-~/.local/share}/asciitect, are kept: delete that folder to remove them.`
  - **`README.txt`**, en anglais : installer (`tar -xzf …`, `cd …`, `sh install.sh`), lancer, désinstaller, où sont les données.
    - Prérequis : un PC 64 bits x86-64 ou ARM64 ; glibc 2.31 ou plus récente (Debian 11, Ubuntu 20.04 et après) ; un bureau Wayland ou X11 avec OpenGL 3 ou OpenGL ES 3.
    - Les fenêtres de fichiers passent par le portail xdg-desktop-portal ou par `zenity`.
    - Les mots sont pris dans la spec (« ASCII art editor »).
- [ ] **Step 3: Écrire `packaging/build-linux.ps1`**. Dans l'ordre :
  - Charger `. toolchain.ps1` et `. zig.ps1`. Lire la version comme `build-installer.ps1`.
  - Vider `packaging/out/linux`. En cas d'échec, ne rien laisser derrière.
  - Pour chaque `@{ Arch='x86_64'; Triple='x86_64-unknown-linux-gnu'; Machine=62 }` et `@{ Arch='arm64'; Triple='aarch64-unknown-linux-gnu'; Machine=183 }`, en contrôlant que la cible rustup est installée :
    - lancer `cargo zigbuild --target "$Triple.2.31" --release --locked -p asciitect_app --bin asciitect` ;
    - vérifier l'en-tête ELF, `0x7F 'E' 'L' 'F'` et `e_machine`, un u16 petit-boutiste à l'octet 18 qui doit valoir `Machine` ;
    - lancer `scripts/check-no-profile-path.ps1 -Path <binaire>` (le `$HOME` → `~` de l'audit).
  - Préparer le dossier de l'archive :
    - pour les `.sh`, refuser tout octet `0x0D` : `throw "<fichier> has CRLF line endings: .gitattributes keeps *.sh in LF, check it out again"` ;
    - tirer les icônes du `.ico` par `New-Object System.Drawing.Icon(<chemin>, n, n)`, `.ToBitmap().Save(<png>, [System.Drawing.Imaging.ImageFormat]::Png)`, pour n de 16, 24, 32, 48 et 256 ;
    - vérifier en relisant que chaque PNG mesure n × n.
  - Écrire une description mtree, avec des barres obliques et en ASCII :
    - `#mtree`, puis une ligne par entrée ;
    - pour un fichier : `./asciitect-<v>-linux-<arch>/<chemin> type=file uname=root gname=root uid=0 gid=0 mode=0755|0644 time=<date du commit HEAD>.0 contents=<chemin Windows avec />` ;
    - pour un dossier : `type=dir mode=0755`.
  - Créer l'archive par `tar.exe -czf <archive> -C <dossier de la description> @<fichier.mtree>`.
  - Relire avec `tar.exe -tvzf` : chaque entrée attendue, avec son mode attendu. Sinon, supprimer l'archive et `throw`.
  - Écrire `SHA256.txt` (`<hash>  <nom>`, une ligne par archive), puis les deux chemins.
- [ ] **Step 4: Brancher dans `check-linux.ps1`**, avant l'envoi : `$Packages = & (Join-Path $root 'packaging/build-linux.ps1') | Where-Object { $_ -like '*.tar.gz' }`, quand `-Packages` n'est pas fourni. Ainsi, `verify.ps1 -Linux` fabrique et essaie les deux archives à chaque passage.
- [ ] **Step 5: Lancer `scripts/check-linux.ps1`** (arrière-plan). Attendu : les tests comme à la Tâche 4, puis `PACKAGE x86_64 PASS` et `PACKAGE arm64 PASS`, et exit 0. **Prouver qu'un contrôle mord** : enlever à la main le `chmod`, c'est-à-dire le `mode=0755` de `asciitect` dans la description. Attendu : `FAIL` sur les modes, dès la relecture de `build-linux.ps1`. Remettre le mode ensuite.
- [ ] **Step 6: Commit** `feat(linux): x86-64 and ARM64 archives with install script, menu entry, file type and icons, tried on the Raspberry`.

### Task 6: Version web — noms à empreinte, échec de chargement (I6)

**Files:**
- Modify: `packaging/build-web.ps1`, `packaging/web/index.html`, `packaging/web-bench/bench.mjs`, `packaging/site/capture-online.mjs`, `verify.ps1` (tests Node du banc)
- Create: `packaging/web-bench/web-folder.mjs`, `packaging/web-bench/web-folder.test.mjs`

**Interfaces:**
- Produces:
  - `webProgram(dir: string) → { glue: string, wasm: string, fingerprint: string }`, exporté par `web-folder.mjs`. Les noms sont `asciitect-<fp>.js` et `asciitect_bg-<fp>.wasm`, où `fp` fait 16 caractères hexadécimaux minuscules.
  - Il lève `no program in <dir>`, `more than one program in <dir>` ou `the glue and the program of <dir> do not carry the same fingerprint`.
  - Nouvel état de page `data-state="failed"`.

- [ ] **Step 1: Écrire `web-folder.test.mjs`** (`node:test`, dossiers temporaires). Les tests :
  - `finds the glue and the program by their fingerprint` ;
  - `refuses a folder without program` ;
  - `refuses two programs` ;
  - `refuses a glue and a program of different fingerprints` ;
  - `ignores the unfingerprinted names of an old build` : un dossier avec seulement `asciitect.js` et `asciitect_bg.wasm` → `no program`.
  - Ajouter `node --test (Join-Path $PSScriptRoot 'packaging/web-bench/*.test.mjs')` à `verify.ps1`, à côté des tests du site. Lancer `node --test packaging/web-bench/web-folder.test.mjs` : attendu, échec (module absent). Écrire `web-folder.mjs`, relancer : PASS.
- [ ] **Step 2: Écrire d'abord les contrôles du banc.** Dans `bench.mjs` :
  - `site` est vérifié par `webProgram(site)`, à la place de `existsSync(join(site, 'asciitect_bg.wasm'))`.
  - Les serveurs `withoutProgram` et `withoutGlue` cachent `webProgram(site).wasm` et `.glue`, et deviennent rechargeables : `hidden` est un `Set` exposé, qu'on peut vider.
  - Un contrôle au démarrage : le `fp` est celui du `sha256` (16 premiers caractères hexadécimaux) des octets du `.js` suivis de ceux du `.wasm` ; et `index.html` cite les deux noms, chacun une fois.
  - Les scénarios « the program file is missing » et « the glue script is missing » attendent l'état `failed` et le panneau `FAILED = 'Asciitect could not be loaded. Check your connection, then reload. Reload Download the desktop app →'`. Puis le banc vide `hidden`, appuie sur Recharger et attend `running`.
  - Un nouveau scénario, `a browser without WebAssembly`, injecte `delete globalThis.WebAssembly;` et attend `unsupported`.
  - Le contrôle des textes traduits ajoute `screen.failed`, et le scénario français voit le panneau `failed`.
  - Le contrôle « the page asked only for its own files » cherche le `.wasm` à empreinte.
  - Lancer `packaging/test-web.ps1` après `build-web.ps1` : attendu, échec (noms fixes).
- [ ] **Step 3: `build-web.ps1`.**
  - Après `wasm-bindgen`, calculer `fp` comme au Step 2 et copier sous les deux noms.
  - Lire `web/index.html` par `[IO.File]::ReadAllText`, ramener les fins de ligne à LF, et remplacer exactement une fois `'./asciitect.js'` et `'./asciitect_bg.wasm'`, sinon `throw 'index.html must name ./asciitect.js and ./asciitect_bg.wasm exactly once'`. Écrire en UTF-8 sans BOM.
  - Appliquer `check-no-profile-path.ps1` aux nouveaux noms.
  - Le message final donne le `fp`.
- [ ] **Step 4: `index.html`.**
  - Appeler `init({ module_or_path: './asciitect_bg.wasm' })`, en objet : la forme chaîne avertit dans la console, et le banc exige une console muette.
  - Si `typeof WebAssembly !== 'object'` avant l'import → `unsupported`.
  - Un import ou un `init()` qui échoue → `failed`, sauf si l'état a déjà changé.
  - Écrire le panneau `#failed` : texte `screen.failed`, bouton Recharger, lien de téléchargement. Les boutons Recharger passent de `id="reload"` à `class="reload"`, et chacun reçoit son écouteur.
  - Textes :
    - `screen.failed` en : `Asciitect could not be loaded. Check your connection, then reload.`
    - `screen.failed` fr : `Asciitect n'a pas pu se charger. Vérifiez votre connexion, puis rechargez.`
  - Le gestionnaire `error` ne lit plus `WebAssembly.RuntimeError` si `WebAssembly` est absent.
- [ ] **Step 5:** `capture-online.mjs` trouve le programme par `webProgram`. Dans `build-site.ps1`, vérifier que le miroir vers `app/` supprime bien les fichiers en trop (anciens noms). Sinon, le noter dans l'« État » : le dépôt du site n'est pas à moi.
- [ ] **Step 6:** Lancer `verify.ps1` → `PASS`.
- [ ] **Step 7: Commit** `feat(web): fingerprinted program files, a load failure says so and offers Reload`.

### Task 7: Version web — mémoire épuisée annoncée, plus de confirmation après l'arrêt (I6)

Une allocation refusée n'est pas toujours mortelle : les allocations faillibles du lot A (`try_reserve`) s'en remettent. L'allocateur se contente donc de **noter** le refus. Seul un arrêt réel du programme (un piège wasm) montre l'écran « mémoire ».

**Files:**
- Create: `crates/asciitect_app/src/browser/memory.rs`
- Modify: `crates/asciitect_app/src/browser.rs` (`pub mod memory;`), `crates/asciitect_app/src/web_browser.rs`, `packaging/web/index.html`, `packaging/web-bench/bench.mjs`

**Interfaces:**
- Produces:
  - `pub struct Announcing<A>`, avec `pub const fn new(inner: A, on_refusal: fn()) -> Self` et `unsafe impl<A: GlobalAlloc> GlobalAlloc for Announcing<A>`. `alloc`, `alloc_zeroed` et `realloc` appellent `on_refusal` quand ils rendent un pointeur nul ; `dealloc` transmet.
  - Fonction globale de la page `asciitectOutOfMemory()` : elle note le manque.
  - Nouvel état `data-state="out-of-memory"`.

- [ ] **Step 1: Tests (`memory.rs`, `#[cfg(test)]`).** Un allocateur d'essai refuse au-delà de 1 Mio et sert le reste par `System` ; un `static REFUSALS: AtomicUsize` compte les appels de `on_refusal`. Les tests :
  - `a_refused_allocation_is_announced_and_stays_null` : `alloc` de 2 Mio → pointeur nul, `REFUSALS` +1 ;
  - `a_granted_allocation_announces_nothing` : 64 octets non nuls, rendus par `dealloc`, `REFUSALS` inchangé ;
  - `a_refused_growth_is_announced` : `realloc` de 64 octets vers 2 Mio → nul, +1, l'ancien bloc reste valable et est rendu ;
  - `a_refused_zeroed_allocation_is_announced`.
  - Les tests se partagent `REFUSALS` : les lancer sous un même verrou `Mutex`, ou bien chacun avec son allocateur et son compteur.
  - Lancer `cargo test -p asciitect_app --lib browser::memory` → échec de compilation. Écrire `memory.rs`. Relancer → PASS.
- [ ] **Step 2: Écrire d'abord les contrôles du banc.**
  - Le scénario « the program stops » existant commence par un trait (une étoile dans le titre). Puis il appelle l'allocateur de wasm-bindgen, `wasm[allocator](0xffffff00, 1)`, par le `.js` à empreinte. `allocator` est le nom que `bench.mjs` lit dans le glue depuis la Tâche 1 : un programme dépouillé appelle `__wbindgen_export` ce qui s'appelait `__wbindgen_malloc`.
  - Il attend `out-of-memory` et le panneau `MEMORY = 'Asciitect ran out of memory: this drawing is too big for the browser. Unsaved changes are lost. Reload Download the desktop app →'`.
  - Ensuite, Recharger ne déclenche aucun `Page.javascriptDialogOpening` dans les 3 s, et la page recharge.
  - Un nouveau scénario, `a trap that is not about memory shows the stop panel`, évalue `setTimeout(() => { throw new WebAssembly.RuntimeError('unreachable'); })` et attend `stopped`, avec `STOPPED` inchangé.
  - Le contrôle des textes traduits ajoute `screen.memory` et `screen.lost`.
  - Lancer le banc : échec attendu.
- [ ] **Step 3: `index.html`.** Avant l'import, définir `window.asciitectOutOfMemory = () => { memoryShort = true; };`. Puis `stop()` met `out-of-memory` si `memoryShort`, sinon `stopped`. Le panneau `#stopped` sert aux deux états ; ses lignes s'affichent par CSS :
  - une cause, `screen.stopped` ou `screen.memory` ;
  - une conséquence, `screen.lost`.
  - Textes :
    - `screen.stopped` en : `Asciitect stopped.` — fr : `Asciitect s'est arrêté.`
    - `screen.memory` en : `Asciitect ran out of memory: this drawing is too big for the browser.` — fr : `Asciitect a manqué de mémoire : ce dessin est trop grand pour le navigateur.`
    - `screen.lost` en : `Unsaved changes are lost.` — fr : `Les modifications non enregistrées sont perdues.`
- [ ] **Step 4: `web_browser.rs`.**
  - `#[global_allocator] static ALLOCATOR: Announcing<std::alloc::System> = Announcing::new(std::alloc::System, page_out_of_memory);`, avec `#[wasm_bindgen] extern "C" { #[wasm_bindgen(js_name = asciitectOutOfMemory)] fn page_out_of_memory(); }`. Commentaire : la page définit cette fonction avant de charger le programme, et l'appel n'alloue rien.
  - Dans l'écouteur `beforeunload`, ne prévenir que si `warn` est vrai **et** que `body.get_attribute("data-state").as_deref() == Some("running")`.
- [ ] **Step 5:** Lancer `verify.ps1` → `PASS`.
- [ ] **Step 6: Commit** `feat(web): an out-of-memory stop says so; a stopped page leaves without asking`.

### Task 8: Copie de secours en ligne — les règles, essayées sur le bureau (I6, décision 9 a)

> **Fichiers du lot B touchés ici, par ajouts seulement** (accord de la session principale, 2026-10-17). Ne rien déplacer, renommer ni reformater d'autre que ces lignes. Le lot B a reçu leur liste exacte :
> - `app.rs`, hors code wasm32, et rien d'autre : le champ `online_backup` en fin de struct `App`, sa ligne en fin d'`impl Default`, `self.keep_online_copy(ui.ctx());` juste après `self.backup(ui.ctx());` dans `show()`, et deux derniers bras dans `answer()` après `Answer::Opened { … }` ;
> - `dialogs.rs` : `mod recover_online;` après `mod working;`, `Dialog::RecoverOnline` en dernière variante, `Answer::RecoverOnline` et `Answer::DiscardOnlineBackups` en dernières variantes, un dernier bras dans `show()` ;
> - `tests/ui/main.rs` : `mod web_backup;`.
> Il n'y a aucun ajout dans `replace_editor()` ni dans `with_browser()`. Un dessin non modifié remet `stored` à `None` à chaque image ; la proposition « Recover » part de `keep_online_copy`, à la première image sans fenêtre ouverte.

Les règles copient celles du bureau (`recovery.rs`, `Autosave::check`) :
- toutes les `INTERVAL` secondes, un dessin modifié dont la révision a changé est copié, avec le texte qu'écrit le bureau : `asciitect_io::write_project(&editor.session.committed_snapshot())` ;
- un dessin qui n'a plus rien à enregistrer perd sa copie **tout de suite**, pour qu'un onglet fermé juste après un téléchargement ne laisse pas une copie périmée ;
- reprendre une copie en fait aussitôt celle de l'onglet, puis l'ancienne disparaît ;
- les copies d'onglets disparus sont proposées à l'ouverture de la page. La plus récente s'ouvre, les autres attendent.

**Files:**
- Create: `crates/asciitect_app/src/browser/backup.rs`, `crates/asciitect_app/src/dialogs/recover_online.rs`, `crates/asciitect_app/tests/ui/web_backup.rs`
- Modify: `crates/asciitect_app/src/browser.rs` (trait et `pub mod backup;`), `crates/asciitect_app/src/app/online.rs`, `crates/asciitect_app/src/app.rs` (wasm32 et les ajouts ci-dessus), `crates/asciitect_app/src/dialogs.rs` (ajouts), `crates/asciitect_app/src/web_browser.rs` (méthodes provisoires, sans effet, jusqu'à la Tâche 9), `tests/ui/common/fake_browser.rs`, `tests/ui/main.rs`

**Interfaces:**
- Produces (Tâche 9 les branche) :
  - dans `browser.rs` :
    ```rust
    /// A copy of a drawing that a tab of this browser left behind when it went.
    #[derive(Clone, Debug, PartialEq)]
    pub struct EarlierBackup { pub id: String, /// Milliseconds since 1970, the page's clock.
                               pub saved_at: f64 }
    // New methods of `trait Browser`, all returning at once:
    fn earlier_backups(&self) -> Vec<EarlierBackup>;            // oldest first, as found when the page opened
    fn earlier_backup_text(&self, id: &str) -> Option<String>;  // None once gone
    fn store_backup(&self, text: &str);                        // replaces this tab's copy
    fn adopt_backup(&self, id: &str);                          // makes `id` this tab's copy, then removes it as an earlier one
    fn drop_backup(&self);                                     // removes this tab's copy
    fn discard_backups(&self, ids: &[String]);
    fn backup_problem(&self) -> Option<String>;                // why the last copy failed, until one is kept
    ```
  - dans `browser/backup.rs` : `pub const INTERVAL: f64 = 10.0;` ; `#[derive(Default)] pub struct OnlineBackup` ; `pub fn tick(&mut self, now: f64, editor: &Editor, browser: &dyn Browser) -> f64` (secondes avant la prochaine vérification) ; `pub fn take_offer(&mut self, browser: &dyn Browser) -> Option<Vec<EarlierBackup>>` (la liste des copies anciennes, une seule fois, `None` si elle est vide) ; `pub fn recovered(&mut self, editor: &Editor)`.
  - dans `dialogs.rs` : `Dialog::RecoverOnline { backups: Vec<EarlierBackup>, confirming: bool }`, `Answer::RecoverOnline(String)` et `Answer::DiscardOnlineBackups(Vec<String>)`.

- [ ] **Step 1: Étendre `FakeBrowser`.**
  - Ajouter les champs `earlier: RefCell<Vec<(EarlierBackup, String)>>`, `backup: RefCell<Option<String>>`, `stores: RefCell<Vec<String>>`, `adopted: RefCell<Vec<String>>`, `discarded: RefCell<Vec<String>>` et `problem: RefCell<Option<String>>`.
  - `adopt_backup(id)` déplace le texte de `earlier` vers `backup`.
  - Écrire les tests de `tests/ui/web_backup.rs`. Pour avancer l'horloge de dix secondes, procéder comme `tests/ui/recovery.rs` :
    - `a_modified_drawing_is_copied_every_ten_seconds` : un trait, puis 10 s → `stores.len() == 1`. Le texte vaut `write_project` du document. Sans changement pendant 10 s de plus → toujours 1.
    - `nothing_is_copied_before_ten_seconds`.
    - `a_downloaded_drawing_loses_its_copy_at_once` : après `Answer::Download`, `backup` est `None` dès l'image suivante.
    - `earlier_copies_are_offered_and_the_most_recent_opens` : deux copies anciennes → la fenêtre `RecoverOnline` est ouverte. Recover → le document affiché est celui de la seconde copie, il est modifié (étoile), et `adopted == [id2]`.
    - `later_keeps_every_copy` (aucun `discarded`) et `discard_asks_then_deletes` : Discard backups → `confirming`. Back (et Échap) → retour, rien d'effacé. Discard backups → `discarded == [id1, id2]`.
    - `a_copy_that_cannot_be_kept_says_so_while_the_drawing_has_changes` : `problem = Some("the browser has no room left for it")` → la barre d'état montre `Automatic backup failed: the browser has no room left for it`. Après un téléchargement, plus rien.
    - `a_copy_gone_meanwhile_says_so` : `earlier_backup_text` rend `None` → `Dialog::Error("This backup is no longer available.")` (texte corrigé par la relecture d'ensemble : la vraie page ne peut pas dire qu'un autre onglet l'a prise).
    - `an_unreadable_copy_says_why` : un texte invalide → l'erreur commence par `The browser's backup cannot be read: `.
    - `the_page_copies_at_the_desktop_rhythm` : `assert_eq!(asciitect_app::browser::backup::INTERVAL, asciitect_app::recovery::INTERVAL)`.
  - Lancer `cargo test -p asciitect_app --test ui web_backup` : attendu, échec de compilation.
- [ ] **Step 2: Le trait et `browser/backup.rs`.** Écrire `OnlineBackup` :
  - `stored: Option<u64>` (révision copiée), `holds: bool`, `offered: bool` et `next_at: f64` (vaut `INTERVAL` au départ).
  - **À chaque image** : un dessin non modifié remet `stored = None` ; s'il a une copie, il la perd (`drop_backup`, `holds = false`). C'est ce qui rend inutile tout ajout dans `replace_editor()` : un document ouvert ou neuf n'est pas modifié à sa première image.
  - **Aux vérifications** (`now >= next_at`, puis `next_at = now + INTERVAL`) : un dessin modifié dont la révision diffère de `stored` est copié (`store_backup`, `stored`, `holds = true`).
  - Tests unitaires du module, avec un petit faux local : les deux règles et le rythme.
  - Dans `web_browser.rs`, les sept méthodes sont provisoires : `Vec::new()`, `None` ou rien, jusqu'à la Tâche 9.
- [ ] **Step 3: La fenêtre (`dialogs/recover_online.rs`).** Mêmes mots que la fenêtre du bureau et que sa confirmation (M8, textes donnés par le lot B le 2026-10-17). Titre : `Recover unsaved work`.
  - Phrase pour une copie : `This browser kept a backup of a drawing that was not downloaded.`
  - Pour n copies : `This browser kept {n} backups of drawings that were not downloaded; the most recent opens, the others wait.`
  - Toujours ensuite : `A backup is a safety net, not a file: download the drawing to keep it.`
  - Boutons : `Recover`, `Discard backups`, `Later`.
  - En confirmation : titre `Discard the backup?` ou `Discard {n} backups?`, phrase `It cannot be recovered afterwards.` ou `They cannot be recovered afterwards.`, boutons `Discard backups` et `Back`. `Back` et Échap reviennent à la fenêtre de récupération.
  - Les mots et les boutons s'écrivent avec `buttons()` et les styles de `dialogs.rs`. La fenêtre garde la même hauteur entre ses deux étapes : la règle « rien ne bouge » (une ligne vide réservée, ou deux lignes de même hauteur).
- [ ] **Step 4: Le branchement.**
  - Dans `app/online.rs` :
    - `keep_online_copy(&mut self, ctx)` : sans navigateur, rien. Sinon, quand aucune fenêtre n'est ouverte, `take_offer` ouvre `Dialog::RecoverOnline { backups, confirming: false }`. Ensuite `tick`, la `notice` du problème tant que `has_unsaved_work()`, et `request_repaint_after(wait)` ;
    - `recover_online(id)` lit la copie (`read_project`), puis fait `Editor::recovered`, `replace_editor`, `adopt_backup` et `online_backup.recovered` ;
    - `discard_online(ids)`.
  - Les ajouts dans `app.rs` et `dialogs.rs`, listés en tête de tâche.
- [ ] **Step 5:** Lancer `cargo test -p asciitect_app --test ui web_backup` → PASS, puis `cargo clippy --locked --target wasm32-unknown-unknown -p asciitect_app -- -D warnings` → propre.
- [ ] **Step 6: Commit** `feat(web): the rules of the browser's backup copy, offered with Recover, tried on the desktop`.

### Task 9: Copie de secours en ligne — la page, et l'essai dans Edge (I6, décision 9 a)

Stockage : **IndexedDB**. `localStorage` plafonne à environ 5 Mo, partagés avec tout le site ; une animation moyenne les dépasse.

Vie des onglets : **Web Locks**. Chaque onglet tient le verrou `asciitect-backup:<id>` tant qu'il vit, et ce verrou se libère seul à sa mort, plantage compris. C'est le même principe que le verrou de fichier du bureau. Un onglet en arrière-plan, qui ne dessine plus d'image, reste vivant.

Les deux API vivent dans la page, en JavaScript : les Web Locks ne sont pas stables dans web-sys, et IndexedDB y serait très verbeux. Les règles, elles, restent en Rust (Tâche 8).

**Files:**
- Modify: `packaging/web/index.html`, `crates/asciitect_app/src/web_browser.rs`, `packaging/web-bench/bench.mjs`
- Create: `packaging/web-bench/backup.mjs` (`export async function backupScenarios(helpers)`)

**Interfaces:**
- Consumes: le trait de la Tâche 8.
- Produces: l'objet de page `window.asciitectBackups`, prêt avant le chargement du programme, avec ces membres :
  - `earlier: Array<{ id, savedAt }>`, du plus ancien au plus récent ;
  - `text(id) → string | undefined`, `store(text)`, `adopt(id)`, `drop()`, `discard(ids)` ;
  - `problem() → string | null`, et `holds: boolean`.

- [ ] **Step 1: Écrire d'abord les scénarios (`backup.mjs`).** Ils lisent l'état par `window.asciitectBackups` et par IndexedDB, que le navigateur montre comme sa propre mémoire. Les boutons passent par le tableau `WINDOWS` de `files.mjs` : ajouter `recover: { Recover: start(0), 'Discard backups': start(1), Later: end(0) }` et `confirm: { 'Discard backups': start(0), Back: end(0) }`.
  1. `a drawing is copied and offered after a reload` : un trait, 11 s d'attente → une copie en base, qui commence comme un fichier `.asciitect`. Recharger, en acceptant la confirmation → la fenêtre Recover est là (`asciitectBackups.earlier.length === 1`). Recover → le titre porte une étoile, et la base n'a plus qu'une copie, sous le nouvel identifiant.
  2. `Later keeps the copy, Discard asks then removes it`.
  3. `a downloaded drawing leaves no copy` : un trait, 11 s, puis Ctrl+S et Download → base vide aussitôt.
  4. `a live tab's copy is not offered to a second tab` : un trait dans l'onglet 1, 11 s, puis l'onglet 2 s'ouvre (`Target.createTarget`) → `earlier` est vide dans l'onglet 2.
  5. `a stopped page offers its drawing after Reload, without asking to leave` : un trait, 11 s, puis l'arrêt par l'allocateur (`allocator`, Tâche 7). Le panneau dit `MEMORY_KEPT = 'Asciitect ran out of memory: this drawing is too big for the browser. Reload: your drawing will be offered from its last backup. Reload Download the desktop app →'`. Recharger → pas de confirmation, Recover est proposé.
  6. `a browser without IndexedDB still runs and says it keeps no copy` : on injecte `delete globalThis.indexedDB`, puis un trait → le programme tourne et la console reste muette. Pas d'image comparée, seulement l'état et la console.
  - Appeler `backupScenarios` depuis `bench.mjs`. Lancer le banc : attendu, échec.
- [ ] **Step 2: La page.** Une fonction `openBackups()` attend au plus 2 s, ne lève jamais, et rend l'objet de l'Interfaces :
  - **Ouverture** : base `asciitect`, magasin `backups` (`keyPath: 'id'`), enregistrements `{ id, savedAt, text }`, `id = crypto.randomUUID()`.
  - Elle prend `navigator.locks.request('asciitect-backup:' + id, () => new Promise(() => {}))`.
  - `earlier` réunit les enregistrements dont le verrou n'est pas dans `(await navigator.locks.query()).held`. Leurs textes sont gardés en mémoire jusqu'à `adopt` ou `discard`.
  - **`store`** : un `put`. En cas de succès, `problem = null` et `holds = true`. En cas d'échec : `QuotaExceededError` donne `the browser has no room left for it`, tout autre échec donne `the browser refused it`.
  - **`adopt`** : une seule transaction (mettre sous son propre identifiant, effacer l'ancien), puis `holds = true`.
  - **`drop`** : effacer, puis `holds = false`.
  - **Sans IndexedDB ni `navigator.locks`**, ou si l'ouverture échoue ou dépasse 2 s : `earlier` est vide, les opérations ne font rien, et `problem()` donne `this browser keeps no backup`.
  - **Avant l'import du programme** : `window.asciitectBackups = await openBackups()`.
  - `stop()` choisit la conséquence affichée : `screen.kept` si `holds`, sinon `screen.lost`.
    - en : `Reload: your drawing will be offered from its last backup.`
    - fr : `Rechargez : votre dessin vous sera proposé depuis sa dernière copie de secours.`
- [ ] **Step 3: `web_browser.rs`.** Les liaisons passent par `#[wasm_bindgen] extern "C"`, un type `PageBackups` et des méthodes `catch`, lues sur `window.asciitectBackups`. Une erreur JavaScript ne fait jamais planter : `earlier_backups` rend vide, et `backup_problem` rend `this browser keeps no backup`. Lire `earlier` une fois, au démarrage. Remplacer les méthodes provisoires de la Tâche 8.
- [ ] **Step 4:** Lancer `verify.ps1` → `PASS`. Vérifier que le banc tient sous son garde-fou de 8 minutes. S'il le dépasse, monter le garde-fou à 10 minutes, avec un commentaire qui en donne la raison.
- [ ] **Step 5: Commit** `feat(web): the browser keeps a backup of the drawing every 10 s and offers Recover when the page opens again`.

### Task 10: Fin de lot — vérification complète, tag, compte rendu

- [ ] **Step 1:** Lancer `verify.ps1 -Linux` → `PASS`, avec les lignes `Linux: N tests passed` et `PACKAGE … PASS`.
- [ ] **Step 2:** Demander à Mickaël l'accord pour `verify.ps1 -Installer`. Il installe et désinstalle pour de vrai sur son compte, ouvre des fenêtres, et refuse de tourner si Asciitect est déjà installé. Sans son accord, ne pas le lancer, et l'écrire dans l'« État ».
- [ ] **Step 3:** `git tag -a v0.1.0 691644f -m "Asciitect 0.1.0: the program of the first published installer"`. Le tag reste local ; le pousser demande son accord.
- [ ] **Step 4:** Supprimer `target/measure-strip-*`, `target/linux-run*` et `target/web-bindgen`. Ne rien supprimer d'autre.
- [ ] **Step 5:** Remplir la section « État » ci-dessous : le verdict, ce qui est fait, ce qui reste, les décisions prises seul, les notes pour les lots A et B et pour le dépôt du site. Commit `docs: lot C state`.

---

## État

### Verdict (2026-10-18, sur `0f77f3e`)

**`verify.ps1 -Linux` : PASS.**
- Windows : 1 018 tests.
- Banc Edge : 288 contrôles réussis, 0 échec.
- Pi : 1 023 tests passés (2 sautés, faute de fenêtre).
- Archives : `PACKAGE arm64 PASS` et `PACKAGE x86_64 PASS`.

**`verify.ps1 -Installer` : PASS le 2026-10-21 sur `a1b308a`, avec l'accord de Mickaël.** Il comprend l'étape Linux.
- Pi : 1 023 tests, les deux archives installées puis retirées.
- Installateur : installation, réinstallation, association, dessin ouvert par son fichier, désinstallation pendant que le programme tourne (la copie témoin survit), clé de désinstallation et version vérifiées.
- Setup : SHA-256 `8C777BA77DD702917D048CA9F090C98E1EABF23E94EC33B11711DBCDABFEF449`.
- Seul avertissement : celui, connu et sans effet, de l'éditeur de liens de Zig (« ignoring deprecated linker optimization setting »).
- Trouvé avant le passage, sur le compte de Mickaël : une installation à moitié défaite, des 17 et 18 octobre. Le programme et les raccourcis étaient là, mais sans entrée de désinstallation ni association. On ignore qui l'a laissée. Elle a été retirée par son propre désinstallateur, sur son accord ; ses données (`%APPDATA%\Asciitect`) sont intactes.

### Fait

Les tâches 1 à 9 ont chacune été relues ; trois ont eu besoin d'une ronde de correction (4, 6, 9). Une relecture d'ensemble a suivi, puis une vague de correction relue elle aussi. Le registre du déroulé, ignoré par git, est supprimé en fin de lot : l'historique git fait foi.
- **Hygiène** : `.gitignore` (M13) ; `*.sh` en LF ; `strip = true`, qui fait passer le wasm de 6,14 à 5,56 Mo (le `.exe` ne change pas) ; garde de version Rust ; Clippy Linux à chaque passage.
- **Installateur** (I8, M12) :
  - fiche de version et nom « Asciitect » dans les Applications ;
  - Asciitect en marche fermé avant l'installation ou la désinstallation ;
  - message sur les données gardées ;
  - contrôle de la clé de désinstallation, de la version, et de la désinstallation pendant que le programme tourne, avec une copie témoin qui doit survivre.
- **Crédits** des deux programmes Linux : 48 crates de plus, 176 au total.
- **Linux sur le Pi**, en copiant Shotoshot :
  - `verify.ps1 -Linux`, imposé par `-Installer` ;
  - tests fabriqués sur le PC, lancés sur le Pi en `nice -n 19`, sous verrou, avec un dossier par copie de travail, nettoyé à la fin (seuls les journaux restent) ;
  - arrêt immédiat si le Pi ne répond pas.
- **Paquet Linux** (I9) : archives x86-64 et ARM64, plancher glibc 2.31 (le symbole le plus récent est 2.30). Elles contiennent `install.sh`, `uninstall.sh`, `README.txt`, les icônes, l'entrée de menu et le type de fichier. Les droits d'exécution sont dans l'archive, et l'archive est reproductible. Les deux archives sont installées puis retirées dans un dossier personnel factice sur le Pi. `$HOME` → `~` : aucun chemin de profil dans les binaires.
- **Web** (I6) :
  - noms de fichiers à empreinte ;
  - écran « Asciitect n'a pas pu se charger » avec Recharger ;
  - un programme que le navigateur ne sait pas compiler dit « ce navigateur ne peut pas » ;
  - écran « mémoire épuisée » ;
  - plus de confirmation de sortie après un arrêt.
- **Copie de secours en ligne** (décision 9 a) :
  - une copie toutes les 10 s, dans IndexedDB ;
  - chaque onglet vivant est protégé par un verrou Web ;
  - « Recover » est proposé au retour, avec la phrase « A backup is a safety net, not a file » et une confirmation avant de jeter, avec les mots du lot B ;
  - une copie refusée est retentée ;
  - l'écran d'arrêt dit si le dessin sera proposé au rechargement.
- **Tag local `v0.1.0`** sur `691644f`, non poussé.

### Reste

1. **Le rassemblement** (section suivante), dans l'ordre A, B, C.
2. **Non fait, sur décision « comme Shotoshot »** : `rust-toolchain.toml`, l'analyse des failles (cargo-audit) et wasm-opt. Voir les décisions plus bas.
3. **M11, deuxième moitié** : `egui_kittest` avec `wgpu` en dev-dépendance, pour les seuls tests de tournage. C'est `asciitect_app/Cargo.toml` et `tests/ui/film*`, des fichiers du lot B.
4. **Mineures laissées par la relecture d'ensemble** (aucune ne bloque) :
   - une copie de secours se calcule dans l'image : rien de mesuré sur un très gros dessin ;
   - pas de copie tant que l'onglet est caché (egui n'y dessine aucune image) ;
   - deux onglets ouverts ensemble peuvent reprendre la même copie, sans rien perdre ;
   - un navigateur sans IndexedDB réécrit le dessin toutes les 10 s pour rien ;
   - la sonde « Pi éteint » ne vient qu'après les étapes Windows ;
   - la spec (lignes 475 et 710) et l'audit (I6) décrivent encore l'ancien état.
5. **Jamais vu pour de vrai** : le programme x86-64 sur un vrai PC Linux (seulement vérifié de loin), Firefox et Safari pour la copie en ligne, et un vrai quota plein (seulement simulé).

### Exceptions de périmètre

Accordées par la session principale, par ajouts seulement, dans des fichiers du lot B ; le lot B a reçu les positions exactes :
- `app.rs` (6 lignes) : le champ `online_backup` et sa ligne dans `Default`, `self.keep_online_copy(ui.ctx());` dans `show()`, deux bras dans `answer()` ;
- `dialogs.rs` (15 lignes) : `mod recover_online;`, rangé par rustfmt après `mod gif_preview;`, la variante `Dialog::RecoverOnline`, `Answer::RecoverOnline` et `Answer::DiscardOnlineBackups`, un bras dans `show()` ;
- `tests/ui/main.rs` (1 ligne) : `mod web_backup;`.

Fichiers hors de la liste du lot, mais nécessaires et relus : `packaging/web-bench/bench.mjs` (Tâche 1 : le nom de l'allocateur change avec `strip`), `packaging/test-web.ps1` (Tâche 6) et `packaging/web-bench/files.mjs` (Tâche 9).

### Arbitrages pris pendant l'exécution (révisables)

| Arbitrage | Raison | Coût si c'est faux |
|---|---|---|
| Le banc lit le nom de l'allocateur de wasm-bindgen dans le glue | `strip` renomme `__wbindgen_malloc` en `__wbindgen_export` | Aucun : le banc échoue haut et fort |
| L'installateur n'est vérifié qu'à la compilation avant l'accord de Mickaël | Le vrai essai installe sur son compte | Un défaut de `[Code]` n'apparaîtra qu'au premier `-Installer` |
| Le dépaquetage sur le Pi se fait sous le verrou (écart à l'ordre du plan) | Deux passes de la même copie ne s'effacent plus | Le verrou est tenu un peu plus longtemps |
| `StartupWMClass=asciitect` reste ; le lot B donne `app_id = "asciitect"` | Annoncé par le lot B (sa tâche 9) | Sans lui, certains bureaux montrent une icône générique pour la fenêtre |
| Une erreur de compilation ou de liaison du wasm → « ce navigateur ne peut pas » | Un vieux navigateur est bien plus fréquent qu'un téléchargement abîmé mais complet | Un portail captif affiche « ne peut pas » au lieu de Recharger (le lien de téléchargement reste) |
| L'allocateur note seulement le refus ; seul un vrai piège montre l'écran mémoire | Les allocations faillibles du lot A s'en remettent | Après un refus rattrapé, un arrêt sans rapport dit « mémoire » |
| Le scénario de l'onglet planté attend jusqu'à 15 s que le verrou se libère | Edge garde le verrou d'une page plantée plus d'1 s sur un PC chargé | Aucun : l'attente est bornée, et la copie doit être proposée après le plantage |

### À faire au rassemblement (lot C fusionne en dernier, après A et B)

Demandes du lot B (2026-10-17), impossibles avant que son travail soit dans `main` :
- **Crédits** : régénérer `scripts/notices.ps1`, car le lot B ajoute `wayland-csd-adwaita` et ses 7 crates Linux (sctk-adwaita, ab_glyph, owned_ttf_parser, tiny-skia, tiny-skia-path, arrayref, strict-num). Ajouter aux « Bundled resources » la police Cantarell que sctk-adwaita embarque par `include_bytes` : texte OFL-1.1 et copyright de Cantarell, lus dans la crate.
- **`verify.ps1 -Installer`** : échouer si la chaîne `ASCIITECT_TEST_CRASH` se trouve dans `target/release/asciitect.exe`. Le lot B met les crochets de test derrière une fonction `test-hooks`.
- **Nom de fenêtre Linux** : vérifier que `main.rs` donne `with_app_id("asciitect")` (lot B, sa tâche 9). Sans lui, la fenêtre s'appelle `Asciitect` et ne correspond pas à `StartupWMClass=asciitect` du paquet.

### Décisions prises seul (révisables)

| Choix | Raison | Comment l'annuler |
|---|---|---|
| Aucune toolchain figée (`rust-toolchain.toml`) ; à la place, `verify.ps1` refuse un Rust autre que `rust-version` | Mickaël : « comme Shotoshot », qui n'en a pas et n'installe rien de plus ; la dérive de Clippy se voit avec un message clair | Créer `rust-toolchain.toml` (`channel = "1.98.0"`) : rustup télécharge environ 300 Mo |
| Aucune analyse des failles connues (cargo-audit) | Shotoshot n'en a pas ; le contrôle des licences existe déjà (`notices.ps1`) | Installer cargo-audit et ajouter une étape à `-Installer` |
| wasm-opt non mesuré | Aucun nouvel outil, comme Shotoshot ; `strip` donne déjà −9,4 % sur le wasm | Installer binaryen et mesurer |
| Clippy Linux à chaque `verify.ps1` | Shotoshot le fait dans tous les modes ; pas de Pi ni de Zig, environ 1 min | Le passer sous `-Linux` |
| Les chemins Windows compilés dans les tests deviennent des liens sur le Pi | Les tests restent intacts, et cela vaut aussi pour les tests à venir | Faire lire les fixtures par `include_bytes!` (lots A et B), puis retirer les liens |
| Archives aussi pour ARM64 | Shotoshot livre les deux ; l'archive ARM64 est la seule qu'on puisse essayer pour de vrai (sur le Pi) | Retirer `arm64` de `build-linux.ps1` |
| Programme en marche fermé avant l'installation ou la désinstallation (fermeture polie, puis forcée après 10 s) | Comme Shotoshot ; un dessin non enregistré garde sa copie de secours du bureau | Une question à la personne avant de forcer |
| Copie en ligne dans IndexedDB, vie des onglets par Web Locks, code de stockage dans la page | Pas de plafond de 5 Mo ; un onglet vivant n'est jamais pris pour mort ; règles en Rust, essayées sur le bureau | Passer à `localStorage` (copie unique, plafonnée) |
| La copie d'un dessin enregistré disparaît tout de suite, pas à la vérification suivante | Un onglet fermé juste après un téléchargement ne propose pas une copie périmée | Revenir au rythme du bureau |
