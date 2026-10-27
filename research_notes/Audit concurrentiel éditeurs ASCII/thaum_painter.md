# Thaum Painter — fiche concurrent (2026-10-17)

Source : code de `github.com/jkennedy1998/thaum-painter` à v0.1.8 (2026-10-12), lu sans le lancer ;
page `jartanddesign.com/thaum-painter/`. Signalé par Mickaël via un post r/ASCII
(« Painted some goldenrod in text »), illisible chez nous (Reddit bloqué).

## Ce que c'est

Peintre « textmode » en Rust (GPLv2+), Linux / Windows / Mac, créé le 2026-09-06, très jeune
(format de fichier volontairement instable, v1 et v2 refusés). Sert aussi d'outil d'assets pour le
jeu de l'auteur. Une cellule est un voxel 3D : glyphe (ou sprite), **une seule couleur, pas de
fond**, un « poids » 0–3, des shaders, une orientation. Police fixe (Thaum Mono, 12×16).
Caractères choisis à la main ; pas de rampe de densité ni de conversion d'image (prévue seulement).

## Absent chez lui, présent chez nous

Fond par cellule, import TTF et Typographe, export PNG / GIF / TXT (il n'exporte aucune image),
pelure d'oignon, durées en ms, ligne et rectangle, copier en texte brut, CLI, version web, format
stable.

## Idées à reprendre (non décidées)

1. **Masques de canaux** : par outil, cases « écrire glyphe / couleur / fond ». Repeindre sans
   toucher aux glyphes, changer les glyphes sans toucher aux couleurs. Comble un manque relevé
   dans `../Reproches utilisateurs ASCII et pixel art/asciitect_etat_2026-10-16.md` (§ outils).
   Chez lui : `domain/painter-session/hand-settings/contract.md`.
2. **Deux mains** : clic gauche et clic droit portent chacun leur outil et leur cellule ; à droite
   la gomme par défaut. Chez nous le clic droit ne fait rien sur le canevas.
   Chez lui : `domain/painter-session/tool-state/contract.md`.
3. **Remplissage enrichi** : voisinage 4 / 8 / « partout » (remplacer toutes les cellules
   identiques), comparaison qui suit le masque de canaux. Chez nous : 4 voisins, cellules
   strictement identiques.
4. **Intermédiaires de glyphes (« shape-fade »)** : entre deux images clés, chaque case passe par
   des glyphes de forme voisine (similarité des masques de pixels, 8 plus proches par glyphe) ;
   une case qui disparaît s'efface par `.`. Le tweening est la demande d'animation n° 1 côté
   Aseprite. Chez nous, la similarité se calculerait sur la police du document, Typographe compris.
   Chez lui : `plans/project-thaum-painter-shape-fade-glyph-space-plan.md`,
   `domain/painter-document/properties/interp_raster.rs`.
5. Petits gestes : coller avec aperçu de ce qui sera écrasé (cases vides marquées) ; pipette sur
   une zone N×N ; préréglages d'outils sur 1–9 ; remplissage d'un tracé au lasso.

À ne pas reprendre : 3D, multijoueur, « poids », temps en « respirations », format instable.
