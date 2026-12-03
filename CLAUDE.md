# Asciitect — mémoire pour les sessions Claude

## Chantiers décidés

La vérification Windows du rapport de santé (`docs/sante/2026-10-cloud.md`, parties 6, 8.6 et
9.5) et les listes « à regarder à l'œil » des lots livrés sont **faites et bonnes** (Mickaël,
2026-10-30). Le 2026-10-30, il a demandé de faire tous les chantiers déjà décidés ci-dessous et
dans la feuille de route (`docs/superpowers/plans/2026-10-22-feuille-de-route-reprises.md`).

6. À faire, 2026-10-16 :
   traduction et choix de la langue. Règle Méthode du 2026-10-16 (module
   `langues-et-traduction`, pas encore redistribué). Plusieurs langues, au minimum anglais et
   français ; choix à l'installation (installeur ou Steam), sinon au premier lancement préréglé
   sur la langue du système, modifiable dans les réglages. Aucun texte affiché en dur : des clés
   et une table par langue ; toute clé créée est traduite dans toutes les langues dans le même
   lot. On traduit le sens, pas les mots ; un nom de fonction connu de tous (« screenshot ») peut
   rester en anglais, les explications se traduisent. L'anglais est l'étalon de longueur : mot
   plus court ou abréviation d'abord, sinon agrandir la zone, sinon réduire la police ; jamais de
   texte coupé. Contrôle automatique rattaché à `verify.ps1` (clé présente dans chaque langue,
   variables identiques, longueur maximale). Propre au projet : remplace « Langue de
   l'interface : Anglais seulement » (`docs/superpowers/specs/2026-10-02-asciitect-design.md:33`)
   et la mise de côté des traductions de l'installateur (même spec, ligne 495) ; vaut pour
   l'application, la version web et l'installateur.
   **Fait le 2026-11-07** (version 0.1.13) : table française, panneau Settings (roue dentée,
   décision A1), installeur et page web bilingues ; compte rendu dans l'« État » de
   `docs/superpowers/plans/2026-11-07-traduction.md`.
7. À faire, 2026-10-17,
   décision de Mickaël d'après le concurrent Thaum Painter
   (`research_notes/Audit concurrentiel éditeurs ASCII/thaum_painter.md`) :
   a. un petit lot d'outils, à cadrer, après la vérification Windows : masques de canaux
      (choisir ce que l'outil écrit : glyphe, couleur, fond), clic droit qui porte son propre
      outil (gomme par défaut), remplissage enrichi (« remplacer partout », comparaison selon
      les masques) ;
   b. un gros lot à part, après la première version publique : images intermédiaires entre
      deux images, chaque case passant par des glyphes de forme voisine, calculés sur la police
      du document.
8. À faire, 2026-10-17,
   décisions de Mickaël (questions à choix) sur les cases plus hautes que larges. Constaté
   dans le code : une case a une largeur et une hauteur libres (`font.rs`, de 1 à 64) ; à
   l'écran et à l'export, elle garde ses vraies proportions ; les outils comptent en cases, sans
   compensation ; la conversion d'image n'existe pas.
   a. **Pas carré, cadré avec le lot d'outils 7a** (même cadrage, même lot). C'est un
      **réglage du dessin**, enregistré dans le fichier : « natif » (la case de la police) ou
      « carré ». En carré, le glyphe n'est pas étiré : il est centré, et on ajoute de l'espace
      sur le petit côté (8×16 devient 16×16) ; le fond de la case remplit l'espace ajouté. La
      police reste intacte et le réglage est réversible. Un ancien fichier s'ouvre en natif.
      Grille, outils, export PNG et GIF, version web : tout suit le pas. Le contraire a été
      écarté : transformer la police, ou laisser le choix à l'import TTF seulement.
      **Fait le 2026-10-17** (lot 7a, morceau 2) : case « Square cells » du panneau de taille,
      format 2 pour un dessin carré seulement ; spec section 4 de
      `docs/superpowers/specs/2026-10-17-lot-7a-outils-design.md`, compte rendu dans la section
      « État » de `docs/superpowers/plans/2026-10-17-lot7a-carre.md`.
   b. **Conversion d'une image en ASCII dans la première version.** Cela remplace la ligne
      « hors v1 » de la spec (`docs/superpowers/specs/2026-10-02-asciitect-design.md:56`).
      C'est un gros lot, à cadrer à part. Il découpe l'image selon le pas du dessin, natif ou
      carré.
      **Fait le 2026-10-22, fusionné dans `main` le même jour** : image de référence, moteur,
      atelier (fichier, image collée, GIF animé). Dans Edge, la page convertit la référence octet
      pour octet comme `asciitect-cli`. Une référence s'enregistre en **format 4** (le format 3
      est celui des axes de symétrie). Compte rendu, fusion comprise : « État » de
      `docs/superpowers/plans/2026-10-17-conversion-3-atelier.md`. Dans le journal à la **0.1.3**
      (2026-10-22), avec le morceau 4 du lot 7a ; mise en ligne après sa vérification. Reste à
      voir à l'œil sur le PC (liste en fin d'« État ») : les deux colonnes à sa taille de fenêtre
      et en étroit (la colonne de gauche défile maintenant, sa barre à côté des cadenas), cadenas
      et planche des glyphes, les huit vignettes sur une photo douce, un GIF de 100 images et
      plus, Hold to compare, les trois entrées Convert (bureau et Edge), un nom de fichier long.
   c. **Conversion vidéo en animation ASCII, dans la première version** (décisions de Mickaël,
      2026-10-17, questions à choix). C'est une extension de 8b, à cadrer une fois la conversion
      d'image posée, dans un lot qui la suit. Chaque image de la source passe par le même
      convertisseur, avec la même précision ; chaque résultat devient une image de la timeline,
      modifiable, puis s'exporte en GIF par l'export existant. Pour garder la modularité, le
      convertisseur ignore d'où viennent les images : seul le lecteur de source change.
      - **Sources** : suites d'images et GIF animés partout, version web comprise ; fichiers
        vidéo (MP4, WebM…) sur le bureau seulement, par le FFmpeg déjà installé chez
        l'utilisateur. On ne livre pas FFmpeg avec le logiciel (taille, licence, brevets
        H.264). Écarté : livrer FFmpeg, ou n'accepter que des suites d'images et des GIF.
      - **Résolution de sortie** : la largeur en cases ; la hauteur suit les proportions de la
        source et le pas du dessin (8a). On choisit aussi la cadence, c'est-à-dire combien
        d'images par seconde on garde. Écarté : colonnes et lignes libres, ou taille du GIF en
        pixels.
      - Le « vidéo » de la ligne 56 de la spec reste ambigu. Il est rangé parmi les formats
        (`.ans`, `.xp`, HTML) et désigne sans doute un **export** vidéo (MP4). Celui-ci reste
        hors v1 ; seule l'entrée vidéo y passe. À corriger dans la spec avec 8b.
9. À faire, 2026-10-17,
   décisions de Mickaël (questions à choix) d'après la veille des reproches d'utilisateurs
   (`reports/Reproches utilisateurs ASCII et pixel art.md`, parties 4 et 5) :
   a. **Copie de secours en ligne** : le navigateur garde une copie du dessin (toutes les 10 s,
      comme le bureau) et propose « Recover » au retour, en disant que c'est un filet et pas un
      fichier. **Remplace** la décision du 2026-10-11 « avertissement seul, pas de copie de
      secours en ligne ». Petit lot à part, avant la mise en ligne.
   b. **Lot « timeline »** : fait le 2026-10-17, avancé avant 8b et intégré à la refonte de la
      timeline (branche `timeline-ergonomie`, spec
      `docs/superpowers/specs/2026-10-17-timeline-ergonomie-design.md`). Il couvre : 1 000
      images, durées en images par seconde, durée de plusieurs images d'un coup, pelure
      d'oignon réglable.
   c. **Lot d'outils 7a élargi** : en plus des masques, du clic droit, du remplissage et du pas
      carré, ellipse, rectangle plein, symétrie, retourner et pivoter une sélection (avec
      correspondance des glyphes), coller un dessin ASCII venu d'ailleurs comme sélection à
      placer.
   Proposé par moi, à valider au cadrage de chaque lot (pas encore décidé) : message clair si
   la carte graphique ne suit pas (avec 9a) ; bouton « retirer les couleurs inutilisées » et
   dézoom sous ¼ (avec 8b) ; Ctrl+Maj+Z, `+`, lecture, image suivante et précédente, test
   AZERTY (avec 5d) ; police d'interface couvrant chaque langue, chemins accentués, canevas
   gauche-à-droite (avec la traduction) ; signature de l'installateur (dépense), banc Firefox,
   aide F1 complète, journal des versions public (avec 5c).
10. Décidé le 2026-10-22,
   décisions de Mickaël (questions à choix) après la découverte d'Ascii-Motion (Cameron Foxly,
   web, modèle After Effects : images clés, shaders, export en code ; ni GIF, ni police
   importée, ni retouche de glyphes, ni bureau). Positionnement de la v1 : « l'Aseprite du
   texte, où la police est la matière » (image par image, glyphes retouchés en direct, GIF
   exact, bureau sans compte). Démo phare : retoucher un glyphe pendant qu'une animation
   tourne. La conversion vidéo (8c) **reste dans la v1**. Communication : **ne pas nommer
   Ascii-Motion** (ni post, ni site) ; ne jamais annoncer ce qui n'est pas livré (Mac, vidéo
   avant son lot). Linux est publié depuis la 0.1.24 (2026-12-03), archives x86-64 et ARM64.

10. À faire, 2026-10-17 :
   **polices fournies**, dix vraies polices pixel dans « Fonts… », sur le bureau et en ligne.
   Spec validée par Mickaël (`docs/superpowers/specs/2026-10-17-polices-fournies-design.md`),
   plan écrit (`docs/superpowers/plans/2026-10-17-polices-fournies.md`), recherche des licences
   dans `research_notes/Polices fournies/candidats.md`. **Codé le 2026-10-17** sur la branche
   `polices-fournies` (`verify.ps1` PASS, 1 035 tests) ; bilan et liste à regarder à l'œil dans la
   section « État » du plan. **Fusionné dans `main` le 2026-10-17** (`19e3f8f`, après la fusion
   de `main` dans la branche et `verify.ps1` PASS sur le résultat : 1 116 tests), **pas poussé**.
   **Recette à l'œil terminée le 2026-10-17**, tout conforme (verdicts dans l'État du plan). Elle
   a ajouté, sur demande de Mickaël, l'**aperçu en direct** : une police cliquée (ou choisie aux
   flèches ↑↓) se voit tout de suite sur le vrai dessin, dans un panneau collé à gauche qui
   n'assombrit plus rien, avec une ligne « Document font » en tête ; « Apply font » la garde en
   une étape d'annulation, « Cancel » ou Échap rendent dessin et vue. Rien d'enregistré ni
   d'exporté ne voit une police seulement essayée. Les crédits nomment Font8x8. Branche
   `polices-fournies`, `verify.ps1` PASS. Règle de Mickaël qui en découle, pour tout futur
   réglage qui change l'allure du dessin : l'aperçu se fait en direct sur le dessin.
   **À la fusion de `lot5-sites` dans `main`** : conflit attendu dans
   `crates/asciitect_app/src/fonts.rs` (`lot5-sites` garde l'ancien panneau, avec
   `widgets::steady_modal`) ; garder le panneau de `main` et y reporter les aides de
   `widgets.rs` qui s'appliquent.
11. Décidé le 2026-10-22,
   décisions de Mickaël (questions à choix) après l'étude d'Ascii-Motion
   (`research_notes/Audit concurrentiel éditeurs ASCII/ascii_motion.md`). Positionnement : « l'Aseprite
   du texte, où la police est la matière » (glyphes retouchés en direct, GIF exact, bureau sans
   compte) ; démo phare : retoucher un glyphe pendant qu'une animation tourne. Communication : **ne
   pas nommer Ascii-Motion**, ne jamais annoncer ce qui n'est pas livré. **Tout reprendre** de
   l'étude, sauf comptes, cloud, galerie et plume de Bézier ; images clés en **modèle complet**
   (blocs étirables, ce qui revient sur « image par image ») ; shaders avec un interrupteur « aperçu
   du GIF ». Ordre des lots R0 à R11 et leur état :
   `docs/superpowers/plans/2026-10-22-feuille-de-route-reprises.md`.

12. À faire, 2026-11-08, demande de Mickaël : **page de tutoriels** (site et aide du
   logiciel), avec des explications visuelles : un GIF par fonction, qui la montre et affiche
   ses raccourcis. Comme tout raccourci se modifie, la page dit le raccourci par défaut et
   rappelle qu'il se change dans les réglages. Les GIF sortent du tournage rejoué par commande
   (lot 5), jamais d'un enregistrement à la main. À cadrer à part ; l'aide du logiciel y mène
   une fois la page en ligne, pas avant.

13. À faire, 2026-11-08, décisions de Mickaël (questions à choix, sur planche) : **un jeu de
   pinceau par bouton de souris**, comme Aseprite (deux couleurs, gauche et droite, X les
   échange, réglage « Right-click » dans ses préférences). Chez nous un jeu complet : glyphe,
   couleur du glyphe, fond, pour le clic gauche et pour le clic droit, en deux blocs côte à côte
   avec ⇄ (X) qui échange les jeux ; jeu droit de départ : case vide, fond transparent.
   a. **L'outil du clic droit (lot 7a) reste, mais vaut « même outil » par défaut** : le clic
      droit dessine avec l'outil courant et le jeu droit ; un clic droit sur un bouton d'outil y
      pose la pastille D (comme aujourd'hui), un second l'enlève et rend « même outil ». Un outil
      choisi pour le clic droit peint avec le jeu droit. Écartés : retirer l'outil du clic droit,
      garder la gomme par défaut.
   b. **Clic droit sur la palette, la planche des glyphes ou à la pipette : remplit le jeu
      droit** (dans le carré actif), au lieu de régler le fond comme aujourd'hui.
   c. **Forme de chaque jeu : piste A1** (décision de Mickaël, 2026-11-08, sur planche
      `docs/maquettes/bloc-pinceau/planche.png`) : deux carrés superposés, le carré avant est
      l'aperçu (vrai glyphe, vraie couleur, vrai fond, proportions réelles de la case) ; détail
      dans la section 3.3 de `docs/superpowers/specs/2026-11-08-deux-jeux-de-pinceau-design.md`.
   À cadrer à part (sort des préférences enregistrées en « gomme », format, tests). L'aperçu aux
   vraies proportions est déjà dans `main` (`432d5fd`, `colors::brush_cell`).

12. Décidé le 2026-11-08,
   décisions de Mickaël (questions à choix, A1 partout) après l'audit de la timeline et de
   l'aperçu. Constat : les calques vivent dans la colonne de gauche de la grille de la timeline ;
   l'onglet Animation remplace le Typographe ; l'aperçu n'est pas animé (image courante au pixel
   près). Aseprite, de mémoire : timeline visible par défaut, masquée par Tab, aperçu flottant.
   a. **Mode dessin par défaut** : la timeline se réduit à une bande de calques compacte (même
      grille, sans transport, en-tête ni colonnes d'images) avec un bouton « Animate ». Le
      bouton, un raccourci ou l'ajout d'une image ouvrent la timeline complète ; un fichier à
      plusieurs images s'ouvre en mode animation ; revenir à une image ne referme rien.
   b. **Aperçu supprimé**, onglet Animation supprimé : le Typographe reste toujours visible. La
      section Calque/Effets devient une section repliable au pied de la colonne de droite, fermée
      par défaut (proposé par moi, non questionné, à confirmer au cadrage).
   c. **Disposition fixe** : pas de réagencement des panneaux. ASCII-36 introuvable (ni dépôt ni
      `recall`).
   Règle « rien ne bouge » : le dessin garde sa place quand la bande s'ouvre ou se ferme.
   **Fait le 2026-11-08** (version 0.1.19, fusionné dans `main`, `verify.ps1` PASS) : spec
   `docs/superpowers/specs/2026-11-08-mode-dessin-design.md`. Bouton « Animate » au bout du coin
   des calques, touche A ; hauteurs des deux états retenues (`layers-height`). Décisions prises
   seul, à revoir si besoin : section Calque/Effets au pied de la colonne de droite (fermée par
   défaut) ; bouton des filtres au bout de l'en-tête de cette section (l'en-tête de la planche
   était plein) ; libellé français « Modifier la pastille » (l'ancien débordait). Reste à voir à
   l'œil : la bande repliée et ouverte, la section ouverte à la plus petite fenêtre (la retouche
   de glyphe y défile).

14. À faire, 2026-11-08, décisions de Mickaël (questions à choix, A1) : **bouton d'aide**, pour
   engager la communauté et aider à maîtriser le logiciel (inspiré du menu « Help »
   d'Aseprite, en plus court). Un bouton « ? » tout à droite de la barre du haut, après la roue
   dentée, qui ouvre une petite liste ; c'est un menu, donc il suit la règle des menus ci-dessous
   (F1, qui ouvre aujourd'hui la fenêtre des raccourcis, ouvre désormais cette liste). Entrées :
   - socle, dès le lot : Raccourcis clavier (la fenêtre actuelle), Nouveautés (les notes de
     version de `changelog.json`, lues dans le logiciel, en anglais et en français, sans
     réseau), Site web (https://mickaelmancini.com/asciitect/), À propos (version, crédits) ;
   - communauté : Reddit et « Signaler un bug », ajoutés seulement quand le Reddit existe et que
     le dépôt `Chmyke/asciitect` (privé au 2026-11-08) ou une page de tickets est public ;
   - Tutoriels (chantier 12), ajouté quand la page est en ligne.
   Jamais de lien vers une cible absente. À cadrer puis livrer en un lot ; vérifier la place du
   bouton à la plus petite fenêtre (règle « rien ne bouge »).
   **Fait le 2026-11-08** (version 0.1.18, `fc7a262`, `verify.ps1` PASS sur `main`) : bouton « ? »
   à droite de la roue dentée, menu `help_menu.rs` (F1, flèches, Entrée, Échap ; chaque entrée est
   une action de la table, sans touche par défaut) ; Nouveautés lues depuis `release_notes.rs`,
   que `scripts/changelog.mjs write` génère et que son `check` contrôle ; crédits et version
   passés de la fenêtre des raccourcis à « À propos ». Sur le bureau, le lien s'ouvre par la
   commande du système (pas de dépendance `webbrowser`). La fenêtre minimale reste à 880 :
   le passage à 920 décidé en cours de lot est devenu inutile quand le nom et le zoom ont quitté
   la barre du haut. **Reste, hors de ce lot** : trois petits menus existants ne suivent pas
   encore la règle des menus (liste d'effets `effects_panel.rs`, réglages de lecture
   `animation/transport.rs`, liste des filtres `filters.rs`).

15. À faire, 2026-11-08, demande de Mickaël : **tout faire au clavier** (lot 5d élargi). Audit :
   43 actions, une touche chacune ; `shortcuts::rebind` refuse bien un conflit mais **aucun écran
   n'y mène et rien n'est enregistré** dans les préférences ; pas de curseur de case, glyphe et
   couleurs à la souris seulement. Planche : `docs/maquettes/raccourcis/` (`sheet.png` fenêtre à
   la Piskel, quatre colonnes, icônes des outils ; `editor.png` éditeur ; `board.html` source).
   Décisions de Mickaël (questions à choix, A1 partout) :
   a. **glyphe au clavier : C, puis le caractère tapé** (bulle ; flèches et Entrée pour un glyphe
      sans caractère) ; écartés : mode glyphe à bascule, Alt+caractère, raccourcis sous Alt ;
   b. **deux touches par action** (colonnes « Key » et « Other key ») ;
   c. **touche déjà prise : prévenir et proposer** (« G is used by Fill », la reprendre ou
      annuler ; l'autre action reste sans touche, filtre « No key »).
   Schéma proposé sur la planche (en ambre), **pas encore validé ligne à ligne** : curseur de
   case aux flèches, Entrée appuie et relâche (Maj+Entrée : jeu droit), 1 à 9 et Maj+1 à 9 par
   position de touche, `<` `>`, F2 F3 F4 masques, `,` `.` images, Maj+Espace lecture, N, Maj+N,
   Maj+O, A, `#` grille, Ctrl+Maj+Z, Ctrl+, réglages, `?` raccourcis, lettre d'outil répétée =
   variante suivante. **Schéma validé et lot cadré le 2026-11-08** : un seul lot (A2, contre ma
   reco de trois morceaux) ; spec `docs/superpowers/specs/2026-11-08-tout-au-clavier-design.md`
   (relue par un constructeur ; grille passée de `#` à Maj+G, choix listés en section 12).
   **Codé le 2026-11-08** sur la branche `tout-au-clavier` (version 0.1.22 : la 0.1.21 publiée porte les GIF des koïs), compte rendu dans
   l'« État » de `docs/superpowers/plans/2026-11-08-tout-au-clavier.md`.

16. Fait le 2026-11-08 (version 0.1.15, branche `gagner-place`), décisions de Mickaël (planches,
   A1 partout) pour **gagner de la place** : plus de bande au-dessus du dessin. Grille, damier
   et zoom en icônes à droite de la barre d'état (comme Photoshop et Aseprite) ; pivoter,
   retourner, Appliquer et Annuler dans une barre qui flotte près de la sélection, seulement
   quand il y en a une (`selection_bar.rs` : sous le dessin, sinon au-dessus, sinon au bord du
   canevas opposé à la sélection ; aucun geste du canevas ne commence sous elle). Bouton « Fit to
   window » retiré (touche F gardée). Doublons retirés : taille en barre d'état, nom du document
   (il est dans le titre), titre « Colors », phrase de couleur ; « Fonts… » sur la ligne du compte
   des glyphes ; éditeur de glyphe sans titre, glyphe à gauche et boutons à sa droite. Reste
   proposé, non fait : la ligne d'onglets (part avec le chantier 12b).
   **Suite faite le 2026-11-08 (version 0.1.20)**, décisions de Mickaël (planche
   `docs/maquettes/une-ligne/planche.png`, A1 et B1) : les catégories de glyphes tiennent sur une
   ligne, chaque onglet montrant un glyphe de sa catégorie dans la police du document (horloge
   pour Recent, grille pour All), son nom en info-bulle et en tête de planche ; pas de menu. La
   durée d'une image s'affiche dans une seule unité, millisecondes ou images par seconde, choisie
   dans Settings (préférence `duration-unit`) ; sous les numéros, seulement à l'image 1 et là où
   elle change.

**P11**, les GIF de 10 ms : fait le 2026-10-17. La veille du même jour a établi, d'après le code
des navigateurs, que Chromium, Edge, Firefox et Safari jouent tout délai de 10 ms ou moins à
100 ms. Décision de Mickaël appliquée : aucun délai encodé sous 20 ms, et l'écart d'arrondi est
reporté sur l'image suivante (`crates/asciitect_io/src/gif_export.rs`, `Encode::write`).
`verify.ps1` passe. Le scénario Edge de 9.5, point 7, reste utile pour le voir de ses yeux.

## Journal des versions (`changelog.json`)

À chaque livraison, Claude écrit l'entrée de la version dans `changelog.json` (la plus
récente en tête), puis lance `node scripts/changelog.mjs write` pour refaire `CHANGELOG.md`.
On n'y met que ce qu'un utilisateur remarque : une vraie fonction, une interface nettement
meilleure, un bug que des gens ont vraiment vu. Jamais de retouche au pixel, de correction
invisible, d'optimisation, de remaniement, d'outillage, de CI, de site ni d'emballage. Une
phrase par point, sur un ton détendu avec une pointe d'esprit, sans jargon, en anglais (`en`)
et en français (`fr`), sans tiret long. Une version sans rien de visible reçoit `"quiet": true`
et une liste vide. La version de `Cargo.toml` doit être l'entrée la plus récente : `verify.ps1`
le contrôle, et `packaging/site/build-site.ps1` refuse de publier sans elle. Un nouveau contenu
prend un nouveau numéro, jamais l'ancien (détail dans `docs/publier.md`).

## Règle permanente : pas de tiret long dans l'interface (2026-10-21)

À garder quand les sections ci-dessus partent. Jamais de tiret long (« — », ni « – » entre deux
espaces) dans un texte visible par l'utilisateur, application, version web, site ou installateur :
une virgule, deux-points, des parenthèses, ou reformuler. Titre de fenêtre : « nom - Asciitect ».
Un tiret seul qui tient lieu de valeur vide reste permis. Contrôle : `scripts/check-dashes.ps1`,
lancé par `verify.ps1` ; une donnée voulue (entrée d'un analyseur) porte `dash-ok` en commentaire.

## Règle permanente : les menus (2026-11-08)

À garder quand les sections ci-dessus partent. Asciitect n'a pas de barre de menus déroulants
et Mickaël y tient : on reste aux boutons tant qu'ils suffisent. Claude **signale de lui-même**
le moment où la barre du haut ou un panneau dépasse ce que des boutons peuvent porter
clairement (place à la plus petite fenêtre, boutons qu'on ne reconnaît plus). Le jour où un
menu existe (barre, menu d'un bouton, liste qui s'ouvre) :
- il est **entièrement navigable au clavier** : un raccourci l'ouvre, les flèches s'y
  déplacent, Entrée choisit, Échap ferme et rend la main là où elle était ;
- ses raccourcis, celui qui l'ouvre comme ceux de ses entrées, sont des actions de la table
  des raccourcis, **modifiables comme les autres** ;
- un test pilote le menu au seul clavier (ouvrir, parcourir, choisir, fermer), rattaché à
  `verify.ps1`.

## Règle permanente : tout texte visible passe par une clé (2026-10-22)

À garder quand les sections ci-dessus partent. Aucun texte affiché n'est écrit en dur dans le
code de l'application : il passe par une clé de la table `asciitect_text` (libellés, info-bulles,
noms accesskit, titres, messages, textes de mesure). Une chaîne qui n'est pas affichée (identifiant,
extension, clé de préférence, journal) porte `text-ok` dans le commentaire `//` qui termine sa ligne
(ou dans une ligne de commentaire juste au-dessus). Les domaines vivent dans
`crates/asciitect_text/src/keys/` (une énumération par domaine) et leurs textes dans
`crates/asciitect_text/src/en/`. Toute clé nouvelle se range dans le bon domaine, sans doublon d'une
phrase déjà là. Contrôle :
`crates/asciitect_app/tests/raw_text.rs`, lancé par `verify.ps1`.
