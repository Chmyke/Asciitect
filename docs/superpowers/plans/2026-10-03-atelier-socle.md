# Atelier — socle et optimisations

**But :** exécuter les optimisations autorisées et améliorer les gestes de l'éditeur actuel.
**Spec :** `../specs/2026-10-03-atelier-evolution.md`.
**Base :** `cb1da38`. Travail dans l'arbre actuel, sans branche ni worktree supplémentaire.
**Vérification :** `verify.ps1`, compilation dans un répertoire séparé si le binaire ouvert
verrouille la sortie habituelle. Tests ciblés pendant chaque étape, commit ciblé après preuve.

## Ordre et frontières

1. [x] Noyau : remplissage sans effet, état historique distinct de la révision de rendu,
   réduction des copies du redimensionnement et mesure de la mémoire retenue.
   Fichiers : core/session.rs, session/colors.rs, history.rs, op.rs, session/resize.rs ;
   app/editor.rs pour le point enregistré. Tests : couleur libre, groupe ouvert, undo/redo,
   bifurcation après undo, ajout direct de palette, document récupéré et redimensionnement.
2. [x] Sauvegardes : temporaires uniques, propriétaires actifs de récupération, écriture
   automatique hors de l'UI. Fichiers : io/save.rs, app/recovery.rs et tests/recovery.rs.
   Garder les API App existantes. Tests : deux écrivains, erreur de fichier, interruption,
   remplacement/fermeture pendant une écriture, session active contre session abandonnée.
3. [x] Glyphes : index stable, cache d'atlas sans comparaison complète répétée, lignes
   visibles uniquement, toute la police accessible. Fichiers : core/font.rs, app/glyphs.rs.
   Tests : ordre et ids arbitraires, deux polices différentes, mutation invalide sans effet,
   changement de police, accès au dernier glyphe par défilement.
4. [x] Rendu : zones sales multiples adaptées aux grands traits, sans changer le résultat
   pixel ni les petits documents. Fichiers : core/op.rs et callers Dirty, app/frame.rs,
   canvas.rs, render/lib.rs si nécessaire. Tests : diagonale, régions éloignées, union,
   palette, annulation et égalité patchs/rendu complet.
5. [x] Atelier : aperçu fidèle, grille/transparence, couleur partagée explicite, état du
   geste, bordures de redimensionnement et absence de sélecteur d'ancrage.
   Fichiers : app/canvas.rs, colors.rs, resize.rs, bars.rs, layout.rs et tests ciblés.
6. [x] Sélection et texte : aperçu du contenu, collage temporaire, touches de déplacement,
   texte externe et curseur. Fichiers : core/session.rs (extraire le domaine si nécessaire),
   app/app.rs/canvas.rs, tests canvas/commands. Tests : clipping, calque verrouillé,
   annulation, police sans certains caractères et priorité d'Échap.
7. [x] Aperçu PNG et revue : rendu exact à l'échelle annoncée, vérification complète,
   revue indépendante, bilan et mémoire. Les autres fonctions produit sont conservées dans
   la spec de suite et ne sont pas déclarées livrées par ce plan.

## Exécution

Avant chaque modification, écrire le scénario de non-régression correspondant et constater
son échec ; exécuter les tests du domaine après la correction. Les étapes 1 à 3 ont des
fichiers distincts et peuvent avancer séparément ; l'étape 4 attend les modifications Op.
Les règles de l'interface consomment les contrats du noyau, jamais l'inverse.

## Points de revue obligatoires

- Le fichier complet, les ids et l'historique sont identiques après annulation.
- Une sauvegarde en retard ne ressuscite pas une récupération supprimée volontairement.
- Aucun cache ne masque une vraie modification de police ou de document.
- Survol et prévisualisation ne créent aucune entrée de palette ni étape d'annulation.
- Échap annule seulement le geste actif ; un clic de fermeture ne peint pas sous le volet.

## Résultat et choix techniques

- Le rognage se manipule par les quatre bords et les huit poignées. Les bords partiellement
  visibles restent actifs même lorsque leur milieu sort de l'écran. Les champs de dimensions
  gardent le centrage existant ; aucun réglage d'ancrage n'est présenté.
- Les glyphes restent tous accessibles ; seules les lignes visibles créent des widgets.
  La police conserve ses identifiants, son ordre et son égalité par contenu ; les instantanés
  partagent les données immuables et les recherches utilisent un index.
- Les formes et le pinceau affichent les vrais glyphes/couleurs. Le collage attend Entrée,
  Apply, Save ou Export ; Échap l'annule. Un déplacement de sélection existante est validé
  au relâchement. Le changement d'outil annule le placement temporaire.
- L'aperçu de sélection est interrogé cellule par cellule dans la zone visible. Aucun
  tableau de toute la sélection n'est reconstruit pendant le déplacement. La copie initiale
  du contenu et sa validation restent proportionnelles au contenu sélectionné.
- Les régions sales utilisent des tuiles de 32 cellules, avec un bitmap de taille bornée.
  Les petits changements gardent leur rectangle exact. L'annulation transfère les buffers
  de redimensionnement et expose leur taille estimée ; aucun plafond ne tronque l'historique.
- L'autosauvegarde sérialise et écrit sur un seul travailleur. Un instantané en attente est
  remplacé par le plus récent. Le numéro de génération empêche une publication tardive ;
  un verrou de fichier protège les sessions vivantes. Les `.lock` vides restent présents.
- L'instantané de document est encore cloné sur l'UI. La publication finale synchronise
  brièvement le renommage. La récupération explicite reste synchrone. Le contenu temporaire
  du sélecteur de couleur est exclu de l'instantané de récupération.
- L'aperçu PNG échantillonne au plus 320 × 200 pixels sans produire une image géante.
  L'image courante et la transparence sont conservées ; une échelle trop grande est signalée
  avant d'ouvrir le sélecteur de destination.

## Mesures et revue

Sonde locale optimisée, document dense de 1024 × 1024 cellules, police 8 × 8, diagonale :
le même exécutable compare le rectangle englobant aux nouvelles régions. Médiane de cinq
mesures : **250,3 ms → 7,56 ms** CPU ; **256 Mio → 8 Mio** de pixels RGBA produits,
32 régions et 32 768 cellules contre 1 048 576. Ce ne sont pas des mesures de fréquence écran.

La revue indépendante a reproduit puis fait corriger : l'annulation Line/Rect par Échap,
le bord visible dont le milieu est hors écran, le coût de l'aperçu des grandes sélections,
Backspace après déplacement à gauche de l'origine du texte, et une couleur de palette
annulée qui pouvait rester dans la récupération. Les comparaisons de rendu, d'annulation,
d'instantanés et les scénarios d'interface couvrent ces contrats.

Le Typographe, l'animation et les exports associés restent les lots produit suivants,
conformément à la spec. Les planches de proposition ne sont pas présentées comme des écrans
déjà implémentés.

## Vérification finale — 2026-10-03

- `verify.ps1` : **PASS**, 356 tests réussis, Clippy avec avertissements interdits,
  formatage et compilation des quatre bibliothèques pour `wasm32-unknown-unknown`.
  `CARGO_TARGET_DIR=target/atelier-check` évite le verrouillage de l'exécutable courant.
  Journal local : `target/atelier-check/verify-final.log`.
- Revue indépendante du diff et des fichiers ajoutés : quatre problèmes importants et
  un mineur reproduits puis corrigés ; aucun défaut bloquant restant identifié.
- Interface native inspectée, fenêtre de contrôle vide fermée ; scénarios egui pour
  les gestes, le collage, les fichiers, les couleurs, les tailles et la récupération.
- Six planches révisées sur trois largeurs : 18 contrôles sans débordement ni erreur JS.
  Elles montrent les trois directions retenues et les trois gestes ; leur source reste
  dans le dossier de visualisations de ce chat.
- Aucun changement de dépendance, de format de fichier, ni de branche. Pas de test de
  coupure électrique ; les courses d'écriture sont exercées par tests de concurrence et
  le retrait temporaire du contrôle de génération a bien fait échouer ses deux tests.
