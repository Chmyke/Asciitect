# Ce que les utilisateurs reprochent aux éditeurs ASCII et pixel art, et ce qu'Asciitect peut en tirer

État au 17 octobre 2026. Rapport pour Mickaël. Il s'appuie sur une base de **1 520 reproches**
rangés en **263 grappes**, et sur l'état vérifié d'Asciitect au 16 octobre (complété par tes
décisions des 16 et 17 octobre).

---

## En bref

- **Ce qui fâche le plus, partout** : perdre son travail. Ce n'est pas le reproche le plus
  nombreux (97 lignes, 34 outils), mais c'est celui qui provoque le plus de colère et de départs.
  Asciitect y répond très bien **sur le bureau**. Il y répond mal **en ligne** : la version
  navigateur n'a aucune copie de secours, par une décision du 11 octobre que les retours
  contredisent nettement.
- **Ce qui est le plus fréquent** : sortir son travail de l'outil sans qu'il soit abîmé
  (export, 192 lignes, 43 outils), puis l'animation et sa timeline (195 lignes). Asciitect est
  déjà en avance sur l'export GIF (couleurs exactes, transparence). Il est en retard sur la
  timeline : pas de vignettes, pas de sélection de plusieurs images, pas de raccourcis.
- **Ce qui est propre à l'ASCII** : copier un dessin en texte qui reste juste ailleurs (Discord,
  courriel, terminal), les largeurs de caractères, les formats de la scène ANSI. Asciitect copie
  déjà la sélection en texte. Il ne sait pas encore **coller** un dessin ASCII venu d'ailleurs.
- **Ta question P11** (GIF à 10 ms) a sa réponse, lue dans le code des navigateurs : Chrome,
  Edge, Firefox et Safari remplacent tout délai de 10 ms ou moins par **100 ms**. Un GIF à 10 ms
  y joue donc 10 fois plus lentement. **20 ms est respecté partout.** Encoder au moins 20 ms
  est ta décision ; les options sont comparées en partie 4.4.
- **Tes décisions des 16 et 17 octobre répondent à des demandes fortes** : conversion d'image et
  de vidéo en ASCII, calque de référence pour décalquer, « pas carré », outils qui n'écrivent
  que le glyphe ou que la couleur, clic droit qui gomme, interface traduite. Les retours les
  confirment, et donnent des pièges précis à éviter (partie 4.1).
- **Trois risques nouveaux nés de ces décisions** : la conversion vidéo va créer des timelines
  de centaines d'images, alors que la timeline actuelle n'est pas faite pour ça ; la conversion
  ajoute des couleurs à une palette qui ne sait pas en retirer ; et un dessin converti avec
  beaucoup de couleurs peut se voir refuser l'export GIF.
- **Ce qu'il ne faut pas faire** : rien pour le téléphone (exclu par décision) ; pas de son, pas
  de scripts, pas d'étiquettes de boucles façon jeu vidéo pour l'instant. Ces demandes viennent
  surtout de développeurs de jeux, pas du public visé.

---

## 1. Méthode, sources, volumes et biais

### Ce qui a été fait

Sept recherches (Aseprite officiel, Aseprite communauté, autres éditeurs pixel de bureau,
éditeurs pixel web et tablette, éditeurs ASCII de bureau, ASCII web et animation, animation et
export), plus les 145 reproches de l'audit du 10 octobre. Chaque ligne de la base est **un
reproche distinct** : outil, famille, thème, citation, lien, date, statut, fréquence, et un avis
« transposable à Asciitect ? » (oui, partiel, non). Les doublons (même lien, même reproche) ont
été fusionnés. Une **grappe** réunit les lignes qui expriment le même besoin, quel que soit
l'outil.

| Type de source | Lignes |
|---|---:|
| Tickets GitHub | 680 |
| Avis Steam | 255 |
| Forums officiels | 208 |
| Avis App Store | 111 |
| Reddit (archive) | 105 |
| Hacker News | 105 |
| Autres (itch, blogs, divers) | 56 |

Familles : pixel bureau 53 %, ASCII bureau 15 %, ASCII web 9 %, pixel web 8 %, pixel tablette
8 %, ASCII terminal 5 %, transversal 2 %. Transposable à Asciitect : **72 % oui**, 22 %
partiel, 6 % non.

### Biais à garder en tête

- **Aseprite pèse 37 % de la base** (558 lignes). Un thème très fourni peut refléter l'effort de
  collecte autant que la gravité. C'est pourquoi le classement compte d'abord le nombre
  d'**outils différents** touchés.
- **Reddit est presque fermé** aux robots (refus explicite de l'archive, erreur 403 sur le
  site) : les plaintes de débutants y sont sous-représentées.
- Les votes GitHub sont faibles (le ticket Aseprite le plus voté a 101 votes) ; les vues du
  forum Aseprite mesurent surtout ce que les débutants cherchent sur un moteur de recherche.
- 87 lignes viennent de résumés ou d'extraits : leurs citations sont à revérifier avant reprise.
- **Asciitect n'a encore aucun utilisateur extérieur** : rien ici n'est un reproche contre lui.
  Tout est déduit en comparant aux autres.

### Comment lire la force d'une preuve

- **Fait vérifié** : lu dans un code source (navigateurs, Asciitect) ou une spécification.
- **Signal fort** : au moins 6 outils différents, ou au moins 10 lignes indépendantes.
- **Signal moyen** : 3 à 5 outils.
- **Isolé** : 1 ou 2 sources. Souvent un cas limite qu'un concurrent a raté, donc utile.

### Où sont les données et comment les filtrer

- Tableur : `reports/Reproches utilisateurs ASCII et pixel art base.xlsx`, feuilles
  **Retours** (une ligne par reproche), **Grappes**, **Par outil**, **Légende**. Dans Retours, les
  filtres utiles sont les colonnes **Grappe**, **Transposable** et **Famille** (par exemple
  Famille = `ascii-*` et Transposable = `oui`).
- Même contenu en `.csv` (séparateur point-virgule, UTF-8) : `reports/Reproches utilisateurs
  ASCII et pixel art base.csv`.
- Base brute : `research_notes/Reproches utilisateurs ASCII et pixel art/base/base_complete.jsonl`
  (une ligne JSON par reproche, champs `id`, `grappe`, `transposable`, `famille`, `theme`…).
  Exemple en Python : garder les lignes dont `famille` commence par `ascii` et `transposable`
  vaut `oui`.
- Carte détaillée des 263 grappes, avec trois exemples chacune : `research_notes/…/grappes.md`.
- Chaque identifiant cité ici (R0001 à R1565) se retrouve dans ces fichiers avec son lien.

---

## 2. Les grandes douleurs, classées

Pour lisibilité, j'ai regroupé les 263 grappes en 15 grandes douleurs (regroupement fait pour ce
rapport, par mots-clés ; les chiffres sont des ordres de grandeur). Le rang suit le nombre
d'outils touchés × le volume × la part transposable.

| Rang | Grande douleur | Lignes | Outils | Transposable « oui » | Dont lignes ASCII |
|---:|---|---:|---:|---:|---:|
| 1 | Sortir son travail : export image et animation | 192 | 43 | 78 % | 34 |
| 2 | Animation et timeline | 195 | 35 | 88 % | 21 |
| 3 | Outils de dessin et sélection | 172 | 40 | 72 % | 54 |
| 4 | Perte de travail | 97 | 34 | 94 % | 19 |
| 5 | Interface et affichage | 104 | 32 | 89 % | 32 |
| 6 | Fidélité du texte et formats ASCII | 92 | 35 | 80 % | 80 |
| 7 | Stabilité et performance | 101 | 36 | 58 % | 29 |
| 8 | Découverte et documentation | 78 | 29 | 83 % | 21 |
| 9 | Raccourcis et entrées | 78 | 28 | 78 % | 35 |
| 10 | Plateforme et installation | 101 | 36 | 39 % | 44 |
| 11 | Couleur et palette | 74 | 29 | 58 % | 23 |
| 12 | Calques | 59 | 15 | 83 % | 9 |
| 13 | Confiance et modèle économique | 98 | 35 | 17 % | 19 |
| 14 | Scripts, API, formats ouverts | 36 | 14 | 69 % | 13 |
| 15 | Import d'autres formats | 23 | 17 | 61 % | 9 |

Trois grappes inclassables (20 lignes) ne sont pas dans le tableau.

### 2.1 Sortir son travail : l'export abîme, se cache ou échoue (signal fort)

Le reproche le plus répandu n'est pas un manque de fonction : c'est un fichier exporté qui n'est
pas ce qu'on voyait à l'écran.

- **Les plateformes abîment le GIF** : Bluesky floute le pixel art même agrandi 4 fois (R1288),
  Discord affiche des GIF déformés (R1282), Twitter impose des limites qu'il faut deviner (R1410).
  14 lignes, 8 outils.
- **Couleurs dégradées par la limite de 256 couleurs du GIF** et scintillement quand la palette
  change d'une image à l'autre (R1256, R1252, R1253, R1264). 11 lignes.
- **Transparence perdue ou parasitée** : points jaunes dans le vide (R0703, Piskel), première
  couleur rendue transparente (R1271), fond noir ajouté (R0903). 12 lignes, 7 outils.
- **Délais d'image faussés** : un GIF réglé sous 20 ms paraît beaucoup plus lent hors de
  l'éditeur (R1219, R1220) ; 67 ms devient 60 ms sans prévenir (R1223, R0151). Voir P11
  (partie 4.4), **fait vérifié**.
- **Choisir quoi exporter** est pénible : une plage d'images, un calque, chaque image en PNG
  séparé (R0560, R0160, R1316). 11 lignes.
- **Où est passé le fichier ?** Dossier d'export imprévu (R0174, R1058) ; dans le navigateur, nom
  imposé (R0761) ; export introuvable dans l'interface (R1130, R1537).
- **Pas de vidéo** (MP4) ni de format animé moderne (WebP, APNG) : les logiciels de montage
  bouclent les GIF de force (R0729), un WebP pèse 13 fois moins qu'un GIF (R1306).

### 2.2 Animation et timeline : le temps est mal montré et pénible à manipuler (signal fort)

La **timeline** est la bande en bas de l'écran qui montre les images de l'animation (les
« frames ») et les calques. La **pelure d'oignon** permet de voir en transparence l'image d'avant
et d'après pendant qu'on dessine.

- **La durée d'une image** : absente dans les outils simples (Piskel oblige à dupliquer une image
  pour la faire durer, R0731) ; ailleurs, en millisecondes que personne ne comprend, sans
  équivalent en images par seconde (R1230, R0103). Dans le forum Aseprite, les fils d'aide
  « 60 fps » et « changer la cadence » cumulent plus de 70 000 vues. La durée par défaut de
  100 ms est jugée mauvaise (R0371).
- **Agir sur plusieurs images à la fois** : changer la durée de plusieurs images n'en change
  qu'une (R1235), impossible d'accélérer un passage en gardant les écarts (R1238), peindre ou
  déplacer sur plusieurs images est répétitif (R0561, R0063).
- **Sélectionner et glisser des images** dans la timeline : confus ou impossible (R0376, R1368).
  11 lignes, 6 outils.
- **Longues animations** : la timeline ne défile pas ou rame (R0109, R0466), l'outil plante
  au-delà d'une centaine d'images (R0696), plafond d'images (R0889).
- **Pas de vue d'ensemble** : pas de vignettes des images (R0370, R0838).
- **Pelure d'oignon pas assez réglable** : nombre d'images avant et après, couleurs passé et
  futur, boucle entre la dernière et la première image (R0111, R0516, R0619, R1378). 14 + 7 + 4
  lignes. Elle disparaît parfois sans raison visible (R0114, R0618).
- **La lecture ne joue pas comme l'export** (R0099, R0621), ou ne permet ni aller-retour ni
  lecture d'une seule partie (R1357).
- **Demandes fortes mais coûteuses** : plusieurs animations par fichier (R0534), calques qui
  bouclent à des longueurs différentes, par exemple un fond de 5 images et un personnage de 2
  (R0558, R0579, R0647), images intermédiaires calculées (R0366), son (R0378). Ces demandes
  viennent surtout du jeu vidéo.
- **Côté ASCII**, la demande la plus nette est simplement **un outil pour créer** des animations :
  les gens bricolent avec ffmpeg et des scripts (R1205) ou réclament de pouvoir fabriquer ce
  qu'ils voient (R1195, ascii.rest, octobre 2026).

### 2.3 Outils de dessin et sélection : il manque les gestes de base (signal fort)

- **Formes limitées** : pas de cercle ni de polygone (R1120, R1519, R0507). 8 lignes, 7 outils.
- **Pinceau d'une seule taille ou forme** (R0951, R0524, R0333).
- **Pas de symétrie**, ou sans axe visible (R0910, R0979, R0325).
- **Sélection** : une seule zone à la fois, pas de lasso (R0742, R0901) ; impossible de
  retourner, pivoter ou redimensionner la sélection (R0741 : le ticket le plus voté de Piskel).
- **Retourner un dessin ASCII est piégeux** : `/` doit devenir `\`, `╕` doit devenir `╒`.
  Moebius Beyond rate une paire de cadres CP437 (R0952).
- **Pipette** : elle prend la couleur du calque courant au lieu de ce qu'on voit (R1068, R0059) ;
  en ASCII, on veut aussi reprendre le **caractère** sous le curseur (R0935).
- **Gomme** absente ou décalée en ASCII web et terminal (R1100, R1163, R1539).
- **Demi-blocs** (deux « pixels » par case avec `▀` et `▄`) : c'est là que les éditeurs ANSI
  cassent le plus (R0969, R1033, R0914).
- **Outil texte faible** dans les éditeurs pixel : pas de retour à la ligne, boîte à tracer,
  texte figé (R0201, R0746). Polices bitmap mal rendues ou absentes (R0538, R0199, R0866).
- **Copier-coller d'images** entre fichiers, fenêtres ou programmes (R0960, R0974, R0581) : 16
  lignes, 12 outils.

### 2.4 Perte de travail : peu fréquente, mais la plus grave (signal fort)

- **Annulation absente ou destructrice** (R0709, R0854, R0896), ou qui ne couvre pas tout :
  recadrer ou changer de palette vide l'historique (R0948, R0963).
- **L'enregistrement abîme le fichier** : ancien fichier effacé avant d'écrire le nouveau, donc
  un plantage pendant Ctrl+S détruit tout (R0650) ; fichier rempli de zéros sur Dropbox (R0180) ;
  un export qui écrase le projet (R1158).
- **Projets qui disparaissent** après 20 h de travail (R0509) ou après une mise à jour (R0834).
- **Fichiers relus de travers** : ce qui revient n'est pas ce qu'on a enregistré (R0944, R0695),
  ou une ancienne version ne s'ouvre plus (R1005). 13 lignes, 12 outils.
- **Fermeture sans avertissement** (R0962, R1024) et **pas de sauvegarde automatique** (R0691,
  R0809, R0986).
- **Dans le navigateur, le stockage est trompeur** : les sauvegardes locales disparaissent
  (R0687, R0688), Ctrl+S dit « enregistré » sans écrire de fichier (R0692), le message du
  navigateur avant de quitter est mal compris (R0693).
- Les notes de recherche le disent toutes : dans les avis négatifs, la perte de données revient
  avec une colère sans commune mesure avec sa fréquence.

### 2.5 Interface et affichage (signal fort)

- **HiDPI** (écrans à haute densité, mise à l'échelle 125 %, 150 %, 200 %) : interface trop petite
  ou trop grande, image floue, trait qui s'éloigne du curseur (R0005, R1018, R0565). 12 lignes.
- **Réglages oubliés** : la grille disparaît à chaque nouveau fichier, motif de remboursement
  (R0243, R0983).
- **Cellules non carrées** : en ASCII, une case est plus haute que large, ce qui déforme les plans
  et les pointillés (R1096, R1135) ; même demande en pixel art rétro (R1297).
- **Zoom** : paliers trop grossiers (R0248), dézoom qui ne va pas assez loin sur un grand dessin
  (R0934), zoom fractionnaire qui déforme une police bitmap (R0949).
- **Thème sombre peu contrasté** : cases à cocher invisibles (R0008), icônes qui se fondent
  (R0009), texte noir sur fond noir (R1020). Personne ne réclame un thème clair dans la base.
- **Traduction** : interface en anglais seulement (R1051, R0571), traductions incomplètes (R0227),
  caractères chinois cassés dans la police d'interface (R0206, R0258, R0259). Écriture de droite à
  gauche : dessin du mauvais côté (R1017), arabe cassé (R0207).
- **Police d'interface pixelisée** illisible (R0235, R0236 : la plus grosse plainte d'un
  utilisateur fidèle).

### 2.6 Fidélité du texte et formats ASCII (signal fort, propre à l'ASCII)

C'est la douleur la plus spécifique : 80 de ses 92 lignes viennent d'outils ASCII.

- **Copier-coller du texte qui ne reste pas juste** : couleurs perdues entre deux fenêtres
  (R0988), copier grisé sous macOS (R1103), et pour certains l'intérêt de l'ASCII est justement de
  le coller dans le Bloc-notes (R1201).
- **Rendu ailleurs** : une police non monospace (largeur variable) casse l'art dans un courriel, une
  page web ou Discord (R1560, R1126, R1209).
- **Jeu de caractères trompeur** : un export « ASCII étendu » qui sort en fait de l'UTF-8 (R1128,
  R1565) ; on préfère l'ASCII imprimable qui marche partout (R1151).
- **Couleurs en texte** : demande d'export avec codes couleur ANSI (les séquences qui colorent le
  texte dans un terminal) dans asciiflow, Monodraw, des convertisseurs, l'ASCII Art Tool de
  Steam (R1106, R1487, R1200, R1072).
- **ANSI** (format de la scène BBS, avec ses métadonnées **SAUCE**) : retour à la ligne à
  80 colonnes qui casse dans Discord ou un terminal large (R1061, R0958), couleurs qui bavent
  (R0923, R0956), truecolor non standard (R0992), fichiers sans SAUCE qui s'ouvrent vides
  (R0946). Une trentaine de lignes en tout, mais seulement dans le public de la scène.
- **Largeur des caractères** : emoji et caractères chinois comptés sur une ou deux cases selon
  l'outil (R1032, R1171) ; caractère combinant qui déborde (R1144).
- **Rendu en image** : caractères braille remplacés par `?` (R1169), police choisie ignorée à
  l'export (R1397), bloc plein `█` qui ne couvre que 99 % de sa case et laisse des lignes de jour
  (R1167).

### 2.7 Stabilité et performance (signal fort, en partie transposable)

- Plantages fréquents (R0288, R0649), lenteur sur grande toile ou avec la grille (R0281, R0760),
  lenteur qui s'installe après une ou deux heures (R0967, R0283).
- **Au démarrage, le mur est le GPU** (la carte graphique) : Moebius, Petmate9, Icy Draw, Playscii
  s'arrêtent ou montrent une fenêtre vide selon le pilote (R0921, R1043, R1082, R1055). C'est la
  première cause de plainte des éditeurs ASCII de bureau.
- **Une mise à jour qui casse tout**, sans retour possible (R0961, R0701, R0511) : 9 lignes,
  8 outils. Dans un outil web, elle frappe tout le monde le même jour.

### 2.8 Découverte et documentation (signal fort)

- **Pas de manuel, pas d'infobulles** (R0915, R0519, R0652) : 16 lignes, 13 outils, la grappe qui
  touche le plus d'outils de toute la base.
- **Fonctions qui existent mais qu'on ne trouve pas** : la récupération de fichiers d'Aseprite
  (R0029), une conversion d'image qui ne marche qu'en déposant l'image sur la fenêtre, sans le dire
  (R1146), des options de lecture cachées dans un menu contextuel (R1355). 15 lignes.
- **Jargon jamais expliqué** : pourquoi le dessin clignote, ce qu'est la police 9 px ou SAUCE
  (R0916) ; pourquoi le fond reste blanc (R0019).
- **Prise en main** : interface déroutante pour « juste une toile » (R0462, R0262).

### 2.9 Raccourcis et entrées (signal fort)

- **Raccourcis cassés ou doubles** : une touche qui fait deux choses à la fois (R0950), un raccourci
  qui tape aussi le caractère dans le dessin (R0943). 13 lignes, 9 outils.
- **Conventions ignorées** : Ctrl+Maj+Z absent pour rétablir (R1028), raccourcis historiques
  changés. Côté scène ANSI, un utilisateur de PabloDraw résume : « ANSI artists are a nostalgic
  bunch » (R0989).
- **Claviers non anglais** : en disposition russe la gomme déclenche une autre commande (R0266),
  raccourcis morts sur clavier cyrillique (R0707) ou nordique (R0913).
- **Raccourcis volés** par le système ou le navigateur : Cmd+Maj+3 sur Mac (R1041), `'` et `/`
  qui ouvrent la recherche de Firefox (R1110).
- **Focus perdu** : après un clic sur un bouton, le clavier n'écrit plus dans le dessin (R0965),
  fatal pour un éditeur où l'on dessine au clavier.
- **Remappage demandé** dans au moins 5 éditeurs ASCII ; dépendance aux touches F sur claviers
  compacts (R0912, R1006).
- **Clic droit** attendu pour la couleur de fond ou la gomme (R0978, R0990) ; au stylet, besoin
  d'équivalents sans clic droit (R0933, R0478).

### 2.10 Plateforme et installation (signal fort, peu transposable)

- Paquets Linux cassés (R0985, R1025), alertes de signature Windows et macOS (R0919 : peur que
  Windows supprime le fichier téléchargé ; R1050), logiciels limités à un système (R1428, R1424).
- Applications web qui ne marchent pas dans tel navigateur (R0789, R0713) ou version installable
  morte (R0717).
- Double-clic sur un fichier qui ouvre une nouvelle fenêtre au lieu de l'existante (R0176).
- Les grappes « version mobile » et « pas de version tablette » (13 lignes) ne sont pas reprises :
  le téléphone est exclu par décision.

### 2.11 Couleur et palette (signal moyen)

- Pas de 256 couleurs ni de couleurs 24 bits dans les éditeurs ANSI (R1448, R1106).
- **Palettes impossibles à échanger** entre logiciels (.gpl de GIMP, Lospec) : R1065, le fil le
  plus vu du forum REXPaint ; R0861, R0766.
- **Palette qui enfle** : des milliers de nuances quasi identiques tirées d'une image (R0481),
  palette encombrée qu'on ne peut pas vider sans abîmer le dessin (R0353), ordre aléatoire
  (R0812).
- **Couleur modifiée sans action** : un code hexadécimal arrondi en silence (#4B4646 devient
  #4A4545, R1087), des couleurs qui dérivent (R0702).
- Remplacer une couleur sur toute l'animation : introuvable ou cassé (R0130, R0584, R0503).

### 2.12 Calques (signal moyen)

Un **calque** est une feuille transparente posée sur les autres.

- Opérations de base absentes ou cachées : dupliquer, supprimer, fusionner les calques choisis
  (R0738, R0814, R0310).
- Dessiner sur le mauvais calque sans s'en rendre compte (R0307, R0513).
- Dans les éditeurs ASCII, les calques sont souvent absents et réclamés (R0936, R1451, R1454) ;
  on veut que les cases vides laissent voir dessous (R1452).
- **Image de référence** (une photo posée sous le dessin pour décalquer) : collée en haut, ni
  déplaçable ni agrandissable (R0922, R0081, R0317).

### 2.13 Confiance et modèle économique (signal fort, mais où Asciitect gagne d'office)

Abandon réel ou supposé (R0572, R1081), licence floue (R0768, R1145) ou changée (R0436), prix
(R0430, R1533), fonctions retirées vers une version payante (R0870), version d'essai qui bloque
après deux créations (R0807), publicités (R0879), œuvres utilisées pour entraîner une IA (R0539),
statistiques activées d'office (R0532), compte dont dépendent les œuvres (R0885). Les avis
négatifs les mieux notés visent presque toujours une rupture de confiance.

### 2.14 Scripts, formats ouverts et import (signal faible à moyen)

- Ligne de commande et scripts (R1064, R1137) ; pilotage par agent IA qui renvoie « succès » sans
  effet visible (R1088, R1089), un usage nouveau en 2026.
- Format de projet fermé ou illisible par d'autres outils (R0172, R0400, R1078), envie de le
  versionner avec git (R1114).
- **Convertir une image en ASCII** depuis l'éditeur : demande nette dans 7 outils ASCII (R1044,
  R1060, R1515, R1146).

---

## 3. Points rares ou uniques à garder

Un point isolé n'est pas un point faible : souvent un cas limite qu'un concurrent a raté et qui
coûte peu à prévenir. Je n'ai gardé que ce qui peut servir Asciitect.

| Point | Source | Pour Asciitect | Parade |
|---|---|---|---|
| Un code couleur hexadécimal arrondi en silence par le sélecteur | R1087, ASCII Motion | S'applique : le sélecteur d'Asciitect a teinte-saturation-valeur et hexadécimal | Test : saisir chaque hex, relire le même hex |
| Un réglage reste actif sur un outil où il est invisible (effilement de la Bézier sur le rectangle) | R1086, ASCII Motion | **S'appliquera au lot 7a** : un masque « n'écrire que la couleur » partagé entre outils est exactement ce cas | Le masque se voit sur chaque outil où il agit |
| Changer d'outil efface une édition non validée | R1084, ASCII Motion | À vérifier : collage flottant ou texte en cours quand on change d'outil | Appliquer et inscrire dans l'annulation, jamais jeter |
| Retourner un cadre CP437 rate une paire (`╕` ↔ `╒`) | R0952, Moebius Beyond | S'appliquera le jour où « retourner » existe | Table de correspondance testée paire par paire |
| Écriture droite-à-gauche : le dessin part du mauvais côté | R1017, Ascii Draw | **S'applique** avec la traduction (arabe, hébreu un jour) | Le canevas reste gauche-à-droite quelle que soit la langue |
| Raccourcis morts sur clavier nordique, cyrillique | R0913, R0707, R0266 | S'applique (AZERTY compris) : `=` et `-` pour zoomer | Test des raccourcis avec plusieurs dispositions |
| Export d'animation qui échoue sur un chemin en caractères non latins | R0623, Krita | À vérifier : tes dossiers contiennent des accents (« Méthode ») | Test d'export vers un dossier accentué et chinois |
| Pixel blanc parasite dans les coins d'un GIF | R1176, agg | À vérifier | Test pixel à pixel sur un GIF de référence |
| Bloc plein `█` qui ne couvre que 99 % de sa case | R1167, agg | Peu probable (rendu au pixel de la police), à verrouiller | Test : un `█` couvre 100 % de sa case en PNG et GIF |
| Un `v` tapé devient `^` à la réouverture | R1117, asciiflow | Ne s'applique pas : Asciitect ne réinterprète jamais le texte | Garder ce principe |
| Outils qui changent un caractère Unicode en `?` | R0975, Icy Draw | Ne s'applique pas : la case garde le glyphe | — |
| Animations figées sans explication quand le système demande « moins d'animations » | R1080, fil HN | **S'applique aux deux sites** (vitrine, appli en ligne) | Respecter le réglage et l'afficher (« animation en pause ») |
| La barre du lecteur cache la dernière ligne du dessin | R1179, asciinema-player | À regarder dans l'aperçu de l'onglet Animation | — |
| Une couleur de fond « transparente » donne des halos quand une plateforme réagrandit | notes animation_export, forum Aseprite | S'applique au GIF transparent | Proposer un fond opaque, ou une couleur cachée neutre |
| La police 9 px oubliée jusqu'à la moitié du dessin | R0942, MoebiusXBIN | Leçon générale : les réglages par défaut comptent | Choisir les défauts avec soin (durée, police, grille) |
| Aperçu des fichiers avant ouverture (vignettes) | R0918, Moebius | Idée faible | — |
| Lister ses manques : brosse de couleur seule, lasso, gabarit d'image, chercher-remplacer couleurs et caractères, palette de caractères réordonnable | R1047, Petmate | La moitié est décidée (7a, calque de référence) ; lasso et palette réordonnable restent absents | — |
| Faire défiler les glyphes avec une touche + molette | R1059, Playscii | S'applique : 351 glyphes, et jusqu'à des milliers après un import TTF | Idée peu coûteuse |
| Garder une image de référence fixe dans la pelure d'oignon | R0112, Aseprite | Idée pour plus tard | — |
| Régler la taille de sortie en lignes et colonnes plutôt qu'en pixels | R1408, VHS | Déjà ton choix pour la conversion vidéo (largeur en cases) | — |
| Temps passé sur un dessin | R0586, Pyxel Edit | Gadget | — |
| Le correcteur orthographique du navigateur souligne les étiquettes | R1134, MonoSketch | Sans objet a priori (egui dessine dans un canvas) [supposé] | — |

---

## 4. Comparaison avec Asciitect

### 4.0 Ce qui a bougé depuis l'inventaire du 16 octobre

L'inventaire de référence décrit le code au commit du 14 octobre. Depuis, tu as décidé (points 6
à 8 de `CLAUDE.md`, modification **non encore commitée** pour les points 7 et 8) :

- **Interface multilingue** (16 octobre) : au moins anglais et français, langue choisie à
  l'installation ou au premier lancement d'après le système, modifiable ensuite. Remplace
  « anglais seulement ». Décidé, pas fait.
- **Petit lot d'outils** (7a, 17 octobre) : des **masques de canaux** (choisir ce que l'outil
  écrit : le glyphe, la couleur du glyphe, le fond, ou une combinaison), un **clic droit** qui porte
  son propre outil (la gomme par défaut), un **remplissage enrichi** (« remplacer partout »).
- **Images intermédiaires** calculées entre deux images (7b) : après la première version publique.
- **Pas carré** (8a) : un réglage du dessin qui rend chaque case carrée sans déformer la police.
- **Conversion d'image en ASCII** dans la première version (8b), avec un **calque de référence**
  pour décalquer (spec du 17 octobre).
- **Conversion vidéo en animation ASCII** (8c) : suites d'images et GIF partout, vidéo sur le
  bureau avec le FFmpeg de l'utilisateur.
- **Deux sites** : la vitrine et l'application en ligne (commit du 17 octobre).

### 4.1 Ce qu'Asciitect règle déjà bien

Statuts : **livré** = vu dans le code ; **décidé** = écrit dans tes décisions, pas encore codé.

| Douleur des autres outils | Réponse d'Asciitect, en mots simples | Statut | Appuis |
|---|---|---|---|
| Enregistrement qui détruit le fichier | Écrit d'abord un fichier temporaire, puis remplace ; synchronise le dossier (le cas Dropbox) | livré | R0650, R0180 |
| Un export qui écrase le projet | Refusé, même par un lien ou un nom piégé | livré | R1158 |
| Plantage sans sauvegarde | Copie de secours toutes les 10 s et proposition de récupérer au lancement suivant | livré (bureau seulement) | R0691, R0809, R0986 |
| Fermeture sans avertissement | Question « Unsaved changes » avant Nouveau, Ouvrir, fermer, sur le bureau et en ligne | livré | R0962, R1024 |
| Annulation qui ne couvre pas tout | Tout ce qui change le document s'annule (palette, glyphes, police, taille, images, calques, durées) et l'annulation montre l'image et le calque touchés | livré | R0948, R0963, R0547 |
| Fichier relu de travers | Format texte lisible, refus clair d'une version inconnue, lecteurs testés au hasard sur des fichiers abîmés | livré | R0944, R0695, R1005 |
| Couleurs du GIF dégradées, scintillement | GIF exact : aucune réduction de couleurs, palettes par image si besoin, transparence gardée | livré | R1256, R1252, R1253 |
| Pas de durée par image | Chaque image a sa durée | livré | R0731, R0488 |
| Pelure d'oignon sans couleurs passé et futur | Image d'avant en bleu, d'après en orange | livré (non réglable) | R0516 |
| Polices bitmap absentes ou mal rendues | La police est un objet de création : planche de glyphes, retouche au pixel qui change aussitôt le dessin, import TTF, fichiers `.asciifont` | livré | R0538, R0199, R0866, R1508 |
| Cases non carrées | Largeur et hauteur de case libres ; « pas carré » en plus | livré + décidé (8a) | R1096, R1135, R1297 |
| Grille et réglages oubliés | Grille, transparence, pelure, boucle, réglages d'export mémorisés | livré | R0243, R0983 |
| Remplacer une couleur sur tout le dessin | Couleurs par référence : modifier une case de palette recolore tout en une étape | livré | R0130, R0584, R0503 |
| Copier son dessin en texte | Copier ou couper met aussi la sélection en texte dans le presse-papiers | livré | R1201, R0988 (en partie) |
| Remplissage qui fuit en diagonale | Remplit seulement les cases identiques qui se touchent par un côté | livré | R0971, R0787 |
| Réinterprétation du texte | Un caractère tapé reste ce caractère ; absent de la police, il est ignoré | livré | R1117, R0975 |
| Logiciel limité à un système | Windows et navigateur (pas encore publiés) | livré | R1428, R1424, R0564 |
| Prix, publicités, IA, compte, télémétrie | Gratuit, licence MIT, aucun compte, aucun accès réseau, aucune mesure d'audience | livré (dépôt encore privé) | R0436, R0539, R0532, R0885, R0807 |
| « Enregistré » trompeur dans le navigateur | Aucun message de succès ; la limite « la page ne sait pas si le navigateur a écrit » est assumée et écrite | livré | R0692 |
| Très grands dessins qui plantent | Affichage réduit au-delà de 32 Mpx, gros calculs avec avancement et Annuler | livré | R0281, R0760 |
| Fonctions introuvables | Infobulle « action · raccourci » sur chaque bouton, ligne d'aide par outil, fenêtre F1 | livré (partiel) | R0029, R1355 |
| Convertir une image en ASCII | Atelier de conversion calculé sur la police du dessin, réglages en direct, remplacement rapide d'une nuance | décidé (8b) | R1044, R1060, R1515, R1146 |
| Créer une animation ASCII depuis une vidéo | Chaque image de la vidéo passe par le convertisseur | décidé (8c) | R1205, R1195 |
| Image de référence figée | Calque de référence déplaçable, agrandissable, avec opacité | décidé (spec 17/10) | R0922, R0081, R0317, R0247 |
| Brosse « couleur seule », chercher-remplacer | Masques de canaux, remplissage « remplacer partout » | décidé (7a) | R1047, R0584 |
| Clic droit couleur de fond ou gomme | Clic droit avec son propre outil, gomme par défaut | décidé (7a) | R0978, R0990 |
| Interface en anglais seulement | Interface traduite, langue au choix | décidé (16/10) | R1051, R0571, R0227 |
| Images intermédiaires | Calculées sur la police | décidé, après la v1 (7b) | R0366, R1496 |
| Raccourcis non modifiables | Écran pour changer les touches, table unique déjà prête dans le code | prévu (5 d) | R0980, R0708, R1041 |

**Ce qui fait la force d'Asciitect face à ces retours** : la fiabilité des fichiers (testée sans
humain), un GIF exact, et la police vivante. Les deux premiers répondent aux plaintes les plus
graves de tout le corpus ; le troisième répond à un manque que presque aucun éditeur ne comble
(plusieurs utilisateurs quittent leur outil faute de rendu fidèle des polices bitmap).

**Pièges que les retours signalent dans tes décisions récentes** :
- **Conversion** : une palette qui enfle à chaque conversion (R0481, R0812). Ta spec l'a vu
  (anti-but « palette qui explose »), mais la palette d'Asciitect **ne sait pas retirer** une
  couleur. Voir 4.3, point 8.
- **Conversion + GIF exact** : un dessin converti avec beaucoup de couleurs peut dépasser
  256 couleurs par image ; l'export GIF le refuse alors (refus explicite, c'est honnête). Piskel
  se fait reprocher ce refus (R0724). Il faut que l'atelier de conversion prévienne avant.
- **Conversion vidéo** : des centaines d'images, alors que la timeline crée un élément par image
  et par calque (non optimisée pour les longues animations) et que d'autres outils plantent ou
  rament au-delà d'une centaine d'images (R0696, R0109, R0466, R0889).
- **Masques de canaux** : un réglage partagé invisible sur certains outils est un piège connu
  (R1086).
- **Image de référence** : une image très grande alourdit le fichier et les copies de secours ;
  la spec le note déjà.
- **Traduction** : traductions incomplètes (R0227), police d'interface sans les caractères de la
  langue (R0206, R0258), raccourcis liés à une disposition de clavier (R0266, R0707), écriture
  droite-à-gauche (R1017).

### 4.2 Ce qui manque et n'est pas décidé

Ni prévu ni refusé dans tes documents.

| Manque, en mots simples | Ce que disent les retours | Force | Appuis |
|---|---|---|---|
| **Raccourcis d'animation** (lire, image suivante et précédente, pelure) et **conventions** : Ctrl+Maj+Z pour rétablir, `+` pour zoomer | Les utilisateurs venus d'Aseprite les cherchent d'abord ; un animateur dit ne pas pouvoir animer sans changer d'image à la molette | Moyen | R1028, R0031, R0627 |
| **Timeline** : vignettes, sélection de plusieurs images, glisser pour réordonner, timeline qui tient des centaines d'images | Douleur n° 2 du corpus ; devient urgente avec la conversion vidéo | Fort | R0376, R1368, R0370, R0838, R0109, R0466, R0696 |
| **Durées lisibles et modifiables par lot** : afficher « 100 ms · 10 i/s », appliquer, multiplier, répartir sur plusieurs images | La milliseconde est incomprise ; l'édition par lot casse chez Aseprite depuis 2019 | Fort | R1230, R0103, R1235, R1238, R1239 |
| **Pelure d'oignon réglable** : nombre d'images avant et après, boucle de la dernière à la première | 25 lignes sur 3 grappes | Moyen | R0111, R0516, R0619, R1378 |
| **Formes** : ellipse, rectangle plein ; **symétrie** avec axe visible ; **taille de pinceau** | Demandés dans 7 outils (formes) et 3 (symétrie), ASCII compris | Moyen | R1120, R1519, R0910, R0979, R0951 |
| **Transformer la sélection** : retourner, pivoter d'un quart de tour, avec correspondance des glyphes | Ticket le plus voté de Piskel ; piège propre à l'ASCII | Moyen | R0741, R0952, R1022 |
| **Coller un dessin ASCII venu d'ailleurs** comme sélection qu'on place | Aujourd'hui, Ctrl+V ne colle du texte qu'au curseur de l'outil Texte | Moyen, propre à l'ASCII | R1022, R1201 |
| **Pipette « ce que je vois »** (toutes couches confondues) en plus de la pipette du calque | La pipette d'Asciitect lit le calque actif : même limite que REXPaint | Isolé à moyen | R1068, R0059 |
| **Calques** : dupliquer, fusionner vers le bas | Opérations de base attendues | Moyen | R0738, R0310, R0311 |
| **Palette** : importer et exporter (.gpl, Lospec) | Fil le plus vu du forum REXPaint | Moyen | R1065, R0861, R0766 |
| **Glisser-déposer un fichier** sur la fenêtre du bureau (projet, police, image à décalquer) | Geste attendu ; une conversion cachée derrière un dépôt non signalé est un contre-exemple | Moyen | R0422, R1146 |
| **Message clair si la carte graphique ne suit pas** : aujourd'hui l'écran reste vide sans OpenGL 2 | Première cause de plainte des éditeurs ASCII de bureau | Fort | R0921, R1043, R1082, R1055 |
| **Aide** : F1 ne cite pas les gestes de souris (Espace + glisser, molette, bouton du milieu) ; pas de guide court ; pas de mot sur « Glyph », « Background », la durée | La grappe qui touche le plus d'outils | Fort | R0915, R0916, R0519 |
| **Choisir ce qu'on exporte** : une image précise, une plage, chaque image en PNG | 11 lignes, 5 outils | Moyen | R0560, R0160, R1316 |
| **Dire l'encodage à l'export texte** (UTF-8, ASCII pur) | « ASCII étendu » qui sort en UTF-8 : piège connu | Moyen | R1128, R1565, R1151 |
| **Grille invisible à ½ et ¼** avec la police 8×8 | Le bouton Grid ne fait rien à ces zooms | Fait constaté dans le code | — |
| **Firefox et Safari non testés** pour la version en ligne | Bugs propres au navigateur : texte multiligne, `'` et `/` dans Firefox, export PNG dans Chrome et Safari | Moyen | R1129, R1110, R1148, R0703 |
| **Journal des versions public** | Un outil sans activité visible est présenté comme mort | Moyen | R0229, R1000, R0750 |

### 4.3 À revoir : décisions existantes remises en question par les retours

Chaque point est étiqueté. Je donne la preuve et sa force ; la décision reste la tienne. Je
n'insiste pas sur ceux que tu as fermés « pour ne pas le redemander » : je les signale une fois.

**1. Décision existante remise en question par les retours : pas de copie de secours en ligne
(11 octobre).** En ligne, seul un avertissement avant de quitter protège le dessin ; un onglet qui
plante perd tout (« Asciitect stopped. Unsaved changes are lost. »).
- Preuve : c'est la douleur dominante des éditeurs web. Piskel a au moins six tickets de sauvegardes
  perdues ou vides (R0687, R0688, R0691) ; JS Paint (R0773), Pixilart (R0791). Le message du
  navigateur avant de quitter est mal compris (R0693). **Signal fort.**
- Ce qui change depuis la décision : l'application en ligne est maintenant un site à part entière
  (commit du 17 octobre), donc un usage réel, plus seulement un essai.
- Options comparées en partie 5 (recommandation 1).

**2. Décision existante remise en question par les retours : export texte « en petit » (10
octobre), sans bouton Copier, sans couleurs ANSI, sans toutes les images.** Tu l'as fermée « pour
ne pas le redemander » ; je donne seulement les faits.
- Bouton Copier : MonoSketch montre l'échec exact, un raccourci pris par le navigateur et aucun
  bouton visible, donc l'utilisateur ne peut pas sortir son dessin (R1130, R1537). Asciitect
  copie la sélection en texte par Ctrl+C, mais sans bouton visible ; dans la version en ligne, ce
  raccourci passe par le navigateur. **Signal moyen.**
- Couleurs ANSI : demandées dans 4 outils (R1106, R1487, R1200, R1072). **Signal moyen.**
- Toutes les images en texte : quelques demandes (R1204, R1200). **Isolé.**

**3. Décision existante remise en question par les retours : pas de réglage de cadence, seulement
des durées en millisecondes.** La remise en question porte sur l'**affichage**, pas sur le
modèle : on peut garder les durées par image et montrer à côté leur équivalent en images par
seconde.
- Preuve : les fils d'aide Aseprite sur la cadence et les 60 fps cumulent plus de 70 000 vues ;
  « je ne comprends pas ce que veut dire milliseconde » (aseprite#496, forum 4764) ; R1230, R0103.
  **Signal fort** en volume de recherche, **moyen** en outils.

**4. Décision existante en partie remise en question : zoom à crans, ¼ au minimum (10
octobre).** Les retours **soutiennent** les crans entiers (un zoom fractionnaire déforme les
polices bitmap, R0949). Ils contestent seulement le **plancher** : un dessin de 1024 × 1024 cases
en 8×8 fait 8 192 pixels ; à ¼ il en occupe encore 2 048, donc « Ajuster » ne le montre pas en
entier (le code le dit : « a quarter even when the image still overflows »). Le dézoom trop court
est reproché ailleurs (R0934, R0248). **Signal moyen ; fait vérifié dans le code.**

**5. Décision existante remise en question par les retours : installateur non signé (11
octobre).** Windows affiche « éditeur inconnu ». Des utilisateurs craignent que Windows supprime le
fichier (R0919) ; la grappe compte 11 lignes sur 9 outils. Le refus de payer pour un logiciel
gratuit est compréhensible (Petmate, R1050), mais il a un coût de confiance. **Signal moyen.** C'est
une dépense : options en partie 5.

**6. Décision existante remise en question par les retours : banc de test Firefox et Safari écarté
« en écrivant, à réviser si besoin ».** Les éditeurs web se font reprocher des bugs propres à un
navigateur (R1129 Firefox, R1110 Firefox, R1148 Chrome et Safari, R0703 Brave). Maintenant que
l'application en ligne est un site public, la question se repose. **Signal moyen.**

**7. Décision existante remise en question par les retours : chaque double-clic ouvre une
nouvelle fenêtre (fenêtre unique écartée « en écrivant »).** Reproché à Aseprite (R0176, et un
ticket de 28 commentaires sur l'instance unique) ; avec plusieurs fenêtres, tes préférences
suivent la règle « la dernière qui écrit l'emporte ». Le code est déjà prêt à ouvrir dans la
fenêtre existante (« Nothing calls it yet »). **Signal faible à moyen.**

**8. Décision existante remise en question par les retours : suppression et réorganisation des
couleurs de palette, hors du lot 1c (3 octobre), jamais reprises.** La palette ne fait que
grandir. Avec la conversion qui ajoute 16 couleurs (ou N) par conversion, elle va enfler vite.
Les retours sur les palettes encombrées (R0353, R0481, R0812) et ta propre spec (anti-but
« palette qui explose ») vont dans le même sens. **Signal moyen ; risque de conception né de 8b.**

**9. Décision existante légèrement remise en question : aucune recherche dans la planche de
glyphes (3 octobre).** Avec 351 glyphes, c'est raisonnable. Après un import TTF de milliers de
glyphes, retrouver un caractère devient lent (R1059, R1153, R1026). Une alternative légère serait
de faire défiler les glyphes à la molette. **Isolé à moyen.**

**10. Décision existante légèrement remise en question : dans le navigateur, chaque
enregistrement crée un nouveau fichier « dessin (1).asciitect » et les exports partent sans
demander de nom.** Reproché à Lospec (R0761) et Piskel (R0719). **Faible.**

**Décisions que les retours confirment** (rien à changer) :
- **Thème sombre seul** : personne ne réclame un thème clair dans la base ; les plaintes portent
  sur le **contraste** du thème sombre (R0008, R0009, R1020). À surveiller : le contraste.
- **Aucun réseau, aucun compte, gratuit et libre** : c'est l'inverse exact de la douleur 13.
- **GIF exact sans réduction de couleurs** : l'inverse de la douleur « couleurs dégradées ».
- **Éditeur d'étiquettes de boucles et planche de sprites retirés** : les demandes viennent du
  jeu vidéo (moteurs, découpe, JSON). Le besoin non-jeu qui reste est modeste : lire ou exporter
  une partie de l'animation (R1357).
- **Formats de la scène (.ans, XBin) hors première version** : la demande est réelle mais propre à
  la scène ANSI, qui n'est pas ton public, et ces formats sont les plus bogués du corpus.
- **Téléphone exclu** : non repris ici.
- **Opacité des calques hors première version** : les éditeurs ASCII demandent surtout que les
  cases vides laissent voir dessous (R1452), ce que la superposition par case fait déjà.
- **Raccourcis modifiables gardés dans la première version** (5 d) : demandés dans au moins
  5 éditeurs ASCII ; les retours confirment ce choix.

### 4.4 P11 : la réponse sur les GIF à 10 ms

**Fait vérifié dans le code source des trois moteurs (octobre 2026)** :
- Chromium (Chrome, Edge, Discord et Slack de bureau) : un délai de 10 ms ou moins devient 100 ms.
- Firefox : un délai de 0 à 10 ms devient 100 ms.
- Safari (WebKit) : un délai de moins de 11 ms devient 100 ms.
- **20 ms est respecté par les trois.** La même règle vaut pour l'APNG et le WebP animé.
- Le GIF compte en centièmes de seconde : toute durée est arrondie à 10 ms près.
- À 60 Hz, une image de 20 ms reste affichée tantôt 16,7 ms, tantôt 33,3 ms : le rythme moyen est
  juste, le rythme instant par instant varie un peu.

**Ce que fait Asciitect aujourd'hui** (vu dans le code) : chaque délai est arrondi au plus proche
multiple de 10 ms, au moins 10 ms, avec le message « Timing adjusted to GIF's 10 ms steps
(minimum 10 ms) ». Un GIF à 10 ms jouera donc 10 fois trop lentement dans tous les navigateurs.
Autre effet : une animation à 15 ms par image devient 20 ms par image (+33 % sur la durée totale),
car l'arrondi ne reporte pas l'écart d'une image à la suivante.

Le scénario Edge prévu (partie 9.5, point 7) confirmera ce que le code montre déjà.

| Option | Pertinence | Simplicité | Risque | Pérennité |
|---|---|---|---|---|
| A. Garder 10 ms minimum | ★ | ★★★ (rien à faire) | Élevé : tout GIF très rapide joue 10 fois plus lentement presque partout | Faible |
| B. Minimum 20 ms, et le dire dans le message | ★★★ | ★★★ (une constante, un message, un test) | Faible : au plus 50 images par seconde | Bonne |
| C. B, plus report de l'écart d'arrondi d'une image à l'autre | ★★★ | ★★ | Faible : la durée totale reste juste, chaque image varie de 10 ms au plus | Très bonne |

**La décision est la tienne.** Si tu choisis B ou C, la vérification se fait sans toi : un test
lit les délais du GIF produit et vérifie qu'aucun n'est sous 20 ms et, pour C, que la durée totale
reste à 10 ms près de celle du dessin.

---

## 5. Recommandations hiérarchisées

★★★ = le plus pertinent. L'effort est une estimation : **S** = une journée environ, **M** =
quelques jours, **L** = une semaine ou plus. Chaque recommandation dit comment la vérifier sans
toi.

| | Recommandation | Effort | Risque | Appuis |
|---|---|---|---|---|
| ★★★ | 1. Copie de secours dans la version en ligne | M | Moyen | Douleur 4 ; R0687, R0688, R0691, R0773, R0791, R0693 |
| ★★★ | 2. GIF : minimum 20 ms (P11, ta décision) | S | Faible | Fait vérifié ; R1219, R1220, R0616 |
| ★★★ | 3. Timeline qui tient les longues animations, avant la conversion vidéo | M à L | Moyen | R0109, R0466, R0696, R0889 ; décision 8c |
| ★★★ | 4. Palette : retirer les couleurs inutilisées, avant la conversion | S à M | Faible | R0353, R0481, R0812 ; décision 8b |
| ★★★ | 5. Raccourcis attendus : Ctrl+Maj+Z, `+`, lecture, image suivante et précédente, pelure ; test avec AZERTY et cyrillique | S | Faible | R1028, R0031, R0627, R0266, R0707, R0913 |
| ★★★ | 6. Message clair quand la carte graphique ne suit pas | S à M | Faible | R0921, R1043, R1082, R1055 |
| ★★★ | 7. Intégrer à la traduction les pièges connus | Dans le lot | Faible | R0227, R0206, R0258, R1017, R0623 |
| ★★ | 8. Durées : montrer l'équivalent en images par seconde, modifier plusieurs images à la fois | M | Faible | R1230, R0103, R1235, R1238 |
| ★★ | 9. Formes et symétrie, dans le cadrage du lot 7a | M | Faible | R1120, R1519, R0910, R0979 |
| ★★ | 10. Retourner et pivoter la sélection, avec correspondance des glyphes | M | Moyen | R0741, R0952 |
| ★★ | 11. Coller un dessin ASCII venu d'ailleurs comme sélection à placer | S à M | Faible | R1022, R1201 |
| ★★ | 12. Pelure d'oignon réglable | S à M | Faible | R0111, R0516, R0619 |
| ★★ | 13. Calques : dupliquer, fusionner vers le bas | S | Faible | R0738, R0310 |
| ★★ | 14. Glisser-déposer un fichier sur la fenêtre du bureau | S | Faible | R0422, R1146 |
| ★★ | 15. Aide : F1 complet, page d'aide courte sur le site | S à M | Faible | R0915, R0916, R0519 |
| ★★ | 16. Dézoom sous ¼ pour que « Ajuster » montre tout | S | Faible | R0934, R0248 ; fait vérifié |
| ★★ | 17. Signature de l'installateur (dépense) | S + coût | Faible | R0919, R1050 |
| ★★ | 18. Banc de test Firefox (puis Safari) pour l'application en ligne | M | Faible | R1129, R1110, R1148 |
| ★ | 19. Palette : import et export (.gpl, Lospec) | S à M | Faible | R1065, R0861 |
| ★ | 20. Pipette « ce que je vois » en option | S | Faible | R1068, R0059 |
| ★ | 21. Export : choisir une image ou une plage ; dire l'encodage du TXT | S à M | Faible | R0560, R1316, R1128 |
| ★ | 22. Fenêtre unique au double-clic | S | Faible | R0176 |
| ★ | 23. Batterie de tests des points rares (partie 3) | S | Faible | R1087, R1086, R1084, R1176, R0623 |
| ★ | 24. Sites : respecter « moins d'animations » ; journal des versions public | S | Faible | R1080, R0229, R1000 |

### Détail des recommandations ★★★

**1. Copie de secours en ligne.** Aujourd'hui, un onglet qui plante ou se ferme perd le dessin.
Le stockage du navigateur peut garder une copie, comme le bureau toutes les 10 s, avec la même
fenêtre « Recover ».

| Option | Pertinence | Simplicité | Risque | Pérennité |
|---|---|---|---|---|
| A. Garder la décision (avertissement seul) | ★ | ★★★ | Élevé : la perte en ligne est la plainte n° 1 des éditeurs web | — |
| B. Copie de secours dans le stockage du navigateur, même fenêtre « Recover » qu'au bureau | ★★★ | ★★ (la logique de récupération existe déjà) | Moyen : ce stockage peut être vidé, il faut dire que c'est un filet et pas un fichier (leçon R0773, R0692) | Bonne |
| C. Réenregistrer le vrai fichier (Chrome et Edge seulement) | ★★ | ★ | Moyen : deux comportements selon le navigateur | Moyenne |

Vérification sans toi : le banc Edge ferme brutalement l'onglet en plein dessin, rouvre la page et
vérifie que « Recover » rend le même document.

**3. Timeline pour longues animations.** La conversion vidéo va produire des centaines d'images.
La timeline crée aujourd'hui un élément d'interface par image et par calque. Il faudrait qu'elle
ne dessine que ce qui est visible, et qu'elle défile bien à la molette et au pavé tactile.
Vérification sans toi : un test qui ouvre un dessin de 1 000 images et mesure le temps d'une
image d'interface.

**4. Palette : retirer les couleurs inutilisées.** Un bouton « retirer les couleurs inutilisées »
suffit, sans toucher au dessin. Vérification : test « après nettoyage, le rendu est identique au
pixel près et la palette ne contient que les couleurs utilisées ».

**5. Raccourcis attendus.** Ce sont des valeurs par défaut, compatibles avec l'écran de
remappage prévu (5 d). Vérification : la table est testée contre les doublons, et avec des
dispositions de clavier simulées (AZERTY, cyrillique).

**6. Message si la carte graphique ne suit pas.** Aujourd'hui, sans OpenGL 2 (bureau à distance,
vieux pilote), la fenêtre reste vide. Un message lisible (ou un fichier journal et une boîte
système) évite le « ça ne marche pas » silencieux. Vérification : lancement forcé en échec dans
`verify.ps1`.

**7. Traduction : les pièges connus.** Le contrôle déjà prévu (clé présente dans chaque langue)
répond à R0227. Ajouter : une police d'interface qui contient les caractères de chaque langue
choisie (R0206, R0258), un canevas qui reste gauche-à-droite (R1017), des raccourcis testés selon
la disposition du clavier (R0266, R0707), et des chemins de fichiers accentués (R0623).

### Signature de l'installateur (recommandation 17)

| Option | Pertinence | Simplicité | Risque | Pérennité |
|---|---|---|---|---|
| A. Ne pas signer ; expliquer l'alerte sur la page de téléchargement | ★ | ★★★ | Alerte « éditeur inconnu », peur du virus | Moyenne |
| B. Signature par un service de certificat (abonnement, prix à vérifier) | ★★★ | ★★ | Faible | Bonne, mais renouvellement à suivre |
| C. Passer par le Microsoft Store, qui signe lui-même | ★★ | ★ | Moyen : un canal de plus à maintenir | Bonne |

C'est une dépense : à toi de trancher.

### À laisser de côté pour l'instant

Son, scripts, étiquettes de boucles, planche de sprites, collaboration en temps réel, formats de
la scène : demandes réelles mais coûteuses, et surtout portées par le jeu vidéo ou la scène ANSI.
Le téléphone est exclu. Les images intermédiaires sont déjà décidées pour après la première
version (7b).

---

## 6. Limites de ce rapport

- La base est biaisée vers Aseprite et vers les outils qui ont un traqueur public ; Reddit est
  presque absent.
- Les 15 grandes douleurs sont un regroupement par mots-clés fait pour ce rapport : quelques
  grappes peuvent être mal rangées. Les 263 grappes d'origine restent la référence.
- L'état d'Asciitect vient de l'inventaire du 16 octobre (lecture du code, application non lancée)
  et de tes décisions écrites des 16 et 17 octobre. Ce qui touche à l'apparence et à la fluidité
  n'a pas été observé. `verify.ps1` n'a pas été relancé sous Windows depuis la session santé.
- Les efforts sont des estimations, pas des devis.
- Aucun utilisateur extérieur n'a encore essayé Asciitect : la meilleure source de reproches à
  venir sera la sienne.
