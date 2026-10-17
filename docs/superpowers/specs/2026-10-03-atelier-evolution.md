# Asciitect — Atelier, gestes et optimisations

## Intention et validation

Mickaël valide les propositions de l'exploration du 2026-10-03 et demande l'exécution des
optimisations jugées pertinentes. Son retour remplace les pistes correspondantes des planches :

- Atelier retenu ; Focus écarté.
- Typographe retenu pour le lot police, Animation pour les lots suivants.
- Tous les glyphes restent directement accessibles : aucune recherche, aucun filtre
  All/Recent/Favorites, aucun sous-ensemble par défaut.
- Aucun navigateur pour un dessin fixe. Un aperçu dédié à l'animation reste pertinent.
- Couleur partagée explicite et sélection prévisualisée retenues.
- Redimensionnement directement sur le dessin, par les bords et les huit poignées.
  Aucun sélecteur d'ancrage et aucune comparaison Before/After. L'ancrage géométrique
  interne garde le bord opposé immobile ; ce n'est pas un réglage présenté à l'utilisateur.
- Les autres propositions restent acceptées. Leur réalisation suit les dépendances du
  produit : améliorer le socle existant, puis police, animation et exports.

## Contrat du socle

L'identité Sortypix sombre, l'accent bleu, l'anglais dans l'interface et les dimensions en
cellules restent inchangés. Outils et couleurs à gauche, canevas central, glyphes à droite.
Pas de réseau, télémétrie, publication ni changement du format de projet.

Les optimisations préservent le contenu, le rendu au pixel près, une annulation par geste,
la récupération et les identifiants de glyphes/couleurs. Aucun historique ne peut être
tronqué silencieusement sous prétexte de mémoire : réduire les copies et mesurer d'abord.
La sérialisation et l'écriture automatiques quittent la boucle UI avec un instantané cohérent.
Une ancienne sauvegarde en vol ne doit jamais recréer un document abandonné ou enregistré.

## Évolution ergonomique

- Pinceau et formes : aperçu avec le glyphe et les couleurs réels, sans modifier le document.
- Couleur partagée : accès explicite, portée lisible, une validation/annulation par édition.
- Canevas : grille optionnelle, transparence distincte, indication des gestes utiles.
- Sélection : contenu visible pendant le déplacement ; collage flottant, Entrée/Échap,
  déplacement d'une cellule au clavier ; texte système et navigation du curseur.
- Redimensionnement : gestes existants conservés, suppression de la grille d'ancrage ;
  bords également saisissables ; retour sur la taille et le contenu rogné dans le canevas.
- Glyphes : planche complète, taille des vignettes adaptable, parcours virtualisé sans
  supprimer l'accès aux glyphes hors écran.
- Export PNG : aperçu, dimensions réelles, choix d'échelle ; préréglages et démarrage guidé
  se traitent avec la persistance des préférences, sans altérer les documents existants.

## Lots futurs conservés

Le Typographe met l'édition bitmap en regard du dessin, affiche ses usages et propose une
variante par duplication. Import/bibliothèque de polices et fichiers .asciifont restent au
lot 2. Animation, calques, durées, pelure d'oignon puis GIF restent aux lots 3 et 4.
L'aperçu d'animation suit la lecture. Les nouvelles préférences de cette section ne signifient
pas que ces sous-systèmes sont déjà livrés.

## Atelier Animation — décision du 2026-10-10

Maquette validée, choix **A1** : le panneau droit alterne entre **Typographer** et
**Animation** par onglets. Les calques sont placés à gauche de la timeline inférieure,
dont la hauteur est ajustable. Le canevas conserve ses outils et son zoom.

Ce premier incrément relie la création des poses à l'export GIF déjà livré : ajout,
duplication, suppression et réordonnancement des frames ; durée individuelle en ms ;
lecture/pause, précédent/suivant et boucle. Les calques disposent de création, nom,
ordre, visibilité, verrouillage et suppression. Un document conserve au moins une
frame et un calque. Les modifications du document sont annulables.

L'aperçu Animation suit la lecture en pixels exacts, indépendamment du zoom du canevas.
La pelure d'oignon montre les différences avec les frames voisines ; elle reste un
affichage d'édition, absent du document et de tous les exports. La lecture suspend
l'édition du canevas. Le réglage de boucle de lecture est distinct de celui de l'export.

L'éditeur de tags est retiré de la première version (décision du 2026-10-10, voir la
section 3 de la spec principale). Les tags présents dans les
fichiers restent valides après modification de la séquence et sont restaurés par undo.
Pas de nouvelle dépendance ni de modification du format de projet.

La timeline a été refaite le 2026-10-17 : icônes, colonne des calques, grille de points,
clic droit, glisser-déposer, plusieurs images à la fois, pelure réglable. Voir
`docs/superpowers/specs/2026-10-17-timeline-ergonomie-design.md`.

## Vérification de l'Atelier

Tests de contrats avant correction, scénarios egui pour les gestes, références de rendu,
aller-retour de fichiers et concurrence des sauvegardes. `verify.ps1` est l'autorité finale.
Les mesures de performance se comparent sur la même scène et la même compilation optimisée.
Les fichiers de preuve temporaires ne sont pas des tests permanents.
