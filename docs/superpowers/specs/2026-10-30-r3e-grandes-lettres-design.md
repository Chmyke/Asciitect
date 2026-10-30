# R3e : grandes lettres (FIGlet et police du document)

Date : 2026-10-30. Feuille de route : `docs/superpowers/plans/2026-10-22-feuille-de-route-reprises.md`
(lot R3). Cadre : `docs/superpowers/specs/2026-10-23-r3-outils-design.md` (décision 1 : grandes
lettres en variante de Texte). Source : point 12 de
`research_notes/Audit concurrentiel éditeurs ASCII/ascii_motion.md`. Licences :
`research_notes/Polices FIGlet/licences.md` (recherche du 2026-10-30).

## Intention

Taper un mot et le poser en lettres géantes faites de caractères. Deux sources : les polices
FIGlet, que tout amateur d'ASCII connaît, limitées à celles qu'on a le droit de redistribuer ; et
**la police du document agrandie**, chaque pixel d'un glyphe devenant une case, ce qui est à nous :
une police retouchée change les grandes lettres.

## Décisions de Mickaël (2026-10-30, questions à choix, A1 chaque fois)

1. **FIGlet et la police du document agrandie**, les deux.
2. **Une vingtaine de polices FIGlet, triées par licence** : seulement celles dont la licence est
   claire.
3. **Le texte géant devient une sélection flottante à placer**, comme un collage.

## Polices livrées (d'après la recherche des licences)

- Les quinze de la distribution officielle figlet 2.2.5, sous BSD-3-Clause (fichiers pris dans
  `github.com/cmatsuoka/figlet`, dossier `fonts/`, **pas** dans les copies de figlet.js) : standard,
  big, slant, small, smslant, block, lean, shadow, smshadow, script, smscript, mini, bubble,
  digital, banner.
- Les trois TOIlet sous WTFPL écrite dans leur en-tête : future, pagga, smblock (format `.tlf`,
  UTF-8, rangés **décompressés** dans le dépôt).
- Exclues : doom, epic, speed, larry3d, graffiti, starwars, ogre, rectangles, isometric1, colossal,
  dos rebel (permission absente ou partielle), ANSI Shadow, 3D-ASCII, Calvin S, bloody (auteur ou
  origine inconnus). Elles restent hors du dépôt.
- Les en-têtes des fichiers restent **intacts** (commentaires compris). `CREDITS.md` des polices
  (`crates/asciitect_io/assets/`) nomme chaque police, sa source et sa licence ; la notice BSD de
  figlet et le texte WTFPL y sont recopiés. Un test refuse une police livrée sans sa ligne de
  crédits.

## Ce qui se voit

- Le bouton Texte porte le triangle des variantes : **Text** (case par case, comme aujourd'hui),
  **Big letters** (FIGlet), **Big pixels** (police du document agrandie). Une touche libre prend
  Big letters (`J` proposé) ; `T` reste Text.
- Avec une variante de grandes lettres, un clic sur le dessin ouvre un **panneau collé à droite**
  (comme le panneau des polices, il n'assombrit rien) avec :
  - un champ de texte (plusieurs lignes permises) ;
  - Big letters : la liste des polices FIGlet, chacune nommée et montrée par un court exemple ;
    Big pixels : le caractère des pixels allumés (défaut `█` si la police l'a, sinon `#`).
- **Aperçu en direct** : dès qu'on tape ou qu'on choisit une police, le texte géant flotte sur le
  dessin au point cliqué, tel qu'il sera posé (règle de l'aperçu en direct). **Place** (ou Entrée
  hors du champ) le change en sélection flottante qu'on déplace puis qu'on pose comme un collage ;
  Échap ou **Cancel** ferment sans rien changer.
- Les couleurs sont celles du pinceau ; les cases vides du texte géant laissent le dessin
  transparent, comme un collage de texte.

## Règles

### FIGlet

- Lecteur des fichiers `flf2a` et `tlf2a` (spec `figfont.txt`) : en-tête (hardblank, hauteur,
  ligne de base, longueur maximale, ancienne et nouvelle disposition, lignes de commentaire, sens
  d'écriture), caractères 32 à 126, les sept caractères allemands, caractères à code. Un fichier
  mal formé est refusé avec un message, jamais une panique (test sur des fichiers tronqués).
- Disposition **horizontale** complète : pleine largeur, ajustement, fusion contrôlée par les six
  règles, fusion universelle, selon l'en-tête ; sens droite à gauche respecté. La fusion
  **verticale** n'est pas faite : les lignes du texte s'empilent.
- Le hardblank devient une espace. Un caractère tapé absent de la police FIGlet est sauté.
- Les caractères produits passent par le chemin du collage de texte (`paste_system_text`) : un
  caractère que la police du document n'a pas suit la règle du collage (même message en barre
  d'état).
- Rendu de référence : pour chaque police livrée, « Hello » et « Asciitect » comparés à un fichier
  attendu produit **une fois** par `figlet` 2.2.5 ou `toilet` et rangé dans les tests ; si l'outil
  n'est pas installé, le constructeur écrit les attendus à la main pour standard, slant et une
  police à fusion universelle, et le note dans l'État.

### Police du document agrandie

- Chaque glyphe du texte (dans la police du document, `drawing_font`) donne un bloc de cases : un
  pixel allumé devient le caractère choisi, un pixel éteint une case vide. Les proportions sont
  corrigées pour que la lettre ait à l'écran l'allure du glyphe : sur des cases plus hautes que
  larges, deux lignes de pixels font une ligne de cases (allumée si l'un des deux l'est), et ainsi
  de suite (rapport arrondi, au moins 1) ; le pas carré du document compte.
- Un caractère tapé absent de la police du document est sauté. Les lettres sont collées (pas
  d'espace entre deux blocs), comme dans la police.

### Commun

- Taille bornée : le texte géant est coupé à 1024 colonnes et 1024 lignes (la taille maximale d'un
  dessin), avec le message de coupe du collage.
- Le choix de police FIGlet, la variante et le caractère des pixels se retiennent dans les
  préférences ; rien dans le fichier.
- Les polices FIGlet sont dans le programme (bureau et web) ; taille du wasm et marge notées dans
  l'État.
- Texte : clés et anglais dans `asciitect_text` ; noms des polices en donnée (`text-ok`) ; aucun
  tiret long.

## Hors du lot

Importer ses propres fichiers `.flf` (à proposer plus tard) ; fusion verticale ; texte géant
modifiable après la pose (décision 3) ; polices FIGlet douteuses.

## Vérification sans moi

- Cœur ou `asciitect_io` (tests d'abord) : lecteur (en-tête, commentaires, caractères à code,
  fichiers tronqués) ; chaque règle de fusion sur un petit cas écrit à la main ; rendus de référence
  des polices livrées ; sens droite à gauche ; caractère absent sauté ; plusieurs lignes ;
  agrandissement de la police par défaut (8×8) et d'une police 8×16 (proportions) et en pas carré ;
  coupe à 1024 ; collage flottant obtenu, une étape d'annulation à la pose.
- Crédits : chaque police livrée a sa ligne, en-têtes intacts (empreinte du fichier comparée à la
  source notée).
- UI (kittest) : variantes de Texte et touche ; panneau, champ, liste, aperçu en direct sur le
  dessin, Place, Échap ; rien ne bouge (`steady.rs`) ; panneau entier à 880x560 ; préférences.
- Banc Edge : une grande lettre posée, cases lues.
- `verify.ps1` : PASS, taille du wasm et marge notées.

## Laissé au constructeur

Noms, crate du lecteur (`asciitect_io` pour la lecture des fichiers, le rendu dans un module pur),
icônes, dessin de la liste, ordre des polices (les plus connues d'abord : standard, big, slant,
small, block, banner…).

## Décisions prises seul (à revoir si besoin)

- Dix-huit polices (quinze BSD et trois WTFPL) plutôt que vingt : les autres sont douteuses.
- Panneau collé à droite avec aperçu en direct, sur le modèle du panneau des polices.
- Proportions corrigées pour la police agrandie ; pas de fusion verticale ; touche `J`.
