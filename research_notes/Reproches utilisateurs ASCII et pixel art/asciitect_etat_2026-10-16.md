# Asciitect : état réel au 2026-10-16 (référence pour comparer les reproches faits aux outils concurrents)

Périmètre : dépôt local `C:\Users\micka\Desktop\Asciitect`, branche `main`, HEAD `90fedb0` (commit du 2026-10-14 19:05 UTC), 245 commits, dépôt distant **privé** `github.com/Chmyke/asciitect`. Méthode : lecture des specs, des sections « État » des plans, du rapport de santé et du code Rust (grep + extraits) ; aucun `cargo`, aucun `verify.ps1`, application non lancée : tout ce qui touche à l'apparence vient du code ou des documents. `docs/maquettes/sonde-web/` et `I:\` non ouverts.

Les liens sont **relatifs à la racine du dépôt** (`C:\Users\micka\Desktop\Asciitect\`), pas au dossier de cette note.

Légende des statuts (utilisée partout) :
- **[livré]** vu dans le code de `crates/` (fichier et ligne cités).
- **[prévu]** écrit dans une spec ou un plan comme à faire, absent du code.
- **[écarté]** refusé ou retiré par une décision de Mickaël (citation, document, date).
- **[absent]** vérifié absent du code, aucune décision écrite trouvée (ni prévu, ni refusé).
- **[doc]** affirmation d'un document non recoupée dans le code ; **[supposé]** déduction non vérifiée.

Base de départ : l'inventaire du 2026-10-10 ([asciitect_etat_actuel.md](research_notes/Audit%20concurrentiel%20éditeurs%20ASCII/asciitect_etat_actuel.md)). Depuis : export texte (lot 4), confort d'usage (lot 4 bis), installateur (5 a), version navigateur en trois plans (5 b), session cloud « santé » en trois passes. Restent 5 c (page du site) et 5 d (raccourcis modifiables).

**Avertissement transversal.** Le code de `main` n'a **pas** encore été vérifié par `verify.ps1` sous Windows depuis la session santé : c'est le premier point à faire ([CLAUDE.md](CLAUDE.md), [sante §9.5](docs/sante/2026-10-cloud.md)). Dernier verdict Windows observé : `verify.ps1` PASS sur `8ae0871` (694 tests, banc Edge de 20 scénarios), le 2026-10-14 ([plan navigateur-fichiers, État](docs/superpowers/plans/2026-10-14-navigateur-fichiers.md) ; mémoire projet `cadrage-asciitect.md`). Sous Linux, la session santé a fini avec 872 tests verts (core 196, render 23, io 121, app 512, cli 20) ([sante §9.1](docs/sante/2026-10-cloud.md)) ; 874 attributs `#[test]` comptés dans `crates/` aujourd'hui.

---

## 1. Plateformes, installation, distribution

### Takeaway
Deux formes existent dans le code : un programme Windows 10+ x64 avec installateur par utilisateur (non signé), et la version navigateur complète (WebAssembly, WebGL 2 exigé). **Aucune n'est encore distribuée publiquement** : l'installateur et le dossier web sont fabriqués localement dans `packaging/out/` (ignoré par git), la page du site (5 c) n'existe pas et le dépôt est privé. macOS et Linux natifs ne sont ni construits ni testés ; le téléphone est explicitement exclu.

### Cited Findings
- **[livré]** Installateur Inno Setup : `PrivilegesRequired=lowest`, `MinVersion=10.0`, `ArchitecturesAllowed=x64compatible`, `ChangesAssociations=yes` ; installation dans `%LOCALAPPDATA%\Programs\Asciitect`, raccourcis Menu Démarrer et bureau posés d'office, case « lancer » finale, désinstallation qui garde dessins, préférences et sauvegardes. — [packaging/asciitect.iss L10-25](packaging/asciitect.iss), [spec L414-428](docs/superpowers/specs/2026-10-02-asciitect-design.md)
- **[livré, doc]** `verify.ps1 -Installer` PASS observé sur `3056f32` puis `2c46591` : installation silencieuse, réinstallation, ouverture d'un dessin par son fichier, désinstallation sans trace ; installateur de ~4,7 Mo. — [plan installateur, État](docs/superpowers/plans/2026-10-11-installateur.md), [plan navigateur-socle, État](docs/superpowers/plans/2026-10-11-navigateur-socle.md)
- **[écarté]** « Limite assumée : l'installateur n'est pas signé. Windows affiche un avertissement « éditeur inconnu » » ; signature payante, macOS et Linux, mise à jour automatique, association des polices : « Hors de ce morceau (validé avec le cadrage) » (2026-10-11). — [spec L431-433, L490-491](docs/superpowers/specs/2026-10-02-asciitect-design.md)
- **[écarté]** « Écarté en écrivant, à réviser si besoin » : fenêtre unique recevant les fichiers suivants, case à cocher pour le raccourci bureau, traductions de l'installateur, archive sans installation, livraison de `asciitect_cli`. — [spec L493-496](docs/superpowers/specs/2026-10-02-asciitect-design.md)
- **[livré]** Version navigateur : page `packaging/web/index.html` (« Loading Asciitect… », « This browser cannot run Asciitect. The desktop app can. », panneau « Asciitect stopped. Unsaved changes are lost. » avec Reload) ; point d'entrée `wasm32` dans `main.rs`. — [index.html L32-35](packaging/web/index.html), [main.rs L57-62](crates/asciitect_app/src/main.rs)
- **[livré, doc]** Programme web de 5 975 020 octets (5,7 Mio) au plan 2, garde-fou à 8 Mio ; testé seulement dans Edge sans fenêtre (banc Node, 20 scénarios au plan 3, dont « écran à 150 % » et « sans WebGL 2 »). « Non essayé : Firefox, Safari, macOS. » — [plan pas-à-pas, État](docs/superpowers/plans/2026-10-13-navigateur-pas-a-pas.md), [spec L540-545](docs/superpowers/specs/2026-10-02-asciitect-design.md)
- **[écarté]** « le téléphone n'est pas une cible : rien n'est prévu pour lui, ni message ni détection » (2026-10-11). — [spec L536-537](docs/superpowers/specs/2026-10-02-asciitect-design.md)
- **[écarté]** Rendu dégradé pour l'ancien WebGL, usage hors connexion, banc Firefox/Safari : « Écarté en écrivant, à réviser si besoin ». — [spec L718-723](docs/superpowers/specs/2026-10-02-asciitect-design.md)
- **[prévu]** 5 c « Page Asciitect du site, tournage du logiciel en action » : « À cadrer ». La mise en ligne de l'essai et son adresse en font partie. — [spec L392-397, L715-716](docs/superpowers/specs/2026-10-02-asciitect-design.md)
- **[absent]** macOS/Linux natifs : le code prévoit les dossiers de données (`~/Library/Application Support/Asciitect`, `~/.local/share/asciitect`) et les fonctions `x11`/`wayland` d'eframe, mais aucune compilation ni test sur ces systèmes, aucune CI. — [recovery.rs L21-28](crates/asciitect_app/src/recovery.rs), [asciitect_app/Cargo.toml L17-21](crates/asciitect_app/Cargo.toml)
- **[livré]** Licence MIT (« Copyright (c) 2026 Mickael Mancini »), gratuite et libre (décision du 2026-10-11) ; rendre le dépôt public est « un geste séparé, décidé à la mise en ligne ». Version `0.1.0`. — [LICENSE](LICENSE), [spec L31, L462-464](docs/superpowers/specs/2026-10-02-asciitect-design.md), [Cargo.toml L6](Cargo.toml)
- **[doc]** À régler avant mise en ligne : 13 crates (egui, eframe, accesskit…) figurent dans les crédits sans ligne de copyright. Un programme qui ne peut ouvrir sa fenêtre (pas d'OpenGL 2, bureau à distance) ne montre rien. — [plan installateur, État](docs/superpowers/plans/2026-10-11-installateur.md)

### Inferences
- Pour un utilisateur extérieur, Asciitect n'est aujourd'hui **pas obtenable** : tout reproche « pas de version Mac/Linux » se compare à la version navigateur, qui n'est pas encore hébergée.
- L'avertissement SmartScreen d'un installateur non signé est un frein connu et accepté.

### Gaps
- Comportement réel sous Firefox, Safari, Chrome, machine lente : non mesuré [doc].
- Exécutable Windows sur machine sans GPU compatible OpenGL 2 : écran vide signalé, sans message ([plan installateur](docs/superpowers/plans/2026-10-11-installateur.md)).

---

## 2. Fichiers : enregistrement, récupération, avertissements, ouverture

### Takeaway
Sur le bureau : un seul format natif `.asciitect` (texte lisible, police et palette incluses), enregistrement atomique, sauvegarde de secours toutes les 10 s avec proposition de récupération au lancement suivant, question « Unsaved changes » avant Nouveau / Ouvrir / fermeture, ouverture par double-clic après installation. Dans le navigateur : ouverture par sélecteur de fichier, enregistrement par téléchargement, avertissement du navigateur avant de quitter, **sans** copie de secours. Ni fichiers récents (écartés), ni glisser-déposer, ni onglets de documents.

### Cited Findings
- **[livré]** Format `.asciitect` : UTF-8, LF, `asciitect 1`, blocs canvas / palette / police / calques / frames / tags / grilles ; une version inconnue est refusée avec un message ; lecteur tolérant aux écritures non canoniques (décision P5 B). — [project.rs L13](crates/asciitect_io/src/project.rs), [spec §6 L112-124](docs/superpowers/specs/2026-10-02-asciitect-design.md), [sante §3, §5](docs/sante/2026-10-cloud.md)
- **[livré]** Enregistrement atomique (fichier temporaire puis remplacement) ; depuis P8 : suit les liens symboliques, garde les permissions (Unix), nom temporaire court, synchronise le dossier, efface les `.tmp` orphelins de plus d'une heure ; un export qui viserait un projet (y compris via lien ou `x.asciitect.`) est refusé. — [sante §9.2 P8, §9.6](docs/sante/2026-10-cloud.md), [save.rs](crates/asciitect_io/src/save.rs)
- **[livré]** Bureau : boutons Nouveau, Ouvrir, Enregistrer, Exporter dans la barre ; « Save as » seulement au clavier (Ctrl+Maj+S), pas de bouton. — [bars.rs L25-28](crates/asciitect_app/src/bars.rs), [shortcuts.rs L131-163](crates/asciitect_app/src/shortcuts.rs)
- **[livré]** Filtres de dialogues : projet `.asciitect`, police `.asciifont`, « Outline font » `ttf`/`otf`, PNG, GIF, texte. Rien d'autre ne s'ouvre. — [files.rs L80-140](crates/asciitect_app/src/files.rs)
- **[livré]** Titre `<nom> — Asciitect`, étoile quand modifié ; question avant fermeture si changements non enregistrés ; la fermeture attend la fin d'un calcul en cours (export PNG, ouverture) puis ne demande que s'il reste quelque chose à perdre ; fermer avec un dialogue ouvert ferme le dialogue et pose la question (Q9). — [app.rs L227-235](crates/asciitect_app/src/app.rs), [sante §9.2 Q9, §9.6](docs/sante/2026-10-cloud.md), commit `90fedb0`
- **[livré]** Sauvegarde de secours (bureau seulement) : toutes les 10 s si le document a changé, sur un fil de travail ; au lancement suivant « Recover / Discard backups / Later », plusieurs sauvegardes : « the most recent opens, the others wait » ; depuis P7 un lancement fini ne laisse plus de verrou. — [recovery.rs L19, L42](crates/asciitect_app/src/recovery.rs), [dialogs.rs L460-467](crates/asciitect_app/src/dialogs.rs), [sante §9.2 P7](docs/sante/2026-10-cloud.md)
- **[livré]** Ouverture par argument : `asciitect.exe <chemin>` (premier argument, rendu absolu) passe par les contrôles de Fichier → Ouvrir ; association `.asciitect` seulement (pas `.asciifont`, décision 2026-10-11) ; **chaque double-clic ouvre une fenêtre de plus**. — [main.rs L10-13](crates/asciitect_app/src/main.rs), [spec L408-409, L435-453](docs/superpowers/specs/2026-10-02-asciitect-design.md)
- **[livré, inutilisé]** `Pending::OpenPath` / `App::open_file` préparés pour ouvrir un fichier dans la fenêtre déjà ouverte : « Nothing calls it yet ». — [app/desktop.rs L63](crates/asciitect_app/src/app/desktop.rs), [sante Q15](docs/sante/2026-10-cloud.md)
- **[écarté]** Fichiers récents : « Non retenu : fichiers récents, bouton de réinitialisation, mécanisme de persistance d'eframe … mémoriser la dernière police pour les nouveaux documents » (lot 4 bis, 2026-10-10). — [spec L357-359](docs/superpowers/specs/2026-10-02-asciitect-design.md)
- **[absent]** Glisser-déposer d'un fichier sur la fenêtre de bureau (aucun `dropped_files`/`hovered_files` dans `crates/`). Dans le navigateur, « déposer un fichier sur la page pour l'ouvrir » est **[écarté]** « en écrivant, à réviser si besoin ». — recherche `crates/`, [spec L718-720](docs/superpowers/specs/2026-10-02-asciitect-design.md)
- **[absent]** Plusieurs documents dans une fenêtre (onglets) ; modèles de démarrage. — recherche `crates/`
- **[livré]** Navigateur, ouvrir : confirmation si modifié, sélecteur limité aux `.asciitect`, refus avant lecture au-delà de 64 Mio (projet, `.asciifont`) et 16 Mio (TTF/OTF). — [spec L562-574](docs/superpowers/specs/2026-10-02-asciitect-design.md), `browser.rs` (`FileKind::limit()`)
- **[livré]** Navigateur, enregistrer : fenêtre « Save drawing » avec le nom prérempli, téléchargement `<nom>.asciitect` ; nom vide ou avec `\ / : * ? " < > |` refusé ; si le téléchargement ne peut pas partir, erreur et l'étoile reste (Q8). — [spec L576-590](docs/superpowers/specs/2026-10-02-asciitect-design.md), [sante §9.2 Q8](docs/sante/2026-10-cloud.md)
- **[écarté]** Navigateur : « un avertissement avant de quitter l'onglet, seulement si le dessin n'est pas enregistré, et rien d'autre (pas de copie de secours en ligne) » (2026-10-11) ; le vrai « Enregistrer » qui réécrit le même fichier (File System Access, Chrome/Edge) écarté en écrivant. — [spec L533-535, L718-719](docs/superpowers/specs/2026-10-02-asciitect-design.md)
- **[doc] Limites assumées en ligne** : la page ne sait pas si le navigateur a vraiment écrit le fichier (annuler dans le navigateur laisse croire le dessin enregistré) ; chaque enregistrement crée un nouveau fichier numéroté « dessin (1).asciitect » ; pas d'« Enregistrer sous ». — [spec L583-590](docs/superpowers/specs/2026-10-02-asciitect-design.md)
- **[livré]** Préférences mémorisées (bureau : `preferences.txt` ; navigateur : `localStorage`, même texte) : taille et état maximisé de la fenêtre (la position est notée mais **pas restaurée**, décision 2026-10-10), grille, transparence, pelure d'oignon, boucle, onglet du panneau droit, hauteur de timeline, dernier dossier (bureau), format / échelle / boucle d'export. Jamais rien du document, ni police, ni zoom. — [preferences.rs L92, L118-139](crates/asciitect_app/src/preferences.rs), [main.rs L21-27](crates/asciitect_app/src/main.rs), [spec L344-359, L604-610](docs/superpowers/specs/2026-10-02-asciitect-design.md)

### Inferences
- Les reproches « perte de travail après plantage » trouvent une réponse forte sur le bureau (secours toutes les 10 s, écriture atomique, tests de concurrence) et faible dans le navigateur (seul l'avertissement de fermeture protège ; un plantage de l'onglet perd tout : « Unsaved changes are lost »).
- Les reproches « pas de fichiers récents » ou « impossible de glisser un fichier » s'appliquent à Asciitect aujourd'hui ; le premier est une décision explicite, le second ne l'est pas sur le bureau.

### Gaps
- `verify.ps1 -Installer` après P7 (verrou effacé) et l'enregistrement sur noms longs / fichier en lecture seule sous Windows : à vérifier ([sante §9.5 points 1-3](docs/sante/2026-10-cloud.md)).

---

## 3. Interface : disposition, zoom, grille, thème, HiDPI, découvrabilité

### Takeaway
Disposition fixe à la Aseprite (outils et couleurs à gauche, canevas, panneau droit Typographer / Animation, timeline en bas, barre d'état), thème sombre unique, interface en anglais. Zoom à crans ¼, ½, 1…32 (lissé sous ×1), Ajuster, molette autour du pointeur. Grille et damier optionnels et mémorisés. Découvrabilité : infobulle « action · raccourci » sur chaque bouton, ligne d'aide par outil au-dessus du canevas, fenêtre F1 (raccourcis + crédits). Pas de tutoriel, pas de manuel.

### Cited Findings
- **[livré]** Zoom : `MIN_ZOOM = 0.25`, `MAX_ZOOM = 32.0` ; crans ¼, ½ puis entiers ; libellés « ½× », « ¼× » ; une valeur hors échelle est ramenée au cran le plus proche ; Ajuster choisit le plus grand cran qui montre tout le dessin, ¼ au minimum. Sous ×1 l'image est lissée. — [view.rs L6-9, L73-117, tests L278-321](crates/asciitect_app/src/view.rs), [spec L335-342](docs/superpowers/specs/2026-10-02-asciitect-design.md)
- **[écarté]** « Non retenu : fraction libre, réglage du lissage » (2026-10-10). — [spec L342](docs/superpowers/specs/2026-10-02-asciitect-design.md)
- **[livré]** Déplacement de la vue : bouton du milieu, ou Espace + bouton gauche ; molette = zoom autour du pointeur. — [canvas.rs L218, L247-249](crates/asciitect_app/src/canvas.rs)
- **[livré]** Grille de cellules optionnelle, mais **invisible quand une cellule fait moins de 6 points à l'écran** : avec la police 8×8, le bouton Grid ne fait rien à ½ et ¼ (report noté). — [canvas_overlay.rs L70-75](crates/asciitect_app/src/canvas_overlay.rs), [plan confort, État « Reporté »](docs/superpowers/plans/2026-10-10-confort-usage.md)
- **[livré]** Grands canevas : au-delà de 32 Mpx (`DISPLAY_PIXELS = 1 << 25`), canevas, pelure et aperçu s'affichent réduits (un trait d'un pixel ne disparaît jamais) ; l'aperçu dit « 1:N pixels ». Remplace l'ancien refus « too large to display ». — [frame.rs L32](crates/asciitect_app/src/frame.rs), [animation/preview.rs L74-75](crates/asciitect_app/src/animation/preview.rs), [sante §9.2 Q11](docs/sante/2026-10-cloud.md)
- **[écarté]** Thème : « Thème sombre uniquement » (palette Sortypix) ; code : `ctx.set_theme(egui::Theme::Dark)`. — [spec §7 L134-137](docs/superpowers/specs/2026-10-02-asciitect-design.md), [theme.rs L13-15](crates/asciitect_app/src/theme.rs)
- **[supposé]** Mise à l'échelle de l'interface : le zoom d'interface d'egui (Ctrl + / −) est pris en compte pour mémoriser la taille de fenêtre ; il n'est pas mémorisé lui-même. HiDPI géré par eframe ; seul le navigateur a un scénario « écran à 150 % » dans le banc. — [app/settings.rs L37-41](crates/asciitect_app/src/app/settings.rs), [plan confort, État](docs/superpowers/plans/2026-10-10-confort-usage.md), [plan pas-à-pas, État](docs/superpowers/plans/2026-10-13-navigateur-pas-a-pas.md)
- **[livré]** Fenêtre de bureau : taille par défaut et taille minimale (`layout::MIN_WINDOW`) ; titre au nom du dessin. — [main.rs L21-22](crates/asciitect_app/src/main.rs)
- **[livré]** Infobulles « Label · Shortcut » (« Cmd » sur Mac ; sans raccourci pour Nouveau dans le navigateur). — [shortcuts.rs L187-190, L203-265](crates/asciitect_app/src/shortcuts.rs)
- **[livré]** Ligne d'aide par outil, ex. « Drag to draw · Space + drag pans · Wheel zooms », « Drag to select · Drag inside to move », « Click to type · Enter starts a line · Esc ends text ». — [canvas_overlay.rs L33-46](crates/asciitect_app/src/canvas_overlay.rs)
- **[livré]** Fenêtre F1 : la table des raccourcis puis « Credits » (police font8x8, palette Resurrect 64) ; elle ne mentionne pas Espace + glisser, molette ni bouton du milieu. — [dialogs.rs L471-493](crates/asciitect_app/src/dialogs.rs)
- **[absent / report sans échéance]** Démarrage guidé et préréglages : « se traitent avec la persistance des préférences » (2026-10-03) ; les préférences sont livrées, le démarrage guidé non. — [atelier-evolution L43-45](docs/superpowers/specs/2026-10-03-atelier-evolution.md)
- **[livré]** Panneau droit : onglets « Typographer » / « Animation » (décision A1 du 2026-10-10). — [atelier-evolution L54-58](docs/superpowers/specs/2026-10-03-atelier-evolution.md)
- **[écarté]** Mode « Focus » écarté ; aucun navigateur (mini-carte) pour un dessin fixe (2026-10-03). — [atelier-evolution L8-12](docs/superpowers/specs/2026-10-03-atelier-evolution.md)

### Inferences
- Les reproches d'interface « austère / boutons texte » touchent surtout la timeline (section 9), le reste suit les icônes au trait de la famille Sortypix.
- Le reproche « pas de thème clair » s'appliquerait, par décision.

### Gaps
- Apparence réelle, lisibilité et fluidité : jugées « à l'œil par Mickaël », listes non revenues par écrit ([plan confort, État](docs/superpowers/plans/2026-10-10-confort-usage.md), mémoire `cadrage-asciitect.md`).

---

## 4. Raccourcis clavier

### Takeaway
Une seule table de 26 actions, figée aujourd'hui ; Ctrl et Maj doivent correspondre exactement, Alt ne déclenche rien. Aucun raccourci d'animation (lecture, frame suivante, pelure). Rétablir = Ctrl+Y seulement. La modification des touches est prévue (5 d, « À cadrer ») et la table « vivante » qui la permettra existe déjà.

### Cited Findings
- **[livré]** Table : Ctrl+N, Ctrl+O, Ctrl+S, Ctrl+Maj+S, Ctrl+E (Export…), Ctrl+Z, Ctrl+Y, Ctrl+X/C/V, Suppr, Ctrl+A, Échap (désélectionner), `=` / `-` (zoom), `F` (ajuster), B E L U G I M T (outils), `X` (échanger les couleurs), F1. — [shortcuts.rs L11-37, L131-163](crates/asciitect_app/src/shortcuts.rs)
- **[livré]** Résolution : « Ctrl and Shift must match exactly; Alt never matches. » Donc Ctrl+Maj+Z ne rétablit pas, et `+` (Maj+= sur clavier US) ne zoome pas ; aucune touche `Key::Plus` liée [supposé : le `+` du pavé numérique non plus]. — [shortcuts.rs L273-286](crates/asciitect_app/src/shortcuts.rs), recherche `Key::Plus`
- **[livré]** Touches câblées hors table : flèches (déplacer la sélection d'une cellule, curseur de texte), Entrée (poser un collage flottant, nouvelle ligne en texte), Retour arrière, Début/Fin, Échap (annuler un geste). — [app/keyboard.rs L56-92](crates/asciitect_app/src/app/keyboard.rs)
- **[livré]** Navigateur : Ctrl+N et Ctrl+Maj+S restent au navigateur (non annoncés) ; F1 et Ctrl+E sont repris à la page ; copier/couper/coller et les touches de caractère restent au navigateur ; « Cmd » écrit sur Mac. — [shortcuts.rs L340-354](crates/asciitect_app/src/shortcuts.rs), [spec L612-624](docs/superpowers/specs/2026-10-02-asciitect-design.md)
- **[livré, préparation]** « Une seule table vivante des raccourcis, lue par la fenêtre, les bulles d'aide et l'écouteur de la page (`shortcuts::rebind`). Aucun écran ne change encore une touche : c'est le lot 5 d. » — [sante §9.2 Q14](docs/sante/2026-10-cloud.md), [shortcuts.rs L124-127](crates/asciitect_app/src/shortcuts.rs)
- **[prévu]** 5 d « Raccourcis modifiables : un écran pour changer les touches », « À cadrer », en dernier mais gardé dans la première version (choix de Mickaël, 2026-10-11), en ligne aussi (Q14 A). — [spec L397-401](docs/superpowers/specs/2026-10-02-asciitect-design.md), [sante Q14](docs/sante/2026-10-cloud.md)
- **[absent]** Raccourcis pour lecture/pause, frame précédente/suivante, pelure d'oignon, calques, taille de pinceau, palette. — [shortcuts.rs L11-37](crates/asciitect_app/src/shortcuts.rs)

### Inferences
- Un utilisateur d'Aseprite cherchera Ctrl+Maj+Z, `,`/`.` pour les frames, Entrée pour la lecture : rien de cela n'existe aujourd'hui.

### Gaps
- Contenu exact de l'écran 5 d (conflits, réinitialisation, export des touches) : non cadré.

---

## 5. Outils de dessin

### Takeaway
Exactement huit outils, inchangés depuis le 2026-10-10 : crayon, gomme, ligne, rectangle (contour), remplissage, pipette, sélection rectangulaire, texte. Pinceau d'une cellule qui écrit toujours la cellule entière (glyphe + couleur de glyphe + fond). Rien d'autre n'est prévu.

### Cited Findings
- **[livré]** `enum Tool` : Pencil, Eraser, Line, Rect (« Paints the outline of a rectangle »), Fill (« the identical cells connected by their sides »), Picker, Select, Text. — [session.rs L23-40](crates/asciitect_core/src/session.rs)
- **[livré]** Pipette : lit la cellule du **calque actif** et de la frame active (pas l'image aplatie) ; une cellule vide ne change rien. — [session.rs L728-742](crates/asciitect_core/src/session.rs)
- **[livré]** Remplissage : inondation à 4 voisins des cellules strictement identiques (pas de tolérance, pas de mode par couleur). — [shape.rs L51](crates/asciitect_core/src/shape.rs)
- **[livré]** Aperçu fidèle sous le pointeur (vrai glyphe, vraies couleurs) ; un trait commencé et fini dans la marge ne marque plus le dessin modifié (corrigé `1a6658c`). — [canvas_overlay.rs](crates/asciitect_app/src/canvas_overlay.rs), [sante §2](docs/sante/2026-10-cloud.md)
- **[livré]** Texte : caractères tapés posés avec les couleurs du pinceau ; tout caractère présent dans la police se tape directement (ex. `é` depuis la police 351 glyphes) ; un caractère absent est ignoré. — [app/keyboard.rs L44-48](crates/asciitect_app/src/app/keyboard.rs), [spec L367-368](docs/superpowers/specs/2026-10-02-asciitect-design.md)
- **[livré]** Seul le bouton gauche dessine : aucun traitement du bouton droit sur le canevas [supposé d'après l'absence de `secondary` dans `canvas.rs`] ; milieu = déplacer la vue. — [canvas.rs L218-249](crates/asciitect_app/src/canvas.rs)
- **[doc]** Périmètre de la première version : « crayon, gomme, ligne, rectangle, remplissage, pipette, sélection avec déplacement et copier/coller, saisie de texte au clavier, annuler/rétablir, zoom ». — [spec §3 L44-45](docs/superpowers/specs/2026-10-02-asciitect-design.md)
- **[absent]** Ellipse/cercle, rectangle plein, taille ou forme de pinceau, symétrie/miroir, dégradé, tramage, rampes d'ombrage, tampons, remplacement de couleur, peinture « glyphe seul » ou « couleur seule » (la tuile « No glyph » écrit une cellule sans glyphe, donc efface le glyphe). Aucune décision écrite. — recherche `ellipse|circle|symmetr|mirror|brush_size` dans `crates/` (seules occurrences : icônes, sélecteur, marges egui)

### Inferences
- Les reproches « outils trop limités » visant des concurrents simples s'appliquent aussi à Asciitect ; ses forces sont ailleurs (police éditable, GIF exact, timeline).

### Gaps
- Aucune trace d'intention (refus ou report) sur ellipse, symétrie, pinceaux : c'est « absent, non décidé ».

---

## 6. Sélection et transformations

### Takeaway
Sélection rectangulaire seule : glisser, déplacer (contenu visible), flèches, Ctrl+A, Suppr, couper/copier/coller avec collage flottant (Entrée / Échap). Aucune transformation (retourner, pivoter, redimensionner), ni lasso ni baguette magique.

### Cited Findings
- **[livré]** Collage sous le pointeur, sinon à la sélection, sinon en haut à gauche ; les cellules vides du presse-papiers laissent le dessin intact. — [app.rs L305-315](crates/asciitect_app/src/app.rs), [session/selection.rs](crates/asciitect_core/src/session/selection.rs)
- **[livré]** Copier/couper mettent aussi la sélection **en texte** dans le presse-papiers du système ; Ctrl+V colle du texte système seulement quand l'outil Texte attend une saisie, sinon il colle le presse-papiers interne. — [app/keyboard.rs L36-43](crates/asciitect_app/src/app/keyboard.rs)
- **[livré]** Sur un calque verrouillé, le contour d'une sélection ne suit plus le pointeur (Q13). — [sante §9.2 Q13](docs/sante/2026-10-cloud.md)
- **[absent]** Retournement, rotation, mise à l'échelle de la sélection, lasso, baguette magique, sélection par couleur ; coller du texte extérieur comme sélection flottante. — recherche `flip|rotate` (seules occurrences sans rapport : `resize.rs`, `timeline.rs`, `save.rs`)

### Inferences
- Le collage de texte ASCII venu d'ailleurs ne fonctionne que comme frappe au curseur de l'outil Texte : utile, mais pas comme un « import » d'art ASCII existant.

### Gaps
- Pas de décision écrite sur les transformations.

---

## 7. Couleur et palette

### Takeaway
Couleur libre 24 bits par référence à une palette de document sans limite (Resurrect 64 par défaut), deux couleurs nommées « Glyph » et « Background » (fond transparent possible), sélecteur maison toujours visible, modification d'une entrée qui recolore tout le dessin en une étape d'annulation. Pas d'import/export de palette, pas de suppression ni de réorganisation d'entrées.

### Cited Findings
- **[livré]** Couleurs par référence, palette sans taille limite, modifier une entrée recolore le dessin (décision §2). — [spec L37, L71-73](docs/superpowers/specs/2026-10-02-asciitect-design.md), [color.rs](crates/asciitect_core/src/color.rs)
- **[livré]** Colonne couleurs : blocs sur 8 colonnes + « + », case-pinceau, pastilles « Glyph » / « Background », échange `X`, « No background », sélecteur TSV + hex ; double-clic = mode modification « Editing swatch — every cell using it changes ». Une couleur réglée n'entre dans la palette qu'au premier trait. — [ergonomie §4 L54-98](docs/superpowers/specs/2026-10-03-ergonomie-design.md), [colors.rs](crates/asciitect_app/src/colors.rs)
- **[livré]** Bouton Annuler actif pendant le réglage d'une couleur ; Rétablir grisé à ce moment (P12). — [sante §9.2 P12](docs/sante/2026-10-cloud.md)
- **[écarté du lot 1c]** « choix entre plusieurs palettes prêtes à l'emploi ; suppression ou réorganisation d'entrées de palette » : hors périmètre du lot 1c (2026-10-03) ; aucun lot ultérieur ne les reprend. — [ergonomie §8 L195-199](docs/superpowers/specs/2026-10-03-ergonomie-design.md)
- **[absent]** Import/export de palette (`.gpl`, `.pal`, Lospec…), curseurs RGB/HSL numériques, pipette d'écran, palettes bornées 16/256 ou mode indexé strict. — recherche `crates/` (la seule mention de Lospec est le commentaire de source de Resurrect 64 dans `color.rs`)
- **[doc]** La palette ne fait que grandir : « Les essais ne polluent donc pas la palette, qui ne sait pas supprimer d'entrée. » — [ergonomie L82-85](docs/superpowers/specs/2026-10-03-ergonomie-design.md)

### Inferences
- Reproches « gestion de palette pauvre » : applicables (pas d'import Lospec, pas de tri ni suppression).

### Gaps
- Aucun document ne dit si la gestion de palette reviendra après la première version.

---

## 8. Calques

### Takeaway
Calques nommés, ordonnés, masquables, verrouillables, supprimables (au moins un reste), superposés **par cellule** (le glyphe du dessus gagne, le premier fond opaque cache le dessous). Ni opacité ni modes de fusion (hors première version), ni fusion de calques, groupes ou cels liés.

### Cited Findings
- **[livré]** Boutons « Add layer », « Delete layer », « Layer up », « Layer down », « Rename layer » / « Apply name » ; cases « Visible » et « Locked » par calque. — [animation.rs L165-259](crates/asciitect_app/src/animation.rs)
- **[livré]** Règle de superposition par cellule (décision §2). — [spec L38, L74-77](docs/superpowers/specs/2026-10-02-asciitect-design.md)
- **[écarté]** « opacité et modes de fusion des calques » : hors première version. — [spec §3 L56-57](docs/superpowers/specs/2026-10-02-asciitect-design.md)
- **[absent]** Fusionner / aplatir des calques, dupliquer un calque, groupes, cels liés, calque de référence. — recherche `merge|flatten_layers|linked` dans `crates/`

### Inferences
- La superposition par cellule est cohérente avec l'export texte (l'image aplatie reste une grille), ce qui explique l'absence d'opacité.

### Gaps
- Pas de décision écrite sur « dupliquer un calque » ou « fusionner vers le bas ».

---

## 9. Animation

### Takeaway
Frames avec durée individuelle en millisecondes, timeline en bas sous forme de boutons texte et d'une grille « L1 · F1 », lecture/pause, précédent/suivant, boucle ou arrêt en fin, pelure d'oignon ±1 frame non réglable, aperçu 1:1 dans l'onglet Animation. Les tags existent dans le modèle et le fichier mais leur interface est retirée par décision. Pas de vignettes, pas de glisser-déposer, pas de raccourcis.

### Cited Findings
- **[livré]** Ligne de commandes : « Play » / « Pause », « Previous frame », « Next frame », « Loop playback », « Onion skin », « Duration » ; puis « Add frame », « Duplicate frame », « Delete frame », « Move frame left », « Move frame right » ; grille de cels « L{n} · F{n} ». — [animation.rs L74-157, L271](crates/asciitect_app/src/animation.rs)
- **[livré]** Lecture : sans boucle, elle s'arrête quand le temps total est écoulé ; pas de ping-pong ni de lecture inversée. — [animation/playback.rs L24-33](crates/asciitect_app/src/animation/playback.rs)
- **[livré]** Pelure d'oignon : frame d'avant en bleu, d'après en orange, seulement les pixels que la frame courante n'a pas ; jamais dans le document ni les exports ; mise à jour par zones depuis Q3. Aucun réglage de portée, d'opacité ni de couleur. — [animation/onion.rs L1-30](crates/asciitect_app/src/animation/onion.rs), [sante §9.2 Q3](docs/sante/2026-10-cloud.md)
- **[livré]** Aperçu de l'onglet Animation : pixels exacts « 1:1 pixels · scroll to inspect » (ou « 1:N » réduit), indépendant du zoom, suit la lecture. — [animation/preview.rs L74-75](crates/asciitect_app/src/animation/preview.rs)
- **[livré]** Une suite de réglages de durée forme une seule étape d'annulation (Q1). — [sante §9.2 Q1](docs/sante/2026-10-cloud.md)
- **[écarté]** « Retirés le 2026-10-10 par Mickaël : l'éditeur de tags d'animation et la planche de sprites. Ce sont des besoins de jeu vidéo, pas ceux du public visé, et ils alourdissent l'outil. » Le fichier garde les tags. Aucune occurrence de « tag » dans `crates/asciitect_app/src`. — [spec L59-62](docs/superpowers/specs/2026-10-02-asciitect-design.md), [project.rs](crates/asciitect_io/src/project.rs)
- **[écarté]** Cadence globale : « Conserver les durées du document plutôt que proposer un réglage de cadence. » — [spec L221](docs/superpowers/specs/2026-10-02-asciitect-design.md)
- **[écarté]** « glyphes animés » : hors première version. — [spec L56](docs/superpowers/specs/2026-10-02-asciitect-design.md)
- **[absent]** Vignettes de cels, réordonner par glisser-déposer, sélection de plusieurs frames, opérations sur une plage, cels liés, raccourcis d'animation, virtualisation de la timeline (« crée des widgets pour toutes les frames et tous les calques »). — [animation.rs](crates/asciitect_app/src/animation.rs), [plan animation L56](docs/superpowers/plans/2026-10-10-atelier-animation.md)

### Inferences
- Les reproches « timeline peu ergonomique » (vignettes, glisser, raccourcis) sont pertinents face à Asciitect ; le noyau fonctionnel (calques × frames, durées par frame, oignon, lecture) est présent.

### Gaps
- Tenue de la timeline sur des centaines de frames : non mesurée [doc].

---

## 10. Typographie (« Typographer »)

### Takeaway
La police est un objet de création : planche de tous les glyphes, éditeur pixel sous la planche dont chaque retouche change aussitôt le dessin et l'animation, nouveaux glyphes et variantes, import TTF/OTF binarisé, fichiers `.asciifont`, bibliothèque personnelle (bureau). La police intégrée a 351 glyphes (ASCII, Latin-1 accentué, cadres, blocs). Pas de suppression de glyphe ni d'outils de glyphe, pas d'import de polices bitmap.

### Cited Findings
- **[livré]** Police intégrée : deux entrées « Font8x8 8×8 » et « Font8x8 Tall 8×16 » ; 351 glyphes = U+0020–007E, U+00A0–00FF, U+2500–257F, U+2580–259F (font8x8, domaine public). — [builtin.rs L32, L105](crates/asciitect_io/src/builtin.rs), [spec L361-369](docs/superpowers/specs/2026-10-02-asciitect-design.md)
- **[écarté]** « Non retenu : grec, hiragana et autres familles de font8x8 ; extension de l'import TTF » (2026-10-10). — [spec L368-369](docs/superpowers/specs/2026-10-02-asciitect-design.md)
- **[livré]** Cellule de 1 à 64 px par côté, largeur et hauteur indépendantes (`MAX_CELL_SIZE = 64`) ; au plus 65 536 glyphes par police (`MAX_GLYPHS`, P6). — [font.rs L4-7](crates/asciitect_core/src/font.rs), [sante §9.2 P6](docs/sante/2026-10-cloud.md)
- **[livré]** Règle d'un nouveau glyphe dans le cœur : un seul caractère, ni contrôle, ni invisible/combinant, pas déjà pris. — [session/fonts.rs L66-69](crates/asciitect_core/src/session/fonts.rs), [sante §9.2 P10](docs/sante/2026-10-cloud.md)
- **[livré]** Import TTF/OTF : binarisation par seuil, réglages taille de cellule / px par em / seuil, « Update preview » avant « Apply font » ; garde-fou contre les polices piégées ; tables de polices variables coupées (Q7 : l'instance par défaut est importée). — [import_font.rs](crates/asciitect_io/src/import_font.rs), [sante §2, §9.2 Q7](docs/sante/2026-10-cloud.md)
- **[livré]** « Your fonts » (bibliothèque personnelle dans `%APPDATA%\Asciitect\fonts`) sur le bureau ; **[écarté]** en ligne : « polices : import TTF et polices par fichier, sans la liste « Your fonts » » (2026-10-11). — [fonts.rs L405](crates/asciitect_app/src/fonts.rs), [spec L535](docs/superpowers/specs/2026-10-02-asciitect-design.md)
- **[écarté]** « Tous les glyphes restent directement accessibles : aucune recherche, aucun filtre All/Recent/Favorites, aucun sous-ensemble par défaut » (2026-10-03). — [atelier-evolution L10-11](docs/superpowers/specs/2026-10-03-atelier-evolution.md)
- **[écarté]** « glyphes multicolores » : hors première version. — [spec L56-57](docs/superpowers/specs/2026-10-02-asciitect-design.md)
- **[prévu, non daté]** Export de la police en TTF : « une idée notée : c'est un chantier à cadrer à part ». — [spec L311-312](docs/superpowers/specs/2026-10-02-asciitect-design.md)
- **[absent]** Supprimer un glyphe, changer le caractère d'un glyphe existant, outils de glyphe (décaler, retourner, inverser, effacer), import BDF/PSF/planche PNG/polices REXPaint. — recherche `remove_glyph|delete_glyph|set_glyph_char` : aucune occurrence
- **[doc]** Laissé tel quel : l'import TTF garde les caractères invisibles (trait d'union conditionnel…), qui s'exportent en `?` ; « c'est à toi de décider ». — [sante §9.6](docs/sante/2026-10-cloud.md)

### Inferences
- La force différenciante (édition de glyphes en direct + import TTF + `.asciifont`) est intacte ; les reproches « pas de CP437 complet » s'atténuent (cadres et blocs fournis) mais les glyphes CP437 spécifiques (smileys, flèches…) restent à dessiner ou importer [supposé : non présents dans les plages listées].

### Gaps
- Qualité visuelle de l'import TTF sur des polices réelles : à regarder par Mickaël ([sante §6 point 6](docs/sante/2026-10-cloud.md)).
- Polices CFF (`.otf`) : sous-programmes imbriqués potentiellement coûteux « soupçonné, non construit » ([sante §3](docs/sante/2026-10-cloud.md)).

---

## 11. Export et import : formats et options

### Takeaway
Trois exports dans un seul dialogue « Export… » (PNG, GIF, TXT), sur le bureau comme dans le navigateur (téléchargements) : PNG de la frame courante à l'échelle entière 1-64, GIF exact de toutes les frames (échelle, boucle, sans réduction de couleurs, délais par pas de 10 ms, minimum 10 ms), texte brut de la frame courante. Import : seulement les projets, `.asciifont` et TTF/OTF. Aucun format de la scène.

### Cited Findings
- **[livré]** Réglages d'export : `format`, `scale`, `looping` ; choix « PNG / GIF / TXT » ; « Scale » jusqu'à `MAX_SCALE = 64` ; par défaut PNG, échelle 4, boucle. — [dialogs.rs L48-58, L322-340](crates/asciitect_app/src/dialogs.rs), [render lib.rs L13-16](crates/asciitect_render/src/lib.rs), [gif_export.rs L25-35](crates/asciitect_io/src/gif_export.rs)
- **[livré]** PNG : frame courante seulement (`export_png(doc, frame, scale)`), transparence conservée ; gros PNG calculés pas à pas avec avancement et Annuler (Q10). — [export.rs L63, L112](crates/asciitect_io/src/export.rs), [sante §9.2 Q10](docs/sante/2026-10-cloud.md)
- **[livré]** GIF : toutes les frames, pixels exacts, palettes locales si nécessaire, transparence, images identiques fusionnées (leurs ms additionnées avant arrondi, P1), aperçu animé, poids exact, « Preparing GIF… 7 / 12 ». Délai : `((delay_ms + 5) / 10).max(1)` centièmes, message « Timing adjusted to GIF's 10 ms steps (minimum 10 ms). » — [gif_export.rs L329-331](crates/asciitect_io/src/gif_export.rs), [dialogs/gif_export.rs L254](crates/asciitect_app/src/dialogs/gif_export.rs), [spec L652-654](docs/superpowers/specs/2026-10-02-asciitect-design.md)
- **[livré]** Limites GIF : refus explicite si une image dépasse 256 couleurs (255 avec transparence) ; image ≤ `MAX_PIXELS / 4` = 16 777 216 px, ≤ 65 535 px par axe ; fichier ≤ 256 Mio. — [gif_export.rs L20-21, L58-66](crates/asciitect_io/src/gif_export.rs)
- **[écarté]** « A1, export exact uniquement. La réduction volontaire des couleurs (A2) n'est pas retenue » ; « aucun curseur « qualité » ni sélecteur d'algorithme » ; comparatif original/optimisé « n'est pas proposé » (2026-10-10). — [spec L193-233](docs/superpowers/specs/2026-10-02-asciitect-design.md)
- **[prévu, en attente de mesure] P11** : « les navigateurs jouent les délais sous 20 ms à environ 100 ms ; encoder au moins 20 ms et le signaler (soupçonné, non vérifié dans un navigateur) ». Décision « P11 A (vérifier d'abord dans Edge) » ; rien n'est changé dans le code ; scénario : GIF de 3 images de 10 ms à regarder dans Edge. — [sante §5 P11, §9.2, §9.5 point 7](docs/sante/2026-10-cloud.md), [CLAUDE.md](CLAUDE.md)
- **[absent]** Options GIF : plage de frames, choix par tag, mise à l'échelle non entière, nombre de répétitions fini (seulement boucle infinie ou une lecture), tramage. — [gif_export.rs L25-30](crates/asciitect_io/src/gif_export.rs)
- **[livré]** TXT : frame courante, calques visibles fusionnés, espace pour une case sans glyphe, `?` pour un glyphe sans caractère ou un caractère invisible/combinant (P2), espaces et lignes de fin retirés, UTF-8 sans BOM, LF ; avis « couleurs et dessins de glyphes non exportés ». — [spec L257-298](docs/superpowers/specs/2026-10-02-asciitect-design.md), [plain_text.rs](crates/asciitect_core/src/plain_text.rs), [export_text.rs](crates/asciitect_io/src/export_text.rs)
- **[écarté]** Export texte, « Non retenu, pour ne pas le redemander » : séquences ANSI, toutes les frames dans un fichier, bouton de copie, choix du caractère de remplacement, commande CLI (2026-10-10). Nuance : le CLI a ensuite reçu `export-text` comme référence du banc web. — [spec L308-310](docs/superpowers/specs/2026-10-02-asciitect-design.md), [cli main.rs L54-58](crates/asciitect_cli/src/main.rs)
- **[écarté]** Planche de sprites (2026-10-10) ; formats de la scène (.ans, .xp), vidéo, HTML, conversion d'image en ASCII : hors première version. — [spec L54-62](docs/superpowers/specs/2026-10-02-asciitect-design.md)
- **[absent]** SVG, APNG, WebP, MP4, XBin, import d'image, d'ANSI ou de texte en fichier. — [files.rs L80-140](crates/asciitect_app/src/files.rs)
- **[livré]** Navigateur : PNG, GIF, TXT téléchargés sous le nom du dessin, sans demander de nom (demander le nom des exports : écarté en écrivant). — [spec L592-593, L721](docs/superpowers/specs/2026-10-02-asciitect-design.md)
- **[livré]** CLI de développement (non livré par l'installateur) : `check`, `render`, `export-gif`, `export-text`, `import-font` ; refuse toute destination `.asciitect` (P16). — [cli main.rs L15, L54-58](crates/asciitect_cli/src/main.rs), [sante §9.2 P16](docs/sante/2026-10-cloud.md)

### Inferences
- Le reproche classique « GIF baveux / couleurs réduites » ne s'applique pas (export exact) ; le reproche inverse « export refusé quand trop de couleurs » peut s'appliquer.
- Le reproche « délais minimaux GIF ignorés par les navigateurs » est identifié mais non tranché (P11).

### Gaps
- Comportement des GIF à 10 ms dans Edge : à mesurer (scénario 9.5 point 7).

---

## 12. Annuler / rétablir

### Takeaway
Pile linéaire, une étape par geste, qui couvre tout ce qui modifie le document (dessin, palette, glyphes, police appliquée, taille du canevas, frames, calques, durées), plafonnée à 512 Mio (les plus anciennes disparaissent), et qui emmène à la frame et au calque modifiés. Rétablir = Ctrl+Y seul ; pas de panneau d'historique.

### Cited Findings
- **[livré]** `MAX_HISTORY_BYTES = 512 * 1024 * 1024` ; « au-delà, les plus vieilles annulations disparaissent (la dernière reste toujours) » (Q4 B, aussi sur le bureau). — [history.rs L12](crates/asciitect_core/src/history.rs), [sante §9.2 Q4, §9.4](docs/sante/2026-10-cloud.md)
- **[livré]** « Annuler et rétablir vont au calque et à la frame qu'ils changent » (P13). — [sante §9.2 P13](docs/sante/2026-10-cloud.md)
- **[livré]** Un seul « geste en cours » ; une modification d'un réglage de couleur valide = une étape ; test de modèle de 2 000 sessions aléatoires « annuler tout redonne le dessin ». — [sante §2, §9.2 Q1](docs/sante/2026-10-cloud.md)
- **[livré]** Rétablir : Ctrl+Y ; Ctrl+Maj+Z sans effet (modificateurs exacts). — [shortcuts.rs L143, L273-286](crates/asciitect_app/src/shortcuts.rs)
- **[absent]** Panneau d'historique, annulation sélective ; historique conservé après fermeture [supposé : le format n'a aucun bloc d'historique]. — [spec §6](docs/superpowers/specs/2026-10-02-asciitect-design.md)

### Inferences
- Les reproches « undo qui ne couvre pas tout » ou « undo qui saute ailleurs sans le montrer » sont traités ; « pas de Ctrl+Maj+Z » reste vrai.

### Gaps
- Aucun.

---

## 13. Limites de performance et de taille

### Takeaway
Canevas de 1 à 1024 cellules par côté, cellule jusqu'à 64×64 px ; image rendue jusqu'à 2^26 px, affichage réduit au-delà de 32 Mpx ; GIF jusqu'à 16,7 Mpx par image ; historique 512 Mio. Les gros calculs (GIF, PNG, ouverture de projet ou de police, import TTF) avancent pas à pas avec avancement et Annuler ; dans le navigateur, un pas de GIF peut figer la page jusqu'à ~0,8 s (accepté).

### Cited Findings
- **[livré]** `MAX_CANVAS = 1024` ; `MAX_CELL_SIZE = 64` ; `MAX_PIXELS = 1 << 26` ; `MAX_SCALE = 64` ; `DISPLAY_PIXELS = 1 << 25` ; `MAX_GIF_PIXELS = MAX_PIXELS / 4`. — [grid.rs L6](crates/asciitect_core/src/grid.rs), [font.rs L4](crates/asciitect_core/src/font.rs), [render lib.rs L13-16](crates/asciitect_render/src/lib.rs), [frame.rs L32](crates/asciitect_app/src/frame.rs), [gif_export.rs L20](crates/asciitect_io/src/gif_export.rs)
- **[livré]** Grilles partagées jusqu'à la première écriture : copie de secours d'un 1024×1024 de 5 ms à 0,4 µs (Q4). — [sante §9.2 Q4](docs/sante/2026-10-cloud.md)
- **[doc]** Navigateur : un pas de GIF dure 34 ms (80×25 à l'échelle 4), 134 ms (160×50), plus de 200 ms dès ~110×110 cases, jusqu'à 842 ms ; « Accepté par Mickaël : la page saccade alors quelques secondes ». Le bureau garde ses fils de travail (décision du 2026-10-13). — [spec L643-669](docs/superpowers/specs/2026-10-02-asciitect-design.md)
- **[doc]** Le navigateur s'arrête à 4 Gio de mémoire ; risque « Asciitect stopped » sur très grands dessins, réduit par Q4 et Q11. — [sante Q4, Q11](docs/sante/2026-10-cloud.md)
- **[doc]** Import TTF aux réglages extrêmes (64×64, 256 px/em) : pas de 50-100 ms au lieu de 2 ms visés. — [sante §3](docs/sante/2026-10-cloud.md)
- **[absent]** Limite explicite du nombre de frames ou de calques (aucune constante `MAX_FRAMES`/`MAX_LAYERS`). — recherche `crates/`

### Inferences
- 1024×1024 cellules suffit pour l'art ASCII courant ; les reproches « lenteur sur gros fichiers » se comparent à une timeline non virtualisée, seul point non optimisé connu.

### Gaps
- Fluidité réelle sur grand canevas : « à l'œil » ([sante §8.6 point 4](docs/sante/2026-10-cloud.md)).

---

## 14. Accessibilité, langue, extensibilité, collaboration, documentation

### Takeaway
Interface en anglais seulement (décision), thème sombre seul, noms accessibles AccessKit sur les éléments (servent aux tests). Aucun script, plugin ni collaboration, aucun accès réseau par principe. Aucune documentation utilisateur hors F1 et les infobulles ; la page du site est à faire.

### Cited Findings
- **[écarté]** « Langue de l'interface : Anglais seulement » (2026-10-02) ; traductions de l'installateur écartées. — [spec L33, L495](docs/superpowers/specs/2026-10-02-asciitect-design.md)
- **[livré]** Noms accessibles (AccessKit) utilisés par les tests d'interface egui_kittest. — [dialogs.rs](crates/asciitect_app/src/dialogs.rs) (occurrence `accesskit`), [plan lot1c, contraintes](docs/superpowers/plans/2026-10-03-lot1c-ergonomie.md)
- **[absent]** Thème clair ou à fort contraste, taille de texte réglable (hors zoom d'egui, [supposé]), test avec lecteur d'écran, navigation complète au clavier [supposé : le banc Edge pilote certains boutons par Tab/Espace]. — [theme.rs L13-15](crates/asciitect_app/src/theme.rs), mémoire `cadrage-asciitect.md` (sonde 6)
- **[écarté]** « scripts » : hors première version. — [spec L56-57](docs/superpowers/specs/2026-10-02-asciitect-design.md)
- **[écarté]** Principes : « aucun message en cas de succès, aucun accès réseau » ; « Pas de réseau, télémétrie » ; en ligne, après chargement, « ni mesure d'audience, ni police distante, ni cookie ». — [spec L141-142, L555-556](docs/superpowers/specs/2026-10-02-asciitect-design.md), [atelier-evolution L24](docs/superpowers/specs/2026-10-03-atelier-evolution.md)
- **[absent]** Collaboration, partage en ligne, comptes. — recherche `crates/`
- **[absent]** Manuel utilisateur, README, documentation du format (`docs/format.md` signalé manquant au lot 1a) ; `docs/` ne contient que `maquettes`, `sante`, `superpowers`. — [lot1a-suites](docs/superpowers/plans/2026-10-03-lot1a-suites.md), `ls docs`
- **[prévu]** Page du site et tournage du logiciel en action (5 c) : maquettes dans `docs/maquettes/site/` (planche retenue, `campfire.asciitect`, sonde de tournage par rendu hors écran). — [spec L396](docs/superpowers/specs/2026-10-02-asciitect-design.md), `docs/maquettes/site/`

### Inferences
- Les reproches « pas de traduction », « pas de mode clair », « pas de scripts » s'appliqueraient tous, par décision.

### Gaps
- Aucune étude d'accessibilité dans le dépôt.

---

## 15. Décisions produit qui restreignent le périmètre (liste de référence)

### Takeaway
La plupart des absences notables sont des choix assumés, datés et sourcés : à ne pas présenter comme des oublis.

### Cited Findings
- 2026-10-02 — Interface en anglais seulement ; thème sombre uniquement ; gratuit, distribué sur le site vitrine ; superposition des calques par cellule. — [spec §2, §7](docs/superpowers/specs/2026-10-02-asciitect-design.md)
- 2026-10-02 — Hors première version : formats de la scène (.ans, .xp), vidéo, HTML, conversion d'image en ASCII, glyphes animés, glyphes multicolores, scripts, mode tuilé, opacité et modes de fusion. — [spec L54-57](docs/superpowers/specs/2026-10-02-asciitect-design.md)
- 2026-10-03 — Focus écarté ; aucune recherche ni filtre dans la planche de glyphes ; aucun navigateur (mini-carte) pour un dessin fixe ; pas de sélecteur d'ancrage ni de comparaison Before/After au redimensionnement. — [atelier-evolution L8-16](docs/superpowers/specs/2026-10-03-atelier-evolution.md)
- 2026-10-03 — Taille en pixels seulement dans l'export ; hors lot 1c : choix de palettes prêtes, suppression/réorganisation d'entrées. — [ergonomie L33, L195-199](docs/superpowers/specs/2026-10-03-ergonomie-design.md)
- 2026-10-10 — Éditeur de tags et planche de sprites retirés (« besoins de jeu vidéo »). — [spec L59-62](docs/superpowers/specs/2026-10-02-asciitect-design.md)
- 2026-10-10 — GIF exact seulement (A1), pas de réduction de couleurs, pas de curseur qualité, pas de réglage de cadence. — [spec L193-224](docs/superpowers/specs/2026-10-02-asciitect-design.md)
- 2026-10-10 — Export texte « en petit » ; non retenus : ANSI, toutes frames, bouton copier, caractère de remplacement, commande CLI. — [spec L259, L308-310](docs/superpowers/specs/2026-10-02-asciitect-design.md)
- 2026-10-10 — Zoom : pas de fraction libre ni réglage du lissage ; préférences : pas de fichiers récents, pas de bouton de réinitialisation, pas de JSON, pas de mémoire de la dernière police ; **la fenêtre ne restaure que sa taille et l'état maximisé** (position notée, non restaurée) ; police intégrée : pas de grec, hiragana, etc. — [spec L342-369](docs/superpowers/specs/2026-10-02-asciitect-design.md), [plan confort, État](docs/superpowers/plans/2026-10-10-confort-usage.md)
- 2026-10-11 — Ordre du lot 5 (installateur d'abord, raccourcis en dernier) ; double-clic sur `.asciitect` seulement ; MIT ; installateur non signé ; Windows 64 bits seulement ; hors 5 a : signature, macOS/Linux, mise à jour automatique ; écartés : fenêtre unique, case raccourci bureau, traductions, archive portable, livraison du CLI. — [spec L387-496](docs/superpowers/specs/2026-10-02-asciitect-design.md)
- 2026-10-11 — Navigateur : avertissement avant de quitter seulement, **pas de copie de secours en ligne** ; pas de « Your fonts » en ligne ; **téléphone pas une cible** ; module web maison ; nom demandé à chaque enregistrement ; WebGL 2 exigé sans rendu dégradé ; écartés : vrai « Enregistrer » réécrivant le fichier, dépôt de fichier sur la page, hors connexion, nom des exports, raccourci de remplacement pour « Nouveau », banc Firefox/Safari. — [spec L533-538, L626-636, L718-723](docs/superpowers/specs/2026-10-02-asciitect-design.md)
- 2026-10-13 — Le bureau garde ses fils de travail ; les gros GIF qui saccadent dans le navigateur sont acceptés ; avancement affiché. — [spec L645-669](docs/superpowers/specs/2026-10-02-asciitect-design.md)
- 2026-10-14 (santé) — Lecteur de fichiers gardé tolérant (P5 B) ; historique plafonné à 512 Mio (Q4 B) ; affichage réduit au-delà de 32 Mpx (Q11) ; garde-fou TTF gardé tel quel (Q6 A) ; tables de polices variables coupées (Q7 A). — [sante §8.7, §9.2, §9.4](docs/sante/2026-10-cloud.md)

### Inferences
- Le public visé est « grand public venant d'Aseprite » plutôt que la scène ANSI ou le jeu vidéo (tags et planche retirés pour cette raison).

### Gaps
- Aucune décision écrite sur : outils de forme supplémentaires, transformations de sélection, gestion de palette après la v1, glisser-déposer de fichier sur le bureau, raccourcis d'animation.

---

## 16. Défauts et limites connus encore ouverts

### Takeaway
Pas de défaut grave connu ouvert dans le code ; restent des vérifications Windows non faites depuis la session santé, la question P11, et une série de limites assumées ou reportées.

### Cited Findings
- **À vérifier sous Windows (bloquant pour toute affirmation « vérifié »)** : `verify.ps1` et `verify.ps1 -Installer` sur `main` ; tests de secours sous charge ; verrou P7 ; enregistrement P8 (noms > 220 caractères, lecture seule, noms courts `OTHER~1.ASC`) ; police variable (Q7) ; canevas 1024×1024 en 8×16 réduit « 1:2 pixels » (Q11) bureau et Edge ; avancement et Annuler (Q10) ; scénario GIF 10 ms (P11) ; téléchargement d'un PNG dans Edge qui part quelques images après le clic ; molette haute résolution et pavé tactile ; dossier `%APPDATA%\Asciitect\fonts` intact après les tests. — [sante §6, §8.6, §9.5, §9.6](docs/sante/2026-10-cloud.md)
- **Laissé tel quel (santé)** : import TTF qui garde les caractères invisibles ; copie de secours lue d'un bloc ; historique compté à taille pleine (oublie un peu tôt) ; verrous des versions d'avant P7 jamais effacés ; `App::open_file` à brancher en attendant la fin d'un calcul. — [sante §9.6](docs/sante/2026-10-cloud.md)
- **Non corrigé (santé)** : coût du décompte TTF hors ordonnanceur (un pas peut durer plus qu'annoncé, ~0,5 s max) ; pas d'import TTF de 50-100 ms aux réglages extrêmes ; polices CFF soupçonnées ; `palette 0` reçoit du blanc ; préférences pathologiques (dossier avec saut de ligne) ; erreurs d'API inatteignables depuis l'interface. — [sante §3](docs/sante/2026-10-cloud.md)
- **Limites d'interface relevées dans le code** : grille invisible à ½ et ¼ (police 8×8) ; F1 ne liste pas les gestes de souris ; pas de Ctrl+Maj+Z ni de `+` pour zoomer ; Save as sans bouton ; pipette sur le calque actif seulement ; palette qui ne fait que grandir ; timeline non virtualisée. — sections 3, 4, 5, 7, 9
- **Limites assumées du navigateur** : pas de copie de secours (un plantage perd le travail) ; enregistrement non confirmé par le navigateur ; un fichier par enregistrement ; réglage changé moins d'une seconde avant la fermeture perdu ; pas de Ctrl+N ni Ctrl+Maj+S ; saccades sur gros GIF ; Firefox/Safari non testés. — [spec L583-610, L729-737](docs/superpowers/specs/2026-10-02-asciitect-design.md)
- **Limites assumées du bureau** : chaque double-clic ouvre une nouvelle fenêtre ; préférences « la dernière qui écrit l'emporte » entre fenêtres ; installateur non signé ; écran vide sans OpenGL 2. — [spec L431-433, L449-452](docs/superpowers/specs/2026-10-02-asciitect-design.md), [plan installateur, État](docs/superpowers/plans/2026-10-11-installateur.md)
- **Reports anciens non revérifiés** [doc, peut-être obsolètes] : `docs/format.md` manquant ; noms réservés Windows acceptés pour la récupération ; aucun avis quand le dossier de données est absent ; écriture des préférences silencieuse en cas d'échec. — [lot1a-suites](docs/superpowers/plans/2026-10-03-lot1a-suites.md), [lot1b-suites](docs/superpowers/plans/2026-10-03-lot1b-suites.md), [plan confort, État](docs/superpowers/plans/2026-10-10-confort-usage.md)
- **Recettes à l'œil jamais revenues par écrit** : remarques de Mickaël sur le lot 4 bis et l'installateur « ne sont pas arrivées par écrit ». — [spec L403-404](docs/superpowers/specs/2026-10-02-asciitect-design.md), mémoire `cadrage-asciitect.md`

### Inferences
- Pour la comparaison, Asciitect peut revendiquer une robustesse testée (fuzzing des lecteurs, test de modèle de l'annulation, banc Edge), mais pas encore un usage réel par des tiers : aucun retour d'utilisateur externe.

### Gaps
- Aucun utilisateur externe, donc aucun reproche réel contre Asciitect à ce jour.

---

## 17. Matrice de synthèse mise à jour (pour le rapprochement avec les reproches)

### Takeaway
Ligne par ligne, ce qu'un utilisateur peut faire aujourd'hui, avec le statut le plus précis possible.

### Cited Findings

| Fonctionnalité | Statut | Source |
|---|---|---|
| Windows 10+ x64, installateur par utilisateur | livré (non publié, non signé) | [asciitect.iss](packaging/asciitect.iss) |
| Version navigateur complète | livré (non hébergé, Edge seul testé) | [index.html](packaging/web/index.html) |
| macOS / Linux natifs | absent ; hors 5 a | [spec L490](docs/superpowers/specs/2026-10-02-asciitect-design.md) |
| Téléphone / tablette | écarté (2026-10-11) | [spec L536](docs/superpowers/specs/2026-10-02-asciitect-design.md) |
| Sauvegarde de secours + récupération | livré (bureau) ; écarté (navigateur) | [recovery.rs L19](crates/asciitect_app/src/recovery.rs) |
| Avertissement modifications non enregistrées | livré (bureau et navigateur) | [app.rs L227](crates/asciitect_app/src/app.rs) |
| Enregistrement atomique | livré | [save.rs](crates/asciitect_io/src/save.rs) |
| Double-clic sur un dessin | livré (nouvelle fenêtre à chaque fois) | [spec L449](docs/superpowers/specs/2026-10-02-asciitect-design.md) |
| Fichiers récents | écarté (2026-10-10) | [spec L357](docs/superpowers/specs/2026-10-02-asciitect-design.md) |
| Glisser-déposer de fichier | absent (bureau) ; écarté (navigateur) | [spec L720](docs/superpowers/specs/2026-10-02-asciitect-design.md) |
| Préférences mémorisées | livré | [preferences.rs](crates/asciitect_app/src/preferences.rs) |
| Position de fenêtre restaurée | écarté (taille et maximisé seulement) | [main.rs L23-27](crates/asciitect_app/src/main.rs) |
| Zoom ¼ ½ 1…32, Ajuster | livré | [view.rs L6-9](crates/asciitect_app/src/view.rs) |
| Zoom libre / fractionnaire | écarté | [spec L342](docs/superpowers/specs/2026-10-02-asciitect-design.md) |
| Grille, damier de transparence | livré (grille invisible < 6 pt/cellule) | [canvas_overlay.rs L73](crates/asciitect_app/src/canvas_overlay.rs) |
| Thème clair | écarté | [spec L136](docs/superpowers/specs/2026-10-02-asciitect-design.md) |
| Interface multilingue | écarté | [spec L33](docs/superpowers/specs/2026-10-02-asciitect-design.md) |
| Infobulles, aide F1, aide par outil | livré | [dialogs.rs L471](crates/asciitect_app/src/dialogs.rs) |
| Tutoriel / démarrage guidé | absent (report sans échéance) | [atelier-evolution L43](docs/superpowers/specs/2026-10-03-atelier-evolution.md) |
| Raccourcis modifiables | prévu (5 d, à cadrer) | [spec L397](docs/superpowers/specs/2026-10-02-asciitect-design.md) |
| Raccourcis d'animation, Ctrl+Maj+Z | absent | [shortcuts.rs L131](crates/asciitect_app/src/shortcuts.rs) |
| 8 outils (crayon, gomme, ligne, rectangle contour, remplissage, pipette, sélection, texte) | livré | [session.rs L23](crates/asciitect_core/src/session.rs) |
| Ellipse, rectangle plein, taille de pinceau, symétrie | absent | recherche `crates/` |
| Transformations de sélection, lasso | absent | recherche `crates/` |
| Couleur libre 24 bits, palette par référence | livré | [color.rs](crates/asciitect_core/src/color.rs) |
| Import/export de palette | absent | recherche `crates/` |
| Suppression/tri d'entrées de palette | écarté du lot 1c | [ergonomie L198](docs/superpowers/specs/2026-10-03-ergonomie-design.md) |
| Calques : créer, nommer, ordonner, masquer, verrouiller, supprimer | livré | [animation.rs L165](crates/asciitect_app/src/animation.rs) |
| Opacité / modes de fusion | écarté (hors v1) | [spec L57](docs/superpowers/specs/2026-10-02-asciitect-design.md) |
| Fusion de calques, cels liés | absent | recherche `crates/` |
| Frames, durée par frame en ms, réordonner | livré | [animation.rs L111-157](crates/asciitect_app/src/animation.rs) |
| Cadence globale (FPS) | écarté | [spec L221](docs/superpowers/specs/2026-10-02-asciitect-design.md) |
| Pelure d'oignon (±1, non réglable) | livré | [onion.rs](crates/asciitect_app/src/animation/onion.rs) |
| Lecture en boucle / une fois | livré ; ping-pong absent | [playback.rs](crates/asciitect_app/src/animation/playback.rs) |
| Éditeur de tags | écarté (2026-10-10) ; tags conservés dans le fichier | [spec L59](docs/superpowers/specs/2026-10-02-asciitect-design.md) |
| Vignettes / glisser dans la timeline | absent | [animation.rs](crates/asciitect_app/src/animation.rs) |
| Édition de glyphes en direct, nouveaux glyphes, variantes | livré | [glyph_editor.rs](crates/asciitect_app/src/glyph_editor.rs) |
| Police intégrée 351 glyphes (blocs, cadres, accents) | livré | [builtin.rs L105](crates/asciitect_io/src/builtin.rs) |
| Import TTF/OTF | livré | [import_font.rs](crates/asciitect_io/src/import_font.rs) |
| Import polices bitmap (BDF, PSF, PNG) | absent | recherche `crates/` |
| Suppression de glyphe, outils de glyphe | absent | recherche `crates/` |
| Recherche/filtres dans la planche | écarté | [atelier-evolution L10](docs/superpowers/specs/2026-10-03-atelier-evolution.md) |
| Export police en TTF | idée notée, à cadrer | [spec L311](docs/superpowers/specs/2026-10-02-asciitect-design.md) |
| Export PNG (frame courante, ×1-64) | livré | [export.rs L63](crates/asciitect_io/src/export.rs) |
| Export GIF exact (toutes frames, boucle) | livré | [gif_export.rs](crates/asciitect_io/src/gif_export.rs) |
| GIF : réduction de couleurs | écarté (A1) | [spec L193](docs/superpowers/specs/2026-10-02-asciitect-design.md) |
| GIF : délai minimum 20 ms | question ouverte P11 | [sante §9.5](docs/sante/2026-10-cloud.md) |
| Export TXT (frame courante) | livré | [export_text.rs](crates/asciitect_io/src/export_text.rs) |
| ANSI, .xp, XBin, HTML, SVG, vidéo, planche de sprites | écarté (hors v1 / retiré) | [spec L54-62](docs/superpowers/specs/2026-10-02-asciitect-design.md) |
| Conversion image → ASCII | écarté (hors v1) | [spec L56](docs/superpowers/specs/2026-10-02-asciitect-design.md) |
| Copie de sélection en texte | livré | [app/keyboard.rs L36](crates/asciitect_app/src/app/keyboard.rs) |
| Annuler illimité (512 Mio), va à la frame/calque | livré | [history.rs L12](crates/asciitect_core/src/history.rs) |
| Canevas jusqu'à 1024×1024 cellules | livré | [grid.rs L6](crates/asciitect_core/src/grid.rs) |
| Scripts / plugins | écarté (hors v1) | [spec L56](docs/superpowers/specs/2026-10-02-asciitect-design.md) |
| Collaboration, réseau, télémétrie | écarté par principe | [spec L142](docs/superpowers/specs/2026-10-02-asciitect-design.md) |
| Manuel utilisateur, page du site | absent ; site prévu (5 c) | [spec L396](docs/superpowers/specs/2026-10-02-asciitect-design.md) |
| Licence libre (MIT) | livré (dépôt encore privé) | [LICENSE](LICENSE) |

### Inferences
- Changements majeurs depuis la matrice du 2026-10-10 : export texte livré ; zoom sous ×1 livré ; préférences livrées ; police intégrée étendue ; installateur et version navigateur livrés (non publiés) ; planche de sprites et éditeur de tags passés de « prévu » à « écarté » ; très grands canevas affichés réduits au lieu d'être refusés ; gros calculs annulables avec avancement.

### Gaps
- Tout ce qui relève du ressenti (élégance, fluidité, clarté) reste non observé : l'application n'a pas été lancée pour cette note.
