# Polices FIGlet : licences et choix pour Asciitect

Recherche du 2026-10-30. Question : quelles polices FIGlet (`.flf`) Asciitect peut-il **redistribuer**
(embarquées dans le programme de bureau et dans la version web), et sur quelle preuve.

Légende des verdicts : **OK** (permission écrite et vérifiée), **OK indirect** (pas de mention dans
le fichier, mais couvert par la licence de la distribution officielle, acceptée par Debian et Fedora),
**douteux** (permission partielle ou absente, auteur connu), **non** (auteur inconnu ou origine
tierce non tracée). Aucune police n'a été téléchargée dans le dépôt ; les en-têtes ont été lus en
ligne.

## 1. Situation globale des licences

### 1.1 Distribution officielle FIGlet (2.2.5, figlet.org)

- Archive : `ftp://ftp.figlet.org/pub/figlet/program/unix/figlet-2.2.5.tar.gz` ; même contenu
  suivi sur GitHub : https://github.com/cmatsuoka/figlet (dossier `fonts/`).
- `LICENSE` du dépôt : **BSD-3-Clause**, copyright Glenn Chappell et Ian Chai (1991-1994), John Cowan
  (1996-2001), Christiaan Keet (2002), Claudio Matsuoka (2011).
- Correction d'une idée reçue : le passage en BSD ne date pas de la 2.2.5 mais de la **2.2.3**
  (`CHANGES` : licence passée de « Academic Free License » à « New BSD License (3-clause) », « as
  agreed by FIGlet authors »). La 2.2.5 (31 mai 2012) a seulement remplacé les tables `8859-*.flc`
  pour régler un problème de licence signalé par Debian (bugs 673096 et 674844).
- **Les polices sont-elles couvertes ?** Oui, d'après Debian : le fichier
  https://sources.debian.org/data/main/f/figlet/2.2.5-3/debian/copyright range tout le paquet sous
  `Files: *` en BSD-3-clause, sauf `inflate.*`/`zipio.*` (Expat), `utf8.*` (ISC), `fonts/8859-*.flc`
  (licence Unicode) et `tests/emboss.tlf` (WTFPL). Aucune exception pour les `.flf` : Debian les
  considère donc BSD-3 et les publie dans `main` (logiciel libre). Pyfiglet range exactement ces
  polices dans son dossier `fonts-standard`, celui des polices « with a clear redistribution
  license » (README de https://github.com/pwaller/pyfiglet), et c'est celui que Fedora a accepté.
- En plus, chaque police de Glenn Chappell porte dans ses lignes de commentaire une permission
  écrite : « Permission is hereby given to modify this font, as long as the modifier's name is
  placed on a comment line. » Seule, cette phrase autorise la modification, pas explicitement la
  redistribution ; c'est la licence BSD de la distribution qui couvre la redistribution.
- Obligations qui en découlent (BSD-3) : garder intactes les lignes de commentaire de chaque
  police, reproduire la notice BSD (copyright plus les trois clauses plus l'avertissement) dans la
  documentation ou l'écran de crédits du binaire et de la version web, ne pas utiliser les noms des
  auteurs pour promouvoir Asciitect. Toute police modifiée reçoit une ligne de commentaire avec le
  nom du modificateur.

### 1.2 Polices « contributed » (figlet.org, `contributed.tar.gz`, ftp.figlet.org `contrib`)

- Archive de plusieurs centaines de polices envoyées par des tiers dans les années 1990. Aucune
  licence d'ensemble n'est donnée sur figlet.org (page d'accueil vérifiée, rien sur les licences).
  Le contenu de l'archive n'a pas été inspecté en détail (non vérifié).
- Chaque fichier dépend de son en-tête : la plupart n'ont qu'un nom d'auteur et une date, quelques
  uns reprennent la phrase de Glenn Chappell (permission de modifier), presque aucun ne donne de
  licence de redistribution.
- Pyfiglet range ces polices dans `fonts-contrib`, celles **sans licence claire**, et écrit en
  avoir retiré certaines faute de droits ; il continue de les publier sur PyPI en estimant que
  « any legal constraint for these fonts has long expired », ce qui est un pari et pas une
  licence. Fedora a retiré `fonts-contrib` de son paquet pyfiglet pour raison de licence (fil de
  la liste legal de Fedora, 2021-2022, ouvert par Lyes Saadi ; blocage levé une fois le paquet
  limité aux polices sous licence acceptée).
- L'argument « un dessin de lettres n'est pas protégeable aux États-Unis » a été avancé dans ce
  fil, sans décision juridique. Il ne vaut pas en Europe de façon sûre (droit d'auteur sur une
  création originale). À ne pas retenir comme base.

### 1.3 Grandes collections

| Collection | Licence du dépôt | Ce qu'elle dit des polices | Conséquence |
|---|---|---|---|
| patorjk/figlet.js (https://github.com/patorjk/figlet.js) | MIT, copyright Patrick Gillespie | rien dans le README ni le LICENSE | la MIT couvre le code de patorjk, pas les polices de tiers qu'il a rassemblées ; ses retouches (« modified by patorjk ») sont à lui |
| xero/figlet-fonts (https://github.com/xero/figlet-fonts) | aucune (`license: null` dans l'API GitHub) | « my collection of ascii art fonts », rien sur l'origine | aucune permission ajoutée ; à ne pas utiliser comme source |
| pwaller/pyfiglet | MIT pour le code | sépare `fonts-standard` (licence claire) et `fonts-contrib` (pas de licence claire) | le meilleur tri disponible, il confirme ce document |
| cacalabs/toilet (https://github.com/cacalabs/toilet, `fonts/`) | WTFPL v2 pour les polices de Sam Hocevar | permission écrite dans chaque en-tête | redistribution libre, mais format `.tlf` (voir 3.6) |

Note : les copies de figlet.js ne sont pas toujours identiques aux originaux (`Standard.flf` y pèse
30 740 octets contre 28 521 dans figlet 2.2.5, `Graffiti.flf` a des caractères ajoutés en 2026).
Pour les polices officielles, prendre les fichiers de figlet 2.2.5, pas ceux de figlet.js.

## 2. Polices proposées (une vingtaine)

Sources des fichiers :
- officielles : `https://raw.githubusercontent.com/cmatsuoka/figlet/master/fonts/<nom>.flf`
- contributed (copie figlet.js) : `https://raw.githubusercontent.com/patorjk/figlet.js/main/fonts/<Nom>.flf`
- TOIlet : `https://raw.githubusercontent.com/cacalabs/toilet/master/fonts/<nom>.tlf`

Tailles en octets, d'après l'API GitHub de chaque dépôt.

### 2.1 Distribution officielle FIGlet 2.2.5 : à embarquer

| Police | Fichier | Taille | Auteur et permission (en-tête) | Verdict |
|---|---|---|---|---|
| Standard | `standard.flf` | 28 521 | Glenn Chappell et Ian Chai, 1993 ; « Permission is hereby given to modify » ; BSD-3 de la distribution | **OK** |
| Big | `big.flf` | 26 384 | Glenn Chappell, 1993 ; même permission ; BSD-3 | **OK** |
| Slant | `slant.flf` | 15 520 | Glenn Chappell, 1993 ; même permission ; BSD-3 | **OK** |
| Small | `small.flf` | 12 235 | Glenn Chappell, 1993 ; même permission ; BSD-3 | **OK** |
| SmSlant | `smslant.flf` | 12 226 | Glenn Chappell, 1993 ; même permission ; BSD-3 | **OK** |
| Block | `block.flf` | 24 438 | Glenn Chappell, 1993 ; même permission ; BSD-3 | **OK** |
| Lean | `lean.flf` | 28 596 | Glenn Chappell, 1993 ; même permission ; BSD-3 | **OK** |
| Shadow | `shadow.flf` | 13 365 | Glenn Chappell, 1993 ; même permission ; BSD-3 | **OK** |
| SmShadow | `smshadow.flf` | 10 832 | Glenn Chappell, 1993 ; même permission ; BSD-3 | **OK** |
| Script | `script.flf` | 15 371 | Glenn Chappell, 1993 ; même permission ; BSD-3 | **OK** |
| SmScript | `smscript.flf` | 11 274 | Glenn Chappell, 1993 ; même permission ; BSD-3 | **OK** |
| Mini | `mini.flf` | 9 102 | Glenn Chappell, 1993 ; même permission ; BSD-3 | **OK** |
| Bubble | `bubble.flf` | 19 926 | Glenn Chappell, 1993, enrichie par John Cowan ; même permission ; BSD-3 | **OK** |
| Digital | `digital.flf` | 15 139 | Glenn Chappell, 1994 ; même permission ; BSD-3 | **OK** |
| Banner | `banner.flf` | 31 897 | Ryan Youck, 1994 (« From a unix program called banner »), katakana de Vinney Thai, cyrillique tiré de la police BDF « koi8x8 » ; **aucune** phrase de permission | **OK indirect** (dans la distribution BSD, acceptée par Debian `main` et le `fonts-standard` de pyfiglet ; le fichier lui même ne donne rien) |

Hors liste mais également dans la distribution : `term.flf` (9 697, recopie l'entrée telle quelle,
utile seulement avec un fichier de contrôle), `ivrit.flf` (10 999, hébreu, droite à gauche),
`mnemonic.flf` (83 167, sans intérêt visuel). Même statut juridique, intérêt faible pour Asciitect.

### 2.2 Polices TOIlet : alternative sûre (WTFPL), format à part

| Police | Fichier | Taille | Permission | Verdict |
|---|---|---|---|---|
| Future | `future.tlf` | 6 136 | Sam Hocevar, 2006 ; « You can redistribute it and/or modify it » sous WTFPL v2 | **OK** |
| Pagga | `pagga.tlf` | 9 825 | Sam Hocevar et pagga, 2010 ; même texte WTFPL | **OK** |
| Small Block | `smblock.tlf` | 16 948 | Sam Hocevar, 2006 ; même texte WTFPL | **OK** |

Ces fichiers sont en UTF-8 (glyphes de blocs Unicode) et certains sont compressés en ZIP
(`mono9.tlf` commence par `PK`). Ils demandent donc un lecteur `tlf2a` et la décompression ZIP ;
à ne prendre que si le lecteur les accepte.

### 2.3 Polices « contributed » populaires : à ne pas embarquer en l'état

| Police | Fichier (figlet.js) | Taille | Ce que dit l'en-tête | Verdict |
|---|---|---|---|---|
| Doom | `Doom.flf` | 7 553 | Frans P. de Vries, 1996, « based on Big » ; reprend la permission de modifier de Big | **douteux** (permission de modifier, pas de licence de redistribution ; dérivée de Big, qui est BSD) |
| Epic | `Epic.flf` | 9 854 | Claude Martins, 1994 ; reprend la permission de modifier | **douteux** |
| Speed | `Speed.flf` | 13 007 | Claude Martins, 1995, « based on Slant » ; reprend la permission de modifier | **douteux** |
| Larry 3D | `Larry 3D.flf` | 11 361 | Larry Gelberg, 1994, « stolen liberally from » puffy.flf de Juan Car ; aucune permission | **douteux** (deux auteurs, aucune permission) |
| Graffiti | `Graffiti.flf` | 10 045 | Leigh Purdie et Tim Maggio, 1994 ; retouches de patorjk 2012 et 2026 ; aucune permission | **douteux** |
| Star Wars | `Star Wars.flf` | 8 165 | Ryan Youck, 1994, « Based on Big.flf » ; « I am not responsible for use of this font » (ce n'est pas une licence) ; nom qui évoque une marque | **douteux** |
| Ogre | `Ogre.flf` | 6 313 | en-tête recopié de Standard (Glenn Chappell et Ian Chai), auteur réel d'Ogre non nommé ; aucune permission | **douteux** |
| Rectangles | `Rectangles.flf` | 5 535 | David Villegas, 1994 ; aucune permission | **douteux** |
| Isometric1 | `Isometric1.flf` | 12 753 | conversion de Kent Nassen, 1994, d'après des polices postées par Lennert Stock (« if you wanna convert them, be my guest ») | **douteux** (invitation à convertir, pas à redistribuer) |
| Colossal | `Colossal.flf` | 14 843 | « Jonathon », 1994 ; aucune permission | **douteux** |
| DOS Rebel | `DOS Rebel.flf` | 25 215 | Valerie Mates, 1994, d'après une police de Ron Bliss ; aucune permission | **douteux** |
| ANSI Shadow | `ANSI Shadow.flf` | 12 180 | « Font Author: ? », police TheDraw (scène ANSI) convertie avec l'éditeur de patorjk | **non** (auteur inconnu) |
| Bloody | `Bloody.flf` | 12 448 | « Figlet conversion by patorjk, April 17, 2008 », source non nommée | **non** (origine non tracée) |
| 3D-ASCII, Calvin S | `3D-ASCII.flf`, `Calvin S.flf` | 13 184, 2 419 | « Font Author: ? », polices TheDraw | **non** |

Pour sortir une de ces polices du doute, il faut une permission écrite de l'auteur (courriel ou
licence publiée). Les adresses des en-têtes datent de 1994 à 1996 et sont presque toutes mortes.
Autre voie propre : dessiner nos propres polices dans le même esprit (une police d'Asciitect est un
fichier `.flf` sous la licence du projet).

## 3. Format FIGlet : ce qu'un implémenteur doit savoir

Spécification de référence : `figfont.txt` (FIGfont Version 2), dans la distribution :
https://github.com/cmatsuoka/figlet/blob/master/figfont.txt (77 423 octets) ; aussi
http://www.jave.de/figlet/figfont.html.

### 3.1 Ligne d'en-tête

Exemple de la spec : `flf2a$ 6 5 20 15 3 0 143 229`

| Champ | Exemple | Sens |
|---|---|---|
| Signature | `flf2a` | cinq premiers caractères du fichier ; `tlf2a` pour TOIlet |
| Hardblank | `$` | caractère collé à la signature : s'affiche comme une espace mais ne se fond pas |
| Height | 6 | hauteur de chaque caractère, en lignes |
| Baseline | 5 | lignes du haut jusqu'à la ligne de base (sans jambages) |
| Max_Length | 20 | longueur maximale d'une ligne, marques de fin comprises (sert à dimensionner un tampon) |
| Old_Layout | 15 | mise en page horizontale par défaut, ancienne forme (-1 à 63) |
| Comment_Lines | 3 | nombre de lignes de commentaire qui suivent l'en-tête (là où sont auteur et permission) |
| Print_Direction | 0 | facultatif : 0 gauche à droite, 1 droite à gauche |
| Full_Layout | 143 | facultatif : mise en page complète (0 à 32 767) |
| Codetag_Count | 229 | facultatif : nombre de caractères à étiquette de code |

Les trois derniers champs sont facultatifs (beaucoup de polices contributed s'arrêtent à
Comment_Lines). Sans Full_Layout, on le déduit d'Old_Layout.

### 3.2 Corps des caractères

- Après les commentaires viennent, dans l'ordre et sans étiquette, les caractères **32 à 126**
  (95 caractères), puis les **7 caractères Deutsch** : 196 (Ä), 214 (Ö), 220 (Ü), 228 (ä),
  246 (ö), 252 (ü), 223 (ß). Un caractère Deutsch absent peut être dessiné vide (largeur nulle).
- Chaque caractère fait Height lignes. Chaque ligne finit par une marque de fin (souvent `@` ou
  `#`, c'est le dernier caractère de la ligne) ; la dernière ligne du caractère en porte deux. On
  retire toutes les marques de fin finales identiques.
- Ensuite, les **caractères à étiquette de code** : une ligne d'étiquette (code puis description
  libre), puis le dessin. Code en décimal, en octal (préfixe `0`) ou en hexadécimal (`0x`) ;
  un code négatif est permis et ne s'affiche jamais par la saisie normale (-1 est interdit). Ordre
  libre. Codes 128 à 255 en Latin-1, au-delà en Unicode.

### 3.3 Mise en page (Full_Layout)

| Valeur | Sens |
|---|---|
| 1, 2, 4, 8, 16, 32 | règles horizontales 1 à 6 |
| 64 | ajustement horizontal (kerning) par défaut |
| 128 | fusion (smushing) horizontale par défaut, l'emporte sur 64 |
| 256, 512, 1024, 2048, 4096 | règles verticales 1 à 5 |
| 8192 | ajustement vertical par défaut |
| 16384 | fusion verticale par défaut, l'emporte sur 8192 |

Old_Layout : -1 pleine largeur, 0 ajustement, 1 à 63 somme des règles horizontales avec fusion par
défaut. Si 128 est présent sans aucune règle horizontale, c'est la **fusion universelle** (le
caractère de droite écrase celui de gauche, sauf qu'un hardblank ne se fait pas écraser), et
Old_Layout vaut alors 0.

Trois modes horizontaux : pleine largeur (caractères côte à côte), ajustement (on rapproche jusqu'au
contact), fusion (on rapproche d'une colonne de plus et on fond les deux sous-caractères qui se
touchent selon les règles ; si aucune règle ne s'applique, on reste au contact).

### 3.4 Les six règles de fusion horizontale

1. **Caractères égaux** (1) : deux sous-caractères identiques donnent un seul ; jamais pour le hardblank.
2. **Soulignement** (2) : `_` est remplacé par `|`, `/`, `\`, `[`, `]`, `{`, `}`, `(`, `)`, `<` ou `>`.
3. **Hiérarchie** (4) : classes `|`, `/\`, `[]`, `{}`, `()`, `<>` ; de deux classes différentes, la
   dernière l'emporte.
4. **Paires opposées** (8) : `[]`, `][`, `{}`, `}{`, `()`, `)(` deviennent `|`.
5. **Grand X** (16) : `/\` donne `|`, `\/` donne `Y`, `><` donne `X` (`<>` ne se fond pas).
6. **Hardblank** (32) : deux hardblanks donnent un hardblank.

Les hardblanks s'affichent en espace à la toute fin, après la fusion.

### 3.5 Vertical (peut être laissé de côté)

Cinq règles (256 à 4096) : égaux, soulignement, hiérarchie (comme à l'horizontale), lignes
horizontales (`-` et `_` empilés donnent `=`), super-fusion des barres verticales. Elles ne servent
qu'au texte sur plusieurs lignes ; on peut commencer par empiler les lignes en pleine hauteur.

### 3.6 Points pratiques

- Les fichiers peuvent être compressés en ZIP (la spec le permet, figlet les lit) : à accepter
  ou à refuser avec un message clair.
- Fichiers de contrôle `.flc` : tables de transcodage, inutiles pour embarquer des polices.
- `tlf2a` (TOIlet) : même structure, texte en UTF-8, caractères multi-octets.
- Valider à la lecture : hauteur cohérente, marques de fin présentes, les 102 caractères requis
  (95 plus 7), sinon refuser la police avec un message plutôt que deviner.
- Pour les tests : la distribution fournit `tests/` avec des sorties attendues de figlet, utiles
  comme références octet pour octet.

## 4. Recommandation

Embarquer les 15 polices de la section 2.1 (prises dans figlet 2.2.5, en-têtes intacts, notice
BSD-3 dans les crédits), éventuellement Future, Pagga et Small Block de TOIlet si le lecteur gère `tlf2a`.
Ne pas embarquer les polices contributed (Doom, Larry 3D, Graffiti, Star Wars, Ogre, ANSI Shadow,
Bloody, etc.) sans permission écrite de leur auteur ; laisser l'utilisateur importer ses propres
`.flf` s'il le souhaite.

## Sources

- https://github.com/cmatsuoka/figlet (`LICENSE`, `CHANGES`, `README`, `fonts/`, `figfont.txt`)
- http://www.figlet.org/ (rien sur les licences)
- https://sources.debian.org/data/main/f/figlet/2.2.5-3/debian/copyright
- https://github.com/pwaller/pyfiglet (README, dossiers `fonts-standard` et `fonts-contrib`)
- https://github.com/patorjk/figlet.js (`LICENSE.txt` MIT, `fonts/`)
- https://github.com/xero/figlet-fonts (aucune licence)
- https://github.com/cacalabs/toilet (`fonts/`, en-têtes WTFPL)
- Liste legal de Fedora, fil sur les polices FIGlet (2021-2022, Lyes Saadi), archives :
  https://lists.fedorahosted.org/archives/list/legal@lists.fedoraproject.org/2021/12/
  (pages protégées contre les robots : contenu connu par les extraits du moteur de recherche,
  non lu en entier ; à relire à la main avant de s'en servir comme preuve)
- https://bugs.launchpad.net/bugs/8804 et https://lists.debian.org/debian-mentors/2012/05/msg00540.html
  (historique des problèmes de licence de figlet)
