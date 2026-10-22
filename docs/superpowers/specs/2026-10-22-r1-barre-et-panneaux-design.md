# R1 : barre et panneaux

Date : 2026-10-22. Deuxième lot de `docs/superpowers/plans/2026-10-22-feuille-de-route-reprises.md`,
points 1, 2, 3, 15 et 19 de `research_notes/Audit concurrentiel éditeurs ASCII/ascii_motion.md`.
Maquette : `docs/maquettes/r1/maquette-r1.png` (source `maquette.html`).

## Intention

Cinq petits gains d'ergonomie vus chez Ascii-Motion, sans toucher au format de fichier. Le fil
conducteur suit notre angle, « la police est la matière » : le pinceau se montre avec le vrai
glyphe de la police, et le choix d'un glyphe mène en un geste à sa retouche.

## Décisions de Mickaël (2026-10-22, questions à choix, maquette vue)

- **Fenêtre des caractères** : une petite fenêtre flottante près du bouton (A1).
- **+ et − du canevas** : on agrandit ou on réduit à droite et en bas, le dessin ne bouge pas (A1).
- **Solo de calque** : écran seulement ; l'export garde tous les calques visibles, le solo n'est
  pas enregistré (A1).
- Lors du cadrage d'ensemble : « tout reprendre », dont ces cinq points tels que proposés dans
  l'étude (la taille en pixels se **lit**, elle ne se tape pas).

## 1. Le pinceau : bouton du caractère et couleurs en une icône

Remplace, dans le panneau de gauche, l'aperçu du pinceau de 48 pt et les deux lignes « Glyph » /
« Background » (`colors.rs` : `brush_preview`, `well_row`).

- **Bouton du caractère** (environ 64 pt) : le glyphe courant dessiné avec la police du document,
  dans la couleur du glyphe, sur la couleur du fond (damier si le fond est transparent). C'est
  l'aperçu du pinceau. Un clic ouvre la fenêtre des caractères (partie 2). « No glyph » s'y voit
  comme aujourd'hui.
- **Couleurs** : deux carrés superposés. Le carré avant (en haut à gauche) est la couleur du glyphe,
  le carré arrière (en bas à droite) celle du fond, hachuré quand il est transparent. Un clic sur un
  carré le rend actif (c'est le « puits » que la palette et le sélecteur règlent) ; le carré actif
  est entouré de bleu. Le carré arrière reste cliquable là où l'avant ne le couvre pas.
- **⇄ Échanger** (bouton existant `Icon::Swap`, touche X) et **↺ Remettre** : le glyphe en blanc,
  le fond transparent, comme un nouveau dessin (`Session::new` : le blanc de la palette, sinon une
  couleur libre blanche). Le glyphe du pinceau ne change pas. Une étape d'annulation si l'échange en
  est une aujourd'hui ; sinon pareil que l'échange.
- Le bloc « No background » et « Edit shared swatch » gardent leur rôle et leur place, près des
  carrés.
- Sous les carrés, une ligne de lecture : « Glyph #FFD166 · Background #7A1F2B » (ou
  « transparent »).

## 2. La fenêtre des caractères

- S'ouvre par le bouton du caractère, flotte près de lui, ne déplace et ne cache rien d'autre que ce
  qu'elle recouvre. Se ferme par Échap, un clic dehors ou son ×. Elle **reste ouverte** après un
  choix, pour essayer plusieurs glyphes ; le bouton du caractère montre le choix tout de suite.
- **Onglets de catégories**, calculés sur la police du document à chaque ouverture (une police
  changée change les onglets) : Recent, Letters, Digits, Punctuation, Math, Arrows, Lines (traits
  de boîtes), Blocks, Geometric, Braille, Other, Mine (glyphes sans caractère, créés par « New
  glyph »), All. Un onglet vide n'apparaît pas. Chaque glyphe est dans exactement une catégorie
  (hors Recent et All), par le premier critère qui le prend, dans cet ordre :
  Mine (`ch` absent), Lines (U+2500 à U+257F), Blocks (U+2580 à U+259F), Geometric (U+25A0 à
  U+25FF), Braille (U+2800 à U+28FF), Arrows (U+2190 à U+21FF, U+27F0 à U+27FF, U+2900 à
  U+297F), Math (U+2200 à U+22FF, et `+ < = > ^ | ~ × ÷ ± ¬`), Digits (`char::is_numeric`), Letters
  (`char::is_alphabetic`), Punctuation (ponctuation ASCII et Latin-1, U+2000 à U+206F), Other.
- **Recent** : les 24 derniers glyphes mis au pinceau, du plus récent au plus ancien, pour la durée
  de la session (pas enregistré).
- La fenêtre se rouvre sur le dernier onglet utilisé ; à la première ouverture, celui qui contient
  le glyphe du pinceau.
- **Clic** : le glyphe va au pinceau. **Double-clic** : il va au pinceau et s'ouvre dans l'éditeur de
  glyphes (bascule sur l'onglet Typographer si besoin), la fenêtre se ferme.
- Les mêmes onglets s'ajoutent au-dessus de la grille du panneau Typographer (`glyphs.rs`), avec
  le même composant ; les deux se souviennent chacun de leur onglet.

## 3. La taille du canevas

Le bouton « 80 × 25 » de la barre du haut (`resize.rs`, `size_label`) devient une barre :
`[+/−] 80 × 25 [+/−] cells · 640 × 400 px`.

- Les deux nombres se **tapent** directement (Entrée ou sortie du champ appliquent ; Échap rend
  l'ancienne valeur). Bornes et refus inchangés (`MAX_CANVAS`, limite de cases de la version web) :
  à la borne, le bouton concerné est grisé et son info-bulle dit pourquoi.
- **+ / −** ajoutent ou retirent une colonne (à droite) ou une ligne (en bas) ; le dessin ne bouge
  pas. Bouton maintenu : ça répète. Un appui (même maintenu) = une étape d'annulation.
- **Pixels** en lecture seule : colonnes × largeur du pas, lignes × hauteur du pas, pas carré
  compris. C'est la taille exacte d'un export PNG ou GIF à l'échelle 1.
- Les poignées autour du dessin restent. La case « Square cells », aujourd'hui dans le volet de
  taille, reste joignable depuis cette barre (un petit bouton qui ouvre le volet réduit à ce
  réglage) ; forme exacte au choix du constructeur.

## 4. Solo de calque

- Un bouton **S** par calque dans la colonne des calques de la timeline, à côté de l'œil et du
  cadenas. Un seul calque en solo à la fois : S sur un autre calque le déplace, S sur le même
  l'enlève.
- En solo, **le canevas** (dessin, lecture sur le canevas, pelure d'oignon) ne montre que ce calque.
  Les autres lignes de la colonne des calques sont estompées. Mettre un calque en solo le rend
  actif, pour qu'on ne dessine pas à l'aveugle.
- **Ne change pas** : l'export (PNG, GIF, texte), son aperçu, l'enregistrement, l'historique
  d'annulation. Le solo n'est pas une modification du dessin. Supprimer le calque en solo enlève le
  solo.

## 5. Recherche dans les raccourcis

- La fenêtre F1 (« Shortcuts and credits ») gagne un champ de recherche en tête, qui prend le focus
  à l'ouverture.
- Il filtre les lignes par nom d'action ou par touche, sans tenir compte des majuscules ; « ctrl+z »
  trouve « Ctrl+Z ». Champ vide : tout. Aucun résultat : une ligne « No shortcut matches ».
- Le même filtre vaut pour la liste où l'on change un raccourci, si elle est dans cette fenêtre.

## Contraintes

- **Rien ne bouge** (règle de Mickaël) : aucun survol, aucun changement d'état (carré actif, solo,
  bouton grisé, onglet choisi, fenêtre ouverte) ne déplace d'autres boutons ou le dessin. Tests
  `steady.rs` avec `styled_window`.
- **Textes** : tout texte visible passe par `asciitect_text` (règle de R0), anglais seul ; pas de
  tiret long.
- Bureau et version web : tout marche dans les deux ; banc Edge mis à jour si un repère d'écran
  qu'il utilise bouge.
- Pas de changement de format de fichier.
- `verify.ps1` PASS.

## Non-buts

- Saisie de la taille en pixels.
- Ancrage au choix (grille à 9 cases) pour + et −.
- Solo enregistré ou exporté.
- Recherche de glyphe par nom Unicode (pas demandé).

## Précisions (mes choix, après relecture ; à revoir si besoin)

- **Pixels** : fonction pure du pas du dessin (natif ou carré) et du nombre de cases ; aucune
  alerte d'export ajoutée à la barre.
- **Remettre** agit sur les deux couleurs, quel que soit le carré actif : le glyphe prend le
  premier blanc de la palette, sinon un blanc libre (non ajouté à la palette), le fond devient
  transparent. Il suit l'échange pour l'annulation : si l'échange n'est pas une étape
  d'annulation (état du pinceau, pas du dessin), Remettre ne l'est pas non plus.
- **Solo** : le filtre vit dans l'affichage du canevas seulement, jamais dans le rendu partagé avec
  l'export. L'aperçu d'animation du panneau de droite et l'aperçu d'export montrent tout. Les
  éditions (remplir « tous les calques », copier, coller) ne changent pas de sens. Un calque caché
  par l'œil que l'on met en solo se montre quand même (« seulement celui-ci ») ; son œil ne change
  pas.
- **+ et −** : un nombre tapé et un appui sur + sont deux étapes d'annulation distinctes. Bouton
  maintenu : première répétition après 400 ms, puis 10 par seconde.
- **Recent** ne montre que les glyphes de la police courante. Si l'onglet mémorisé est vide (police
  changée), la fenêtre s'ouvre sur l'onglet qui contient le glyphe du pinceau.
- **Recherche des raccourcis** : sur les noms affichés (donc ceux de la langue courante) et sur les
  touches. Si le changement de raccourci (`shortcuts.rs`, rebind) est dans la même fenêtre, le
  filtre s'y applique ; sinon, rien à faire de plus.

## Laissé au constructeur

- Disposition exacte du bloc pinceau dans le panneau de gauche, tant que la maquette est respectée
  et que rien ne bouge.
- Forme de l'accès à « Square cells » depuis la barre de taille.
- Où vit le classement des glyphes (fonction pure dans `asciitect_core`, testée hors interface,
  conseillée).
