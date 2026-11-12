# Sélection et transformation : cadrage (2026-11-08)

Demande de Mickaël : refaire l'outil de sélection en outil de sélection **et** de transformation,
le meilleur de Photoshop et d'Aseprite. **État : propositions en attente de sa validation**, sauf
le bug du changement de calque, corrigé le même jour. **Validé par Mickaël le 2026-11-08 (« lance le lot ») ; livré le 2026-11-12, version 0.1.23** : voir « État » en fin de document.

## Existant constaté dans le code

- Outil Select à trois variantes : rectangle (M), lasso (Q), baguette (W)
  (`SelectShape`, `crates/asciitect_core/src/session.rs`).
- Maj ajoute, Alt retire, Maj+Alt retire aussi (`canvas.rs`, `fn combine`).
- Glisser dans la sélection la déplace (cellules flottantes, `session/selection.rs`).
- Retourner et pivoter d'un quart de tour (Maj+H, Maj+V, Maj+R, Maj+L), avec échange des
  caractères reflets (`/` et `\`, `(` et `)`) par `turned_glyph`.
- Contour en trait plein bleu (`canvas_overlay/outline.rs`).
- Changer d'outil garde la sélection ; aucun outil de dessin n'en tient compte (le pot remplit
  hors de la sélection) ; seul le dégradé s'en sert.
- Clic droit : l'outil du clic droit (gomme par défaut), quel que soit l'outil actif.
- Changer d'image efface la sélection.

## Décisions de Mickaël (questions à choix, 2026-11-08)

1. Reflets de caractères : **gardés aux miroirs et aux quarts de tour**, jamais aux angles libres.
   Hors de ces cas, un caractère ne change que par sa couleur et son fond.
2. Plusieurs calques transformés ensemble : faisable, **lot suivant**, à part.
3. Lasso : **gardé comme variante** de l'outil Select (pas d'icône), mêmes poignées.
4. Rotation à la souris : **pas de 15° par défaut, Maj = 45°, Ctrl = libre** ; quarts de tour
   restent sur Maj+R et Maj+L.

## Bug corrigé

Changer de calque effaçait la sélection (`set_layer` passait par `finish_cel_edit`). La sélection
garde maintenant les mêmes cases sur le nouveau calque ; une cellule flottante est toujours
abandonnée. Test : `the_selection_stays_the_same_cells_on_another_layer`.

## Propositions (à valider)

### Comportement de base

- P1. Contour en pointillés animés (fourmis), sans redessin quand rien n'est sélectionné.
- P2. Recliquer l'icône de sélection (ou M quand Select est actif) désélectionne.
- P3. Prendre un outil qui dessine (crayon, trait, rectangle, ellipse, texte, gomme) désélectionne
  et pose d'abord une transformation en cours. Gardent la sélection : pot, dégradé, pipette,
  déplacement de calque. Le pot et le dégradé ne peignent **que dans** la sélection.
- P4. Changer d'image garde aussi la sélection (comme Aseprite), même logique que le calque.
- P5. Modificateurs Photoshop : Maj ajoute, Alt retire, **Maj+Alt garde l'intersection**
  (aujourd'hui elle retire) ; Ctrl+clic sur un calque sélectionne son contenu.
- P6. Clic droit, outil Select actif : un menu (ailleurs, l'outil du clic droit reste). Entrées :
  Désélectionner (Ctrl+D), Resélectionner (Ctrl+Maj+D), Intervertir (Ctrl+Maj+I), Calque par
  copier (Ctrl+J), Calque par couper (Ctrl+Maj+J), Transformer (Ctrl+T), Retourner, Pivoter 90°,
  Remplir avec le pinceau, Effacer.

### Transformation

- P7. Huit poignées (coins et milieux des côtés), carrés pleins comme Shotoshot ; curseurs de
  redimensionnement adaptés. Le cadre se cale sur les cases. Maj garde les proportions, Alt part
  du centre. Tirer un côté au-delà de l'opposé fait un miroir.
- P8. Près d'un coin, à l'extérieur : curseur de rotation ; pivot au centre ; pas de 15°, Maj
  45°, Ctrl libre (décision 4).
- P9. Validation à la Photoshop : Entrée ou clic hors du cadre valide, Échap annule ; une
  transformation validée est une seule étape d'annulation.
- P10. Calcul non destructif : chaque aperçu repart des cases d'origine (pas de perte en
  enchaînant les gestes). Chaque case d'arrivée prend la case source qui tombe sous son centre
  (plus proche voisin, calculé en pixels pour respecter une case plus haute que large) : les
  contours font naturellement des marches d'escalier. À l'agrandissement, des cases se
  dupliquent ; à la réduction, une case garde la plus présente de ce qu'elle couvre, une case
  pleine l'emportant sur une vide (un trait fin ne disparaît pas).
- P11. Jamais de caractère tourné ni redessiné ; seuls les reflets aux angles droits (décision 1).

## Plan d'implémentation (après validation)

Chaque étape se livre seule, testée, `verify.ps1` vert, textes en clés EN et FR.

1. Base : P1 à P5 (cœur et tests UI).
2. Menu du clic droit P6, raccourcis Ctrl+J, Ctrl+Maj+J, Ctrl+Maj+I, Ctrl+Maj+D.
3. Moteur pur `asciitect_core::transform` (P10, P11) : échelle signée, rotation, pivot ;
   tests (identité, quart de tour égal à `turned`, miroir, agrandir, réduire sans perdre un trait).
4. Mode transformation (P7 à P9) : la cellule flottante porte sa transformation ; poignées,
   zones de rotation, curseurs, calage, validation.
5. Lot suivant : plusieurs calques (décision 2).

## État (2026-11-12, version 0.1.23)

Livré sur la branche `selection-transformation`, fusionnée dans `main` après `verify.ps1`.

- P1 à P5 : fourmis (bleu et tirets clairs, immobiles quand egui coupe ses animations, comme
  dans les tests), désélection par un outil qui dessine ou un second clic sur l'icône, pot et
  remplissage partout bornés à la sélection, image et calque gardent la sélection, Maj+Alt donne
  l'intersection.
- P6 : menu du clic droit (outil Select) et Maj+F10, menu générique `action_menu.rs` partagé avec
  le menu d'aide ; Ctrl+D, Ctrl+Maj+D, Ctrl+Maj+I, Ctrl+J, Ctrl+Maj+J ; « Remplir la sélection »
  sans touche, dans le menu.
- P7 à P11 : moteur `asciitect_core::transform`, poignées `transform_handles.rs`.

Décisions de Mickaël pendant le lot : reclic sur l'icône = désélectionner s'il y a une
sélection, sinon menu des variantes (A1, 2026-11-11).

Décisions prises seul, à revoir si besoin :
- pas d'action « Transformer » (Ctrl+T est déjà Polices) : les poignées sont toujours là sur une
  sélection, comme dans Aseprite ;
- un outil qui dessine **pose** ce qui flotte (avant : le jetait) ;
- la sélection reste sur le nouveau calque après « Calque par copier/couper » ;
- dans la fiche des raccourcis, lignes regroupées « Resélect., intervertir », « Miroir horiz.,
  vert. », « Pivoter dr., g. », « Calq. copie, coupe » (abréviation imposée par la largeur en
  français) ;
- un pointeur immobile ne déplace plus la surbrillance d'un menu qui s'ouvre sous lui ;
- le cadre gris des poignées ne se dessine qu'une fois la sélection tournée ou étirée ;
- curseur de rotation dessiné par l'application (egui n'en a pas).

Reste à voir à l'œil : les fourmis, les poignées et la flèche de rotation ; une rotation libre
sur des cases 8×16 ; le menu du clic droit près d'un bord de la fenêtre.
Hors lot : plusieurs calques transformés ensemble (lot suivant, décision 2) ; transformer au
seul clavier.
