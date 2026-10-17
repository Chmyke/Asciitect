# Polices fournies — une dizaine de vraies polices dans « Fonts… »

Date : 2026-10-17. Demande de Mickaël, une capture de la version en ligne à l'appui : « sur le
site comme sur l'application, il faut qu'on ait un choix de fontes. Quand on clique sur Fonts,
on a le choix entre plusieurs fontes, en plus de pouvoir apporter les siennes. » Décisions par
questions à choix dans la même session. Maquette de disposition montrée en image (rendu
approximatif, noms provisoires).

Sources : `crates/asciitect_app/src/fonts.rs` (le panneau), `crates/asciitect_io/src/builtin.rs`
(la liste actuelle), `crates/asciitect_io/assets/CREDITS.md`, la recherche des licences
`research_notes/Polices fournies/candidats.md`.

---

## 1. Intention

Le panneau « Fonts… » a déjà une « Built-in library », sur le bureau comme en ligne, mais elle ne
contient qu'**une seule police**, font8x8, en deux hauteurs : « Font8x8 8×8 » et « Font8x8 Tall
8×16 », qui est la même police étirée. Ouvrir un `.asciifont` et importer un TTF / OTF marchent
déjà partout.

Le but est de **choisir le caractère d'un dessin sans aller chercher une police sur Internet** :
une dizaine de polices pixel nettes, de styles et de tailles de case différents, prêtes à
l'emploi, avec les cadres et les blocs dont l'art ASCII a besoin. La police est ce qui distingue
Asciitect (planche de glyphes, retouche en direct) : une bibliothèque vide la fait mal paraître
dès le premier clic.

**Réussi si** : on ouvre « Fonts… », on voit d'un coup d'œil une dizaine de polices toutes
différentes, chacune écrite avec elle-même ; on clique, l'aperçu montre lettres, chiffres,
cadres, blocs et accents ; « Apply font » change le dessin comme aujourd'hui.

**Raté si**, même en marchant : une police dont la licence ne permet pas de la vendre dans le
logiciel ; une police qui n'a pas les cadres ou les blocs sans que la liste le laisse deviner ;
le panneau qui rame à l'ouverture, surtout en ligne ; la version en ligne nettement plus lourde
à télécharger.

---

## 2. Décisions de Mickaël (2026-10-17, questions à choix, toutes sur ma recommandation)

| Sujet | Décision |
|---|---|
| Genre | Polices **pixel** à licence libre, modernes, et polices des **vieux PC IBM** (VGA, EGA…) |
| Écarté | Amiga, Commodore 64, Atari : polices de constructeurs, licences incertaines. Polices vectorielles (TTF modernes) dans la liste : l'import TTF existe déjà |
| Nombre | **Une dizaine**, choisies et vérifiées une à une. Pas de navigateur de centaines de polices |
| Disposition | **Liste** : une ligne par police, son nom écrit avec la police elle-même, la taille de case à droite ; le grand aperçu reste dessous |
| « Font8x8 Tall 8×16 » | **Retirée** : de vraies polices 8×16 la remplacent |
| Police d'un nouveau dessin | **Font8x8 8×8, inchangée** |
| Bureau et en ligne | **La même liste** des deux côtés (sa demande) |
| Cadres et blocs manquants | **Montrés dans l'aperçu** : la ligne d'aperçu contient aussi des caractères hors du jeu du PC, et un caractère absent apparaît en case pointillée grisée. Aucune mention de plus dans la liste |
| Marque « IBM » | **Retirée des noms** : « VGA 8×16 », « EGA 8×14 », « CGA 8×8 » ; l'origine (polices des PC IBM, reprises par VileR) est dite dans les crédits |

Inchangé, déjà décidé avant : le bouton « Open font… » (`.asciifont`, `.ttf`, `.otf` ; sur
`main` depuis `4cd7df0`, il remplace « Open .asciifont… » et « Import TTF / OTF… ») des deux côtés ; la
liste « Your fonts » (polices gardées sur l'ordinateur) sur le bureau seulement, pas en ligne
(décision du 2026-10-11, à ne pas rouvrir).

---

## 3. Comportement

**Le panneau.** La rangée de boutons texte « Built-in library » devient une liste verticale,
dans un cadre, une ligne par police :
- à gauche, le **nom de la police dessiné avec ses propres glyphes** (pas avec la police de
  l'interface) ;
- à droite, en gris, « W × H · N glyphs » ;
- la ligne choisie est surlignée, comme la sélection actuelle.

Cliquer une ligne fait exactement ce que fait aujourd'hui un bouton de la bibliothèque :
l'aperçu passe à cette police, le message et toute conversion ou lecture en cours sont
abandonnés. Le reste du panneau ne change pas : boutons d'ouverture et d'import, réglages de
conversion, « Save document font » (bureau), « Export .asciifont… » (en ligne), « Apply font »,
« Cancel ».

**L'aperçu.** Aux trois lignes actuelles (majuscules, minuscules, chiffres et signes) s'ajoute
une quatrième : cadres simples, doubles, arrondis et épais, blocs, trames et quarts de case,
quelques accents, par exemple `┌─┬─┐ ╔═╗ ╭━╮ ░▒▓█ ▀▄▌▐ ▖▗▘▝ éàçü`. **Un caractère absent de la
police apparaît en case pointillée grisée** (décision de Mickaël), sur les quatre lignes :
aujourd'hui il laisse une case vide, qu'on ne distingue pas d'une espace. Avec une police du
PC, `╭━╮` et `▖▗▘▝` apparaissent ainsi en pointillé : on voit ce qui manque avant d'appliquer.

**Appliquer.** « Apply font » ne change pas : les caractères présents dans les deux polices
changent dans tout le dessin, les glyphes sans équivalent sont gardés et ajustés à la nouvelle
taille de case.

**Les documents existants.** La police est enregistrée dans le fichier : un dessin fait avec
« Font8x8 Tall 8×16 » ou toute autre police garde la sienne. Retirer une entrée de la liste ne
casse rien. Le format `.asciitect` et le format `.asciifont` ne changent pas.

**Nouveau dessin.** Toujours Font8x8 8×8 (`default_font()`), comme aujourd'hui.

---

## 4. Les polices

Liste proposée par la recherche (`research_notes/Polices fournies/candidats.md`, partie 1 ; le
détail, les adresses des licences et les polices en réserve y sont). Toutes les licences ont été
lues à la source. *Le choix des dix est le mien, à partir de ses deux décisions (genre, nombre) :
il peut le réviser.*

| # | Police (nom dans la liste) | Case | Licence | Cadres et blocs | Source à convertir |
|---|---|---|---|---|---|
| 1 | Font8x8 | 8×8 | Domaine public | complets | `default.asciifont`, inchangé |
| 2 | Unscii 8 (viznut) | 8×8 | Domaine public | complets + graphismes | `.hex` |
| 3 | CGA Thin 8×8 (VileR, d'après IBM) | 8×8 | CC BY-SA 4.0 | jeu du PC | jeu « Plus », `.otb` |
| 4 | Fixed 5×8 (X11) | 5×8 | Domaine public | jeu du PC | BDF |
| 5 | Cozette | 6×13 | MIT | complets + graphismes | BDF |
| 6 | EGA 8×14 (VileR, d'après IBM) | 8×14 | CC BY-SA 4.0 | jeu du PC | jeu « Plus » |
| 7 | Unscii 16 (viznut) | 8×16 | Domaine public | complets + graphismes | `.hex` (**pas** « unscii-16-full », qui est GPL) |
| 8 | VGA 8×16 (VileR, d'après IBM) | 8×16 | CC BY-SA 4.0 | jeu du PC | jeu « Plus » |
| 9 | VGA 9×16 (VileR, d'après IBM) | 9×16 | CC BY-SA 4.0 | jeu du PC | jeu « Plus » |
| 10 | Spleen 12×24 | 12×24 | BSD-2-Clause | complets | BDF |

Sept tailles de case, cinq allures : PC d'époque (quatre), terminal net, arrondie, graphique
riche, toute petite, grande.

*Mon choix, en écrivant le plan* : la CGA retenue est sa variante à trait fin (« CGA Thin »),
pas la CGA épaisse proposée par la recherche. Font8x8 reprend la police 8×8 du BIOS des PC IBM,
qui est la police épaisse de la CGA : les lettres des deux seraient presque identiques, contre
le critère « toutes différentes ». Un test le vérifie (partie 6). Pas de case carrée 16×16 : aucune police pixel sérieuse n'existe, et
le « pas carré » du lot 7 a répond à ce besoin.

**Trois niveaux de cadres et blocs.** « Complets » : tous les filets U+2500–U+257F et tous les
blocs U+2580–U+259F. « Jeu du PC » : les 40 filets et 8 blocs de la page de code 437
(`─│┌┐└┘├┤┬┴┼`, doubles et mixtes, `▀▄█▌▐░▒▓`) ; manquent les coins arrondis, traits gras,
pointillés, quarts et huitièmes de case. *Mon choix* : on garde ces polices telles qu'elles sont
dessinées, sans compléter les glyphes manquants (ce serait une adaptation, qui obligerait à
republier la police modifiée sous CC BY-SA, et ce ne serait plus la vraie police du PC). Ce qui
manque se voit dans l'aperçu (partie 3). Un glyphe sans équivalent est déjà gardé par « Apply
font » : rien ne se perd en changeant de police.

**Si une source ne correspond pas au tableau** (la couverture d'Unscii, de Spleen et le nombre
de glyphes de Fixed sont déduits, pas comptés). *Mes choix, pour que le constructeur n'ait pas à
s'arrêter* : le niveau de cadres et blocs d'une police est celui que donne son fichier réel, pas
celui du tableau ; une police un peu en dessous de « complets » (par exemple Cozette, que la
recherche dit « quasi complets ») prend un niveau « presque complets » dans les tests, sans autre
effet visible que les cases pointillées de l'aperçu. Si une licence ou une mention ne se
confirme pas sur le fichier téléchargé (la mention de domaine public de Fixed, par exemple), la
police est remplacée par une police de réserve de même rôle dont la licence est vérifiée
(partie 3 de la recherche : Spleen 5×8 pour la toute petite, Spleen 16×32 ou Leggie pour la
grande). Chaque écart est écrit dans la section « État » du plan et me sera signalé.

**Sous-ensembles.** *Mon choix* : pour Unscii et Cozette, on ne garde que les caractères Unicode
standard utiles au dessin (ASCII, latin, filets, blocs, formes géométriques, « legacy
computing » U+1FB00–U+1FBFF et ce qui leur est propre dans ces plages), **sans** leur zone d'usage
privé (motifs PETSCII et télétexte d'Unscii, icônes de Cozette) : ces caractères ne
s'afficheraient nulle part ailleurs dans un export texte. Estimation de la recherche : environ
8 000 glyphes en tout, environ 165 Ko compressés (contre 17 000 et 290 Ko pour les jeux entiers).
Les polices de VileR gardent tous leurs glyphes imprimables (754 : latin, grec, cyrillique ; les
787 points de code moins les 33 caractères de contrôle C0 et DEL, dont les glyphes sont des copies
au pixel près de glyphes gardés), y compris ceux qui seraient en zone d'usage privé : on ne les
retouche pas.

**Licences, ce qu'elles obligent.**
- CC BY-SA 4.0 (les quatre IBM) : changer de format n'est pas une adaptation ; il suffit de
  créditer VileR avec un lien vers le pack et la licence. On ne retouche aucun glyphe.
- MIT (Cozette) et BSD-2 (Spleen) : notice de copyright et texte de licence recopiés dans
  `THIRD-PARTY-NOTICES.txt`.
- Domaine public (Font8x8, Unscii, Fixed) : aucune obligation, crédit par courtoisie. Le
  générateur vérifie la mention `COPYRIGHT "Public domain font…"` du fichier BDF de Fixed
  réellement utilisé.
- *À trancher avant Steam, hors de ce lot* : la licence CC interdit toute protection technique
  qui empêcherait de copier la police. Si la version Steam utilise l'enveloppe DRM de Steam
  (facultative), il faudra aussi livrer ces polices en fichiers `.asciifont` lisibles.

---

## 5. Contraintes

**Licences.** Chaque police retenue a une licence lue à la source (fichier de licence ou page
officielle), qui permet de la redistribuer dans un programme vendu et de la convertir dans le
format d'Asciitect. Pour chacune : crédit dans `crates/asciitect_io/assets/CREDITS.md`, dans la
fenêtre des crédits de l'application (aujourd'hui une seule phrase, `DEFAULT_FONT_CREDIT`,
affichée par `dialogs.rs`) et dans `packaging/THIRD-PARTY-NOTICES.txt` (écrit par
`scripts/notices.ps1`), avec le texte de licence quand elle l'exige. Les restrictions de nom
(par exemple les « Reserved Font Names » de la licence OFL) sont respectées : si une conversion
compte comme une modification, la police change de nom dans la liste et le crédit dit d'où elle
vient.

**Conversion reproductible.** Les polices sont converties au moment du développement, pas à
l'exécution, en fichiers `.asciifont` embarqués dans le programme, comme `default.asciifont`
(généré par `examples/gen_default_font.rs`). Les fichiers sources et leur licence restent dans
le dépôt, et la conversion se relance par une commande. Les identifiants de glyphe sont les
points de code, comme pour la police intégrée. Les sources arrivent en trois formats (`.hex`,
BDF, et `.otb` ou TTF « Px » pour les polices de VileR) : leur lecture vit dans le générateur,
pas dans le programme, et n'ajoute aucune dépendance au programme livré. Les fichiers sources
sont téléchargés depuis les adresses officielles notées dans la recherche, une seule fois, avec
leur empreinte SHA-256 notée dans `CREDITS.md` comme pour Abel.

**Poids.** Tout est embarqué dans le programme, donc dans le téléchargement de la version en
ligne (aujourd'hui environ 6 Mo de wasm, 1,6 Mio compressé). *Mon choix, révisable* : la liste
entière ne doit pas ajouter plus d'environ 300 Ko compressés au téléchargement en ligne ; au-delà,
on garde un sous-ensemble utile des grandes polices (ASCII, latin-1, cadres, blocs, plus leurs
signes graphiques propres) plutôt que tous leurs glyphes.

**Rapidité.** Ouvrir le panneau ne doit pas ralentir. Aujourd'hui `FontPanel::open` relit toute la
bibliothèque à chaque ouverture (`builtin_fonts()`) : avec dix polices, la lecture se fait une
seule fois. Dessiner dix noms avec dix polices différentes ne doit pas reconstruire de texture à
chaque image (la `GlyphSheet` actuelle ne tient qu'une police à la fois).

**Textes.** Les noms de polices sont des noms propres et ne se traduisent pas. Les textes
ajoutés à l'interface sont rares (la ligne « W × H · N glyphs » reprend le format actuel) ; ils
entreront dans la table des langues avec le lot de traduction.

---

## 6. Vérification sans intervention humaine

Tout est rattaché à `verify.ps1` :
- **Bibliothèque** (`asciitect_io`) : chaque police se lit ; sa taille de case et son nombre de
  glyphes sont ceux annoncés ; elle contient l'ASCII imprimable ; celles annoncées « complets »
  contiennent U+2500–U+257F et U+2580–U+259F, celles annoncées « jeu du PC » les 48 caractères
  de la page 437 ; ni Unscii ni Cozette ne contiennent de caractère de la zone d'usage privé ;
  quelques glyphes de chaque police sont comparés pixel à
  pixel à leur dessin d'origine (la conversion est exacte) ; deux polices de même taille de case
  diffèrent sur au moins la moitié des lettres et chiffres ; les identifiants sont les points de code ;
  les noms sont uniques ; la première entrée est `default_font()` ; aucune entrée « Tall ».
- **Crédits** : chaque police de la liste a son crédit dans la fenêtre des crédits et dans
  `THIRD-PARTY-NOTICES.txt` ; un test échoue si une police est ajoutée sans crédit.
- **Panneau** (tests d'interface) : à l'ouverture, chaque nom de la liste est présent ; cliquer
  une ligne met son nom et sa taille dans l'aperçu ; « Apply font » donne au document la taille
  de case de cette police ; le panneau de la version en ligne montre la même liste ; pour une
  police du PC, l'aperçu compte comme absents exactement `╭━╮▖▗▘▝` (la règle « absent » est une
  fonction pure, testée sans dessiner).
- **Poids** : la croissance du téléchargement en ligne est mesurée par la fabrication web et
  bornée par un test.

---

## 7. Hors périmètre

Polices Amiga, C64, Atari ; navigateur de centaines de polices avec recherche ; nouveaux formats
d'import (BDF, PSF, planche PNG) ; liste « Your fonts » en ligne ; changement de la police par
défaut ; pas carré (lot 7 a, morceau 2).

---

## 8. Laissé au constructeur

L'ordre des lignes, la taille du nom dessiné, la manière de garder les polices lues et leurs
textures, la forme exacte du générateur et du test de poids, le sous-ensemble de glyphes s'il en
faut un.
