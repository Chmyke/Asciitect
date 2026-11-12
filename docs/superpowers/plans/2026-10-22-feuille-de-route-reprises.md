# Feuille de route : tout ce qu'on reprend d'Ascii-Motion

Date : 2026-10-22. Source : `research_notes/Audit concurrentiel éditeurs ASCII/ascii_motion.md`
(les numéros entre crochets renvoient aux points de cette étude). Branche de départ :
`reprises-ascii-motion`, tirée de `main` `abee33b` (0.1.3).

## Décisions de Mickaël (2026-10-22, questions à choix)

- **Tout** reprendre, sauf : comptes, cloud et galerie (pas de serveur) ; plume de Bézier.
  Les exports en code (React, Ink, OpenTUI, Bubbletea) restent.
- **Shaders et GIF** : un interrupteur « aperçu du GIF ». Coupé, l'écran montre toutes les
  nuances ; allumé, il montre le GIF tel qu'il sera écrit, réduit à 256 couleurs par image.
- **Images clés : modèle complet.** Un calque porte des blocs de dessin qui s'étirent dans le
  temps ; les réglages (effets, shaders, transformations de calque) s'animent par images clés
  avec courbes. Cela **revient sur « image par image »** du positionnement du même jour : le
  dessin à la main image par image reste possible (un bloc d'une image), mais n'est plus le seul
  modèle.
- L'ordre ci-dessous m'a été délégué (« dans l'ordre le plus logique pour la programmation »).

## Principe de l'ordre

1. D'abord ce dont tout le reste dépend (les textes traduits).
2. Puis les petits lots qui ne touchent pas au modèle du document : valeur visible tôt, peu de
   risque, aucun travail refait plus tard.
3. Puis le **changement de modèle** (timeline complète, format de fichier), **avant** tout ce qui
   lit ce modèle : effets, shaders, générateurs, exports, MCP. Faits avant, ils seraient à
   reprendre.
4. Le MCP après les exports et les effets, pour que sa liste de commandes ne change plus.
5. Le thème clair quand toute l'interface existe : chaque élément reçoit ses deux jeux de couleurs
   une seule fois.
6. L'accueil et le titre animé en dernier : ils montrent le logiciel fini.

Chaque lot : cadrage (questions), spec, plan, code test d'abord, `verify.ps1` PASS, fusion dans
`main`. Un lot qui ajoute un texte visible le traduit dans toutes les langues dans le même lot.

## Les lots, dans l'ordre

| Lot | Contenu [points de l'étude] | Effort | Dépend de |
|---|---|---|---|
| **R0** | Traduction : clés, table par langue (anglais, français), choix de la langue, contrôle dans `verify.ps1`. Déjà décidé (`CLAUDE.md`, point 6). | L | rien |
| **R1** | Barre et panneaux : couleurs en une icône [1] ; bouton du caractère, catégories calculées sur la police, récents, double-clic vers la retouche [2] ; taille du canevas avec + et -, pixels affichés [3] ; recherche dans les raccourcis [15] ; solo de calque [19]. | M | R0 |
| **R2** | Pinceau : taille et forme, gomme réglée à part, avec masques, symétrie et clic droit [4]. | M | R0 |
| **R3** | Outils : lasso et baguette magique [11] ; boîte ASCII à jonctions [9] ; dégradé tramé sur la densité de la police (`density_ramp` à exposer) [8] ; grandes lettres FIGlet, licences triées [12]. | L | R2 |
| **R4** | **Timeline complète** : blocs de dessin étirables, images clés avec courbes, transformations de calque (position, échelle, rotation, ancre), opacité, groupes [17, 19]. Format de fichier 5 et ouverture des formats 1 à 4. Le GIF exact et la pelure d'oignon suivent. | XL | R0 |
| **R5** | Effets : registre à réglages déclaratifs ; effets par case animables (teinte, niveaux, remplacer couleurs ou glyphes, dispersion, vague, tremblement, traînées) et filtres appliqués [13]. | L | R4 |
| **R6** | Shaders : lueur, distorsion d'écran, lignes de balayage, aberration chromatique, flou, pixellisation, calculés sur le processeur, animables ; interrupteur « aperçu du GIF » [16]. | L à XL | R4, R5 |
| **R7** | Générateurs : ondes, bruit, particules, pluie, pluie « Matrix », texte animé [18]. | L | R4, R5 |
| **R8** | Exports : suite de PNG et feuille de sprites ; SVG fidèle à la police ; ANSI ; HTML ; JSON ; composants React, Ink, OpenTUI, Bubbletea [7]. Tous rendent effets et shaders. | L | R4 à R7 |
| **R9** | MCP : d'abord sans fenêtre sur les fichiers, avec les outils de police ; puis en direct avec l'application de bureau ; puis la version web par un pont local [6]. Une seule liste de commandes avec l'interface, test de parité. | L + L | R4 à R8 |
| **R10** | Thème clair, bouton soleil ou lune, contraste vérifié automatiquement ; le dessin garde son propre fond [14]. | M à L | R1 à R9 |
| **R11** | Fenêtre d'accueil avec « Don't show again » et la démo phare ; titre animé fait dans Asciitect [5, 10]. | M | tout |

**Hors de cette liste, déjà décidé ailleurs** : la conversion vidéo (8c), les images
intermédiaires par glyphes voisins (7b), la copie de secours en ligne (9a). L'**export vidéo**
(MP4, WebM) reste hors v1 par la décision du 2026-10-17 ; à rouvrir avec Mickaël après R8 s'il le
veut.

**Avant R0** : la vérification Windows de `CLAUDE.md` (parties 9.5, 6 et 8.6 de
`docs/sante/2026-10-cloud.md`) et la liste « à regarder à l'œil » des plans `conversion-3-atelier`
et `lot7a-formes` restent à faire avec Mickaël.

## État

- 2026-10-22 : feuille de route écrite. R0 à cadrer.
- 2026-10-22 : R0 fait (clés de texte, `verify.ps1` PASS, 2 256 tests), fusionné dans `main` en avance rapide (`24ba697`), pas poussé. Prochain lot : R1 à cadrer.
- 2026-10-23 : R1 fait (`verify.ps1` PASS deux fois, 2 363 tests, banc Edge stable), fusionné dans `main` en avance rapide, pas poussé. Détails et liste « à regarder à l'œil » dans l'État du plan `2026-10-22-r1-barre-et-panneaux.md`. Prochain lot : R2 (pinceau) à cadrer.
- 2026-10-23 : R2 fait (pinceau : forme et taille du crayon et de la gomme, un bouton qui ouvre son menu, `[` et `]`, préférences), relu, `verify.ps1` PASS (2 422 tests, banc Edge compris), fusionné dans `main` en avance rapide, pas poussé. Détails, décisions et liste « à regarder à l'œil » dans l'État du plan `2026-10-23-r2-pinceau.md`. Prochain lot : R3 (outils) à cadrer ; y proposer l'épaisseur des lignes, rectangles et ellipses, écartée de R2.
- 2026-10-23 : R3 cadré (spec `2026-10-23-r3-outils-design.md`) : colonne pleine hauteur et variantes d'outils, cinq petits lots R3a à R3e, limite web à 12 Mio (décisions de Mickaël, A1). R3a (placement : colonne des outils jusqu'à la barre d'état, défaut de rognage à 880x560 corrigé) fait, `verify.ps1` PASS (2 423 tests), fusionné dans `main` en avance rapide, pas poussé. Prochain lot : R3b (variantes, lasso, baguette) à cadrer.
- 2026-10-23 : R3b fait (sélection en forme libre : bouton Select à variantes, lasso Q, baguette W, Maj ajoute, Alt retire), relu, `verify.ps1` PASS (2 490 tests, banc Edge compris), wasm 8 234 247 octets (marge 4 348 665 sous 12 Mio), fusionné dans `main` en avance rapide, pas poussé. Détails, décisions, textes visibles (confirmés) et liste « à regarder à l'œil » dans l'État du plan `2026-10-23-r3b-selection-libre.md`. Prochain lot : R3c (boîte à jonctions) à cadrer, avec l'épaisseur des lignes, rectangles et ellipses.
- 2026-10-23 : décision de Mickaël (question à choix, A1) pendant la vérification Windows : l'interface d'import et de choix des polices est confuse (Apply font, Save font, Rename font…) et doit être **entièrement revue**. Lot à cadrer **juste après la vérification Windows, avant R3c** (comprendre ce qui le perd, maquette mesurée, questions, spec). L'import lui-même fonctionne (vérifié par `asciitect-cli` sur deux polices variables et deux TTF).
- 2026-10-28 : refonte du panneau des polices faite (panneau à droite, liste en trois parties, import rangé d'office, réglages en direct, clic droit), relue, `verify.ps1` PASS, fusionnée dans `main` en avance rapide, pas poussée. Détails, décisions et liste « à regarder à l'œil » dans l'État du plan `2026-10-24-polices-refonte.md`. Prochain lot : R3c (boîte à jonctions) à cadrer, avec l'épaisseur des lignes, rectangles et ellipses.
- 2026-10-28 : R4 avancé avant R3c à R3e (décision de Mickaël, A1). Spec validée `2026-10-28-r4-timeline-complete-design.md` : trois lots R4a (blocs, format 5), R4b (images clés, transformations, courbes en préréglages), R4c (opacité par pixels, groupes). Prochain lot : R4a, plan à écrire. R3c à R3e restent à faire après.
- 2026-10-28 : R4a fait (blocs de dessin étirables, format 5, version 0.1.5), `verify.ps1` PASS (2 636 tests, banc Edge compris), wasm 8 354 371 octets (marge 4 228 541 sous 12 Mio), sur la branche `r4a-blocs`, fusion après la relecture de toute la branche. Détails, écarts et liste « à regarder à l'oeil » dans l'État du plan `2026-10-28-r4a-blocs.md`. Prochain lot : R4b (images clés) à cadrer.
- 2026-10-28 : R4b fait (images clés : un calque glisse, grossit et tourne entre deux images clés, panneau Layer, outil Move layer, losanges dans la timeline, version 0.1.6), `verify.ps1` PASS (2 740 tests, banc Edge compris), wasm 8 496 687 octets (marge 4 086 225 sous 12 Mio), relu (branche entière), fusionné dans `main` en avance rapide le 2026-10-29, pas poussé. Détails, écarts, décisions et liste « à regarder à l'oeil » dans l'État du plan `2026-10-28-r4b-images-cles.md`. Prochain lot : R4c (opacité par pixels, groupes) à cadrer.
- 2026-10-30 : vérification Windows faite et bonne (Mickaël). R4c fait (opacité animable, fondu par pixels, groupes, format 6, version 0.1.7), relu, `verify.ps1` PASS (2 766 tests, banc Edge compris), wasm 8 560 858 octets (marge 4 022 054 sous 12 Mio), fusionné dans `main` en avance rapide, pas poussé. Détails dans l'État du plan `2026-10-30-r4c-opacite-groupes.md`. R4 est complet. Prochain lot : R3c (boîte à jonctions) à cadrer, puis R3d, R3e, R5.
- 2026-10-30 : R3c fait (boîte à jonctions en cinq styles, variante de Rectangle, touche K, styles grisés selon la police ; épaisseur commune de 1 à 20 pour Ligne, Rectangle et Ellipse ; version 0.1.8), décisions de Mickaël A1, relu, `verify.ps1` PASS (2 835 tests, banc Edge compris), wasm 8 601 536 octets (marge 3 981 376 sous 12 Mio), fusionné dans `main` en avance rapide, pas poussé. Détails dans l'État du plan `2026-10-30-r3c-boite-epaisseur.md`. Prochain lot : R3d (dégradé tramé), cadré le même jour (A1 partout).
- 2026-10-30 : R3d fait (dégradé tramé, touche D, caractères rangés par leur encre dans la police du document, linéaire ou radial, trame de Bayer partagée avec la conversion ; version 0.1.9), décisions de Mickaël A1, relu, `verify.ps1` PASS (2 889 tests, banc Edge compris), wasm 8 641 967 octets (marge 3 940 945 sous 12 Mio), fusionné dans `main` en avance rapide, pas poussé. Détails dans l'État du plan `2026-10-30-r3d-degrade.md`. Prochain lot : R3e (grandes lettres), cadré le même jour (A1 partout), licences dans `research_notes/Polices FIGlet/licences.md`.
- 2026-10-30 : R3e fait (grandes lettres : dix-huit polices FIGlet libres, police du document agrandie, touche J, pose en collage ; version 0.1.10), décisions de Mickaël A1, relu (un défaut corrigé), `verify.ps1` PASS (2 961 tests, banc Edge compris), wasm 9 007 737 octets (marge 3 575 175 sous 12 Mio), fusionné dans `main` en avance rapide, pas poussé. R3 est complet. Prochain lot : R5a (registre et filtres appliqués), R5 cadré le même jour (A1 partout : effets sur calque ou groupe, couleur la plus proche de la palette, trois lots).
- 2026-10-30 : R5a fait (registre déclaratif des effets, filtres Hue / Saturation, Levels, Replace color, Replace glyph, aperçu en direct, couleur la plus proche de la palette ; version 0.1.11), décisions de Mickaël A1, relu (un défaut corrigé), `verify.ps1` PASS (3 008 tests, banc Edge compris), wasm 9 084 160 octets (marge 3 498 752 sous 12 Mio), fusionné dans `main` en avance rapide, pas poussé. Prochain lot : R5b (effets vivants de couleur et de caractère, format 7), à cadrer. Constat du même jour : R0 n'a posé que les clés ; la table française et le choix de la langue (point 6 de `CLAUDE.md`) restent à faire.
- 2026-10-30 : R5b cadré (spec `2026-10-30-r5b-effets-vivants-design.md`, décisions de Mickaël A1 : onglets Layer | Effects dans l'onglet Animation, bouton Apply pour figer). Décision du même jour : la traduction (table française, choix de la langue, point 6 de `CLAUDE.md`) passe juste après R5b, avant R5c.
- 2026-10-30 : R5b fait (effets vivants : pile Layer | Effects, réglages animés, Apply, format 7 ; version 0.1.12), décisions de Mickaël A1, relu (sept défauts corrigés), `verify.ps1` PASS (3 099 tests, banc Edge compris), wasm 9 262 612 octets (marge 3 320 300 sous 12 Mio), fusionné dans `main` en avance rapide, pas poussé. Prochain lot : la traduction (table française, choix de la langue), à cadrer, puis R5c.
- 2026-11-07 : traduction faite (table française, glossaire, panneau Settings avec la langue, langue de l'installeur ou du système au premier lancement, installeur et page web bilingues ; version 0.1.13), décision de Mickaël A1 (bouton Réglages), relue, `verify.ps1` PASS, fusionnée dans `main`, pas poussée. Détails, décisions et liste « à regarder à l'œil » dans l'État du plan `2026-11-07-traduction.md`. Prochain lot : R5c, à cadrer.
- 2026-11-11 : R5c cadré (spec `2026-11-11-r5c-effets-de-mouvement-design.md` : Wave, Jitter, Scatter, Trails en un lot, format 8), cadrage décidé par Claude à la demande de Mickaël (A2), relu par un constructeur, **en attente de la relecture de Mickaël** avant le plan.
- 2026-11-12 : R5c fait (effets de mouvement : Wave, Jitter, Scatter, Trails dans la pile, Apply, format 8, mémoire de mouvement pour la toile et l'export ; version 0.1.24), cadrage et arbitrages décidés par Claude à la demande de Mickaël (A2), relu par tâche puis en entier (un défaut de toile corrigé à la contre-relecture), `verify.ps1` PASS (3 475 tests, banc Edge 57 scénarios et 505 contrôles), fusionné dans `main` en avance rapide, pas poussé. Décisions prises seul et liste « à regarder à l'œil » dans l'État du plan `2026-11-11-r5c-effets-de-mouvement.md`. R5 est complet. Prochain lot : R6 (shaders), à cadrer.
