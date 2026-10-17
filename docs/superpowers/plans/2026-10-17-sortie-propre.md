# Plan directeur — une sortie propre (2026-10-17)

Source : l'audit `docs/sante/2026-10-17-audit-sortie.md`. Les repères (C1, I3, M5…) renvoient à
ses constats. Ce plan découpe le travail en lots qui ne touchent pas les mêmes fichiers, pour
qu'ils avancent en parallèle, chacun dans sa session et sa copie de travail. Chaque lot écrit son
propre plan détaillé avant de toucher au code.

## Décisions de Mickaël (2026-10-17, questions à choix)

- **Tout corriger avant la sortie, Linux compris.** La timeline de 1 000 images reste dans le
  lot 9 b, où elle est déjà prévue.
- **Dépôt public séparé**, rempli par une commande à chaque version (code, licences, README) ;
  ce dépôt-ci reste l'atelier privé.
- **Budget de cases** : 50 millions de cases sur le bureau, 20 millions en ligne, avec un
  message clair quand un dessin ou un fichier le dépasse.
- **Fichier changé sur le disque** depuis le dernier enregistrement : Ctrl+S demande
  « The file changed on disk » avec Replace / Save as… / Cancel.
- **Linux vérifié sur son Raspberry Pi 5** (hôte SSH `pi`, Debian 12, bureau Wayland labwc,
  portail GTK), en **priorité minimale** : Rust installé dans son dossier utilisateur, sans droits
  administrateur ; compilation et tests en `nice -n 19` sur 2 cœurs. **Le Pi fait tourner son bot
  de trading : ne jamais utiliser `sudo`, ne rien installer par `apt`, ne tuer ni redémarrer aucun
  processus, ne rien toucher hors du dossier du projet et de `~/.rustup`, `~/.cargo`.** Le Pi est
  ARM : il vérifie le code propre à Linux, pas le binaire x86-64 qu'on livrera.

## Règles communes à tous les lots

1. Partir de `main`, dans sa propre copie de travail (worktree) et sa branche.
2. Écrire d'abord son plan détaillé (`superpowers:writing-plans`), puis l'exécuter
   (`superpowers:subagent-driven-development`, modèle sonnet pour les implémenteurs et les
   relecteurs, consigne de Mickaël) ; relecture d'ensemble à la fin, même si chaque tâche est
   approuvée.
3. Test d'abord : chaque correction a un test qui échoue avant elle.
4. `verify.ps1` doit passer à la fin du lot ; en rendre le verdict. Le lancer comme le dit la
   mémoire du projet (via `cmd /c "powershell -NoProfile -ExecutionPolicy Bypass -File …"` et un
   fichier de sortie).
5. Ne toucher que les fichiers de son lot. Si un autre fichier doit changer, le noter dans son
   compte rendu au lieu de le modifier.
6. Ne pas fusionner dans `main`, ne rien pousser, ne rien publier sans l'accord de Mickaël.
7. Questions à Mickaël : par l'outil de questions, en expliquant d'abord en mots simples
   (format A1/A2/A3, A1 recommandée, étoiles, « Je ne sais pas, conseille-moi »).
8. Pièges connus : le banc Edge ne doit jamais envoyer Ctrl+C/V (il écrit dans le vrai
   presse-papiers) ; aucun `rm` hors de ses propres dossiers ; cargo jamais depuis Git Bash
   (`link.exe` de Git masque MSVC).
9. D'autres sessions travaillent en même temps (`lot7a-pas-carre` touche le rendu et l'interface,
   `claude/heuristic-moser-2d24c4` la timeline) : prévoir de se remettre à jour sur `main` avant
   la fusion.

## Lot A — Moteur et fichiers

**Fichiers** : `crates/asciitect_core`, `crates/asciitect_io` (sauf `save.rs`),
`crates/asciitect_render`, `crates/asciitect_cli` ; dans `asciitect_app`, seulement les appels
qui doivent montrer les nouveaux refus (insertion d'image ou de calque, redimensionnement,
ouverture, collage).

- **C2** police OTF/CFF piégée : borner le parcours des sous-programmes CFF (et CFF2) comme
  `components.rs` le fait pour les composites TTF, sans nouvelle dépendance. Construire le piège
  dans un test, et étendre le fuzzing maison aux polices TTF/OTF.
- **I1** `checked_mul` partout où calques × images est calculé ; budget de cases (décidé :
  50 M bureau, 20 M en ligne) refusé à la lecture, à l'ajout d'image ou de calque, au
  redimensionnement, au collage ; allocations faillibles dans le rendu ; message lisible.
- **I5, partie cœur** : `glyph_dirty` ne balaie plus tout le document à chaque pixel de glyphe
  (`op.rs:260`) ; durées et noms de calque ne redessinent plus le canevas (`timeline.rs:213`).
- **M2** noms non UTF-8 dans le refus d'écraser un projet ; **M4** avertissements du CLI et
  lecture bornée ; **M7** texte sur calque verrouillé ; **M15** API (`Session.tool`, `FillMode`
  en enum, rapprochement des polices en un seul endroit) ; **M16** export GIF et lecture d'un gros
  projet ; inverse d'historique qui échoue en version de sortie (vider les piles plutôt
  qu'ignorer).

## Lot B — Application de bureau (interface, plate-forme, code Linux)

**Fichiers** : `crates/asciitect_app` sauf la partie web (`web_browser.rs`, `web_keys.rs`, le code
`wasm32` d'`app.rs`) et sauf les appels du lot A ; plus `crates/asciitect_io/src/save.rs`.

0. **Fusionner `lot5-sites`** (2 commits : `b1b500d` « rien ne bouge », `c2569b3` aide des
   gestes). Deux conflits : `colors.rs` (garder la colonne stable de `lot5-sites` —
   `scroll_in_lane`, `edit_row` — et y remettre les ajouts du lot 7a : `writes`, `fill_block`, le
   défilement vers la zone d'édition) et `dialogs.rs` (une seule section « Mouse and canvas » qui
   réunit `MOUSE_HELP` et `GESTURES`, sans doublon). `verify.ps1` doit passer avant la suite.
- **I3** « rien ne bouge » : bloc Fill toujours présent (grisé hors remplissage), en-têtes de
  timeline à largeur fixe, rappels de la barre d'état après les coordonnées, fenêtre Fonts et
  dialogue d'export à hauteur stable ; `steady.rs` couvre le remplissage, le clic droit en
  remplissage et l'édition d'une couleur.
- **I4** raccourcis après Tab (`text_edit_focused`).
- **I5, partie interface** : compteur d'usage du glyphe hors des traits, mipmaps seulement sous
  ×1, damier en une forme, sélection flottante rendue une fois. La virtualisation de la timeline
  reste au lot 9 b.
- **I7** nouvel essai du renommage sous Windows ; dialogue « The file changed on disk » (décidé :
  Replace / Save as… / Cancel) ; dialogues de fichiers rattachés à la fenêtre.
- **I8, partie app** : la version (« Asciitect 0.1.0 ») dans Credits.
- **I9, code Linux** : confirmation quand l'extension ajoutée après le dialogue désigne un fichier
  existant ; dialogues hors du fil de l'interface ; message quand ni portail ni `zenity` ;
  message de démarrage propre à Linux ; `app_id` et décorations GNOME (`wayland-csd-adwaita`) ;
  `XDG_DATA_HOME` vide ou relatif ignoré ; `--help`, `--version`, arguments `file://`. Écrire les
  tests Linux (`cfg(target_os = "linux")`) : ils tourneront sur le Pi par le lot C.
- **M1, M3, M5, M6, M8, M10, M14**, et **M9** (dossier de polices injecté dans les tests, tests de
  vitesse qui peuvent échouer, tests de plantage qui échouent sans fenêtre sous `verify.ps1`).

## Lot C — Web, emballage, vérification Linux

**Fichiers** : `verify.ps1`, `scripts/`, `packaging/`, `Cargo.toml` racine (profils),
`.gitignore`, `rust-toolchain.toml`, `crates/asciitect_app/src/web_browser.rs`, `web_keys.rs`, le
code `wasm32` d'`app.rs` (copie de secours en ligne), `browser.rs` si besoin.

- **Vérification Linux sur le Pi** (décidée) : installer Rust (rustup, dossier utilisateur) sur
  `pi` ; une étape de `verify.ps1` envoie l'arbre par SSH et y lance clippy et les tests en
  `nice -n 19 -j 2`. À trancher avec Mickaël : étape toujours présente (verify échoue si le Pi est
  éteint) ou option `-Linux` comme `-Installer`. Respecter les interdits du Pi (plus haut).
- **I6** noms de fichiers web avec empreinte, message « échec de chargement » avec Recharger,
  erreur mémoire annoncée, plus de confirmation de sortie après l'arrêt ; **copie de secours en
  ligne** (décision 9 a du 2026-10-17, toutes les 10 s, « Recover » au retour, présentée comme un
  filet) ; `wasm-opt` et `strip` mesurés.
- **I8, partie emballage** : `test-installer.ps1` exige la clé de désinstallation et la version
  affichée ; `rust-toolchain.toml` ; analyse des dépendances (`cargo audit` ou `cargo deny`) ;
  tag `v0.1.0` local sur `691644f` (pousser un tag demande son accord).
- **M11, M12, M13**, crédits pour `x86_64-unknown-linux-gnu`, `$HOME` remplacé par `~` dans les
  binaires Linux.
- **Paquet Linux** : `.desktop`, type MIME `*.asciitect`, icônes PNG tirées du `.ico`, archive
  ou AppImage x86-64. À trancher avec Mickaël : où fabriquer le binaire x86-64 (depuis le PC avec
  `cargo-zigbuild` et Zig, ou sur un serveur GitHub). La carte Linux du site reste « coming soon »
  tant qu'il ne dit pas autre chose.

## Lot D — Dépôt public séparé (après A, B, C)

Une commande qui exporte le code d'une version vers un dossier propre (crates, `Cargo.*`,
`LICENSE`, `THIRD-PARTY-NOTICES.txt`, `README.md`, le nécessaire à `verify.ps1`), sans notes
d'atelier, recherche, rapports, maquettes ni plans, avec une identité d'auteur sans e-mail
personnel. Créer le dépôt GitHub et y pousser est une publication : accord explicite de Mickaël,
au moment de le faire.

## Rassemblement

Fusion dans `main` sur accord de Mickaël, dans l'ordre A, B, C, chacun remis à jour sur `main`
et vérifié. Puis `verify.ps1` complet avec l'étape Linux, `verify.ps1 -Installer`, le lot D, et
les vérifications Windows encore ouvertes (`docs/sante/2026-10-cloud.md` § 9.5, points 2 à 8).

## Hors de ce chantier

Timeline de 1 000 images (lot 9 b), traduction, lot d'outils 7 a, pas carré, conversion d'image
(8 b), polices fournies.

## Décisions prises seul (révisables)

| Choix | Raison | Comment l'annuler |
|---|---|---|
| Trois lots parallèles découpés par fichiers | Évite que deux sessions écrivent dans le même fichier | Les fondre en un seul lot, plus long |
| La fusion de `lot5-sites` confiée au lot B | Ses deux conflits touchent la colonne couleur et l'aide, que le lot B réécrit de toute façon | La faire à part avant le lot B |
| Garde CFF écrite chez nous, sans patcher ttf-parser | Pas de nouvelle dépendance ni de copie de bibliothèque à maintenir | Si le lot A juge un correctif de ttf-parser nécessaire, il te le demande |
