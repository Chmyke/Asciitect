# Asciitect : état réel au 2026-10-10 (inventaire code et documentation)

Périmètre : dépôt local `C:\Users\micka\Desktop\Asciitect`, branche `lot1c-ergonomie` (HEAD `a5ef52f`, 2026-10-10 01:46). Méthode : lecture des specs, des plans et du code Rust ; aucun `cargo` lancé ; l'application n'a pas été lancée, donc aucune observation visuelle (les affirmations d'interface viennent du code). `I:\N` non touché. Les chemins des liens sont relatifs à la racine du dépôt.

Légende des statuts :
- **[a]** implémenté, vu dans le code (ou dans un test ou un journal de vérification lu).
- **[b]** spécifié ou planifié, absent du code (absence vérifiée par recherche).
- **[c]** inconnu ou non vérifiable ici.
- **[doc]** affirmation de la documentation non recoupée par le code (mesure de l'auteur, intention, décision).

Identité : éditeur d'art ASCII de bureau, Rust (édition 2024, rust-version 1.98) + egui/eframe 0.36.2 (rendu `glow`), workspace de 5 crates (`core`, `render`, `io`, `app`, `cli`), environ 22 000 lignes de Rust (`.rs` : core 7 142, app 11 452, io 2 683, render 553, cli 217), 63 commits entre le 2026-10-02 et le 2026-10-10 ([Cargo.toml](Cargo.toml), `git log`). `main` est resté à `182c8e6` (fin du lot 1b) ; tout le reste vit sur `lot1c-ergonomie`.

---

## 1. Modèle de dessin : cellule, couleur, jeu de glyphes, taille du canevas

### Takeaway
Une cellule = un glyphe optionnel (identifiant dans une police bitmap propre au document) teinté par une couleur de trait, plus une couleur de fond optionnelle (transparente par défaut). Les couleurs sont du RGB 24 bits, mais référencées par index dans une palette de document sans limite de taille (Resurrect 64 par défaut). Il n'existe ni attributs de texte (gras, clignotement…), ni encodage imposé (pas de CP437) ; le canevas va de 1 à 1024 cellules par côté et se redimensionne de façon annulable.

### Cited Findings
- **[a]** Une cellule est `Cell { ink: Option<Ink { glyph: GlyphId, fg: ColorId }>, bg: Option<ColorId> }` ; `bg: None` = fond transparent ; une cellule peut être vide. Aucun autre champ : pas de gras, clignotement, souligné, ni drapeau d'attribut. — [grid.rs L6-29](crates/asciitect_core/src/grid.rs)
- **[a]** Couleur libre 24 bits `Rgb{r,g,b}` ; une cellule désigne un `ColorId` (index de palette). La palette ne supprime jamais d'entrée, elle ajoute et modifie ; modifier une entrée recolore tout le dessin (`Op::SetPaletteColor`). — [color.rs L1-41](crates/asciitect_core/src/color.rs), [session.rs L446-449](crates/asciitect_core/src/session.rs), [spec L66-69](docs/superpowers/specs/2026-10-02-asciitect-design.md)
- **[a]** Palette par défaut des nouveaux documents : Resurrect 64 (Kerrie Lake, 64 entrées) ; l'ancienne palette VGA 16 reste dans le code (`Palette::vga_16`) mais ne sert plus aux nouveaux documents. Un fichier ouvert garde sa palette. — [color.rs L62-99](crates/asciitect_core/src/color.rs), [document.rs L95](crates/asciitect_core/src/document.rs), [ergonomie L100-105](docs/superpowers/specs/2026-10-03-ergonomie-design.md)
- **[a]** Pinceau initial : glyphe `#` (sinon le premier), couleur de trait blanc `#ffffff`, pas de fond. — [session.rs L149-185](crates/asciitect_core/src/session.rs)
- **[a]** Un glyphe est un masque 1 bit (pixels allumés ou éteints) teinté par la couleur de trait ; il a un identifiant stable, local à sa police, et éventuellement un caractère Unicode associé. Pas de glyphe multicolore. — [font.rs L6-33](crates/asciitect_core/src/font.rs), [spec L54-57](docs/superpowers/specs/2026-10-02-asciitect-design.md)
- **[a]** Une police par document, à taille de cellule fixe de 1 à 64 pixels par côté (`MAX_CELL_SIZE = 64`). — [font.rs L4, L76-90](crates/asciitect_core/src/font.rs)
- **[a]** Jeu de glyphes intégré : police 8×8 de 95 glyphes (ASCII imprimable, identifiant = code ASCII) issue de `font8x8` (domaine public) ; seconde variante « Font8x8 Tall 8×16 » obtenue par duplication verticale des lignes. Donc la bibliothèque fournie ne contient ni caractères de blocs/ombrage (░▒▓█) ni de tracé de boîtes CP437. — [builtin.rs L5-31, test L70-77](crates/asciitect_io/src/builtin.rs), [CREDITS.md L9-24](crates/asciitect_io/assets/CREDITS.md)
- **[a]** Le « texte » n'existe que par le caractère attaché à un glyphe : le texte copié donne un espace pour une cellule sans glyphe et `?` pour un glyphe sans caractère. — [selection.rs L352-373](crates/asciitect_core/src/session/selection.rs)
- **[a]** Canevas : `MAX_CANVAS = 1024` par côté, validé de 1 à 1024 ; nouveau document par défaut 80×25, taille demandée dans le dialogue « New document » (colonnes, lignes). — [grid.rs L4](crates/asciitect_core/src/grid.rs), [document.rs L87-91, L266-270](crates/asciitect_core/src/document.rs), [editor.rs L13](crates/asciitect_app/src/editor.rs), [dialogs.rs L145-156](crates/asciitect_app/src/dialogs.rs)
- **[a]** Plafonds de rendu : image rendue au plus 2^26 = 67 108 864 pixels, échelle d'export de 1 à 64 ; un canevas dont l'image dépasse la texture maximale de la carte graphique affiche « This canvas is too large to display. It can still be saved. ». — [render lib.rs L9-12](crates/asciitect_render/src/lib.rs), [canvas.rs L16-17, L105-109](crates/asciitect_app/src/canvas.rs)
- **[a]** Redimensionnement = édition annulable (`Op::ReplaceCanvas`) sur tous les calques et toutes les frames ; le contenu rogné est restauré par annulation ; demande hors bornes refusée sans effet. Interface : pastille « C × R » dans la barre du haut qui ouvre un volet (colonnes, lignes, Apply, aperçu en pointillé), huit poignées autour du dessin (le bord opposé reste fixe), taille « C × R » près du curseur, Échap annule le geste, barre d'état « Cropped · Ctrl+Z restores ». Ancrage centré en interne, sans sélecteur d'ancrage affiché. — [resize.rs L172-300](crates/asciitect_app/src/resize.rs), [bars.rs L83-87](crates/asciitect_app/src/bars.rs), [atelier-evolution L14-16](docs/superpowers/specs/2026-10-03-atelier-evolution.md), [ergonomie L120-152](docs/superpowers/specs/2026-10-03-ergonomie-design.md)
- **[a]** Aplatissement par cellule, du calque le plus haut vers le bas : on garde le premier glyphe rencontré et on s'arrête au premier fond opaque. Un glyphe d'un calque haut peut donc se combiner avec le fond d'un calque bas. Pas d'opacité de calque ni de modes de fusion. — [document.rs L204-243](crates/asciitect_core/src/document.rs), [spec L54-57, L69-72](docs/superpowers/specs/2026-10-02-asciitect-design.md)
- **[a]** Les calques et les frames sont dans le modèle depuis le lot 1 : une grille de cellules par couple calque × frame, des tags (nom, première et dernière frame). — [document.rs L8-26, L71-83](crates/asciitect_core/src/document.rs)

### Inferences
- Le modèle ressemble davantage à un éditeur de « tuiles bitmap » (REXPaint avec jeux de tuiles, Playscii avec jeux de caractères) qu'à un éditeur ANSI/CP437 (Moebius, PabloDraw, Icy Draw en mode ANSI) : pas de contrainte 16 couleurs, pas de bits d'attribut, pas de mode iCE/blink. À confirmer lors de la comparaison.
- La palette qui ne fait que grandir (aucune suppression, aucun tri, aucune fusion) peut se « polluer » avec des couleurs libres ; la spec l'assume (`ergonomie L85-86, L198-199`).

### Gaps
- Aucune spec ni aucun plan ne mentionne des attributs de cellule (gras, clignotement) ; l'intention est inconnue **[c]**.
- Combinaison canevas 1024×1024 avec police 8×16 : dépasse le budget 2^26 pixels (1024×8 × 1024×16 = 134 M) donc affichage refusé ; calcul fait ici, non testé en exécution.

---

## 2. Outils de dessin

### Takeaway
Huit outils : crayon (B), gomme (E), ligne (L), rectangle contour (U), remplissage (G), pipette (I), sélection rectangulaire avec déplacement (M), texte (T). Il manque, par rapport à un éditeur de mode texte classique : ellipse, rectangle plein, taille de pinceau, symétrie, rampes d'ombrage/densité, peinture « glyphe seul » ou « couleur seule », remplacement de couleur, tampons, retournement/rotation de sélection, et rien de cela n'est planifié dans la documentation.

### Cited Findings
- **[a]** Enum `Tool` : Pencil, Eraser, Line, Rect, Fill, Picker, Select, Text. Barre d'outils verticale à icônes seules ; raccourcis B, E, L, U, G, I, M, T (choix « comme Aseprite »). — [session.rs L20-30](crates/asciitect_core/src/session.rs), [tools.rs L10-19](crates/asciitect_app/src/tools.rs), [shortcuts.rs L145-152](crates/asciitect_app/src/shortcuts.rs), [lot1b plan « Choix visibles »](docs/superpowers/plans/2026-10-03-lot1b-application.md)
- **[a]** Crayon : trait continu (Bresenham) d'une cellule de large, qui écrit la cellule entière du pinceau (glyphe + couleur de trait + fond) en remplaçant l'existante, y compris en effaçant le fond existant quand le fond du pinceau est « aucun ». Un trait entier = une étape d'annulation. — [shape.rs L4-28](crates/asciitect_core/src/shape.rs), [session.rs L269-273, L489-515](crates/asciitect_core/src/session.rs), [lot1a-suites L48-49](docs/superpowers/plans/2026-10-03-lot1a-suites.md)
- **[a]** « No glyph » (première tuile de la planche) : le pinceau écrit une cellule sans glyphe avec le fond choisi ; comme l'écriture remplace la cellule entière, cela efface aussi le glyphe qui s'y trouvait. Ce n'est donc pas un vrai mode « couleur seule » qui préserverait le glyphe. — [glyphs.rs L24, L312-327](crates/asciitect_app/src/glyphs.rs), [session.rs L40-47](crates/asciitect_core/src/session.rs)
- **[a]** Gomme : écrit `Cell::EMPTY` sur le calque et la frame actifs (glyphe et fond). — [session.rs L274-277, L313](crates/asciitect_core/src/session.rs)
- **[a]** Ligne : Bresenham, aperçu pendant le glissement avec le vrai glyphe et les vraies couleurs, écriture au relâchement ; Échap annule. Rectangle : contour seulement (aucune variante pleine) ; pas d'ellipse ni de cercle. — [session.rs L345-352, L372-378](crates/asciitect_core/src/session.rs), [shape.rs L30-48](crates/asciitect_core/src/shape.rs), [canvas_overlay.rs L79-118](crates/asciitect_app/src/canvas_overlay.rs)
- **[a]** Remplissage : inondation à 4 voisins des cellules **strictement égales** à la cellule cible (glyphe, couleur de trait et fond), sans tolérance ni mode « par couleur » ; sans effet si la cellule du pinceau est déjà celle de la cible. — [shape.rs L50-74](crates/asciitect_core/src/shape.rs), [session.rs L521-539](crates/asciitect_core/src/session.rs)
- **[a]** Pipette : charge glyphe, couleur de trait et fond depuis la cellule du **calque actif** (pas de l'image aplatie) ; une cellule vide laisse le pinceau inchangé. — [session.rs L541-558](crates/asciitect_core/src/session.rs), [canvas_overlay.rs L28](crates/asciitect_app/src/canvas_overlay.rs)
- **[a]** Sélection rectangulaire : glisser pour sélectionner, glisser à l'intérieur pour déplacer (contenu visible pendant le déplacement), flèches pour déplacer d'une cellule, Ctrl+A, Suppr, Ctrl+X/C/V. Le collage est flottant (aperçu sous le pointeur), validé par Entrée ou Apply, annulé par Échap ; les cellules vides du presse-papiers laissent le dessin intact. Pas de rotation, retournement, mise à l'échelle, lasso ni baguette magique. — [session.rs L280-286, L353-366](crates/asciitect_core/src/session.rs), [selection.rs L341-435](crates/asciitect_core/src/session/selection.rs), [app.rs L372-386](crates/asciitect_app/src/app.rs), [layout.rs L130-139](crates/asciitect_app/src/layout.rs)
- **[a]** Texte : un clic place le curseur ; les caractères tapés sont écrits avec la couleur de trait et le fond du pinceau ; Entrée revient à la colonne de départ, Retour arrière, flèches, Début/Fin, Échap termine ; un caractère absent de la police est ignoré ; le collage de texte système fonctionne avec ce curseur. Chaque caractère tapé est une étape d'annulation. — [text.rs L22-95](crates/asciitect_core/src/session/text.rs), [app.rs L329-340, L358-371](crates/asciitect_app/src/app.rs), [lot1a-suites L48-49](docs/superpowers/plans/2026-10-03-lot1a-suites.md)
- **[a]** Aperçu fidèle : crayon et gomme montrent sous le pointeur le vrai glyphe et les vraies couleurs (couleurs libres comprises), sans modifier le document ; un tracé de ligne/rectangle fait de même. — [canvas_overlay.rs L79-118, L207-242](crates/asciitect_app/src/canvas_overlay.rs)
- **[a]** Seul le bouton gauche dessine ; le clic droit sur le canevas ne fait rien ; le bouton du milieu (ou Espace + gauche) déplace la vue. — [canvas.rs L199-206, L209-234](crates/asciitect_app/src/canvas.rs)
- **[a]** Annuler/rétablir : pile linéaire sans plafond, une étape par geste ; seul raccourci de rétablissement Ctrl+Y (Ctrl+Maj+Z ne correspond à rien car les modificateurs doivent coïncider exactement). — [history.rs L11-17](crates/asciitect_core/src/history.rs), [shortcuts.rs L134-135, L195-207](crates/asciitect_app/src/shortcuts.rs), [atelier-evolution L26-28](docs/superpowers/specs/2026-10-03-atelier-evolution.md)
- **[a]** Absence vérifiée par recherche dans le code : symétrie, tampon, ellipse/cercle, taille de pinceau, dégradé, tramage, rampes d'ombrage, retournement/rotation de sélection (les seules occurrences trouvées sont sans rapport : icônes, sélecteur de couleur, rotation de listes). — recherche regex sur `crates/**/*.rs`
- **[doc]** Le périmètre de la première version publique liste exactement : crayon, gomme, ligne, rectangle, remplissage, pipette, sélection avec déplacement et copier/coller, saisie de texte, annuler/rétablir, zoom. Aucun autre outil n'est planifié. — [spec L44-46](docs/superpowers/specs/2026-10-02-asciitect-design.md)

### Inferences
- Pour un artiste venant de REXPaint ou Moebius, les manques les plus visibles sont : rectangle/ellipse plein, symétrie, et une peinture dissociée glyphe/couleur de trait/fond (l'écriture est toujours « cellule entière »).
- Le fait que la pipette lise le calque actif et non l'aplati peut surprendre sur un dessin à plusieurs calques.

### Gaps
- Pas de document indiquant si ellipse, symétrie ou rampes sont refusés ou simplement non priorisés **[c]**.

---

## 3. Côté glyphes et polices (« Typographe »)

### Takeaway
La police est un objet de création : on retouche un glyphe pixel par pixel dans un éditeur placé sous la planche, et chaque utilisation dans le dessin (et dans les frames) change aussitôt. On peut importer une TTF/OTF vectorielle (binarisée par seuil), ouvrir/enregistrer des `.asciifont`, et garder une bibliothèque personnelle. En revanche : pas de suppression de glyphe, pas de recherche volontairement, pas d'import de polices bitmap.

### Cited Findings
- **[a]** Panneau droit de 280 pt à deux onglets « Typographer » / « Animation ». Onglet Typographer : bouton « Fonts… », planche complète des glyphes (lignes virtualisées, curseur « Glyph size » de 24 à 64 pt, tuile « No glyph » en premier), puis éditeur de glyphe dans la moitié basse. — [layout.rs L20, L78-117](crates/asciitect_app/src/layout.rs), [glyphs.rs L289-376](crates/asciitect_app/src/glyphs.rs)
- **[a]** Tous les glyphes restent accessibles directement, sans recherche ni filtre All/Recent/Favorites : décision explicite de l'auteur. — [atelier-evolution L10-11](docs/superpowers/specs/2026-10-03-atelier-evolution.md), [typographe plan L18](docs/superpowers/plans/2026-10-09-typographe.md)
- **[a]** Éditeur de glyphe : grille de pixels à la taille de cellule, clic gauche allume, clic droit éteint, interpolation du geste, un geste = une annulation ; affiche le nom (`A · U+0041` ou `#id`), le nombre d'utilisations (« N uses ») et « Edits update every use in the drawing ». Boutons « New glyph » (caractère optionnel, unique, imprimable) et « Duplicate glyph » (variante indépendante sans caractère, le dessin garde l'original). — [glyph_editor.rs L20-182](crates/asciitect_app/src/glyph_editor.rs), [session/fonts.rs L16-63, L128-135](crates/asciitect_core/src/session/fonts.rs)
- **[a]** Effet en direct : seules les régions contenant le glyphe modifié sont redessinées, et seule l'image du glyphe modifié est renvoyée à la carte graphique pour la planche. Un glyphe inutilisé reste une modification sauvegardable et annulable. — [glyphs.rs L81-124](crates/asciitect_app/src/glyphs.rs), [typographe plan L66-72](docs/superpowers/plans/2026-10-09-typographe.md)
- **[a]** Fenêtre « Fonts » : bibliothèque intégrée (2 polices : « Font8x8 8×8 » et « Font8x8 Tall 8×16 »), « Your fonts » (bibliothèque personnelle, un `.asciifont` par police dans `<dossier de données>/fonts`, soit `%APPDATA%\Asciitect\fonts` sous Windows), « Open .asciifont… », « Import TTF / OTF… », « Add to library » (nom validé, aucune variante existante écrasée), « Export .asciifont… ». Aperçu d'un échantillon de texte avant « Apply font ». — [fonts.rs L90-146, L175-191, L195-286, L427-460](crates/asciitect_app/src/fonts.rs), [recovery.rs L22-36](crates/asciitect_app/src/recovery.rs)
- **[a]** Import TTF/OTF : `ttf-parser` + `ab_glyph_rasterizer`, local, sans réseau ; réglages : taille de cellule 1-64 × 1-64, taille de caractère (px par em, ≤ 256), seuil d'encre 1-255 ; importe tous les caractères Unicode non-contrôle mappés (jusqu'à 65 536), triés par point de code, identifiant = point de code ; première face d'une collection ; faces sans table `glyf` ni `cff` refusées ; binarisation par seuil (pas d'anti-crénelage) ; limites strictes (fichier 16 Mio, 64 Mi pixels cumulés, 8 192 commandes de contour par glyphe…) ; traitement dans un travailleur natif avec « Update preview » obligatoire avant « Apply font ». — [import_font.rs L13-21, L77-157](crates/asciitect_io/src/import_font.rs), [fonts.rs L226-264](crates/asciitect_app/src/fonts.rs), [CREDITS.md L38-54](crates/asciitect_io/assets/CREDITS.md)
- **[a]** Appliquer une police à un dessin existant : les caractères sont rapprochés par caractère (identifiants du document conservés), les glyphes sans correspondance sont gardés et redimensionnés au plus proche voisin si la cellule change, les masques anonymes identiques sont rapprochés un à un pour ne pas se dupliquer à chaque Apply. L'application d'une police de cellule différente change la taille en pixels du dessin. — [session/fonts.rs L73-125](crates/asciitect_core/src/session/fonts.rs), [fonts.rs L123](crates/asciitect_app/src/fonts.rs)
- **[a]** Format `.asciifont` : texte UTF-8 (`asciifont 1`, `font W H N`, `glyph <id> U+XXXX|-`, lignes de `.` et `#`), version 1 seulement ; le projet `.asciitect` embarque le même bloc police. — [default.asciifont L1-12](crates/asciitect_io/assets/default.asciifont), [fontblock.rs L5-22](crates/asciitect_io/src/fontblock.rs), [text.rs L88-104](crates/asciitect_io/src/text.rs)
- **[a]** Absent : suppression de glyphe, changement du caractère d'un glyphe existant, outils de glyphe (décalage, retournement, inversion, effacement total), import de polices bitmap (BDF, PSF, feuille de tuiles PNG, polices REXPaint). Aucun code ne les mentionne. — recherche dans `session/fonts.rs`, `font.rs`, `glyph_editor.rs`, `import_font.rs`
- **[a]** Licences : glyphes intégrés dans le domaine public (mention de l'en-tête amont), crédités dans l'aide ; la police Abel (OFL) ne sert qu'aux tests. L'auteur avait noté la licence de `default.asciifont` comme « non vérifiée » le 2026-10-03 ; `CREDITS.md` l'affirme ensuite. — [CREDITS.md L9-36](crates/asciitect_io/assets/CREDITS.md), [lot1a-suites L43-44](docs/superpowers/plans/2026-10-03-lot1a-suites.md)
- **[doc]** Argument de différenciation : « Retoucher une police en direct existe déjà (Icy Draw) » ; l'originalité est la combinaison avec timeline, couleur libre et GIF. — [spec L11-16](docs/superpowers/specs/2026-10-02-asciitect-design.md)

### Inferences
- Le seul mécanisme de jeu de caractères est « police bitmap + caractères Unicode optionnels » ; reproduire une page de code (CP437) suppose d'importer ou dessiner soi-même les glyphes de blocs et de boîtes, que la police intégrée n'a pas.
- L'import TTF fournit un moyen indirect d'obtenir des blocs/boîtes (si la police les contient), mais aucune police à bloc n'est livrée dans l'application.

### Gaps
- Qualité visuelle réelle de l'import TTF et de la bibliothèque : non observée (pas de lancement) **[c]**.
- Fonctionnement de la bibliothèque personnelle sous macOS/Linux : chemins prévus dans le code, jamais exercés **[c]**.

---

## 4. Côté couleur

### Takeaway
Couleur libre 24 bits via un sélecteur maison (teinte, saturation, valeur, hex) toujours visible, palette de blocs façon Aseprite avec deux « puits » nommés (Glyph / Background), échange par `X`, modification d'un bloc partagé en direct avec une seule étape d'annulation. Pas d'import/export de palette, ni de réorganisation ou suppression d'entrées.

### Cited Findings
- **[a]** Colonne couleurs de 164 pt, de haut en bas : palette en blocs de 18 pt sur 8 colonnes (défilement au-delà de 12 rangées) suivie d'un bloc « + » ; case-pinceau 48 pt (glyphe courant dans la couleur de trait sur le fond, damier si pas de fond) ; bouton d'échange ; deux puits « Glyph color » et « Background color » ; bloc « No background » ; bouton « Edit shared swatch » ; sélecteur. — [colors.rs L17-133](crates/asciitect_app/src/colors.rs), [layout.rs L17](crates/asciitect_app/src/layout.rs)
- **[a]** Gestes : clic sur un bloc = couleur du puits actif ; clic droit = couleur de fond ; double-clic = mode modification du bloc ; réglage du sélecteur = nouvelle couleur pour le puits actif ; « + » ajoute tout de suite. — [ergonomie L69-78](docs/superpowers/specs/2026-10-03-ergonomie-design.md), [colors.rs L135-240](crates/asciitect_app/src/colors.rs)
- **[a]** Couleur libre provisoire : elle n'entre dans la palette qu'au premier trait qui l'utilise réellement (pas sur un calque verrouillé, ni la couleur de glyphe sans glyphe) ; si elle existe déjà, son entrée est réutilisée ; un remplissage sans effet n'ajoute rien. — [session/colors.rs L67-80, L103-140](crates/asciitect_core/src/session/colors.rs), commit `9b7a3fe`, [atelier-socle L11-15](docs/superpowers/plans/2026-10-03-atelier-socle.md)
- **[a]** Mode modification d'un bloc : bandeau « Editing swatch — every cell using it changes », « Done » / « Cancel » / Échap ; le dessin se recolore en direct ; une validation = une étape d'annulation, une sortie sans changement n'en fait aucune. — [colors.rs L40-44, L241-274](crates/asciitect_app/src/colors.rs), [session/colors.rs L144-190](crates/asciitect_core/src/session/colors.rs)
- **[a]** Sélecteur maison (carré saturation/valeur + bande de teinte + champ hex ; `#` et espaces tolérés, hex invalide = champ rouge sans effet) ; pas de curseurs RGB, pas de pipette d'écran. — [picker.rs L1-31](crates/asciitect_app/src/picker.rs), [colors.rs L275-330](crates/asciitect_app/src/colors.rs), [lot1c-suites L23-24](docs/superpowers/plans/2026-10-03-lot1c-suites.md)
- **[a]** Échange glyphe/fond (bouton + touche `X`), sans effet quand il n'y a pas de fond. — [session/colors.rs L88-100](crates/asciitect_core/src/session/colors.rs), [shortcuts.rs L153](crates/asciitect_app/src/shortcuts.rs)
- **[a]** La palette est écrite en hexadécimal dans le fichier projet (`palette N` puis une couleur par ligne). — [project.rs L12-16](crates/asciitect_io/src/project.rs)
- **[b]** Hors périmètre déclaré du lot 1c : choix entre plusieurs palettes prêtes à l'emploi, suppression ou réorganisation d'entrées de palette. — [ergonomie L195-199](docs/superpowers/specs/2026-10-03-ergonomie-design.md)
- **[a]** Aucun import ni export de palette (`.gpl`, `.pal`, Lospec, etc.) dans le code ; Resurrect 64 est codée en dur. — recherche dans `crates/`
- **[a]** Crédit de Resurrect 64 affiché dans la fenêtre d'aide (F1). — [dialogs.rs L264-267](crates/asciitect_app/src/dialogs.rs)

### Inferences
- Pour comparaison : la logique « couleur par référence à la palette, recolorer une entrée recolore le dessin » se rapproche de l'indexation d'Aseprite en mode indexé, mais sans palette bornée ni changement de palette entier.
- L'absence de gestion de palette (import/export/tri/suppression) est un manque clair face à Aseprite ou Moebius.

### Gaps
- Le sélecteur n'a pas de pipette écran ni de modes RGB/HSL numériques **[a]** ; aucune intention de les ajouter dans les documents **[c]**.

---

## 5. Calques et animation

### Takeaway
Livrés le 2026-10-10 : calques (créer, renommer, réordonner, masquer, verrouiller, supprimer), frames (ajouter, dupliquer, supprimer, réordonner, durée en ms par frame), timeline en bas sous forme de tableau de boutons, lecture avec boucle, pelure d'oignon (une frame avant, une après) et aperçu 1:1 dans un onglet. Les tags existent dans le modèle et le fichier mais n'ont aucune interface ; aucune vignette dans la timeline ni aucun raccourci clavier d'animation.

### Cited Findings
- **[a]** Modèle : `Layer { name, visible, locked }`, `Frame { duration_ms }` (100 ms par défaut), une grille par couple calque × frame, `Tag { name, from, to }`. Un document garde toujours au moins une frame et un calque. — [document.rs L8-26, L71-106](crates/asciitect_core/src/document.rs), [animation plan L16](docs/superpowers/plans/2026-10-10-atelier-animation.md)
- **[a]** Timeline : panneau bas redimensionnable (210 pt par défaut, min 150, max 45 % de la hauteur) ; ligne 1 : Play/Pause, Previous frame, Next frame, cases « Loop playback » et « Onion skin », durée (`DragValue` de 1 ms à `u32::MAX`, suffixe « ms ») ; ligne 2 : Add frame (après la frame courante, durée copiée), Duplicate frame (tous les calques), Delete frame, Move frame left/right ; ligne 3 : Add layer (au-dessus du calque actif), Delete layer (refusé si dernier ou verrouillé), Layer up/down, Rename layer ; grille : en-têtes « Frame N / X ms », une ligne par calque (le plus haut en premier) avec cases « Visible » et « Locked » et boutons de cel « L{n} · F{n} ». — [layout.rs L58-65](crates/asciitect_app/src/layout.rs), [animation.rs L54-273](crates/asciitect_app/src/animation.rs), [session/animation.rs L16-46, L127-144](crates/asciitect_core/src/session/animation.rs)
- **[a]** La grille de la timeline n'a ni vignette de cel, ni glisser-déposer pour réordonner, ni sélection multiple, ni cel lié ; les boutons d'animation sont des mots (« Add frame », « Layer up »…), pas des icônes du jeu de 19 icônes. — [animation.rs L54-273](crates/asciitect_app/src/animation.rs), [icons.rs L11-51](crates/asciitect_app/src/icons.rs)
- **[a]** Toutes ces modifications sont des opérations annulables ; seuls les cels modifiés sont retenus dans l'historique structurel ; les tags suivent leurs frames lors des insertions, suppressions et déplacements (enveloppe contiguë des membres d'origine). — [timeline.rs](crates/asciitect_core/src/document/timeline.rs), [animation plan L50-51](docs/superpowers/plans/2026-10-10-atelier-animation.md)
- **[a]** Pelure d'oignon : calque d'affichage uniquement, absent du document et de tous les exports ; montre en bleu (frame précédente) et orange (frame suivante) les pixels voisins qui diffèrent de la frame courante, à opacité fixe ; une seule frame de chaque côté, pas de réglage de portée ni d'opacité ; désactivée pendant la lecture. — [onion.rs L5-37](crates/asciitect_app/src/animation/onion.rs), [layout.rs L144](crates/asciitect_app/src/layout.rs)
- **[a]** Lecture : horloge absolue, durées variables par frame, bouclage ou arrêt sur la dernière frame, réglage de boucle distinct de celui du GIF ; l'édition du canevas est suspendue pendant la lecture, et toute modification ou fenêtre modale l'arrête. — [playback.rs](crates/asciitect_app/src/animation/playback.rs), [layout.rs L51, L148-149](crates/asciitect_app/src/layout.rs), [app.rs L108-110, L163](crates/asciitect_app/src/app.rs)
- **[a]** Onglet « Animation » du panneau droit : aperçu de la frame courante, pixels exacts 1:1 (plus voisin), sur damier, défilable, indépendant du zoom du canevas ; il suit la lecture. Pas de zoom propre à l'aperçu. — [preview.rs L11-66](crates/asciitect_app/src/animation/preview.rs)
- **[a]** Aucun raccourci clavier pour lecture, navigation entre frames ou pelure d'oignon (la table des 26 actions n'en contient pas). — [shortcuts.rs L8-35](crates/asciitect_app/src/shortcuts.rs)
- **[a]** Tags : lus, écrits (`tags N`, `tag from to nom`), validés et conservés par les modifications de séquence et par l'annulation, mais aucune interface de création/édition/lecture par tag ; l'export GIF exporte toutes les frames sans tenir compte des tags. — [project.rs L31-39, L131-145](crates/asciitect_io/src/project.rs), recherche « tag » dans `crates/asciitect_app/src` : aucune occurrence
- **[b]** « L'éditeur de tags reste un incrément ultérieur du lot 3 » ; l'export des tags est aussi un incrément séparé. — [atelier-evolution L71-73](docs/superpowers/specs/2026-10-03-atelier-evolution.md), [animation plan L17](docs/superpowers/plans/2026-10-10-atelier-animation.md)
- **[b]** Hors première version : opacité et modes de fusion des calques, glyphes animés, mode tuilé, scripts. — [spec L54-57](docs/superpowers/specs/2026-10-02-asciitect-design.md)
- **[doc]** Report déclaré : la timeline crée des widgets pour toutes les frames et tous les calques (pas de virtualisation) ; aucune mesure de latence sur grand document ne soutient une affirmation de performance. — [animation plan L56](docs/superpowers/plans/2026-10-10-atelier-animation.md)

### Inferences
- Face à Aseprite, ASCII Motion ou Playscii : la timeline fonctionne mais reste rudimentaire en ergonomie (tableau de boutons texte, pas de vignettes, pas de tags manipulables, pas de raccourcis) ; elle couvre pourtant le noyau (calques + frames + durées par frame + onion + lecture).
- La durée par frame en millisecondes (pas de cadence globale en FPS) est un choix assumé par la spec GIF (« conserver les durées du document plutôt que proposer un réglage de cadence »).

### Gaps
- Comportement sur de gros documents animés (beaucoup de frames × calques) : non mesuré **[c]**.
- Ergonomie réelle de la timeline : acceptation manuelle par l'auteur annoncée comme restante **[doc]** ([animation plan L57, L59](docs/superpowers/plans/2026-10-10-atelier-animation.md)).

---

## 6. Import et export

### Takeaway
Format natif texte lisible `.asciitect` (police et palette incluses), export PNG (frame courante, échelle entière) et export GIF exact sans perte (toutes les frames) avec aperçu animé et poids exact. Ni texte brut, ni ANSI, ni XBin, ni `.xp`, ni HTML/SVG, ni planche de sprites, ni conversion d'image en ASCII : tout cela est absent, et la plupart est explicitement hors première version.

### Cited Findings
- **[a]** Format natif `.asciitect` : texte UTF-8, fins de ligne LF, première ligne `asciitect 1`, blocs `canvas`, `palette`, `font` (glyphes en `.`/`#`), `layers`, `frames`, `tags`, puis une grille par cel avec cellules `glyphe:trait:fond` (ou `.` pour vide). Un seul fichier par projet, police incluse. Seule la version 1 existe ; une version plus récente donne un message clair. Écriture atomique (fichier temporaire puis remplacement). Aucune documentation de format séparée (`docs/format.md` signalé comme manquant). — [project.rs L10-77](crates/asciitect_io/src/project.rs), [text.rs L88-104](crates/asciitect_io/src/text.rs), [save.rs](crates/asciitect_io/src/save.rs), [lot1a-suites L72](docs/superpowers/plans/2026-10-03-lot1a-suites.md)
- **[a]** Export PNG : frame courante seulement, calques visibles aplatis, échelle entière de 1 à 64 (4 par défaut), transparence conservée ; dialogue avec aperçu borné à 320×200 et dimensions réelles en pixels ; l'écriture utilise `std::fs::write` (non atomique) et refuse seulement d'écraser le chemin du projet courant. — [export.rs L41-50](crates/asciitect_io/src/export.rs), [dialogs.rs L158-215](crates/asciitect_app/src/dialogs.rs), [export_preview.rs](crates/asciitect_app/src/dialogs/export_preview.rs), [files.rs L127-137](crates/asciitect_app/src/files.rs), [lot1b-suites L40-41](docs/superpowers/plans/2026-10-03-lot1b-suites.md)
- **[a]** Export GIF (commit `cab2f8b`, 2026-10-10) : toutes les frames du document, échelle entière 1-64, boucle ou lecture unique, pixels exacts sans quantification, sans tramage, sans suppression d'images distinctes ; table globale si l'ensemble des couleurs tient dans 256, sinon tables locales ; transparence prise en charge ; images consécutives identiques regroupées (durées cumulées) ; mode opaque : choix du plus petit encodage LZW entre image complète et rectangle de différences ; mode transparent : images indépendantes effacées après lecture. — [gif_export.rs L47-137](crates/asciitect_io/src/gif_export.rs), [frames.rs](crates/asciitect_io/src/gif_export/frames.rs), [export-gif plan L127-139](docs/superpowers/plans/2026-10-10-export-gif.md)
- **[a]** Limites GIF : refus explicite (jamais de réduction silencieuse) quand une seule image dépasse 256 couleurs (255 avec transparence) ; image de 16 777 216 pixels au plus, 65 535 pixels par axe, 256 Mio d'octets encodés ; délais arrondis au multiple de 10 ms le plus proche (minimum 10 ms) avec message « Timing adjusted to GIF's 10 ms steps ». Dépendance `gif =0.14.2` (fonctionnalités `std`, `raii_no_panic`). — [palette.rs L50-57](crates/asciitect_io/src/gif_export/palette.rs), [gif_export.rs L17-18, L98-99, L143-156](crates/asciitect_io/src/gif_export.rs), [dialogs/gif_export.rs L81-83](crates/asciitect_app/src/dialogs/gif_export.rs), [io Cargo.toml](crates/asciitect_io/Cargo.toml)
- **[a]** Dialogue GIF : bascule PNG/GIF, échelle partagée, case « Loop », préparation en arrière-plan annulable, aperçu animé obtenu en décodant le GIF préparé (Pause/Play, Restart, bascule « 1:1 »), poids affiché en octets, bouton « Export » actif seulement quand le résultat préparé correspond aux réglages actuels ; les octets enregistrés sont ceux de l'aperçu (écriture atomique) ; un lecteur indépendant (System.Drawing, Windows) relit les GIF dans un test. — [dialogs.rs L158-215](crates/asciitect_app/src/dialogs.rs), [dialogs/gif_export.rs](crates/asciitect_app/src/dialogs/gif_export.rs), [gif_preview.rs L63-88](crates/asciitect_app/src/dialogs/gif_preview.rs), [files.rs](crates/asciitect_app/src/files.rs), [check-gif-decoder.ps1](scripts/check-gif-decoder.ps1)
- **[a]** Presse-papiers : Ctrl+C/X placent aussi la sélection en texte brut sur le presse-papiers du système (une ligne par rangée, espace si pas de glyphe, `?` si glyphe sans caractère) ; Ctrl+V avec l'outil Texte colle du texte système au curseur ; Ctrl+V avec un autre outil ne colle que le presse-papiers interne (donc pas de collage de texte extérieur comme sélection flottante). Le presse-papiers interne appartient à la `Session` (perdu à l'ouverture d'un autre document, déduit du code). — [app.rs L296-303, L329-335](crates/asciitect_app/src/app.rs), [selection.rs L341-373](crates/asciitect_core/src/session/selection.rs), [lot1b-suites L41-42](docs/superpowers/plans/2026-10-03-lot1b-suites.md)
- **[a]** CLI `asciitect-cli` : `check <file.asciitect>` (valide et affiche taille, calques, frames, glyphes, couleurs) et `render <file.asciitect> <out.png> [--frame N] [--scale N]` (`--frame` indexé à partir de 0, refuse d'écraser son entrée). Pas de GIF, pas de texte, pas d'autre format en CLI ; le CLI n'est pas dans la compilation web. — [cli main.rs L6-85](crates/asciitect_cli/src/main.rs), [verify.ps1 L20](verify.ps1), [lot1a-suites L48](docs/superpowers/plans/2026-10-03-lot1a-suites.md)
- **[a]** Ouverture : seulement les fichiers `.asciitect` (et `.asciifont`, TTF/OTF pour les polices) ; pas d'import de texte, d'ANSI ni d'image ; pas de glisser-déposer de fichier (aucun usage de `dropped_files`). — [files.rs L33-78](crates/asciitect_app/src/files.rs), recherche dans `crates/asciitect_app/src`
- **[b]** Lot 4 non terminé : « planche de sprites, texte brut quand les glyphes correspondent à de vrais caractères » sont dans la spec et dans le périmètre du lot 4 mais n'existent pas dans le code. — [spec L51-52, L173, L246-247](docs/superpowers/specs/2026-10-02-asciitect-design.md)
- **[b]** Hors première version publique : formats de la scène (.ans, .xp), vidéo, HTML, conversion d'image en ASCII. Aucune échéance ultérieure. — [spec L54-57](docs/superpowers/specs/2026-10-02-asciitect-design.md)
- **[a]** Version web : l'ouverture, l'enregistrement et les exports sont désactivés dans la compilation `wasm32` ; le dialogue GIF y répond « File export is available in the desktop app. ». — [bars.rs L22-32](crates/asciitect_app/src/bars.rs), [app.rs L520-546](crates/asciitect_app/src/app.rs), [dialogs/gif_export.rs L172-181](crates/asciitect_app/src/dialogs/gif_export.rs)

### Inferences
- Par rapport au champ concurrentiel (Moebius, PabloDraw, Icy Draw, REXPaint), Asciitect n'ouvre ni n'écrit aucun format de la scène : un travail y est aujourd'hui enfermé (`.asciitect`, PNG, GIF), ce qui limite l'interopérabilité et la publication de pièces ANSI.
- Le GIF exact sans quantification est un point fort technique rare, mais la contrainte « 256 couleurs par image » peut bloquer l'export de dessins très colorés (de nombreux dégradés de couleurs libres).

### Gaps
- Taille réelle des fichiers `.asciitect` sur gros canevas (format texte, une cellule par jeton) : non mesurée **[c]**.
- Le `.asciitect` n'écrit pas d'état d'interface (zoom, outil) **[a]** (aucun champ correspondant).

---

## 7. Expérience d'utilisation (UX)

### Takeaway
Application de bureau egui, thème sombre unique « Sortypix », interface en anglais seulement, mise en page à cinq zones (barre du haut, outils, couleurs, canevas, panneau droit à onglets, timeline en bas, barre d'état). Zoom entier uniquement (jamais sous ×1), annuler sans limite, sauvegarde de récupération toutes les 10 s, pas de préférences persistantes, pas de raccourcis personnalisables.

### Cited Findings
- **[a]** Fenêtre native 1240×820 au départ, minimum 880×560 ; titre `<document> — Asciitect` ; icône d'application (un « A » en blocs, barre bleue) posée à la fenêtre et sur l'exécutable. — [main.rs L6-17](crates/asciitect_app/src/main.rs), [layout.rs L26](crates/asciitect_app/src/layout.rs), [app.rs L141](crates/asciitect_app/src/app.rs), [ergonomie L154-176](docs/superpowers/specs/2026-10-03-ergonomie-design.md)
- **[a]** Disposition : barre du haut (Nouveau, Ouvrir, Enregistrer, Exporter | Annuler, Rétablir | nom du document et pastille « C × R » | à droite : zoom −, « N× », zoom +, ajuster, aide clavier) ; colonne d'outils de 48 pt ; colonne de couleurs de 164 pt ; canevas central avec bandeau (nom de l'outil, bascules « Grid » et « Transparency », indication contextuelle) ; panneau droit de 280 pt (onglets Typographer / Animation) ; timeline basse redimensionnable ; barre d'état (taille « C × R cells », avis de rognage, coordonnées de la cellule survolée, avis rouge d'erreur de sauvegarde automatique). — [layout.rs L14-153](crates/asciitect_app/src/layout.rs), [bars.rs L36-97](crates/asciitect_app/src/bars.rs)
- **[a]** Icônes dessinées par code (19 icônes, trait de 1,5 px, accent bleu au survol et à la sélection) ; une infobulle « action · raccourci » par bouton ; la barre d'outils n'a pas de libellés. — [icons.rs L11-51](crates/asciitect_app/src/icons.rs), [shortcuts.rs L172-178](crates/asciitect_app/src/shortcuts.rs), [spec L133-137](docs/superpowers/specs/2026-10-02-asciitect-design.md)
- **[a]** Table unique des raccourcis (26 actions) : Ctrl+N / O / S / Maj+S / E, Ctrl+Z, Ctrl+Y, Ctrl+X / C / V, Suppr, Ctrl+A, Échap (désélectionner), `=` zoom avant, `-` zoom arrière, `F` ajuster, B E L U G I M T pour les outils, `X` échanger les couleurs, F1 aide. La fenêtre F1 liste cette table et les crédits ; elle ne liste pas Espace + glisser, la molette ni le bouton du milieu. L'édition des raccourcis par l'utilisateur est prévue au lot 5. — [shortcuts.rs L8-156](crates/asciitect_app/src/shortcuts.rs), [dialogs.rs L249-268](crates/asciitect_app/src/dialogs.rs), [lot1b-suites L59](docs/superpowers/plans/2026-10-03-lot1b-suites.md), [spec L174](docs/superpowers/specs/2026-10-02-asciitect-design.md)
- **[a]** Zoom : entier, de 1 à 32 pixels d'écran par pixel d'image (une cellule 8×8 fait donc 8 pixels à ×1) ; la molette change d'un cran autour du pointeur, `=`/`-` d'un cran autour du centre, `F` choisit le plus grand zoom entier qui montre tout le dessin en gardant 14 pt de marge pour les poignées. Le zoom ne descend jamais sous ×1 : un dessin plus large que la zone d'affichage à ×1 déborde (80×25 avec police 8×8 = 640×200 px tient dans la fenêtre par défaut ; un dessin de 200 cellules de large non). L'auteur note ce point comme « à trancher avec Mickaël » (zoom < 1 ou fractionnaire). — [view.rs L5-6, L40, L49, L63-66](crates/asciitect_app/src/view.rs), [canvas.rs L116-123, L152-207](crates/asciitect_app/src/canvas.rs), [lot1c-suites L28, L37-40](docs/superpowers/plans/2026-10-03-lot1c-suites.md)
- **[a]** Déplacement de la vue : bouton du milieu, ou Espace + bouton gauche ; la vue ne peut pas quitter totalement le dessin (32 pt restent visibles). — [canvas.rs L199-206](crates/asciitect_app/src/canvas.rs), [view.rs L9, L54-59](crates/asciitect_app/src/view.rs)
- **[a]** Retours visuels : curseur en croix sur le canevas (main fermée pendant le déplacement), contour de la cellule survolée, contour bleu de la sélection, curseur de texte encadré, pointillés bleus de la future taille, grille de cellules optionnelle (affichée seulement si une cellule fait au moins 6 pt), damier de transparence optionnel, ligne d'aide par outil au-dessus du canevas (« Drag to draw · Space + drag pans · Wheel zooms », etc.). La grille et la transparence reviennent à « désactivé » à chaque lancement. — [canvas.rs L137-144, L258-315](crates/asciitect_app/src/canvas.rs), [canvas_overlay.rs L23-72](crates/asciitect_app/src/canvas_overlay.rs), [layout.rs L124-143](crates/asciitect_app/src/layout.rs)
- **[a]** Sauvegarde de récupération : toutes les 10 s si le document a changé, sérialisation et écriture sur un travailleur hors de l'interface (un seul instantané en attente, numéro de génération contre les publications tardives, verrou par session), au lancement suivant la fenêtre « Recover unsaved work » propose Recover / Discard backups / Later ; garde « Unsaved changes » avant Nouveau, Ouvrir et fermeture. — [recovery.rs L19, L22-36](crates/asciitect_app/src/recovery.rs), [app.rs L140-159, L271-278, L402-410](crates/asciitect_app/src/app.rs), [dialogs.rs L217-247](crates/asciitect_app/src/dialogs.rs), [atelier-socle L69-76](docs/superpowers/plans/2026-10-03-atelier-socle.md)
- **[a]** Langue de l'interface : anglais seulement (documentation en français) ; thème sombre uniquement (fond `#0d1117`, cartes `#161b22`/`#1c232c`, texte `#e6edf3`, accent `#58a6ff`, vert/rouge réservés au sens) ; aucun accès réseau. — [theme.rs L3-15](crates/asciitect_app/src/theme.rs), [spec L33, L128-137](docs/superpowers/specs/2026-10-02-asciitect-design.md)
- **[a]** Absent : préférences persistantes (taille des tuiles de glyphes, grille, onion, outil lui-même repartent à zéro), liste des fichiers récents, glisser-déposer de fichiers, plusieurs documents à onglets (un seul `Editor` par fenêtre), modèles de démarrage, tutoriel de premier lancement. — recherche « persist/recent/dropped_files » dans `crates/asciitect_app/src` : aucune occurrence utile
- **[b]** « Préréglages et démarrage guidé » repoussés avec « la persistance des préférences ». — [atelier-evolution L43-45](docs/superpowers/specs/2026-10-03-atelier-evolution.md)
- **[a]** Accessibilité de test : chaque élément cliquable porte un nom accessible (AccessKit) ; c'est ainsi que les tests d'interface le trouvent. — [lot1c plan « Global Constraints »](docs/superpowers/plans/2026-10-03-lot1c-ergonomie.md)
- **[a]** Découvrabilité : le bouton d'export est nommé « Export PNG · Ctrl+E » dans l'infobulle alors que le dialogue qu'il ouvre propose aussi le GIF (le choix PNG/GIF n'est visible qu'après ouverture, PNG sélectionné par défaut). — [shortcuts.rs L98](crates/asciitect_app/src/shortcuts.rs), [dialogs.rs L165-178](crates/asciitect_app/src/dialogs.rs)
- **[doc]** Sur Mac, les infobulles diront « Ctrl+ » au lieu de Cmd ; le zoom par « + » (Maj+=) ne fonctionne pas. — [lot1b-suites L45-46](docs/superpowers/plans/2026-10-03-lot1b-suites.md)

### Inferences
- L'interface applique de façon cohérente le style d'Aseprite (outils à gauche, couleurs, timeline en bas, raccourcis B/E/L/U/G/I/M/T), mais l'animation (boutons texte, grille de « L1 · F1 ») en dévie.
- L'impossibilité de réduire sous ×1 pénalise les grands canevas (par exemple 200×100 cellules) ; elle touche aussi les poignées de redimensionnement, qui sortent de la zone visible.
- Absence de préférences persistantes : à chaque lancement, les bascules d'affichage repartent de zéro.

### Gaps
- Je n'ai pas lancé l'application : aucune évaluation visuelle (élégance, lisibilité de l'icône en barre des tâches) ; l'auteur indique que ce contrôle reste manuel **[doc]** ([lot1c-suites L14-17](docs/superpowers/plans/2026-10-03-lot1c-suites.md)).
- Comportement sur écrans à forte densité de pixels : géré par du code d'ajustement (`pixels_per_point`) mais non observé **[c]**.

---

## 8. Qualité, vérification, bogues connus et décisions ouvertes

### Takeaway
Une commande fait autorité (`verify.ps1` : format, Clippy sans avertissement, tests du workspace, compilation `wasm32` des quatre bibliothèques) ; le journal du 2026-10-10 01:45 affiche 443 tests réussis et `PASS`. La stratégie est nourrie de tests d'interface par gestes (`egui_kittest`), d'images de référence au pixel près et de décodage GIF indépendant. Le seul contrôle non automatisé est l'inspection visuelle de la fenêtre.

### Cited Findings
- **[a]** `verify.ps1` enchaîne : `cargo fmt --all -- --check` ; `cargo clippy --workspace --all-targets --locked -- -D warnings` ; `cargo test --workspace --locked` ; vérification de la cible `wasm32-unknown-unknown` puis `cargo build --locked --target wasm32-unknown-unknown -p asciitect_core -p asciitect_render -p asciitect_io -p asciitect_app` ; imprime `PASS`. La variable `ASCIITECT_BLESS` est effacée pour qu'aucun réglage ne réécrive l'image de référence. Le CLI n'est pas compilé en `wasm32`. — [verify.ps1 L1-26](verify.ps1)
- **[a]** Journal lu : `target/verify-animation-final.log` (2026-10-10 01:45) somme 443 tests réussis, 0 échec, dernière ligne `PASS` ; le comptage des attributs `#[test]` dans le code donne 443 (core 154, render 14, io 43, app 225, cli 7). Je n'ai pas relancé la commande (consigne : pas de `cargo`). — journal local `target/verify-animation-final.log`, recherche `#\[test\]`
- **[a]** Stratégie de test : tests de `core` sur chaque opération et « appliquer puis annuler redonne le document » ; image de référence PNG au pixel près (`crates/asciitect_io/tests/golden/sample.png`, régénérée seulement avec `ASCIITECT_BLESS=1`) ; GIF relus et comparés à `render_frame` à l'échelle choisie (boucle, effacement, palettes locales, durées) ; décodeur indépendant System.Drawing (test Windows) ; 19 fichiers de tests d'interface `egui_kittest` pour les gestes, fichiers, récupération, polices, animation ; tests de concurrence des sauvegardes ; méthode « test rouge puis vert » consignée dans les plans, avec relecture indépendante par lot. — [spec L146-162](docs/superpowers/specs/2026-10-02-asciitect-design.md), [gif tests](crates/asciitect_io/tests/gif_export.rs), [app tests](crates/asciitect_app/tests), [atelier-socle L98-112](docs/superpowers/plans/2026-10-03-atelier-socle.md)
- **[doc]** Mesure de l'auteur (sonde optimisée, document dense 1024×1024, police 8×8, diagonale, médiane de 5) : 250,3 ms → 7,56 ms de CPU et 256 Mio → 8 Mio de pixels produits grâce aux zones sales par tuiles de 32 cellules ; « pas des mesures de fréquence écran ». — [atelier-socle L81-86](docs/superpowers/plans/2026-10-03-atelier-socle.md)
- **[doc]** Limites déclarées de la vérification : pas de test de coupure électrique ; interface native inspectée seulement en partie (Échap physique de l'utilisateur a interrompu une inspection) ; l'inspection GPU reste une étape manuelle. — [atelier-socle L108-112](docs/superpowers/plans/2026-10-03-atelier-socle.md), [typographe plan L108-110](docs/superpowers/plans/2026-10-09-typographe.md), [animation plan L57](docs/superpowers/plans/2026-10-10-atelier-animation.md)

**Bogues connus, limites et reports encore valides au vu du code (état 2026-10-10)**
- **[a]** Zoom entier ≥ 1 seulement ; un grand dessin n'a pas ses poignées visibles et déborde ; le volet de taille reste disponible. — [view.rs L40, L65](crates/asciitect_app/src/view.rs), [lot1c-suites L37-40](docs/superpowers/plans/2026-10-03-lot1c-suites.md)
- **[a]** Gestes Espace, molette et bouton du milieu absents de la fenêtre d'aide. — [dialogs.rs L254-262](crates/asciitect_app/src/dialogs.rs)
- **[a]** Pas de point d'entrée web : `fn main() {}` sous `wasm32` ; l'essai web n'existe pas encore. — [main.rs L34-35](crates/asciitect_app/src/main.rs)
- **[a]** PNG écrit sans écriture atomique ; GIF et projet en écriture atomique. — [files.rs L127-137, L17-27](crates/asciitect_app/src/files.rs)
- **[a]** Timeline sans virtualisation ; annulation d'un GIF qui attend la fin de la compression en cours (ancien et nouveau calcul peuvent coexister brièvement). — [animation plan L56](docs/superpowers/plans/2026-10-10-atelier-animation.md), [export-gif plan L141-144](docs/superpowers/plans/2026-10-10-export-gif.md)
- **[doc]** Déplacer une partie d'un intervalle de tag peut inclure des frames intermédiaires (en attendant l'éditeur de tags). — [animation plan L51](docs/superpowers/plans/2026-10-10-atelier-animation.md)
- **[doc]** Reports du lot 1a encore listés : `docs/format.md` manquant, `Grid::new` sans borne, noms réservés Windows acceptés comme noms de récupération, pas de `fsync` du dossier, messages d'erreur de version imparfaits, tests manquants de bornes. — [lot1a-suites L51-109](docs/superpowers/plans/2026-10-03-lot1a-suites.md)
- **[doc]** Reports du lot 1b non traités : verrou par lancement pour qu'une deuxième fenêtre ne voie jamais une sauvegarde vivante (atténué), sauvegarde la plus récente illisible qui bloque les plus anciennes, aucun avis quand le dossier de données est absent, `with_extension` qui garde « art.v2 » sans ajouter `.asciitect`. — [lot1b-suites L44-66](docs/superpowers/plans/2026-10-03-lot1b-suites.md)
- **[doc]** Résolus depuis (ne plus citer comme défauts) : remplissage sans effet qui ajoutait une couleur, comparaisons complètes de la police à chaque image, copies du redimensionnement, sauvegarde automatique sur le fil de l'interface, Échap pendant un glissement. — [lot1c-suites L3-6, L43-47](docs/superpowers/plans/2026-10-03-lot1c-suites.md), [atelier-socle L11-37](docs/superpowers/plans/2026-10-03-atelier-socle.md), [app.rs L350-352](crates/asciitect_app/src/app.rs)

**Décisions ouvertes ou à trancher**
- **[doc]** Zoom inférieur à 1 ou fractionnaire : « à trancher avec Mickaël ». — [lot1c-suites L39-40](docs/superpowers/plans/2026-10-03-lot1c-suites.md)
- **[doc]** Licence de `default.asciifont` à confirmer ; ordre des blocs du format à aligner entre spec et code ; documentation de `--frame` (indexé à 0). — [lot1a-suites L41-48](docs/superpowers/plans/2026-10-03-lot1a-suites.md)
- **[doc]** Tableau des concurrents « à revérifier avant publication ». — [spec L261](docs/superpowers/specs/2026-10-02-asciitect-design.md)
- **[doc]** Acceptation visuelle manuelle de l'animation (trois poses, durées, calques, annuler, lecture avec pelure d'oignon, enregistrer/rouvrir, export GIF). — [animation plan L59](docs/superpowers/plans/2026-10-10-atelier-animation.md)

### Inferences
- L'état du dépôt est sain côté vérification (journal PASS au moment du dernier commit, 01:45 contre 01:46), mais la couverture visuelle réelle de l'application (rendu GPU, ergonomie) repose sur l'auteur.
- La documentation française très détaillée (specs, plans, ledgers) rend l'historique des décisions exceptionnellement traçable ; c'est un actif pour la comparaison de « maturité d'ingénierie ».

### Gaps
- Tests non relancés ; l'état d'arbre exact vérifié par le journal est supposé égal à `HEAD` (journal 01:45, commit 01:46) **[c]**.
- Aucune CI, aucun rapport de couverture **[a]** (aucune configuration de CI trouvée dans `git ls-files`).

---

## 9. Différenciation annoncée, public visé, non-objectifs

### Takeaway
Asciitect se vend comme « un éditeur d'art ASCII pour le grand public, très inspiré d'Aseprite » : timeline à la Aseprite + édition de glyphes en direct + couleur libre + export GIF, dans une interface accessible, avec la police comme objet de création. Non-objectifs explicites : formats de la scène, vidéo, HTML, conversion d'image, scripts, mode tuilé, opacité/fusion de calques, réduction de couleurs du GIF, recherche/filtres dans la planche de glyphes.

### Cited Findings
- **[doc]** Intention : « on dessine des images et des animations en caractères, on choisit sa police, on la retouche glyphe par glyphe, et chaque retouche se voit aussitôt dans le dessin et l'animation ». — [spec L5-9](docs/superpowers/specs/2026-10-02-asciitect-design.md)
- **[doc]** Démarcation : retoucher une police en direct existe déjà (Icy Draw) ; aucun outil ne réunit les quatre éléments timeline à la Aseprite, édition de glyphes en direct, couleur libre et export GIF, dans une interface accessible. — [spec L11-16](docs/superpowers/specs/2026-10-02-asciitect-design.md)
- **[doc]** Critère de réussite de la première version publique : installer le logiciel (ou l'essayer dans le navigateur), dessiner un sprite animé sur plusieurs calques, retoucher un glyphe en voyant l'animation changer, exporter un GIF. — [spec L18-20](docs/superpowers/specs/2026-10-02-asciitect-design.md)
- **[doc]** Décisions : plateforme bureau + essai web depuis un seul code Rust ; interface egui ; gratuit, distribué sur le « site vitrine » ; interface en anglais seulement ; identité visuelle de la famille Sortypix ; distinct de SKETCH (outil sur mesure d'Alphactory). — [spec L11-12, L24-38](docs/superpowers/specs/2026-10-02-asciitect-design.md)
- **[doc]** Tableau de concurrents de l'auteur (relevé du 2026-10-02) : Icy Draw (éditeur de police bitmap en direct, calques, GIF ; manque une timeline dessinée), ASCII Motion (timeline, pelure d'oignon, calques ; manque polices personnalisées et GIF « non testé »), REXPaint (calques, couleur libre, polices personnalisées ; manque animation et autre système que Windows), Playscii (frames, pelure d'oignon, GIF ; manque maintenance et éditeur de glyphes). Statut de ce tableau : relevé de l'auteur, à revérifier. — [spec L259-268](docs/superpowers/specs/2026-10-02-asciitect-design.md)
- **[doc]** Refus explicites : mode « Focus », recherche et filtres All/Recent/Favorites dans la planche de glyphes, navigateur pour un dessin fixe, sélecteur d'ancrage et comparaison Before/After du redimensionnement ; réduction volontaire des couleurs du GIF (option A2) non retenue (décision du 2026-10-10 : A1, export exact seulement) ; aucun curseur de qualité ni sélecteur d'algorithme GIF. — [atelier-evolution L7-18](docs/superpowers/specs/2026-10-03-atelier-evolution.md), [spec L185-198](docs/superpowers/specs/2026-10-02-asciitect-design.md)
- **[doc]** Contraintes de principe : pas de réseau ni de télémétrie ; aucun message en cas de succès ; aucune dépendance de production sans accord ; compilation `wasm32` préservée. — [atelier-evolution L22-24](docs/superpowers/specs/2026-10-03-atelier-evolution.md), [spec L236-239](docs/superpowers/specs/2026-10-02-asciitect-design.md)
- **[a]** Les éléments de la promesse sont, un par un : timeline à la Aseprite (calques + frames + durées + onion + lecture : présent, sans tags manipulables), édition de glyphes en direct (présente), couleur libre (présente), export GIF (présent et exact). — voir sections 3, 4, 5, 6.

### Inferences
- Public réel visé : artistes pixel/ASCII « grand public » venant d'Aseprite plutôt que vétérans de la scène ANSI ; l'absence totale de formats de la scène (.ans, XBin, .xp) et de contraintes de palette 16 couleurs confirme ce positionnement.
- L'angle différenciant se vérifie dans le code, mais le tableau de concurrents est un relevé de l'auteur avec une mention « non testé » ; à contre-vérifier dans les autres notes.

### Gaps
- Aucun plan commercial, prix, ni positionnement marketing au-delà de « gratuit » et « site vitrine » **[c]**.
- Aucun profil d'utilisateur, test utilisateur ou retour externe dans le dépôt **[c]**.

---

## 10. Plateformes, distribution et licence

### Takeaway
Seul Windows est construit et vérifié aujourd'hui ; il n'y a ni installateur, ni site, ni version web exécutable, ni fichier de licence dans le dépôt. Le code contient quelques prévisions macOS/Linux jamais exercées. La publication est le lot 5, non commencé.

### Cited Findings
- **[a]** Workspace Rust : édition 2024, `rust-version = "1.98"`, `publish = false`, profil `release` avec LTO thin et `codegen-units = 1`. Dépendances de production : `eframe 0.36.2` (`default_fonts`, `glow` ; `x11` et `wayland` sous Linux), `rfd 0.17.2` (hors web), `png 0.18.1`, `gif =0.14.2`, `ttf-parser 0.25.1`, `ab_glyph_rasterizer 0.1.10` ; `winresource` en dépendance de compilation pour l'icône de l'exécutable. — [Cargo.toml](Cargo.toml), [app Cargo.toml](crates/asciitect_app/Cargo.toml), [io Cargo.toml](crates/asciitect_io/Cargo.toml), [build.rs](crates/asciitect_app/build.rs)
- **[a]** Chaîne de vérification propre à Windows (PowerShell 5.1, outils MSVC via `scripts/toolchain.ps1`, test de décodage GIF via System.Drawing). — [verify.ps1](verify.ps1), [toolchain.ps1](scripts/toolchain.ps1), [check-gif-decoder.ps1](scripts/check-gif-decoder.ps1)
- **[a]** Le code prévoit des dossiers de données pour macOS (`~/Library/Application Support/Asciitect`) et Linux (`$XDG_DATA_HOME/asciitect`) mais il n'existe aucune trace de compilation, test ni exécution sur ces systèmes (pas de CI). — [recovery.rs L22-36](crates/asciitect_app/src/recovery.rs)
- **[a]** Un exécutable de débogage existe localement (`target/debug/asciitect.exe`) ; en release la console est masquée (`windows_subsystem = "windows"`). Aucun artefact de release, installateur, script d'empaquetage, fichier de configuration de CI, site, ni `README` ou `LICENSE` dans les fichiers suivis. — `git ls-files`, [main.rs L2](crates/asciitect_app/src/main.rs)
- **[b]** Lot 5 « Publication » : version web, installateur, page du site, édition des raccourcis ; « Le logiciel se télécharge et s'essaie depuis le site ». — [spec L174, L168-174](docs/superpowers/specs/2026-10-02-asciitect-design.md)
- **[a]** Version web aujourd'hui : seules les quatre bibliothèques se compilent en `wasm32` (vérification dans `verify.ps1`) ; l'application n'a pas de point d'entrée web et les fichiers sont désactivés. — [verify.ps1 L20](verify.ps1), [main.rs L34-35](crates/asciitect_app/src/main.rs), [app.rs L520-546](crates/asciitect_app/src/app.rs)
- **[doc]** Modèle : gratuit, distribué sur le site vitrine ; version web : ouverture et enregistrement par téléchargement de fichier, pas d'accès aux polices installées. — [spec L30, L254-256](docs/superpowers/specs/2026-10-02-asciitect-design.md)
- **[c]** Licence d'Asciitect lui-même : aucun fichier de licence, aucune mention dans le dépôt ni dans `Cargo.toml` (`publish = false`) ; on ne sait pas si le code sera ouvert ou fermé. Les licences des composants tiers sont documentées (Font8x8 domaine public, Resurrect 64 usage libre, Abel OFL pour les tests, `ttf-parser` MIT ou Apache-2.0, `ab_glyph_rasterizer` Apache-2.0). — [CREDITS.md](crates/asciitect_io/assets/CREDITS.md)
- **[a]** Dépôt Git local sans remote configuré ; aucune étiquette de version ; branches `lot1c-ergonomie` (63 commits) et `main` (arrêtée à la fin du lot 1b). — `git remote -v`, `git tag`, `git branch -a`

### Inferences
- Le produit n'est pas distribuable en l'état : pour un utilisateur externe, il faut compiler depuis les sources avec une chaîne Rust 1.98 et MSVC.
- L'intention multiplateforme (macOS/Linux, web) est affichée dans la spec mais la preuve reste à produire (lot 5).

### Gaps
- Nom commercial, identité de marque, domaine, hébergement du site : inconnus **[c]**.
- Version publiée ? Aucun indice : le dépôt n'a ni remote ni tag **[a]**.

---

## 11. Chronologie réelle des livraisons (git) et état par lot

### Takeaway
En neuf jours calendaires (en fait quatre jours d'activité : 2026-10-02, 10-03, 10-09, 10-10), 63 commits ont livré les lots 1 (socle et dessin), 1c (ergonomie), l'« Atelier » (optimisations et gestes), 2 (police, « Typographe »), 3 (calques et animation, sans éditeur de tags) et 4 en partie (GIF exact). Le lot 5 (publication) n'a pas commencé.

### Cited Findings
- **[a]** Répartition des commits : 16 le 2026-10-02, 42 le 2026-10-03, 1 le 2026-10-09, 4 le 2026-10-10. — `git log --format=%ad`
- **[a]** Jalons : spec `6f6e8a6` et plan 1a (2026-10-02) ; socle sans interface (`core`, `render`, `io`, `cli`) le 2026-10-02 ; application (lot 1b) `62f37ea`…`4526a14` le 2026-10-03 ; ergonomie (lot 1c : Resurrect 64, redimensionnement, sélecteur maison, icône, disposition) `8d8c52f`…`cb1da38` le 2026-10-03 ; « Atelier » `e9a75dc` (2026-10-03 23:31) ; Typographe `17d0066` (2026-10-09 23:52) ; spec et plan GIF `406410b`, `88f1933` (2026-10-10 00:14 et 00:37) ; GIF `cab2f8b` (00:52) ; animation `a5ef52f` (01:46). — `git log`
- **[a]** Tableau de l'état par lot de la spec (§10) :

| Lot (spec) | Contenu prévu | État constaté dans le code |
|---|---|---|
| 1 Socle et dessin | cinq crates, modèle, format, rendu, outils, palette, planche en lecture, PNG, récupération | Livré (2026-10-03) |
| 1c Ergonomie (intercalé) | disposition, couleurs, palette Resurrect 64, taille du dessin, icône | Livré (2026-10-03) |
| Atelier (hors lots) | aperçu fidèle, grille/transparence, sélection flottante, texte externe, poignées, optimisations | Livré (2026-10-03), préférences persistantes et démarrage guidé repoussés |
| 2 Police | import TTF, bibliothèque intégrée, planche extensible, éditeur de glyphes, `.asciifont` | Livré (2026-10-09) |
| 3 Calques et animation | calques, frames, timeline, pelure d'oignon, tags, lecture | Livré sauf éditeur de tags (2026-10-10) |
| 4 Exports | GIF exact avec aperçu et poids, planche de sprites, texte brut | GIF livré (2026-10-10) ; planche de sprites et texte brut non faits |
| 5 Publication | version web, installateur, page du site, édition des raccourcis | Non commencé |

— sources : [spec L164-183](docs/superpowers/specs/2026-10-02-asciitect-design.md) ; état constaté dans les sections 1 à 10 de ces notes.

### Inferences
- Les quatre jours d'activité et la présence de plans, ledgers et revues indépendantes suggèrent un développement très assisté par agents, avec une cadence de livraison de lot par jour en fin de période ; à nuancer : tout est sur une branche non fusionnée dans `main`.

### Gaps
- Les dates sont celles des commits ; elles peuvent refléter la date système de la machine plutôt qu'un calendrier réel (la présente session date aussi du 2026-10-10) **[c]**.

---

## 12. Matrice de synthèse pour la comparaison (présent / absent / prévu)

### Takeaway
Cette matrice ramène l'inventaire à une liste de contrôle comparable aux éditeurs concurrents ; chaque ligne renvoie aux sections ci-dessus. « Prévu » ne vaut que s'il existe un écrit explicite ; « absent » signifie vérifié absent du code.

### Cited Findings

| Fonctionnalité | Statut | Source principale |
|---|---|---|
| Cellule : glyphe + couleur de trait + fond | [a] présent | [grid.rs L6-29](crates/asciitect_core/src/grid.rs) |
| Attributs de texte (gras, clignotement, souligné) | [a] absent, non planifié | [grid.rs L13-18](crates/asciitect_core/src/grid.rs) |
| Couleur libre 24 bits par référence de palette | [a] présent | [color.rs](crates/asciitect_core/src/color.rs) |
| Palette bornée (16 / 256) ou mode indexé strict | [a] absent | [color.rs L36-41](crates/asciitect_core/src/color.rs) |
| Palette par défaut Resurrect 64 | [a] présent | [color.rs L62-99](crates/asciitect_core/src/color.rs) |
| Import/export de palette | [a] absent | recherche dans `crates/` |
| Suppression/réorganisation d'entrées de palette | [b] écarté du lot 1c | [ergonomie L198-199](docs/superpowers/specs/2026-10-03-ergonomie-design.md) |
| Recoloration partagée d'une entrée | [a] présent | [session/colors.rs L144-190](crates/asciitect_core/src/session/colors.rs) |
| Jeu ASCII 95 glyphes intégré | [a] présent | [builtin.rs L70-77](crates/asciitect_io/src/builtin.rs) |
| Blocs/ombrage/boîtes CP437 fournis | [a] absent (à dessiner ou importer) | [builtin.rs](crates/asciitect_io/src/builtin.rs) |
| Éditeur de glyphes en direct | [a] présent | [glyph_editor.rs](crates/asciitect_app/src/glyph_editor.rs) |
| Import TTF/OTF vectoriel | [a] présent | [import_font.rs](crates/asciitect_io/src/import_font.rs) |
| Import de polices bitmap (BDF, PSF, PNG) | [a] absent | recherche dans `crates/` |
| Format de police propre `.asciifont` + bibliothèque utilisateur | [a] présent | [fonts.rs L195-286](crates/asciitect_app/src/fonts.rs) |
| Suppression de glyphe, outils de transformation de glyphe | [a] absent | [session/fonts.rs](crates/asciitect_core/src/session/fonts.rs) |
| Crayon, gomme, ligne, rectangle contour, remplissage, pipette, texte | [a] présent | [session.rs L20-30](crates/asciitect_core/src/session.rs) |
| Ellipse, rectangle plein, taille de pinceau, symétrie | [a] absent | recherche dans `crates/` |
| Peinture glyphe seul / couleur seule (masques) | [a] absent | [session.rs L40-47, L489-515](crates/asciitect_core/src/session.rs) |
| Rampes d'ombrage/densité, tampons | [a] absent | recherche dans `crates/` |
| Sélection rectangulaire, déplacement, copier/coller flottant | [a] présent | [selection.rs](crates/asciitect_core/src/session/selection.rs) |
| Retournement/rotation de sélection, lasso | [a] absent | [selection.rs](crates/asciitect_core/src/session/selection.rs) |
| Annuler/rétablir illimité | [a] présent (rétablir = Ctrl+Y seul) | [history.rs](crates/asciitect_core/src/history.rs), [shortcuts.rs L134-135](crates/asciitect_app/src/shortcuts.rs) |
| Calques : créer, renommer, réordonner, masquer, verrouiller, supprimer | [a] présent | [animation.rs L153-209](crates/asciitect_app/src/animation.rs) |
| Opacité et modes de fusion des calques | [b] hors première version | [spec L54-57](docs/superpowers/specs/2026-10-02-asciitect-design.md) |
| Frames : ajouter, dupliquer, supprimer, réordonner, durée en ms | [a] présent | [animation.rs L54-152](crates/asciitect_app/src/animation.rs) |
| Timeline avec vignettes ou glisser-déposer | [a] absent | [animation.rs L210-272](crates/asciitect_app/src/animation.rs) |
| Pelure d'oignon (±1 frame, colorée, non exportée) | [a] présent | [onion.rs](crates/asciitect_app/src/animation/onion.rs) |
| Lecture dans l'application + boucle + aperçu 1:1 | [a] présent | [playback.rs](crates/asciitect_app/src/animation/playback.rs), [preview.rs](crates/asciitect_app/src/animation/preview.rs) |
| Tags d'animation (modèle et fichier) | [a] présents ; interface [b] incrément ultérieur | [project.rs L31-39](crates/asciitect_io/src/project.rs), [atelier-evolution L71-73](docs/superpowers/specs/2026-10-03-atelier-evolution.md) |
| Format natif texte lisible | [a] présent | [project.rs](crates/asciitect_io/src/project.rs) |
| Export PNG (frame courante, échelle 1-64) | [a] présent | [export.rs](crates/asciitect_io/src/export.rs) |
| Export GIF exact, aperçu animé, poids exact | [a] présent | [gif_export.rs](crates/asciitect_io/src/gif_export.rs) |
| Export GIF avec réduction de couleurs | [b] refusé (A2) | [spec L187-190](docs/superpowers/specs/2026-10-02-asciitect-design.md) |
| Planche de sprites, texte brut | [b] lot 4 prévu, non fait | [spec L51-52, L246-247](docs/superpowers/specs/2026-10-02-asciitect-design.md) |
| `.ans`, XBin, `.xp`, HTML, SVG, vidéo | [b] hors première version | [spec L54-57](docs/superpowers/specs/2026-10-02-asciitect-design.md) |
| Conversion d'image en ASCII | [b] hors première version | [spec L54-57](docs/superpowers/specs/2026-10-02-asciitect-design.md) |
| Copie de la sélection en texte brut (presse-papiers système) | [a] présent | [selection.rs L352-373](crates/asciitect_core/src/session/selection.rs) |
| CLI (`check`, `render` PNG) | [a] présent | [cli main.rs](crates/asciitect_cli/src/main.rs) |
| Zoom fractionnaire ou inférieur à ×1 | [a] absent, « à trancher » | [view.rs L40, L65](crates/asciitect_app/src/view.rs) |
| Sauvegarde de récupération automatique | [a] présent (10 s) | [recovery.rs L19](crates/asciitect_app/src/recovery.rs) |
| Préférences persistantes, fichiers récents, glisser-déposer | [a] absent ; [b] persistance repoussée | [atelier-evolution L43-45](docs/superpowers/specs/2026-10-03-atelier-evolution.md) |
| Raccourcis personnalisables | [b] lot 5 | [spec L174](docs/superpowers/specs/2026-10-02-asciitect-design.md) |
| Interface multilingue / thème clair | [a] absent (anglais, sombre seulement) | [spec L33, L128-132](docs/superpowers/specs/2026-10-02-asciitect-design.md) |
| Version web | [b] lot 5 ; compile en `wasm32`, pas de point d'entrée | [main.rs L34-35](crates/asciitect_app/src/main.rs) |
| Installateur, site, licence publique | [b] lot 5 / [c] licence inconnue | [spec L174](docs/superpowers/specs/2026-10-02-asciitect-design.md) |

### Inferences
- Les différences structurantes à comparer en priorité : (1) police bitmap éditable en direct + import TTF ; (2) GIF exact avec aperçu et poids ; (3) absence de tout format de la scène ; (4) outils de dessin limités à huit ; (5) pas de contrainte de palette ni d'attributs de texte.

### Gaps
- Cette matrice ne couvre pas les performances ressenties, l'ergonomie réelle ni la stabilité en usage prolongé, qui exigeraient de lancer l'application **[c]**.
