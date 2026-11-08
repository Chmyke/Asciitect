# Tout au clavier : raccourcis, éditeur, fenêtre, dessin sans souris

Spec du chantier 15 (`CLAUDE.md`), lot 5d élargi. Cadrée le 2026-11-08 avec Mickaël.
Planche : `docs/maquettes/raccourcis/` (`sheet.png`, `editor.png`, source `board.html`).

## 1. Intention

Un objectif d'Asciitect : **concevoir une image entièrement au clavier, sans la souris**. Il faut
des raccourcis partout, et pouvoir très facilement choisir un glyphe, une couleur ou changer de
fond. Chaque raccourci se change, se remet par défaut un par un ou tous ensemble, et on voit tout
de suite quand une touche sert déjà ailleurs, et à quoi. La fenêtre des raccourcis montre tout
d'un coup, sur plusieurs colonnes, à la manière de Piskel, avec l'icône de chaque outil.

Réussite : sur la plus petite fenêtre (880 × 560), quelqu'un ouvre un dessin, choisit un outil,
un glyphe, une couleur de glyphe et de fond, trace un rectangle et une ligne, passe à l'image
suivante, enregistre, sans jamais toucher la souris ; et retrouve ses touches modifiées au
lancement suivant, sur le bureau comme en ligne.

Anti-buts : un raccourci qui se déclenche pendant qu'on tape du texte ; une touche qui ne marche
pas sur AZERTY ; un écran de réglage qui bouge sous la souris ; une touche qu'on croit libre et
qui fait deux choses.

## 2. Décisions de Mickaël (2026-11-08, questions à choix)

- **Glyphe au clavier : C, puis le caractère tapé** (A1). Écartés : un mode glyphe à bascule,
  Alt + caractère (AltGr vaut Ctrl+Alt sous Windows, donc `# @ { } [ ] | ~` impossibles sur
  AZERTY, et le navigateur prend Alt+D, Alt+F, Alt+flèches), les raccourcis sous Alt.
- **Deux touches par action** (A1) : colonnes « Key » et « Other key ».
- **Touche déjà prise : prévenir et proposer** (A1) : « G is used by Fill », boutons « Use it
  here » et « Cancel » ; l'autre action reste sans touche et se retrouve par le filtre « No key ».
- **Schéma de touches de la planche validé** tel quel (« Oui, cadre le lot »).
- **Un seul lot** (A2, contre ma recommandation de trois morceaux) : table, sauvegarde, éditeur,
  fenêtre, curseur de case et nouvelles actions arrivent ensemble.

## 3. Ce qui existe (audit du 2026-11-08)

- `crates/asciitect_app/src/shortcuts.rs` : `enum Action` (43 actions), `Action::ALL` (l'ordre est
  l'index), `Binding { key, command, shift }` (une touche, pas d'Alt), `default_binding()`, table
  vivante `BINDINGS` (thread-local), `rebind()` qui refuse une touche prise, `reset_bindings()`,
  `Keyboard { browser, mac }` (touches gardées par le navigateur, « Cmd » sur Mac),
  `belongs_to_page()` (touches que la page prend au navigateur, `web_keys.rs`). `[`, `]`, `+`
  tapés marchent par le caractère (AltGr, AZERTY) tant que leur action garde sa touche par défaut.
- Aiguillage : `app/keyboard.rs` (`App::keyboard`), `App::perform` dans `app.rs`. Rien ne part
  quand une fenêtre modale est ouverte ou qu'un champ de texte a le focus ; un bouton qui a le
  focus garde Entrée, Espace et les flèches ; l'outil Texte prend les caractères tapés.
- **Aucun écran ne change une touche, et rien n'est enregistré** (`preferences.rs` n'a pas de
  ligne de raccourci). La fenêtre F1 (`dialogs.rs`, `fn help`) est une liste à deux colonnes avec
  recherche (décision R1, §5 de `2026-10-22-r1-barre-et-panneaux-design.md`), puis gestes de la
  souris, timeline, crédits et version.
- Icônes dessinées par le code (`icons.rs`, `enum Icon`, `Icon::ALL`).
- Au clavier, on ne dessine pas : pas de curseur de case ; les flèches ne déplacent qu'une
  sélection (outil Sélection) ou le curseur du texte. Glyphe, couleurs, fond : souris seulement.

## 4. La table des raccourcis

### 4.1 Modèle

- Chaque action a **un identifiant texte stable** (par ex. `pencil`, `redo`, `glyph-color-3`),
  indépendant de l'ordre de la table : c'est lui qu'on enregistre.
- Chaque action a **deux emplacements** : « Key » et « Other key », chacun vide ou tenant une
  touche. Une touche ne peut tenir que dans un seul emplacement de toute la table.
- Chaque action appartient à **un groupe** (section de la fenêtre et de l'éditeur) et peut porter
  une icône (`Icon`) : Tools, Glyph and color, Draw with keys, Selection, Animation, File and
  edit, View. Ordre des groupes et des actions : celui de la planche.
- **Comment une touche se reconnaît**, pour qu'elle marche sur QWERTY comme sur AZERTY :
  - lettres, touches nommées (Entrée, Échap, flèches, Début, Fin, Page préc./suiv., Suppr, F1 à
    F12, Espace) : par la touche, avec Ctrl (Cmd sur Mac) et Maj ;
  - **chiffres : par la position de la touche** (rangée du haut, `physical_key` d'egui) et aussi
    par le pavé numérique, de sorte que sur AZERTY « 1 » marche sans Maj, et Maj+1 aussi ;
  - **signes** (`[ ] < > , . # ? = - +`) : par le **caractère tapé**, quelle que soit la
    combinaison qui le produit (AltGr compris). Ce qui existe pour `[ ] +` devient la règle
    générale et ne dépend plus de « tant que la touche est celle par défaut ».
  - avec Ctrl, un signe se reconnaît par la touche (egui n'envoie pas de caractère tapé quand Ctrl
    est tenu) : Ctrl+, est une touche, pas un caractère ;
  - Alt n'entre dans aucun raccourci (AltGr = Ctrl+Alt sous Windows, et le navigateur prend Alt).
- **Une pression ne déclenche qu'une action**, dans cet ordre : d'abord les touches (lettres,
  touches nommées, toute combinaison avec Ctrl), puis les positions de la rangée des chiffres,
  enfin le caractère tapé. Ce qu'une règle a pris ne passe pas à la suivante (le caractère de
  cette pression est ignoré). Exemples : sur QWERTY, Maj+3 donne le fond 3 et jamais `#` ; sur
  AZERTY, la touche 6 donne la couleur 6 et jamais `-`.
- **La capture de l'éditeur** enregistre selon la même règle : une lettre, une touche nommée ou
  une combinaison avec Ctrl comme touche ; une touche de la rangée des chiffres comme position
  (avec ou sans Maj) ; sinon le caractère tapé. Le doublon se juge sur ce qui est enregistré.
- Le constructeur choisit la représentation (par ex. une énumération touche / caractère /
  position) ; le comportement ci-dessus est ce qui compte.

### 4.2 Où les raccourcis ne partent pas

Inchangé : une fenêtre modale ouverte, un champ de texte qui a le focus, l'outil Texte qui tape
(il garde Entrée, Retour arrière, flèches, Début, Fin, Échap), un bouton qui a le focus (il garde
Entrée, Espace, flèches). La bulle « C » (§6) prend les caractères tant qu'elle est ouverte.

### 4.3 Enregistrement

- Dans le fichier de préférences existant (bureau et navigateur), **une ligne par action
  modifiée** seulement : identifiant, puis ses deux emplacements. Une action absente garde sa
  valeur par défaut, si bien qu'une touche par défaut changée dans une version future arrive
  chez tout le monde sauf chez qui l'a modifiée.
- Une ligne illisible, un identifiant inconnu ou une touche qui ferait doublon à la lecture :
  ignorés (l'action garde son défaut), sans message, comme les autres réglages.
- L'écriture passe par le mécanisme d'attente existant des préférences (`Keeper` en ligne).

### 4.4 Plateformes

- **Navigateur** : les touches que le navigateur ne donne jamais à la page (la liste de
  `Keyboard { browser }`, comme Ctrl+N, Ctrl+W, Ctrl+T, Ctrl+Maj+N, Ctrl+Maj+T) ne peuvent pas
  être choisies : l'éditeur le dit (« The browser keeps this key. ») et garde l'ancienne touche.
  `belongs_to_page` suit la table vivante, donc les touches choisies par l'utilisateur.
- Liste des touches gardées par le navigateur, à poser dans `Keyboard { browser }` : Ctrl+N,
  Ctrl+T, Ctrl+W, Ctrl+Tab, Ctrl+Maj+N, Ctrl+Maj+T, Ctrl+Maj+W, Ctrl+Maj+Tab, et F11 ; Ctrl+Maj+S
  (déjà noté par la spec du lot 5 b).
- New et Save as n'existent pas en ligne (règle existante) : ni dans l'éditeur, ni dans la
  fenêtre, ni dans les nombres des filtres. Les nombres du bureau et du navigateur peuvent donc
  différer.
- **Mac** : « Cmd » partout où le bureau Windows dit « Ctrl » (règle existante).

## 5. Le schéma de touches par défaut

Nouveau en gras. Tout est modifiable dans l'éditeur, sauf ce qui est marqué « fixe ».

**Tools** (une lettre, comme aujourd'hui) : B Pencil, E Eraser, U Rectangle, K Box,
O Ellipse, G Fill, D Gradient, I Color picker, M Rectangle selection, Q Lasso, W Magic wand,
T Text, J Big letters, (aucune) Big pixels, P Reference tool, V Move layer, **Ctrl+I pipette d'écran** (la
ligne Line a disparu avec l'outil, sur `main`).
**Variantes** : chaque groupe a une action de tête (M Sélection, U Rectangle, T Texte). Quand un
outil du groupe est actif, la touche de tête passe à la variante suivante, en boucle (Sélection
→ Lasso → Baguette ; Rectangle → Ellipse → Boîte ; Texte → Grandes lettres → Grands pixels). Les autres
touches (Q, W, K, J) choisissent toujours leur outil directement ; la touche de tête, quand un
autre groupe est actif, choisit l'outil de tête.

**Glyph and color** :
- **C : choisir un glyphe en le tapant** (§6) ; **Maj+K : fenêtre des glyphes** (déjà là à la
  souris), qui devient entièrement navigable au clavier (flèches, Entrée choisit, Échap ferme).
- **Maj+C et Maj+B : envoyer la couleur de la pipette d'écran au glyphe ou au fond** (actions
  `color-to-glyph` et `color-to-background`, venues de `main`).
- **1 à 9 : couleur 1 à 9 de la palette pour le glyphe ; Maj+1 à 9 : pour le fond** (18 actions,
  chacune modifiable ; la fenêtre les montre sur deux lignes « 1…9 » et « Shift+1…9 »).
- **Maj+0 : pas de fond** (fond transparent).
- **`<` et `>` : couleur précédente et suivante de la palette** pour le glyphe (sans boucler).
- X : échanger (aujourd'hui les deux couleurs ; « jeux gauche et droit » une fois le chantier 13
  livré, qui renomme l'action).
- **F2, F3, F4 : allumer ou éteindre ce que l'outil écrit** (glyphe, couleur, fond : les
  « Writes » de `tool_options.rs`), avec la règle existante de ces cases.
- `[` et `]` : pinceau plus petit, plus grand (inchangé).
- Avant le chantier 13, ces actions visent le pinceau ; après, le **jeu gauche** (spec
  `2026-11-08-deux-jeux-de-pinceau-design.md` §3.2 : ce qui n'est pas un geste de souris utilise
  le jeu gauche).

**Draw with keys** (§7) : **flèches : déplacer le curseur de case** (4 actions) ; **Maj+flèche :
8 cases d'un coup** (fixe : suit les touches des 4 actions) ; **Entrée : appuyer, relâcher** ;
**Maj+Entrée : pareil avec le clic droit** (fixe : suit Entrée) ; Échap annule (existant).

**Selection** : Ctrl+A, Échap, Suppr, Ctrl+X, Ctrl+C, Ctrl+V, Maj+H, Maj+V, Maj+R, Maj+L
(inchangés).

**Animation** : **`,` et `.` : image précédente, suivante** (s'arrêtent aux bouts) ; **Début et
Fin : première, dernière image** ; **Maj+Espace : lecture, pause** ; **N : nouvelle image** (comme
le bouton de la timeline) ; **Maj+N : nouveau calque** ; **Maj+O : pelure d'oignon** ;
**Page préc., Page suiv. : calque au-dessus, en dessous**. La touche **A** (mode dessin ou
animation) est livrée par le chantier 12a : l'action ToggleTimeline (groupe Animation, id
`toggle-timeline`) garde sa touche par défaut A, comme sur `main`.

**File and edit** : Ctrl+N, Ctrl+O, Ctrl+S, Ctrl+Maj+S, Ctrl+E, Ctrl+Z, Ctrl+Y et **Ctrl+Maj+Z**
(deuxième touche de Refaire). Couper, copier, coller sont dans Selection seulement.

**View** : `=` et `-` zoom (**deuxième touche : `+` et `-` du pavé numérique**, car sur AZERTY
`-` est sur la touche 6, prise par la couleur 6), F ajuster, **Maj+G grille** (et non `#` comme
sur la planche : sur QWERTY, `#` est Maj+3, pris par le fond 3), H référence, **F1 ouvre le menu
d'aide** (action Help, chantier 14, livré), **`?` ouvre la fenêtre des raccourcis** (action
Shortcuts, l'entrée « Keyboard shortcuts » du menu, qui reprend l'ancienne action Help de cette
branche : une seule action), **Ctrl+, réglages**. Les entrées « What's new », « Website » et
« About » du menu sont des actions sans touche par défaut ; tant qu'elles n'ont pas de touche,
la fenêtre des raccourcis ne les liste pas (le menu est leur place), et elles y entrent dès
qu'on leur en donne une. Le menu est entièrement navigable au clavier (règle des menus) : F1
l'ouvre, les flèches s'y déplacent, Entrée choisit, Échap ou F1 de nouveau le ferme.

**Customize shortcuts** : nouvelle action, sans touche par défaut, qui ouvre l'éditeur.

**Mouse** (fixe, montré seulement) : Espace + glisser déplace la vue, la molette zoome, et les
gestes déjà listés aujourd'hui (canevas, calque, timeline).

## 6. Choisir un glyphe en le tapant (C)

- C ouvre une **bulle** collée au-dessus du bloc du pinceau (colonne des couleurs), qui dit
  « Type a glyph » et montre la planche des glyphes de la police du document avec une case
  surlignée (celle du glyphe actuel).
- Un caractère tapé (AltGr, touches mortes et accents compris) qui a un glyphe dans la police :
  ce glyphe devient celui du pinceau (jeu gauche après le chantier 13), la bulle se ferme.
- Un caractère sans glyphe : la bulle reste ouverte et dit « No glyph for “é” in this font. »
- Flèches : déplacent la case surlignée dans la planche (pour un glyphe sans caractère) ;
  Entrée la choisit et ferme. Échap ferme sans rien changer.
- La bulle est une liste qui s'ouvre : elle suit la règle des menus (ouvrir, parcourir, choisir,
  fermer au seul clavier, test dédié), et sa touche C est une action de la table.
- Elle ne déplace rien autour d'elle (règle « rien ne bouge ») et rend la main où elle était.

## 7. Dessiner au clavier

- **Curseur de case** : un contour de case (bleu, comme l'aperçu au survol) qui apparaît dès
  qu'on presse une flèche alors que le canevas a la main. Il part de la case sous la souris si
  elle est sur le dessin, sinon du centre de la partie visible. Il disparaît quand la souris bouge
  sur le dessin, et repart de la case de la souris à la flèche suivante.
- La vue suit le curseur : s'il sort de la partie visible, elle défile juste ce qu'il faut.
- L'aperçu habituel (pointe du pinceau, aperçu de forme, symétrie) se montre au curseur.
- **Entrée = presser le bouton gauche de la souris sur la case du curseur ; Entrée à nouveau =
  le relâcher.** Entre les deux, chaque déplacement du curseur est un déplacement de souris
  bouton pressé : le crayon trace, la ligne et les formes s'étirent, la sélection et le lasso
  s'étendent, le dégradé suit. Les outils qui agissent d'un coup (Remplissage, Pipette, Baguette)
  agissent dès la première Entrée et ne restent pas pressés.
- **Maj+Entrée** : la même chose avec le bouton droit (outil et jeu du clic droit).
- Échap pendant un geste : l'annule, comme pour un geste de souris aujourd'hui.
- Un vrai clic de souris pendant un geste au clavier relâche d'abord le geste au clavier.
- **Outil Texte** : le curseur de texte est le curseur de case. Sans curseur de texte, Entrée le
  pose sur la case du curseur (comme un clic) ; ensuite tout est inchangé (taper écrit, Entrée
  va à la ligne, Échap termine).
- **Outil Sélection avec une sélection** (règle d'aujourd'hui) : les flèches la déplacent d'une
  case, Maj+flèche de 8, Entrée pose un collage flottant ; sinon elles déplacent le curseur.
- **Les usages selon le contexte suivent la table** : ce qui déplace le curseur de case déplace
  aussi la sélection et le curseur de texte ; la touche « appuyer, relâcher » pose aussi un
  collage flottant. Seuls restent fixes : Entrée (à la ligne), Retour arrière, Début, Fin et
  Échap dans l'outil Texte, et Échap qui annule un geste.
- Les touches dérivées comptent comme prises : si « curseur à droite » est sur D, Maj+D est
  pris par « 8 cases à droite », et l'éditeur le dit comme pour un doublon.
- Un bouton qui a le focus garde ses flèches (inchangé).

## 8. L'éditeur des raccourcis

D'après `editor.png`. Fenêtre de taille fixe (`widgets::steady_modal`), qui tient à 880 × 560.

- **On l'ouvre** par « Customize… » dans la fenêtre des raccourcis, par un bouton du panneau
  Settings et par l'action « Customize shortcuts ».
- **En tête** : champ de recherche (focus à l'ouverture ; nom de l'action dans la langue courante
  ou texte de la touche, sans tenir compte de la casse ni des espaces, comme la recherche F1),
  puis les filtres « All », « Changed (n) », « No key (n) » ; les nombres gardent leur place.
- **Liste** qui défile, groupée par sections : icône, action, « Key », « Other key », ↺. Le ↺
  est toujours là, grisé tant que l'action a ses touches par défaut ; actif, il les lui rend.
  Une action modifiée porte un point ambre après son nom. Une action sans aucune touche montre
  « No key » en ambre dans « Key ».
- **Changer une touche** : clic sur un emplacement (ou Entrée quand il a le focus) → « Press a
  key… ». La combinaison suivante est prise ; une touche de modification seule attend la suite.
  Échap annule ; Retour arrière vide l'emplacement. Refusées avec un message, l'ancienne touche
  restant : Tab (navigation), une combinaison avec Alt (« Alt can't be used in shortcuts. »), une
  touche gardée par le navigateur (§4.4). Échap ne peut donc pas être donnée par capture ; ↺
  rend Échap à Désélectionner.
- **Touche déjà prise** : l'emplacement passe en rouge et une ligne s'ouvre dessous : « ⚠ G is
  used by Fill. » avec « Use it here » (la touche passe ici, Fill perd cet emplacement) et
  « Cancel » (rien ne change). Rien ne change tant qu'on n'a pas choisi.
- **Pied** : « Click a key to change it. Esc cancels, Backspace removes it. », « Reset all »
  (qui demande confirmation sur place : « Reset every shortcut? » Reset / Cancel) et « Done ».
- Chaque changement prend effet tout de suite et s'enregistre (§4.3) ; « Done » et Échap ferment.
- Tout l'éditeur se pilote au clavier (Tab entre les zones, flèches dans la liste, Entrée).

## 9. La fenêtre des raccourcis

D'après `sheet.png`. Elle s'ouvre par `?` ou par l'entrée « Keyboard shortcuts » du menu d'aide
(F1).

- Titre « Shortcuts », phrase « Every key can be changed. », boutons « Customize… » et
  « Mouse » (la page des gestes de la souris et de la timeline), ✕. Pas de bouton « Credits » :
  les crédits et la version sont dans « About » du menu d'aide.
- **Quatre colonnes**, tout visible d'un coup sans défiler à 880 × 560, en anglais comme en
  français : sections et ordre de la planche. Chaque ligne : icône de l'action (si elle en a
  une), touche(s) dans des cases de clavier, nom. Elle montre les touches **actuelles** de
  l'utilisateur ; une action sans touche y figure avec un tiret seul.
- La ligne « Same key again: next variant » sous les outils.
- **Recherche** (décision R1 gardée) : un champ dans la ligne de titre ; ce qui ne correspond
  pas s'estompe, rien ne bouge ni ne disparaît.
- Aucun texte coupé, aucun défilement. La fenêtre a une taille fixe : si une langue dépasse, on
  prend d'abord un mot plus court, puis on réunit deux actions sœurs sur une ligne (comme
  `,` `.` ou Début, Fin sur la planche), puis on réduit la police de la fenêtre, jamais sous
  11 points.

## 10. Contraintes

- Tous les textes passent par des clés `asciitect_text`, en anglais et en français, sans tiret
  long ; les noms de touches affichés (« Ctrl », « Shift », « Space », « PgUp »…) aussi, avec
  leur version française si l'usage le veut (« Maj », « Espace », « Page préc. »).
- Règle « rien ne bouge » : survol, capture, ligne de conflit, filtres, recherche (tests
  `steady.rs`).
- Règle des menus pour la bulle C et la fenêtre des glyphes.
- Aucune dépendance nouvelle. Format des préférences : lignes ajoutées seulement, un ancien
  fichier se lit comme avant.
- `colors.rs` et `glyphs.rs` sont aussi touchés par le chantier 13 : se remettre à jour sur `main`
  avant d'y toucher, et ne pas mélanger les deux lots.

## 11. Vérification sans moi

Rattachée à `verify.ps1` :
- Unitaires (table) : deux emplacements, conflit et « Use it here », vider, ↺ d'une action et
  « Reset all », lecture et écriture des préférences (aller-retour, ligne illisible, identifiant
  inconnu, doublon à la lecture), touches refusées en ligne, reconnaissance par caractère et par
  position (AZERTY simulé : « & » tapé avec la position 1 donne la couleur 1).
- Interface (kittest) : capture, conflit, filtres et leurs nombres, ↺, Reset all ; la fenêtre
  tient sans défiler ni couper à 880 × 560 en anglais et en français ; `steady.rs` pour l'éditeur,
  la fenêtre et la bulle ; bulle C au seul clavier (ouvrir, taper, flèches, Entrée, Échap) ;
  fenêtre des glyphes au seul clavier.
- **Scénario « sans souris »** : un test qui, au seul clavier, choisit Rectangle, un glyphe par C,
  une couleur de glyphe et de fond par les chiffres, trace un rectangle, passe à l'image
  suivante, et vérifie les cases du document.
- Chaque nouvelle action a un test qui la déclenche par sa touche par défaut.
- Banc Edge : un scénario qui change une touche dans l'éditeur, recharge la page et vérifie
  qu'elle est gardée et qu'elle agit.
- Journal : entrée de version dans `changelog.json` (anglais, français), nouveau numéro.

## 12. Mes choix, à revoir à la lecture

| Choix | Pourquoi | Pour l'annuler |
|---|---|---|
| Chiffres par position, signes par caractère, lettres par touche | seul moyen que 1 à 9 marche sans Maj sur AZERTY et que `# < >` marchent partout | une règle unique par touche |
| Alt jamais dans un raccourci | AltGr = Ctrl+Alt, navigateur | autoriser Alt sur le bureau seulement |
| Seules les actions modifiées s'enregistrent | un défaut amélioré plus tard arrive chez tout le monde | enregistrer toute la table |
| Bulle C au-dessus du bloc du pinceau | le glyphe choisi se voit aussitôt dans le bloc | bulle au curseur de case |
| `,` `.` et `< >` s'arrêtent aux bouts | pas de saut surprise de la dernière image à la première | boucler |
| Touche de tête du groupe actif = variante suivante | répond à la question R3b sans touche de plus | une touche dédiée |
| Une pression = une action : touche, puis position des chiffres, puis caractère | sinon Maj+3 ferait fond 3 et `#` à la fois | une autre priorité |
| Grille sur Maj+G au lieu de `#` ; zoom arrière aussi au pavé numérique | conséquences de la ligne précédente sur QWERTY et AZERTY | garder `#` et renoncer à Maj+3 pour le fond 3 |
| Fenêtre des glyphes sur Maj+K, grille sur Maj+G, pipette d'écran Ctrl+I, couleur vers glyphe/fond Maj+C/Maj+B | suivent la décision A1 de Mickaël sur `main` (commit dd9482c) ; Maj+T reste la transparence | d'autres lettres |
| Les touches de contexte (sélection, texte, collage) suivent la table | changer une touche la change partout | garder flèches et Entrée fixes dans ces contextes |
| Curseur de case qui part de la souris et s'efface quand elle bouge | passage souris ↔ clavier sans saut | curseur toujours visible |
| Outils d'un coup (Remplissage, Pipette, Baguette) agissent à la première Entrée | une Entrée de moins | presser puis relâcher pour tous |
| Recherche gardée dans la fenêtre, en estompant | décision R1, rien ne bouge | retirer la recherche |
| Échap ne se capture pas | elle annule la capture | une capture en deux temps |

## 13. Laissé au constructeur

Représentation interne des touches et des identifiants ; dessin exact des cases de clavier ;
façon dont la vue suit le curseur ; découpage du code (par ex. `shortcuts.rs` en module avec
`table`, `binding`, `store`) ; texte exact des messages dans les limites ci-dessus.

## 14. Hors lot

Les entrées à venir du menu d'aide (Reddit, bugs, tutoriels) ; les
jeux gauche et droit (chantier 13) ; touches à deux temps (« chords ») ; Alt ; profils de
raccourcis (« comme Aseprite », « comme Photoshop »).
