# Refonte du panneau des polices (« Fonts… »)

Date : 2026-10-24. Lot décidé le 2026-10-23 (feuille de route des reprises,
`docs/superpowers/plans/2026-10-22-feuille-de-route-reprises.md`) : l'interface d'import et de
choix des polices est confuse et doit être entièrement revue, avant R3c. Maquette :
`docs/maquettes/polices/maquette-polices.png` (page `index.html` à côté, fonds = vrais rendus du
programme), montrée à Mickaël.

## Constat

Parcours fait à l'écran le 2026-10-23 (`main` 67f4ff6, PC Windows, Consolas importée), puis
mesuré par un test d'interface à 880x560 le 2026-10-24.

- Le panneau s'ouvre sur le bord gauche, 478 pt de large, toute la hauteur. Il cache les outils,
  les couleurs et les deux tiers du dessin : à 880x560, le dessin va de x 225 à 592 et le panneau
  s'arrête à x 478, il en reste **114 x 98 pt** visibles pour juger la police.
- Sans défiler, on ne voit que les 11 polices fournies. « Your fonts » est coupé, **« Open font… »
  est sous « Apply font »** (y 546 pour une fenêtre de 560), « Save document font » à y 614, le nom
  de la police montrée, son échantillon et ses caractères manquants encore plus bas.
- « Document font » (la police du dessin) est rangée sous le titre « Built-in library ».
- Une police importée (.ttf, .otf) n'a pas de nom affiché (la ligne choisie n'est plus
  surlignée). Ses réglages (case, taille, seuil d'encre) demandent « Update preview » après chaque
  changement ; pendant ce temps la partie « Save document font » disparaît.
- Pour garder une police importée : Apply font, **rouvrir** le panneau, taper un nom, « Add to
  library ». Ses réglages sont alors perdus.
- « Your fonts » : des noms sans aperçu ni taille ; impossible de renommer ou de supprimer.
- « Rename font », cité par Mickaël, n'existe pas : c'est le champ « Name » au-dessus de « Add to
  library ».
- L'import lui-même fonctionne (vérifié par `asciitect-cli` sur Bahnschrift, Segoe UI Variable,
  Consolas, Lucida Console ; rapport de santé, partie 9.5 point 4).

## Décisions de Mickaël (2026-10-24, questions à choix, A1 chaque fois)

1. **Placement** : le panneau s'ouvre **à droite**, à la place de la colonne Typographer /
   Animation, jusqu'à la barre d'état. Les outils, les couleurs et tout le dessin restent visibles.
2. **Import** : une police importée entre **d'office** dans « Yours », nommée d'après le fichier ;
   plus de deuxième passage pour l'enregistrer. Renommer et supprimer au clic droit.
3. **Réglages d'import en direct** : le dessin se met à jour seul une demi-seconde après le
   dernier changement ; plus de bouton « Update preview ». Réglables tant que le panneau est
   ouvert.

Règles déjà établies qui s'appliquent : aperçu en direct sur le vrai dessin avec Apply / Cancel,
une seule étape d'annulation, rien d'enregistré dans le dessin tant que ce n'est pas validé
(2026-10-17) ; rien ne bouge au survol ou quand une partie change (« rien ne bouge ») ; pas de
tiret long ; tout texte visible par clé, dans chaque langue.

## Ce qui se voit

### Le panneau

- « Fonts… » (onglet Typographer) ouvre le panneau **à la place de la colonne de droite**
  (Typographer / Animation) : même bord gauche que cette colonne, jusqu'au bord droit de la
  fenêtre, du dessous de la barre du haut jusqu'au-dessus de la barre d'état. La timeline et les
  calques gardent leur place à gauche du panneau ; ce qui était sous le panneau à droite (le bout
  de la timeline) est caché tant qu'il est ouvert.
- Le dessin entier est montré à gauche du panneau, ajusté une fois à l'ouverture (et à chaque
  changement de taille de case), comme aujourd'hui à droite du panneau. Les outils et les couleurs
  restent visibles ; comme aujourd'hui, le panneau garde le clavier et le pointeur : on ne dessine
  pas pendant un essai de police.
- Pas d'assombrissement. Un clic hors du panneau ne le ferme pas ; Échap = Cancel.

De haut en bas :

1. **Titre** « Fonts ».
2. **La liste**, qui prend toute la hauteur restante et défile seule. Trois parties, chacune avec
   un petit titre gris :
   - « This drawing » : une ligne, « Document font », la police actuelle du dessin, pour revenir au
     départ.
   - « Built-in » : les 11 polices fournies.
   - « Yours » : les polices gardées sur cet ordinateur, triées par nom. Vide : « None yet. Import a
     font to keep it here. » (une ligne grise).
   Chaque ligne : le nom **écrit avec la police elle-même**, à gauche ; à droite, en petit gris, la
   case et le nombre de glyphes (« 8×16 · 2 511 »). La ligne montrée sur le dessin a un cadre bleu.
3. **Les réglages d'import**, seulement quand la ligne montrée est une police convertie depuis un
   .ttf ou un .otf pendant cette ouverture du panneau : « From Consolas.ttf », puis Cell (largeur ×
   hauteur, px), Size (px), Ink (curseur 1 à 255). Leur place est réservée en permanence (vide sinon)
   : rien ne bouge quand ils paraissent.
4. **Ce qui manque** : « Every character of the drawing is in this font. » ou « This font lacks N
   characters of the drawing (M cells). », et la case « Replace them with the closest characters »
   (grisée quand rien ne manque). Comme aujourd'hui, les caractères manquants sont en pointillés sur
   le dessin.
5. **Une zone de message** de deux lignes (erreurs), toujours réservée.
6. **Les boutons**, toujours visibles en bas : « Import… » à gauche ; « Apply » et « Cancel » à
   droite.

À 880x560, tout tient sans défiler sauf la liste elle-même (au moins 5 lignes de police visibles entières ; règle revue le 2026-10-24 pendant le code, le chiffre 7 était une estimation).

### Choisir

- Un clic sur une ligne la montre sur le dessin (aperçu en direct, comme aujourd'hui). ↑ et ↓
  passent à la ligne suivante ou précédente, à travers les trois parties, et font défiler la liste
  jusqu'à elle.
- Apply garde la police montrée (une seule étape d'annulation) et ferme le panneau. Cancel ou Échap
  rendent au dessin sa police et ferment. Apply est grisé pendant une lecture ou une conversion.

### Importer

- « Import… » ouvre le choix d'un fichier .ttf, .otf ou .asciifont (fenêtre du système sur le
  bureau, choix du navigateur en ligne).
- Pendant la lecture ou la conversion, la ligne de la police à venir paraît en tête de « Yours »
  avec le nom du fichier, un sablier tournant et « Converting… » à la place de sa taille ; Apply est
  grisé.
- Une fois prête, la police est **enregistrée d'office** dans « Yours » sous le nom du fichier sans
  son extension (« Consolas ») ; si ce nom est pris, « Consolas 2 », « Consolas 3 »… (règle
  actuelle des versions, qui n'écrase jamais). Sa ligne est montrée sur le dessin.
- Une police .ttf ou .otf est convertie avec les réglages par défaut (case 8 × 16, taille 14,
  seuil 128) ; ses réglages paraissent sous la liste.
- Un fichier illisible ou qui n'est pas une police : message dans la zone de message, rien n'est
  enregistré, la ligne provisoire disparaît.

### Régler une police importée (en direct)

- Changer Cell, Size ou Ink relance la conversion **une demi-seconde après le dernier changement**
  (glisser une valeur ne lance rien tant qu'on bouge). Pendant la conversion, la ligne montre le
  sablier ; le dessin garde l'aperçu précédent.
- Le résultat remplace la police enregistrée sous le même nom (même fichier) et l'aperçu sur le
  dessin ; si la case change de taille, le dessin est ré-ajusté.
- Les réglages ne sont réglables que pendant cette ouverture du panneau : une fois le panneau
  fermé, la police gardée est un .asciifont (le .ttf n'est pas conservé).

### Ranger ses polices (clic droit)

- Clic droit sur une ligne de « Yours » : menu « Rename » (F2), « Export .asciifont… »,
  « Delete ». Double-clic sur le nom ou F2 sur la ligne montrée = Rename.
- **Rename** : le nom devient un champ dans la ligne, même place, même hauteur ; Entrée valide,
  Échap ou un clic ailleurs annule. Un nom refusé (caractères, nom pris) garde le champ ouvert et
  dit pourquoi dans la zone de message. Le fichier est renommé.
- **Delete** : demande « Delete the font Consolas from your fonts? Drawings that use it keep their
  copy. » avec « Delete » et « Cancel ». Si elle était montrée sur le dessin, la ligne
  « Document font » est montrée à sa place.
- Clic droit sur « Document font » : « Keep in my fonts » (l'enregistre dans « Yours » sous « My
  font », « My font 2 »…, et ouvre aussitôt Rename sur sa ligne) et « Export .asciifont… ». C'est
  le chemin pour garder une police dont on a retouché les glyphes.
- Pas de menu sur les polices fournies.

### Version en ligne

- Pas de dossier sur l'ordinateur : « Yours » liste les polices importées pendant que la page est
  ouverte, sans les garder. Leur menu : « Export .asciifont… » et « Remove from list ». Le menu de
  « Document font » : « Export .asciifont… ».

### Ce qui disparaît

« Built-in library », « Your fonts » (remplacé par « Yours »), « Open font… » (remplacé par
« Import… »), « Save document font », le champ « Name », « Add to library », « Update preview » et
son conseil, la ligne « .asciifont, .ttf, .otf » à côté du bouton, l'échantillon « ABC… » sous la
liste (chaque nom est écrit avec sa police, et le dessin est l'aperçu), le nom en gras de la
police montrée (c'est la ligne au cadre bleu).

## Technique (pour le plan)

État relevé le 2026-10-24 :

- La colonne de droite est `egui::Panel::right("glyphs")`, **280 pt fixes à toute taille**
  (`layout.rs`, `GLYPHS_WIDTH`), au-dessus de la timeline ; le bouton « Fonts… » y appelle
  `panels.fonts.open(editor)`.
- Le panneau actuel est un `egui::Modal` ancré en haut à gauche, 478 pt (`PANEL_RIGHT` dans
  `fonts.rs`, aussi lu par `workshop/layout.rs`), qui pose `editor.overlay_right` ; l'ajustement
  du dessin (`canvas.rs`, `view::uncovered`) sait déjà tenir compte d'un recouvrement par la droite
  (`editor.overlay_left`, utilisé par l'atelier).
- L'essai de police est dans la session (`begin_font_trial`, `try_font`, `finish_font_trial`,
  `cancel_font_trial`, `lacking_glyphs`, `set_replace_lacking`) : **inchangé**.
- La bibliothèque : `save_library_font` (validation du nom, versions « nom 2 », écriture atomique),
  `refresh_library`. Rien pour renommer, supprimer ou importer dans la bibliothèque.
- Les textes : clés `FontsText` (`asciitect_text/src/keys/fonts.rs`), anglais seul pour l'instant
  (`en/fonts.rs`, `match` exhaustif). Le modèle clic droit + double-clic pour renommer existe pour
  les calques (`animation/grid.rs` : `layer_name`, `open_rename`, `commit_rename`, `name_field`,
  `layer_menu`) : à suivre. F2 n'est lié à rien.

Lignes directrices :

1. **Placement** : le panneau couvre exactement le rectangle `x ∈ [bord gauche de la colonne de
   droite, bord droit]`, `y ∈ [bas de la barre du haut, haut de la barre d'état]`. La couche
   doit connaître ces deux bords (la mise en page les garde quelque part, pas de constantes
   recopiées). Il pose `editor.overlay_left` (plus `overlay_right`) à l'ouverture et à chaque image,
   et le remet à `None` à la fermeture. Le contenu de la colonne (glyphes, éditeur) n'est pas
   dessiné tant que le panneau est ouvert (rien n'est cliquable dessous).
2. **Découpage** : sortir de `fonts.rs` (2 179 lignes) au moins (a) la bibliothèque sur disque
   (lister avec la taille de case et le nombre de glyphes, enregistrer, renommer, supprimer,
   importer, avec ses tests sur dossier temporaire, sans egui) et (b) la conversion avec attente
   d'une demi-seconde (horloge passée en argument, testable sans attendre). Le panneau garde
   l'affichage et l'orchestration.
3. **Liste** : une seule suite de lignes (dessin, fournies, les tiennes) que parcourent le clic,
   ↑ ↓ et le défilement ; chaque ligne écrite avec sa police (les fournies ont déjà leur
   `GlyphSheet` de nom ; les tiennes sont lues à l'ouverture du panneau, bornées par la limite de
   taille actuelle des .asciifont, une illisible s'affiche dans la police de l'interface, grisée, avec
   l'erreur en infobulle). Un nom trop long pour la ligne est coupé net à la largeur, avec « … », et
   le nom entier en infobulle.
4. **Hauteurs réservées** (règle « rien ne bouge ») : réglages d'import, ce qui manque, message,
   boutons ont chacun une place fixe ; la liste prend le reste. Un champ de renommage a la hauteur de
   la ligne.
5. **Import** : `Import…` passe par les demandes existantes (`Request::Open`, fenêtre du système /
   navigateur). Une fois la police prête (lecture ou conversion finie), elle est enregistrée dans la
   bibliothèque (desktop avec dossier) ; en ligne, ou sans dossier, elle est gardée en mémoire pour la
   durée de la page ou du panneau. La conversion en cours est abandonnée si le panneau se ferme ou si
   une autre ligne est choisie (comme aujourd'hui), et rien n'est alors écrit.
6. **Export** : `Request::Export` exporte la police **de la ligne visée par le menu** (pas
   seulement celle du dessin) ; le nom proposé est celui de la police (« Document font » propose le
   nom du dessin, comme aujourd'hui).
7. **Suppression** : efface le fichier .asciifont de la bibliothèque après la confirmation (c'est
   ce que l'utilisateur demande ; les dessins gardent leur copie de la police).

## Tests

Chaque comportement ci-dessus a son test ; la commande qui fait autorité reste `verify.ps1`.

- **Bibliothèque** (unitaires, dossier temporaire) : importer ajoute « Consolas » puis
  « Consolas 2 » ; renommer refuse un nom invalide ou pris et ne touche à rien ; supprimer enlève le
  fichier et lui seul ; la liste donne nom, case, nombre de glyphes, triée ; un fichier illisible est
  listé comme tel.
- **Attente** : trois changements à 0,2 s d'intervalle lancent une seule conversion, 0,5 s après le
  dernier ; une conversion finie remplace le fichier sous le même nom.
- **Panneau** (kittest) : à 880x560 et 1280x800, le panneau est exactement sur la colonne de droite,
  de la barre du haut à la barre d'état ; le dessin entier est visible à sa gauche ; Import…, Apply
  et Cancel sont entiers et visibles sans défiler ; au moins 5 lignes de police visibles entières à 880x560.
- **Parcours** : importer un .ttf (Abel, déjà dans les tests) le range dans « Yours », surligné,
  montré sur le dessin ; changer Size reconvertit après l'attente, sans bouton ; Apply garde la
  police en une étape d'annulation ; Cancel rend la police d'origine et laisse la police rangée.
- **Rangement** : clic droit puis Rename, double-clic, F2 ; Entrée garde, Échap annule ; Delete
  demande confirmation ; « Keep in my fonts » sur « Document font » crée « My font » et ouvre le
  renommage ; Export depuis une ligne de « Yours » écrit cette police.
- **Rien ne bouge** (`steady.rs`, `styled_window`) : ouvrir le panneau, choisir une ligne, lancer et
  finir une conversion, faire paraître les réglages, ouvrir un renommage ne déplacent ni les boutons
  du panneau, ni le dessin.
- **Version en ligne** (`web_fonts.rs`, banc Edge `packaging/web-bench`) : Import… demande au
  navigateur, la police paraît dans « Yours » pour la page ; Export télécharge ; le banc Edge
  (position du bouton Fonts…, ordre de tabulation du panneau) est mis à jour et passe.
- Les anciens tests qui citent les textes disparus sont réécrits sur le nouveau parcours, pas
  supprimés : chacun garde ce qu'il protégeait (essai annulé, conversion abandonnée à la fermeture,
  lecture par tranches, limite de taille, export qui n'écrase jamais le projet ouvert).

## Hors de ce lot

- Garder le .ttf d'origine pour re-régler plus tard (écarté, question 3, A2).
- La traduction (règle du 2026-10-16) : les nouvelles clés sont en anglais comme toutes les autres
  aujourd'hui ; elles seront traduites avec le lot des langues.
- L'éditeur de glyphes et la planche de glyphes de l'onglet Typographer : inchangés.

## Choix faits par moi (à revoir si besoin)

- **Pas d'échantillon « ABC… »** : chaque nom est écrit avec sa police et le dessin sert d'aperçu.
  Raison : la place, à 880x560. Pour annuler : réserver une ligne d'échantillon sous la liste
  (une ou deux lignes de police en moins visibles).
- **Un .asciifont importé entre aussi dans « Yours »**, comme un .ttf, par cohérence.
- **Suppression avec confirmation**, fichier effacé (pas de corbeille : il faudrait une
  dépendance de plus).
- **« Keep in my fonts »** sur la ligne « Document font » : c'est le seul chemin pour garder une
  police dont on a retouché les glyphes (ce que faisait « Add to library »).
- **Pas de menu sur les polices fournies.**
- **En ligne** : « Yours » dure le temps de la page, menu « Export » et « Remove from list ».
- **Nom trop long** : coupé avec « … », nom entier en infobulle.
- **Nom de fichier hors des règles** (`JetBrainsMono[wght].ttf`, `font.v2.ttf`…) : le nom est
  nettoyé avant l'enregistrement : chaque caractère hors lettres, chiffres, espace, `-`, `_` devient
  une espace, les espaces répétées se fondent, le tout est rogné et coupé à 100 octets ; vide, il
  devient « My font » ; un nom réservé par Windows reçoit « font » à la suite. Le renommage, lui,
  garde la validation stricte d'aujourd'hui (le champ dit pourquoi un nom est refusé).
- **Une seule police réglable à la fois** : seule la dernière importée pendant l'ouverture garde
  son .ttf en mémoire et ses réglages. Quitter sa ligne abandonne l'attente ou la conversion en
  cours ; en y revenant, les réglages affichés sont ceux du fichier enregistré (le dernier résultat
  fini). Une nouvelle importation remplace la précédente comme police réglable.
- **Apply grisé aussi pendant la demi-seconde d'attente**, pour ne jamais garder un résultat qui
  ne correspond plus aux réglages affichés.
