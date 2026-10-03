# Asciitect — ergonomie (lot 1c)

Date : 2026-10-03. Complète la spec principale `2026-10-02-asciitect-design.md` (§7
Interface) sans la contredire. S'intercale entre le lot 1 et le lot 2 ; l'ordre des lots
2 à 5 ne change pas.

## 1. Intention

Après le lot 1, Mickaël a essayé l'application et relevé quatre gênes :

- on ne comprend pas ce que sont la couleur de trait et la couleur de fond, et modifier une
  couleur est lent (fenêtre modale, double-clic) ;
- la palette par défaut (16 couleurs du mode texte) est laide ;
- la taille du dessin est figée à la création ;
- l'application n'a pas d'icône, et la disposition manque d'élégance.

Réussite : sans explication, on voit ce que le pinceau va poser, on change une couleur ou
la taille du dessin en un geste, et l'interface laisse aux glyphes la place qu'ils méritent.

## 2. Décisions validées (2026-10-03)

| Sujet | Décision |
|---|---|
| Disposition | Outils en colonne au bord gauche, puis couleurs, dessin au centre, glyphes à droite |
| Palette | Présentée en tableau de blocs, façon Aseprite |
| Noms | « Glyph » et « Background » nomment les deux couleurs du pinceau (« Ink » disparaît) |
| Sélecteur | Toujours visible ; donne une nouvelle couleur **et** permet de modifier un bloc |
| Palette par défaut | Resurrect 64 (Kerrie Lake), pour les nouveaux documents seulement |
| Taille | Nombre de cases seulement ; volet depuis la barre du haut **et** poignées |
| Icône | Piste I1 : un A en blocs, barre bleue, sur fond sombre |
| Livraison | Un seul lot |

Écarté : régler la taille en pixels hors de l'export ; page du site (trop tôt) ; avancer
l'animation et le GIF avant les polices.

## 3. Disposition

De gauche à droite, sous la barre du haut et au-dessus de la barre d'état :

1. **Outils** : une seule colonne des huit outils, boutons de 32 pt, collée au bord gauche.
2. **Couleurs** : colonne juste assez large pour huit blocs de palette (§4).
3. **Dessin** : prend toute la place restante.
4. **Glyphes** : panneau de 280 pt, cases d'au moins 24 pt, défilement vertical.

La barre du haut garde son contenu et gagne la pastille de taille « C × R » après le nom
du document (§5). La barre d'état est inchangée.

Aucune zone vide n'est affichée pour la timeline : le lot 3 ajoutera un panneau bas. La
taille minimale de la fenêtre garantit au moins 320 pt de large au dessin.

La construction des panneaux quitte `app.rs` pour un module dédié à la disposition, afin
que `app.rs` ne grossisse pas (report du lot 1b).

## 4. Couleurs

### Colonne couleurs, de haut en bas

1. **Palette** : blocs jointifs sur 8 colonnes, dans l'ordre de la palette, suivis d'un bloc
   « + ». Le bloc de la couleur de glyphe est cerné de bleu, celui du fond de blanc.
2. **Case-pinceau** : une grande case qui montre le glyphe courant, dans la couleur de
   glyphe, sur la couleur de fond (damier discret si pas de fond). C'est elle qui explique
   les deux couleurs.
3. **Pastilles** « Glyph » et « Background », nommées en toutes lettres, cliquables. L'une
   des deux est **active** (cernée) ; « Glyph » l'est au départ.
4. **Échange** : bouton flèches et touche `X`. Sans fond, l'échange ne fait rien.
5. **Pas de fond** : bloc barré à côté de « Background ».
6. **Sélecteur** : teinte, saturation, valeur et champ hex, toujours visible.

### Gestes

| Geste | Effet |
|---|---|
| Clic sur un bloc | Le bloc devient la couleur de la pastille active |
| Clic droit sur un bloc | Le bloc devient la couleur de fond (raccourci conservé) |
| Clic sur une pastille | Elle devient active ; le sélecteur affiche sa couleur |
| Réglage du sélecteur | **Nouvelle couleur** pour la pastille active |
| Clic sur « + » | Ajoute tout de suite la couleur du sélecteur à la palette |
| Double-clic sur un bloc | Le sélecteur passe en **mode modification** de ce bloc |

### Nouvelle couleur

Une couleur réglée au sélecteur est provisoire : la case-pinceau et la pastille la montrent,
mais elle n'entre dans la palette qu'au premier trait qui l'utilise (ou par « + »). Si elle
existe déjà dans la palette, son entrée est réutilisée. Les essais ne polluent donc pas la
palette, qui ne sait pas supprimer d'entrée.

### Mode modification

Un bandeau dans la colonne dit « Editing swatch — every cell using it changes », avec
« Done » et « Cancel ». Le dessin se recolore en direct pendant le réglage. « Done » valide ;
un clic sur un autre bloc valide aussi, puis agit comme un clic normal ; « Cancel » ou Échap
restaure la couleur d'origine.

- Une modification validée fait **une** étape d'annulation, quel que soit le nombre de
  réglages intermédiaires. Une sortie sans changement n'en fait aucune.
- Un code hex invalide colore le champ en rouge et ne change rien.

La fenêtre modale de couleur est supprimée.

### Palette par défaut

Resurrect 64 remplace les 16 couleurs du mode texte pour tout nouveau document. Un fichier
existant garde sa palette : elle est dans le fichier. Pinceau initial : glyphe blanc
(`#ffffff`), pas de fond. Kerrie Lake est citée dans `CREDITS.md` et dans la fenêtre des
crédits. Les 64 valeurs, dans l'ordre (source : lospec.com/palette-list/resurrect-64) :

```
2e222f 3e3546 625565 966c6c ab947a 694f62 7f708a 9babb2
c7dcd0 ffffff 6e2727 b33831 ea4f36 f57d4a ae2334 e83b3b
fb6b1d f79617 f9c22b 7a3045 9e4539 cd683d e6904e fbb954
4c3e24 676633 a2a947 d5e04b fbff86 165a4c 239063 1ebc73
91db69 cddf6c 313638 374e4a 547e64 92a984 b2ba90 0b5e65
0b8a8f 0eaf9b 30e1b9 8ff8e2 323353 484a77 4d65b4 4d9be6
8fd3ff 45293f 6b3e75 905ea9 a884f3 eaaded 753c54 a24b6f
cf657f ed8099 831c5d c32454 f04f78 f68181 fca790 fdcbb0
```

## 5. Taille du dessin

### Modèle

Redimensionner est une édition comme les autres : elle passe par un `Op`, donc elle
s'annule. Elle change `cols` et `rows` et remplace les cellules de **tous** les calques et
de **toutes** les images. L'inverse restaure dimensions et contenu à l'identique, y compris
ce qui a été rogné. `Session` expose une méthode de redimensionnement qui prend la nouvelle
taille et l'ancrage, vide la sélection et termine une saisie de texte en cours.

- Bornes : de 1 à `MAX_CANVAS` (1024) par côté ; une demande hors bornes est refusée sans
  rien changer.
- Ancrage : neuf positions. Il dit où reste le contenu existant ; les cases ajoutées sont
  vides, les cases en trop sont coupées.
- Le format de fichier ne change pas : il porte déjà la taille.

### Volet

La pastille « C × R » de la barre du haut ouvre un volet (pas une fenêtre modale) : champs
colonnes et lignes, grille 3 × 3 d'ancrage (centre par défaut), bouton « Apply ». Tant que
le volet est ouvert, un cadre en pointillé montre la future taille sur le dessin. Entrée
applique, Échap ferme sans rien changer.

### Poignées

Huit poignées (quatre bords, quatre coins) dessinées **à l'extérieur** du dessin, dans sa
marge, pour ne recouvrir aucune case. Tirer une poignée déplace le bord correspondant par
cases entières ; le bord opposé reste fixe. Pendant le geste : cadre d'aperçu et taille
« C × R » affichée près du curseur. Relâcher applique en une étape d'annulation ; Échap
pendant le geste annule.

### Retour

Après un redimensionnement qui a coupé du contenu, la barre d'état l'indique (« Cropped ·
Ctrl+Z restores »). Le zoom ne change pas.

## 6. Icône

Un A de 10 × 10 cases centré dans un carré de 16 × 16 aux coins arrondis : fond `#0d1117`,
liseré `#283039`, lettre `#e6edf3`, barre du A `#58a6ff`. Le motif (`X` lettre, `B` barre) :

```
...XXXX...
..XXXXXX..
.XXX..XXX.
.XX....XX.
.XX....XX.
.BBBBBBBB.
.BBBBBBBB.
.XX....XX.
.XX....XX.
.XX....XX.
```

- Le motif est décrit une seule fois dans le code ; les tailles 16, 24, 32, 48 et 256 px en
  sont tirées par agrandissement net (sans lissage).
- **Fenêtre** : icône posée à la création de la fenêtre.
- **Fichier `.exe`** : un `.ico` versionné dans le dépôt, intégré à la compilation Windows
  par `winresource` (dépendance de compilation, absente du binaire et de la cible web).

## 7. Vérification

Tout est rattaché à `verify.ps1`.

- **Noyau** : redimensionner puis annuler rend un document égal à l'original, dans les deux
  sens et pour chaque ancrage ; tous les calques et images sont touchés ; les bornes sont
  refusées sans effet ; la palette par défaut a 64 entrées aux valeurs ci-dessus.
- **Interface (tests automatiques existants, kittest)** : un clic sur une pastille la rend
  active ; un clic de palette vise la pastille active ; `X` échange ; une couleur provisoire
  n'entre dans la palette qu'au premier trait ; le mode modification fait une seule étape
  d'annulation et aucune sans changement ; un hex invalide ne change rien ; le volet et une
  poignée redimensionnent ; Échap annule un geste de poignée.
- **Icône** : le `.ico` versionné est identique, octet pour octet, à celui que régénère le
  code à partir du motif.
- **À l'œil, par Mickaël** : élégance de la disposition et lisibilité de l'icône dans la
  barre des tâches. C'est le seul contrôle non automatisé.

## 8. Hors périmètre

Timeline, calques et GIF (lots 3 et 4) ; polices (lot 2) ; site (lot 5) ; échelle en pixels
ailleurs que dans l'export ; choix entre plusieurs palettes prêtes à l'emploi ; suppression
ou réorganisation d'entrées de palette.
