# Asciitect — mémoire pour les sessions Claude

## À faire en priorité : vérifier sur le PC Windows ce que le cloud n'a pas pu voir

Les 31 questions du rapport de santé (`docs/sante/2026-10-cloud.md`) sont tranchées et
appliquées. Le détail, décision par décision, est dans la **partie 9**.

Un conteneur Linux ne peut ni lancer `verify.ps1`, ni l'installateur, ni Edge.

**Au début de la prochaine session avec Mickaël :**

1. Rappelle-lui la liste « À vérifier sur ton PC Windows ». Elle est répartie en trois
   endroits : la partie 9.5 d'abord, puis les parties 6 et 8.6.
2. Le premier point est de lancer `verify.ps1` sur `main`, puis `verify.ps1 -Installer`. P7
   efface maintenant le verrou d'une session finie, et le test de l'installateur cherche ce
   verrou pendant que le programme tourne.
3. Passe les points un à un avec lui. Note chaque résultat dans le rapport, sous le point.
4. Corrige ce qui échoue, test d'abord.
5. Quand tout est vérifié, supprime cette section (ou tout ce fichier s'il ne reste rien
   d'autre).
6. À faire, 2026-10-16 (hors vérification Windows : à garder si la section part au point 5) :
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
7. À faire, 2026-10-17 (hors vérification Windows : à garder si la section part au point 5),
   décision de Mickaël d'après le concurrent Thaum Painter
   (`research_notes/Audit concurrentiel éditeurs ASCII/thaum_painter.md`) :
   a. un petit lot d'outils, à cadrer, après la vérification Windows : masques de canaux
      (choisir ce que l'outil écrit : glyphe, couleur, fond), clic droit qui porte son propre
      outil (gomme par défaut), remplissage enrichi (« remplacer partout », comparaison selon
      les masques) ;
   b. un gros lot à part, après la première version publique : images intermédiaires entre
      deux images, chaque case passant par des glyphes de forme voisine, calculés sur la police
      du document.

**P11**, les GIF de 10 ms : fait le 2026-10-17. La veille du même jour a établi, d'après le code
des navigateurs, que Chromium, Edge, Firefox et Safari jouent tout délai de 10 ms ou moins à
100 ms. Décision de Mickaël appliquée : aucun délai encodé sous 20 ms, et l'écart d'arrondi est
reporté sur l'image suivante (`crates/asciitect_io/src/gif_export.rs`, `Encode::write`).
`verify.ps1` passe. Le scénario Edge de 9.5, point 7, reste utile pour le voir de ses yeux.
