# R5 : effets (filtres appliqués, effets vivants), et R5a en détail

Date : 2026-10-30. Feuille de route : `docs/superpowers/plans/2026-10-22-feuille-de-route-reprises.md`
(lot R5). Source : point 13 de `research_notes/Audit concurrentiel éditeurs ASCII/ascii_motion.md`,
décision 11 de `CLAUDE.md` (tout reprendre de l'étude). Socle : R4
(`docs/superpowers/specs/2026-10-28-r4-timeline-complete-design.md`).

## Intention

Changer l'allure d'un dessin sans le repeindre case par case. Deux familles : des **filtres
appliqués** (une transformation écrite une fois dans le dessin, annulable), et des **effets
vivants** posés sur un calque, qui ne touchent pas aux cases, s'animent comme l'opacité et se
voient à l'écran comme à l'export. Le GIF reste exact : aucune couleur hors palette.

## Constat (2026-10-30, `r3e-grandes-lettres`)

- Animation de R4 : `asciitect_core/src/motion.rs` (`Track<T>`, `Key<T>`, `Ease`, `Property`,
  `Motion` à un champ par piste, valeurs entières pour garder `Layer: Eq`) ; éditions par
  `session/motion.rs`, une étape `TimelineEdit::Motion` ; évaluation par image dans
  `document/compose.rs` (`pose`, `place`, `Placed`, `posed_cell`).
- Rendu : `asciitect_render::render_frame` (strates d'opacité puis fondu par pixels) ; mêmes chemins
  pour la toile, l'export GIF et PNG, la pelure d'oignon ; l'export texte par `flatten`. La toile se
  met à jour par tuiles sales (`Dirty`).
- Format 6 : `asciitect_io/src/project.rs`, `motionblock.rs` (lignes `value` et `key` par
  propriété) ; un format plus récent est refusé (`FileNeedsNewer`).
- Panneau Layer : `asciitect_app/src/layer_panel.rs`, cinq lignes taillées pour la plus petite
  fenêtre.
- Couleur la plus proche : seulement dans la conversion (`asciitect_convert/src/colours.rs`,
  OKLab). Remplacer partout : `FillMode::everywhere`.

## Décisions de Mickaël (2026-10-30, questions à choix, A1 chaque fois)

1. **Un effet vivant s'accroche à un calque ou à un groupe** : une pile d'effets par calque, dans
   le panneau Layer, réglages animables comme l'opacité.
2. **Couleur la plus proche de la palette** pour la teinte et les niveaux : le GIF reste exact.
3. **Trois lots** : R5a registre et filtres appliqués ; R5b effets vivants de couleur et de
   caractère ; R5c effets de mouvement (dispersion, vague, tremblement, traînées). Chacun cadré dans
   son détail, vérifié et fusionné à part.

## Architecture commune (posée par R5a)

- **Registre déclaratif** dans `asciitect_core::effects` : chaque effet déclare son identifiant
  stable (enregistré dans le fichier à partir de R5b), sa clé de nom, et ses réglages (`Param` :
  nombre borné avec pas, couleur de la palette, glyphe, choix parmi des clés, interrupteur), avec
  leurs valeurs par défaut. L'interface construit ses champs à partir de cette déclaration, sans
  code par effet ; R5b réutilise la même déclaration pour les effets vivants et leurs pistes.
- Un effet est une **fonction pure de cases** : `(cellule, réglages, contexte) -> cellule`, le
  contexte donnant la palette, la police, la position et l'image. La même fonction sert au filtre
  (écrit dans le dessin) et, en R5b, à l'effet vivant (appliqué au rendu).
- **Couleur la plus proche** : un module du cœur (`asciitect_core::nearest`), en OKLab, partagé par
  la conversion qui le prend du cœur (sortie de la conversion inchangée), comme `density` en R3d.

## R5a : registre et filtres appliqués

### Ce qui se voit

- Un bouton **Filters** dans la barre du haut ouvre la liste des filtres. Choisir un filtre ouvre un
  **panneau collé à droite** (comme le panneau des polices, sans assombrir le dessin) avec ses
  réglages, la portée, **Apply** et **Cancel**.
- **Aperçu en direct** : tant que le panneau est ouvert, le dessin montre le résultat sur la portée
  choisie ; **Cancel** ou Échap rendent le dessin tel quel ; **Apply** l'écrit en **une étape**
  d'annulation.
- **Portée** : la sélection s'il y en a une, sinon l'image courante du calque courant ; un choix
  **All frames** étend au calque entier (toutes les images). Calque verrouillé : Apply grisé avec la
  raison.
- Filtres de R5a :
  - **Hue / Saturation** : décalage de teinte (-180 à 180), saturation et clarté (-100 à 100), sur
    la couleur du glyphe, du fond, ou les deux (masque Writes) ; chaque couleur obtenue est la plus
    proche de la palette.
  - **Levels** : noir, blanc et gamma, même masque, couleur la plus proche.
  - **Replace color** : une couleur de la palette en une autre, sur le glyphe, le fond ou les deux.
  - **Replace glyph** : un glyphe en un autre (choisis dans la planche des glyphes de la police).
- Le filtre ne crée jamais de couleur : la palette ne change pas.

### Règles

- Une case vide reste vide ; un canal absent (pas de fond) reste absent.
- Aperçu calculé seulement sur les cases visibles ; Apply calcule toute la portée une fois ; une
  portée de 50 millions de cases reste utilisable (mesure dans l'État).
- La teinte et la saturation se calculent en OKLCh ; la couleur la plus proche en distance OKLab.
- Les réglages de chaque filtre se retiennent dans les préférences ; rien dans le fichier en R5a.
- Textes : clés et anglais dans `asciitect_text` ; aucun tiret long.

### Hors de R5a

Effets vivants (R5b, R5c), format 7, effets sur un groupe.

### Vérification sans moi (R5a)

- Cœur : registre (chaque filtre déclare des réglages valides, valeurs par défaut dans leurs bornes,
  identifiants uniques) ; chaque filtre sur des cas écrits à la main (teinte de 120 sur une palette
  de 6 couleurs, niveaux, remplacements, case vide, canal absent, masque) ; couleur la plus proche
  (égale à celle de la conversion sur ses palettes de test) ; portée sélection, image, toutes les
  images ; une étape ; Cancel sans trace ; calque verrouillé ; grande portée en temps borné.
- Conversion : sortie inchangée.
- UI : bouton, liste, panneau construit depuis la déclaration, aperçu en direct, Apply, Cancel,
  Échap ; rien ne bouge ; panneau entier à 880x560 ; préférences.
- Banc Edge : Replace glyph sur un dessin, enregistrer, lire les cases.
- `verify.ps1` PASS, taille du wasm et marge notées.

## R5b et R5c (à cadrer chacun à son tour)

- **R5b** : pile d'effets par calque et par groupe dans le panneau Layer (ajouter, retirer, ranger,
  éteindre), réglages animables par les pistes de R4, format 7 ; effets Hue, Levels, Replace color,
  Replace glyph vivants. Couleur la plus proche à chaque image.
- **R5c** : dispersion, vague, tremblement, traînées ; les cases déplacées restent dans la grille ;
  tremblement et dispersion déterministes (graine enregistrée) pour que le GIF soit le même à
  chaque export ; les traînées lisent les images précédentes.

## Laissé au constructeur

Noms, place exacte du bouton Filters (sans rien déplacer), dessin du panneau, forme des champs tant
qu'ils viennent de la déclaration.

## Décisions prises seul (à revoir si besoin)

- Bouton Filters dans la barre du haut et panneau à droite avec aperçu en direct.
- Teinte en OKLCh ; portée par défaut : sélection, sinon image courante ; All frames en option.
- Réglages des filtres retenus dans les préférences.
