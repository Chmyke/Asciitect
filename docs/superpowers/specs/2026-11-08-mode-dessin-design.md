# Mode dessin : la timeline se replie en bande de calques

Décisions de Mickaël du 2026-11-08 (A1 partout), notées dans `CLAUDE.md`, point 12.

## Constat

- Les calques vivent dans la colonne de gauche de la grille de la timeline : cacher la
  timeline cacherait les calques.
- L'onglet « Animation » de la colonne de droite remplace le Typographe ; il porte l'aperçu
  et la section Calque/Effets.
- L'aperçu montre l'image courante au pixel près ; il n'anime rien.

## Ce qui change

1. **Deux états de la bande du bas.** Fermée (mode dessin, par défaut) : la même grille, sans
   barre de lecture, sans numéros ni colonnes d'images ; restent le coin (Layers, ajouter,
   supprimer, monter, descendre) et les lignes des calques avec leurs gestes. Ouverte : la
   timeline d'aujourd'hui.
2. **Bouton « Animate »** au bout du coin de la grille, à la même place dans les deux états,
   allumé quand la timeline est ouverte. Raccourci « A », réassignable.
3. **Ouverture automatique** quand le nombre d'images augmente (ajout, duplication, collage,
   conversion, ouverture d'un fichier à plusieurs images). Revenir à une image ne referme rien.
   Un nouveau document d'une image s'ouvre fermé.
4. **Hauteurs.** Chaque état garde sa hauteur, réglable à la poignée et retenue dans les
   préférences : 210 points ouverte (comme avant), en-tête et deux lignes fermée.
5. **Rien ne bouge** : quand la bande change d'état, le dessin garde sa place à l'écran.
   La pelure d'oignon ne s'affiche que timeline ouverte ; fermer arrête la lecture.
6. **Aperçu et onglet supprimés.** La colonne de droite est toujours le Typographe. La section
   Calque/Effets s'y place en bas, repliable, fermée par défaut ; le bouton des filtres va
   au bout de la ligne de « Fonts… ».
7. La préférence `animation-tab` n'est plus écrite ; un ancien fichier qui la porte se lit
   sans erreur.

## Vérification

Tests d'interface dans `crates/asciitect_app/tests/ui/` : état par défaut, ouverture par le
bouton, le raccourci et l'ajout d'une image, fichier à plusieurs images, place du dessin,
Typographe toujours visible, section Calque/Effets atteignable, hauteurs retenues. Le tout par
`verify.ps1`.
