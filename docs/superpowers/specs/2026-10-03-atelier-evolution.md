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
lot 2. Animation, calques, durées, tags, pelure d'oignon puis GIF restent aux lots 3 et 4.
L'aperçu d'animation suit la lecture. Les nouvelles préférences de cette section ne signifient
pas que ces sous-systèmes sont déjà livrés.

## Vérification

Tests de contrats avant correction, scénarios egui pour les gestes, références de rendu,
aller-retour de fichiers et concurrence des sauvegardes. `verify.ps1` est l'autorité finale.
Les mesures de performance se comparent sur la même scène et la même compilation optimisée.
Les fichiers de preuve temporaires ne sont pas des tests permanents.
