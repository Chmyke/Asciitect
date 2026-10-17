# Audit de pré-sortie — 17 octobre 2026

Audit complet avant la première version publique : bugs, protection, performance, Windows,
Linux, version web, emballage, dépôt. **Rien n'a été corrigé** : chaque point attend ta décision.

## Comment il a été fait

- Copie détachée de `main` au commit `4cd7df0`, lue par six auditeurs indépendants (cœur et
  rendu ; fichiers et ligne de commande ; plate-forme et Linux ; interface ; emballage, web et
  dépôt ; tests et dépendances). Les points importants ont été recoupés par moi dans le code et
  dans les sources des bibliothèques (egui, egui_glow, rfd, ttf-parser).
- Les sujets déjà traités ou tranchés par la passe santé (`2026-10-cloud.md`) ne sont pas repris.
- « Vérifié » : chemin lu de bout en bout. « Supposé » : mécanisme lu, effet non observé.
  Les durées sont des estimations, aucune n'est mesurée.

## Verdict de la vérification

- **`verify.ps1` sur `4cd7df0` : PASS** (969 tests, 3 ignorés exprès — le tournage —, banc Edge
  complet), 473 s.
- **Compilation Linux** (`cargo clippy --workspace --all-targets --target x86_64-unknown-linux-gnu
  -D warnings`) : **aucun avertissement**. Le code compile pour Linux ; il n'y a été ni lié ni
  lancé (pas de WSL sur ce PC).
- Pendant l'audit, `main` a avancé jusqu'à `6cc7444` (fusion du timelapse) : ce commit-là n'a pas
  été vérifié.

## Corrections apportées aux auditeurs

- « Le wasm fait 7,14 Mio, 11 % de marge » : faux, il fait **6,14 Mo** (23 % sous le garde-fou).
- « rfd n'a pas de dialogue sous Linux » : faux, rfd 0.17.2 passe par le portail xdg (libdbus
  chargé à l'exécution), puis par `zenity`.
- « `cargo fmt` n'aurait pas tourné » : faux, `verify.ps1` l'a passé.
- Le test `right_click.rs` qui cherchait l'ancienne ligne d'aide : déjà réglé dans `main`.

---

## 🔴 Critique

### C1. Le dépôt n'est pas prêt à devenir public
Vérifié. Le site annonce « public source ». Tel quel, ouvrir le dépôt publierait :
- **des données de tiers** : la base des 1 520 reproches d'utilisateurs (`reports/…base.csv`,
  `.xlsx`, `research_notes/Reproches…/base/*.jsonl`), avec 244 liens de profils Steam, des
  pseudonymes et des citations. Risque RGPD et droit d'auteur, et la licence MIT couvre tout le
  dépôt ;
- **ton adresse e-mail** dans 205 commits, et des chemins `C:\Users\micka` dans des plans, specs
  et sondes ;
- **l'atelier** : `CLAUDE.md` (et `AGENTS.md`, sa copie), plans, sondes, maquettes, notes de
  recherche, 16 `.patch` déjà fusionnés (362 Ko). Environ 67 % du poids suivi.
- Et tout l'historique : une fois public, il ne se corrige plus.
Il manque aussi un `README` (prérequis, `powershell -ExecutionPolicy Bypass -File verify.ps1`).
Aucun secret, jeton ni clé trouvé dans les 300 derniers commits.

### C2. Une police OTF piégée bloque l'import pour toujours
Vérifié dans ttf-parser 0.25.1 (`tables/cff/cff1.rs:29,481,641` : profondeur limitée à 10, aucun
compteur d'opérations) ; le piège n'a pas été construit. `crates/asciitect_io/src/import_font.rs:393`,
`import_font/components.rs:34` (aucun prix calculé pour une police CFF).
- Scénario : un `.otf` de 2 Ko dont chaque sous-programme appelle le suivant 100 fois, sur 10
  niveaux, sans tracer un seul trait : les limites de traits ne se déclenchent jamais.
- En ligne : l'onglet gèle, le dessin non enregistré est perdu (pas encore de copie de secours en
  ligne). Sur le bureau : un fil à 100 % pour toujours ; Annuler attend la fin d'un pas qui ne
  finit pas. CLI : bloqué jusqu'à Ctrl+C.
- C'est la même famille que le défaut le plus grave de la passe santé (composites TTF) ; la
  question 7 n'a fermé que les polices variables, pas CFF.

## 🟡 Important

### I1. Un projet piégé fait planter la version web ; aucune borne de mémoire
Vérifié. `crates/asciitect_io/src/project.rs:261,287,332`, `crates/asciitect_core/src/document.rs:226,349`.
- Le lecteur n'a aucun plafond de calques ni d'images. En wasm (`usize` 32 bits, pas de contrôle
  de débordement en release), `65536 × 65536` vaut 0 : un fichier d'environ 2 Mo s'ouvre sans
  aucune case, puis le premier dessin plante l'onglet.
- Plus largement, une case pèse 20 octets en mémoire et rien ne borne calques × images × cases :
  100 images en 1024² ≈ 2 Go (`grid.rs:63`, `session/animation.rs:20`, `session/resize.rs:40`,
  `asciitect_render/src/lib.rs:104`). Dans le navigateur, un échec d'allocation tue l'onglet sans
  message.

### I2. Le travail en cours n'est pas rassemblé
Vérifié.
- `lot5-sites` a 2 commits hors de `main` (`b1b500d` « rien ne bouge », `c2569b3` aide des
  gestes), avec **un conflit** dans `crates/asciitect_app/src/dialogs.rs` (deux sections d'aide
  insérées au même endroit : à fusionner en une seule).
- Autres branches non fusionnées : `lot7a-pas-carre` (4 commits), `claude/heuristic-moser-2d24c4`
  (6, grille de la timeline), plus trois copies de travail avec des changements non commités.
- L'installateur 0.1.0 déjà en ligne vient de `lot5-sites` `691644f`, et il n'existe **aucun tag
  git** : impossible de savoir plus tard quel code a été publié.

### I3. « Rien ne bouge » : le bloc Fill décale la colonne couleur
Vérifié. `crates/asciitect_app/src/colors.rs:171` : choisir le remplissage (ou le mettre au clic
droit) insère ~90 pt avant « Edit shared swatch », le sélecteur et le champ hex. Arrivé avec le
lot 7a, après la règle. `steady.rs` ne le voit pas (ses essais se font au crayon).
Autres déplacements, supposés : en-têtes de la timeline dont la largeur suit la durée
(`animation.rs:234`), rappels de la barre d'état placés avant les coordonnées (`bars.rs`), fenêtre
Fonts et dialogue d'export qui se recentrent quand leur contenu change.

### I4. Après la touche Tab, plus aucun raccourci ne marche
Vérifié dans egui 0.36.2 (`context.rs:2986`). `crates/asciitect_app/src/app/keyboard.rs:29` teste
`egui_wants_keyboard_input()`, qui est vrai dès qu'**un bouton** a le focus clavier, pas seulement
un champ texte. Un appui sur Tab donne le focus à un bouton : outils, Entrée, Échap ne répondent
plus. Correction d'une ligne : `ctx.text_edit_focused()`.

### I5. Lenteurs sur les gros documents
Code vérifié, coûts estimés.
- **Retouche d'un glyphe** : chaque pixel modifié balaie toutes les cases de toutes les images
  (`asciitect_core/src/op.rs:260`), et le compteur d'usage du glyphe refait un second balayage à
  chaque pas de trait, parce qu'il se cache sur la révision (`glyph_editor.rs:43`). 1 000 images ×
  2 calques × 200×100 : au moins 100 ms par mouvement.
- **Timeline** non virtualisée : un widget et un `format!` par case calque × image, à chaque
  repeint (`animation.rs:221-283`). 1 000 images × 20 calques ≈ 60-100 ms par image.
- **Mipmaps** de toute la texture du canevas régénérés à chaque case peinte
  (`canvas.rs:21`, egui_glow `painter.rs:631`), alors qu'ils ne servent que sous ×1.
- **Sélection flottante** dessinée case par case à chaque image (`canvas_overlay.rs:160`).
- **Damier de transparence** : ~22 000 rectangles par image (`canvas_overlay.rs:66`).
- Durées et noms de calque redessinent tout le canevas (`asciitect_core/src/document/timeline.rs:213`).

### I6. Version web
- `asciitect.js` et `asciitect_bg.wasm` ont des noms fixes (`packaging/build-web.ps1:31`) : un
  visiteur pendant un déploiement peut recevoir le nouveau js avec l'ancien wasm (supposé :
  dépend du cache Cloudflare). Remède : noms avec empreinte.
- Une simple coupure réseau affiche « This browser cannot run Asciitect »
  (`packaging/web/index.html:98-101`), sans bouton Recharger.
- Pas de copie de secours en ligne : décidée le 2026-10-17 (9a), pas livrée.
- Après « stopped », la page demande encore de confirmer la sortie (`web_browser.rs:47`).

### I7. Windows : protections de l'enregistrement
- Aucun nouvel essai quand l'antivirus, l'indexeur ou OneDrive tient le fichier pendant le
  renommage (`asciitect_io/src/save.rs:76`) : « Access is denied » sur un Ctrl+S qui marchait
  une seconde avant. Supposé (mécanisme classique de Windows).
- Le même projet ouvert dans deux fenêtres, ou modifié par OneDrive : le dernier qui enregistre
  écrase l'autre sans prévenir (aucun contrôle de date). Vérifié.
- Dialogues de fichiers sans fenêtre parente (`files.rs:46`) : la fenêtre principale reste
  cliquable derrière. Supposé.

### I8. Sortie : version, contrôle de l'installateur, intégration continue
Vérifié.
- La version n'apparaît nulle part dans l'application (`dialogs.rs:507`, Credits) ni sur la page.
- `packaging/test-installer.ps1:9,14,97` vérifie que la clé de désinstallation est absente avant
  et après, jamais qu'elle **existe** après l'installation, ni la version affichée : un AppId
  changé passerait.
- Aucune intégration continue, aucun `rust-toolchain.toml` (un clippy plus récent peut casser
  `-D warnings` sans qu'une ligne change), aucun `cargo audit`.

### I9. Linux : ce qui doit être réglé avant le lot 5 e
- **Écrasement sans confirmation** (vérifié) : sous Linux, taper « castle » dans la fenêtre
  d'enregistrement ne déclenche aucune question ; l'application ajoute ensuite `.asciitect`
  (`files.rs:137`) et remplace `castle.asciitect`. Windows n'a pas ce défaut (le dialogue ajoute
  l'extension lui-même). Même chose pour PNG, GIF, texte, police.
- **Fenêtre figée** pendant les dialogues de fichiers (appel synchrone au portail,
  `files.rs:46-122`) : GNOME peut proposer « Forcer à quitter ».
- Sans portail ni `zenity`, « Open » ne fait rien et ne dit rien ; le message d'échec au
  démarrage ne parle que de pilotes Windows (`failure.rs:48`).
- Pas d'`app_id` ni de décorations GNOME (`main.rs:38`, feature `wayland-csd-adwaita`).
- `XDG_DATA_HOME` vide ou relatif → dossier courant (`recovery.rs:30`).
- Crédits sans la quarantaine de crates propres à Linux (`scripts/notices.ps1:151`) ; `$HOME`
  pas remplacé par `~` dans les binaires (`scripts/toolchain.ps1`).
- À fabriquer : `.desktop`, type MIME `*.asciitect`, icônes PNG, format de paquet (AppImage ou
  tarball), un contrôle Linux répétable (7 tests Unix ne tournent jamais sous `verify.ps1`).

## 🟢 Mineur

| # | Constat | Où |
|---|---|---|
| M1 | Chaque Ctrl+S interroge chaque fichier du dossier avant de trier (lent dans un gros dossier) — 3 auditeurs | `asciitect_io/src/save.rs:158` |
| M2 | Linux : un projet au nom non UTF-8 échappe au refus « ne jamais écraser un projet » | `asciitect_io/src/project.rs:25` |
| M3 | Windows : `CON`, `NUL`, `COM1`… acceptés comme noms de police | `fonts.rs:529`, `exchange.rs:31` |
| M4 | CLI : avertissements GIF et `?` perdus ; lecture non bornée avant le test des 16 Mio | `asciitect_cli/src/main.rs:191,207,225` |
| M5 | Ctrl+V avec le pointeur dans la marge colle hors de l'image | `app.rs:307` |
| M6 | « Play » sur une seule image fige le canevas jusqu'à Pause | `animation.rs:75` |
| M7 | Texte tapé sur un calque verrouillé : le curseur avance, rien ne s'écrit, aucun avis | `asciitect_core/src/session/text.rs:23` |
| M8 | « Discard backups » : un clic, toutes les copies, sans confirmation | `dialogs.rs:464` |
| M9 | Une vingtaine de tests lisent ton vrai dossier de polices ; 2 tests de vitesse ne peuvent pas échouer ; les tests de plantage passent à vide sans fenêtre | `fonts.rs:90,518`, `asciitect_core/tests/selection.rs:198,295`, `tests/ui/failure.rs:94` |
| M10 | Web sur Mac : la touche « delete » (Backspace) n'efface pas la sélection ; nom de document long non tronqué | `shortcuts.rs:148`, `bars.rs:112` |
| M11 | Profil de sortie : ni `strip`, ni `wasm-opt` ; `egui_kittest` + wgpu (≈38 crates) pour 3 tests ignorés | `Cargo.toml:12`, `asciitect_app/Cargo.toml:41` |
| M12 | Installateur : pas de fiche de version du setup (`VersionInfo*`, `AppCopyright`), pas d'`AppMutex`, la désinstallation laisse `%APPDATA%\Asciitect` sans le dire | `packaging/asciitect.iss` |
| M13 | `.gitignore` sans `.claude/`, `node_modules/`, `__pycache__/` | `.gitignore` |
| M14 | Hooks de test (`ASCIITECT_TEST_CRASH`, `ASCIITECT_TEST_REPORT`) dans le binaire livré ; `cfg(test)` dans du code de production | `failure.rs:190`, `dialogs/gif_export.rs:32` |
| M15 | API trop large : `Session.tool` public contourne `set_tool` ; `FillMode` permet un état sans effet (enum à 3 cas) ; logique de rapprochement des polices en double | `asciitect_core/src/session.rs:57`, `session/selection.rs:15`, `session/fonts.rs:91` |
| M16 | Export GIF d'un long film : image entière codée en plus du rectangle, couleur cherchée dans un `BTreeMap` par pixel ; fin de chargement d'un gros projet revalidée d'un bloc (gel visible en ligne) | `gif_export/frames.rs:65`, `palette.rs:15`, `project.rs:211` |

## Suspects non tranchés

- Rasterisation d'un glyphe piégé de 8 192 courbes extrêmes : long, pas infini, non mesuré.
- Un trait commencé puis Ctrl+S au clavier : le relâchement du bouton peut se perdre derrière le
  dialogue natif (stylo « collé »).
- Dessiner sur un calque masqué est permis et ne montre rien.
- Accessibilité : `eframe` sans ses fonctions par défaut n'embarque probablement pas `accesskit`.
- `ttf-parser` (lit des fichiers fournis par l'utilisateur) est figé avec `=` : ses correctifs
  n'arrivent pas par `cargo update`.

## Décisions de Mickaël (2026-10-17, questions à choix)

- **Périmètre : tout corriger avant la sortie, Linux compris** (A2, contre ma recommandation
  « lot sortie Windows + web d'abord, Linux dans son lot 5 e »). La timeline de 1 000 images
  reste dans le lot 9 b, où elle est déjà prévue.
- **Dépôt public : un dépôt séparé**, rempli par une commande à chaque version (code, licences,
  README) ; ce dépôt-ci reste l'atelier privé (A1).

## Rappel : vérifications Windows encore ouvertes

Le point 1 de `2026-10-cloud.md` § 9.5 est passé le 2026-10-17. Restent les points 2 à 8 de § 9.5,
puis les parties 6 et 8.6.
