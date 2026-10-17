# Reproches des utilisateurs : éditeurs ASCII dans le navigateur et outils d'animation ASCII (état au 16 octobre 2026)

Complément de l'audit du 2026-10-10 (`Audit concurrentiel éditeurs ASCII/`). Les tickets et commentaires déjà cités là-bas sont exclus : ASCII Motion #1, 2, 3, 8, 11, 14, 21, 24, 37, 39, 50, 51, 62, 67, 69, 74, 92 (contexte), 96, 99, 123, 145, 162-167 ; asciiflow #58, 60, 85, 90, 238, 241, 319 ; MonoSketch #374, 586, 601, 608 ; Durdraw #4, 10, 17, 47, 59, 66 ; et les 109 commentaires HN déjà cités. Les 136 lignes de la base sont dans `base/ascii_web_animation.jsonl`, une plainte distincte par ligne. Le fichier ne contient pas de BOM, et chaque ligne a été relue avec Python (15 champs, valeurs autorisées respectées).

Sources principales : l'API GitHub (`gh`, en lecture seule), l'API HN Algolia (fils complets de 26 publications), et une seule requête PullPush avant blocage. « (ancien) » signale un élément antérieur à 2023, gardé parce que le problème est probablement toujours là. Les citations sont en version originale, en 15 mots au plus.

## 1. Ce qui casse pour les utilisateurs d'éditeurs ASCII dans le navigateur

### Takeaway
Le plus gros point de casse est **sortir le dessin de l'outil** : copier-coller, raccourcis en conflit avec le navigateur, export qui diffère de l'écran, encodage annoncé comme « ASCII » mais en UTF-8. Viennent ensuite les **comportements propres au navigateur** (Firefox, Safari, macOS, mobile, limites de taille des canvas) et les refontes d'interface qui retirent des outils familiers. La perte de travail est rare mais grave quand elle arrive : changer d'outil annule une édition, ou un export écrase le projet.

### Cited Findings

**Copier, coller et sortir le texte (très fréquent)**
- MonoSketch : le raccourci Cmd+Maj+C est déjà pris par le navigateur Dia, et aucun bouton visible ne copie le texte : « I can't get the the drawn diagram out of the tool for use elsewhere » (2026-05-06). Le mainteneur renvoie vers « Export Text » — [MonoSketch #686](https://github.com/tuanchauict/MonoSketch/issues/686)
- MonoSketch : « ctrl+C copies the json representation of the selected objects » ; il faut connaître Ctrl+Maj+C pour avoir le texte (2026-02-13) — [HN 47002706](https://news.ycombinator.com/item?id=47002706)
- asciiflow sur macOS : Cmd+C ne copie rien, seul Ctrl+C marche (fermé 2026-05) — [asciiflow #366](https://github.com/lewish/asciiflow/issues/366). Sous macOS Tahoe, avec Safari et Firefox : « copy was also greyed out in the edit menu » (2025-12) — [asciiflow #338](https://github.com/lewish/asciiflow/issues/338)
- asciiflow : l'export « Extended » produit des traits U+2500 en UTF-8 : « got 0xE29480 which is definitely not ASCII » (2025-08-27). Les options s'appellent « ASCII Basic » et « ASCII Extended » — [HN 45042703](https://news.ycombinator.com/item?id=45042703)
- (ancien) asciiflow : « My diagram looks great on screen but when I try to export it gets mangled ». Des caractères invisibles restent après des copies de formes (r=7, c=15, 2021) — [asciiflow #185](https://github.com/lewish/asciiflow/issues/185)
- ASCII Drawing Board : le pinceau par défaut utilise des caractères décoratifs. Un utilisateur demande l'ASCII imprimable 32-126, « from which the output would work in more places ». L'auteur refuse — [HN 45482454](https://news.ycombinator.com/item?id=45482454)
- Vidéo vers ASCII : « I thought the point of ASCII art was that it could be exported into Notepad. » (2024-08-29, avis contesté dans le fil) — [HN 41391860](https://news.ycombinator.com/item?id=41391860)

**Rendu différent selon la machine, le navigateur et la police (récurrent)**
- asciiflow : « I still haven't figured out how to get browsers to render the monospace fonts correctly » (2024-03-09) — [HN 39653492](https://news.ycombinator.com/item?id=39653492)
- MonoSketch : les retours à la ligne d'une zone de texte disparaissent sous Firefox, et le mainteneur ne le reproduit pas sous Chrome (r=2, 2026-03) — [MonoSketch #685](https://github.com/tuanchauict/MonoSketch/issues/685)
- asciiflow : sous Firefox, taper `'` ou `/` ouvre la recherche rapide. Le problème était déclaré corrigé en février 2026, mais il a encore été vu en juin 2026 avec Firefox 151 (r=6) — [asciiflow #202](https://github.com/lewish/asciiflow/issues/202)
- Glyph Drawing Club : l'export PNG d'un grand canevas échoue sous Chrome et Safari, mais pas sous Firefox (2026-02-27) — [GDC #49](https://github.com/hlotvonen/glyph-drawing-club/issues/49)
- ASCII Drawing Board : l'espacement fixe ne suit pas le curseur, même avec le pinceau par défaut, sous Firefox Windows (2025-10-06) — [HN 45486470](https://news.ycombinator.com/item?id=45486470), [HN 45491957](https://news.ycombinator.com/item?id=45491957)
- MonoSketch : le correcteur orthographique du navigateur souligne en rouge chaque étiquette (« GND », « uF ») — [HN 47002792](https://news.ycombinator.com/item?id=47002792)
- Rapport hauteur/largeur des cellules : asciiflow reçoit une demande de cellules carrées « to create layouts with 1:1 accuracy », le 2026-10-13, donc **après l'audit précédent** — [asciiflow #374](https://github.com/lewish/asciiflow/issues/374). MonoSketch reçoit une demande de pointillés compensés « for the taller character height of vertical segments » (2026-09-30) — [MonoSketch #688](https://github.com/tuanchauict/MonoSketch/issues/688)
- Caractères difficiles : l'antislash ne se sélectionne pas dans la palette d'ASCII Art Paint ([#2](https://github.com/Kirilllive/ASCII_Art_Paint/issues/2)). Un caractère combinant s'affiche autrement dans l'éditeur que dans un champ texte ([#5](https://github.com/Kirilllive/ASCII_Art_Paint/issues/5)). asciiflow ne permet pas les emoji : « have to add emojis in my IDE after I draw the diagram » ([#339](https://github.com/lewish/asciiflow/issues/339))

**Perte de travail, fichiers et ouverture**
- ASCII Motion : « switches to another tool without hitting the apply button, the work is lost ». C'est l'outil ASCII Box ; corrigé en avril 2026 — [#110](https://github.com/CameronFoxly/Ascii-Motion/issues/110)
- ASCII Motion : après une mise à jour, la fenêtre de connexion ne s'ouvrait plus, ce qui bloquait les projets en ligne (2026-10-08, corrigé le jour même, avec un test ajouté au déploiement). C'est le deuxième incident de connexion après #74 — [#172](https://github.com/CameronFoxly/Ascii-Motion/issues/172)
- ASCII Art Paint plante sur un fichier texte d'environ 1 Mo : « If i try to load a 1000 KB map.txt into the program it snaps » — [#6](https://github.com/Kirilllive/ASCII_Art_Paint/issues/6)
- asciiflow : l'appli Electron « is unmaintained and out of date ». Une version installable hors ligne (PWA) est demandée (r=2, 2026-02) — [#346](https://github.com/lewish/asciiflow/issues/346). (ancien) La sauvegarde Google Drive a été coupée par Google, « not been verified yet by Google » (r=19) — [#118](https://github.com/lewish/asciiflow/issues/118). (ancien) Des utilisateurs veulent des fichiers locaux versionnés dans git ; seul le stockage du navigateur leur a été proposé — [#37](https://github.com/lewish/asciiflow/issues/37)
- MonoSketch : le format JSON plaît parce qu'il se versionne, mais il manque un outil en ligne de commande pour le rendre en texte dans une chaîne de documentation — [#684](https://github.com/tuanchauict/MonoSketch/issues/684)

**Refontes d'interface et outils retirés (récurrent pour asciiflow en 2025-2026)**
- L'outil main a été retiré : « The hand you could use to drag the screen around. » (r=3). Le mainteneur reconnaît que le défilement et le zoom ne conviennent pas à tous, notamment au pavé tactile — [#334](https://github.com/lewish/asciiflow/issues/334)
- Il n'y a plus de gomme en pinceau : « Select+delete can only clear a rectangle » (2026-07) — [#371](https://github.com/lewish/asciiflow/issues/371). Les icônes d'outils ont disparu ([#372](https://github.com/lewish/asciiflow/issues/372)). La barre horizontale est trop longue ([#370](https://github.com/lewish/asciiflow/issues/370)). Retour arrière ne marche plus après un changement de mode ([#373](https://github.com/lewish/asciiflow/issues/373))
- Vitesse de dessin : MonoSketch reçoit une demande de touches 1 à 5 et d'un verrouillage d'outil comme dans Excalidraw ([HN 47004472](https://news.ycombinator.com/item?id=47004472)) et de la duplication par Alt+glisser ([#682](https://github.com/tuanchauict/MonoSketch/issues/682)). asciiflow reçoit des demandes de raccourcis vim ([HN 43566111](https://news.ycombinator.com/item?id=43566111)) et de dessin sans souris ([HN 45041136](https://news.ycombinator.com/item?id=45041136))
- Fonctions cachées : la conversion d'image d'ASCII Art Paint n'est découverte qu'en déposant l'image sur la fenêtre ([#8](https://github.com/Kirilllive/ASCII_Art_Paint/issues/8)). Un panneau de réglages passe inaperçu dans un convertisseur vidéo ([HN 41393092](https://news.ycombinator.com/item?id=41393092))

**Couleur et export**
- asciiflow : « use colors for text and lines and later export them using ANSI escape codes » (2025-12). Un utilisateur a forké l'outil avec une IA pour l'ajouter. Le mainteneur rappelle que le texte brut ne porte pas de couleur. Un autre propose la couleur comme calque séparé du texte — [#336](https://github.com/lewish/asciiflow/issues/336)
- ASCII Motion : une couleur hexadécimale est modifiée par un arrondi RGB vers HSV (#4B4646 devient #4A4545) — [#70](https://github.com/CameronFoxly/Ascii-Motion/issues/70)

**Performance sur les grandes grilles**
- ascdraw (auteur) : « Number of cells on screen matters: rendering 80x80 is not a problem. » Le coût vient au dézoom vers 1000x1000 — [HN 49018989](https://news.ycombinator.com/item?id=49018989)
- ascii.rest : « The framerate is super low on my phone on the front page. » — [HN 49995284](https://news.ycombinator.com/item?id=49995284)

### Inferences
- Pour Asciitect, la copie doit donner le texte attendu partout, par un bouton visible et pas seulement par un raccourci. L'encodage exact (ASCII 7 bits, CP437, UTF-8) doit être affiché au moment de l'export, et l'export doit sortir du même modèle que l'écran. Ces trois points se testent sans intervention humaine, en comparant la sortie à des fichiers de référence.
- Dans le navigateur, il faut tester Firefox à part : texte multiligne, touches `'` et `/`, raccourcis Cmd sur macOS. Il faut aussi prévoir les limites de taille de canvas pour l'export PNG ou GIF d'un grand projet.
- Ne jamais annuler une édition en cours quand on change d'outil : l'appliquer et l'inscrire dans l'historique d'annulation, comme l'a choisi ASCII Motion.

### Gaps
- Aucun retour exploitable sur le rendu dans Discord, Slack ou GitHub après collage (tabulations, espaces en fin de ligne) dans les sources lues. Le sujet reste couvert par la section 8 de l'audit précédent.
- Aucune donnée chiffrée de performance (cellules, images par seconde) pour un éditeur web, à part la remarque d'ascdraw.
- Les liens de partage ne génèrent presque pas de plaintes nouvelles. Seuls apparaissent l'hébergement d'ascii.rest ([#43](https://github.com/bas3line/ascii/issues/43)) et la dépendance à Google Drive.

## 2. Reproches propres à l'animation

### Takeaway
Les utilisateurs se heurtent à quatre problèmes. Ils veulent **sortir l'animation dans un format qui reste fidèle** : un GIF qui boucle, des blocs sans jours entre les cellules, des emoji et du braille bien rendus, des frames en texte, et du MP4/WebM/SVG que les outils GIF refusent. Ils veulent **une gestion du temps prévisible** (pause sur la dernière frame, longs délais, cumul d'arrondis). Ils doivent **lire l'animation hors de l'éditeur** : lecteur autonome, petit terminal, web avec mouvement réduit. Et ils doivent **piloter l'éditeur par script ou agent sans que l'état diverge**. Beaucoup demandent un outil de *création* là où il n'existe que des lecteurs ou des bibliothèques.

### Cited Findings

**Export GIF, vidéo et texte**
- agg : « Caracters that should take 100% of the cell width are only taking 99% ». Des lignes de jour apparaissaient dans l'art en blocs. Corrigé en 1.8.0 en dessinant les blocs comme de la géométrie alignée sur la cellule (2026-04/05) — [agg #108](https://github.com/asciinema/agg/issues/108). Ce correctif a créé une autre incohérence : « ■ U+25A0 is rendered as synthetic full-cell geometry instead of a font glyph » (ouvert, 2026-07) — [agg #119](https://github.com/asciinema/agg/issues/119)
- agg : les GIF ne bouclaient plus, et il fallait « use ImageMagick (`mogrify -loop 0 <gif>`) to add looping » (2023) — [#36](https://github.com/asciinema/agg/issues/36). Le braille était remplacé par « ? » (2026-03, corrigé en 1.8.1) — [#105](https://github.com/asciinema/agg/issues/105). Les emoji étaient absents (r=4, c=14) — [#65](https://github.com/asciinema/agg/issues/65). Des emoji comptés sur une colonne au lieu de deux décalaient les lignes — [#115](https://github.com/asciinema/agg/issues/115). Des pixels blancs apparaissaient dans les coins — [#91](https://github.com/asciinema/agg/issues/91). La police de secours ne se contrôle pas — [#31](https://github.com/asciinema/agg/issues/31)
- Refus des auteurs : pour le MP4/WebM, « This is a non-goal. », il faut passer par ffmpeg (2025) — [agg #89](https://github.com/asciinema/agg/issues/89). Pour le SVG animé, « focused on GIF only », alors que svg-term-cli n'est plus maintenu — [agg #49](https://github.com/asciinema/agg/issues/49). (ancien) gif-for-cli lit l'animation mais ne l'exporte pas en GIF ou MP4 (r=7) — [#1](https://github.com/google/gif-for-cli/issues/1). Un fond transparent devient blanc — [#25](https://github.com/google/gif-for-cli/issues/25)
- Frames en texte : la conversion d'asciinema en texte s'arrête au dernier effacement d'écran (« truncated », ouvert, 2026) — [asciinema #739](https://github.com/asciinema/asciinema/issues/739). (ancien) Un animateur range ses frames en fichiers texte séparés pour les rejouer en JavaScript — [octobanana/asciimation #3](https://github.com/octobanana/asciimation/issues/3). Un convertisseur vidéo reçoit la question « is there anyway to export to text with escape codes? » — [HN 41389872](https://news.ycombinator.com/item?id=41389872)
- Poids des fichiers : l'auteur de Tattoy « can seem to get they're filesizes down » pour ses GIF et WebP de démo. Il passe à la vidéo, qui s'ouvre en plein écran sur iOS sans l'attribut `playsinline` — [HN 44275937](https://news.ycombinator.com/item?id=44275937), [HN 44273651](https://news.ycombinator.com/item?id=44273651)
- (ancien) Le rendu de Terminalizer échoue sur de nombreuses configurations Linux (#79 r=21, #96 r=14, #90 r=14), et le projet est jugé abandonné (#189 r=13 ; #248 en 2025, installation impossible sur Apple Silicon) — [#96](https://github.com/faressoft/terminalizer/issues/96), [#189](https://github.com/faressoft/terminalizer/issues/189). asciicast2gif est très lent (r=4, c=16) — [#51](https://github.com/asciinema/asciicast2gif/issues/51)

**Temps, boucle et lecture**
- (ancien) asciicast2gif : « Option to add a delay to the last frame » — [#76](https://github.com/asciinema/asciicast2gif/issues/76). Même besoin que Durdraw #59, déjà cité.
- Durdraw : un long délai de frame (jusqu'à deux minutes) bloque la sortie de la visionneuse (2025, corrigé) — [#96](https://github.com/durdraw/durdraw/issues/96). Les .dur ne se lisent que dans Durdraw, qui exigeait 80 colonnes, ce qui empêchait d'agrandir la police pour filmer — [#60](https://github.com/durdraw/durdraw/issues/60)
- Durdraw : « edits made while an animation is playing are applied to all frames ». Ce comportement est apprécié mais n'était pas documenté — [#64](https://github.com/durdraw/durdraw/issues/64)
- (ancien) agg : la durée du GIF différait de celle de l'enregistrement, car la limite des temps morts était ignorée — [#5](https://github.com/asciinema/agg/issues/5). asciinema : un utilisateur craignait un cumul d'arrondis des délais à la milliseconde. Fausse alerte (deltas en nanosecondes), mais « a very easy mistake to make » — [#712](https://github.com/asciinema/asciinema/issues/712)
- Terminal Text Effects : « the slower ones would probably become tedious real quick » — [HN 40504833](https://news.ycombinator.com/item?id=40504833). Un effet ne s'anime pas comme dans la démo — [HN 40505903](https://news.ycombinator.com/item?id=40505903)

**Animation intégrée au web (sujet chaud en octobre 2026)**
- ascii.rest est une bibliothèque d'animations ASCII pour pages web, à 474 points sur HN le 2026-10-07. Son dépôt [bas3line/ascii](https://github.com/bas3line/ascii) compte environ 893 étoiles neuf jours après sa création. Plaintes relevées :
  - mouvement réduit : « I see nothing being animated because my system is set to prefer reduced motion » ([HN 49995481](https://news.ycombinator.com/item?id=49995481)) ;
  - rien ne s'anime sur Mac ([HN 49996280](https://news.ycombinator.com/item?id=49996280)) ;
  - lignes mélangées ([HN 49995351](https://news.ycombinator.com/item?id=49995351)) ;
  - spinners « vibrating extremely angrily » ([HN 49996303](https://news.ycombinator.com/item?id=49996303)) ;
  - « the webpage doesn't have the ASCII in it.  It's images. » ([HN 50004872](https://news.ycombinator.com/item?id=50004872)) ;
  - rejet d'animations générées par IA ([HN 49996577](https://news.ycombinator.com/item?id=49996577)) ;
  - et surtout : « It would be awesome to be able to create these. » ([HN 49996444](https://news.ycombinator.com/item?id=49996444)).
- Asciline (vidéo ASCII, 2026-06) : « web browsers don't natively support .ans inside <canvas> without Ansilove.js or Xterm.js hacks » ([HN 48544775](https://news.ycombinator.com/item?id=48544775)). « always the same chars ... only colouring tags change » ([HN 48540260](https://news.ycombinator.com/item?id=48540260)). Le README est jugé « heavily vibed » ([HN 48540600](https://news.ycombinator.com/item?id=48540600))
- Terminal Text Effects : « Non fixed width font would fail all over the places with quirks of css. » — [HN 40507486](https://news.ycombinator.com/item?id=40507486). Un ancien artiste ANSI : « could make exportable animations for all my BBS needs » — [HN 40507797](https://news.ycombinator.com/item?id=40507797)

**Pilotage par script ou agent (nouveau en 2026)**
- ASCII Motion avec MCP : au moins quatre tickets d'un même utilisateur (2026-03 et 2026-08) décrivent des outils qui renvoient « succès » sans effet visible :
  - collage perdu après un changement de frame ([#154](https://github.com/CameronFoxly/Ascii-Motion/issues/154)) ;
  - état serveur divergent du canevas ([#153](https://github.com/CameronFoxly/Ascii-Motion/issues/153)) ;
  - import d'image vide ([#152](https://github.com/CameronFoxly/Ascii-Motion/issues/152)) ;
  - exports vides après une mise à jour ([#91](https://github.com/CameronFoxly/Ascii-Motion/issues/91), c=9).

  Il demande aussi un aperçu ANSI, car l'agent « works essentially blind » ([#155](https://github.com/CameronFoxly/Ascii-Motion/issues/155)). Tout est corrigé en v2.2.0 par des commandes sérialisées et acquittées.

**Gestion des frames et de la timeline**
- ASCII Motion : la boîte « Renommer » d'un bloc de frames est inutilisable à la souris — [#111](https://github.com/CameronFoxly/Ascii-Motion/issues/111)
- (ancien) Glyph Drawing Club : « Frames with onion skin (to make animation) » est ouvert depuis 2019 — [#15](https://github.com/hlotvonen/glyph-drawing-club/issues/15)
- Débutants : « everyone has a million different suggestions for which coding language ». Ce débutant cherche à faire de l'animation générative sans image source, et le web ne lui parle que de conversion (r/ASCII, 2026-07-30, score 5, source PullPush) — [Reddit](https://www.reddit.com/r/ASCII/comments/1vadlo3/how_to_make_generative_andor_procedural/)
- Bricolage : chaîne ffmpeg, convertisseur et boucle shell pour transformer une vidéo en frames ASCII (2026-06) — [exercises-dataset #14](https://github.com/hasaneyldrm/exercises-dataset/issues/14)

### Inferences
- **Pour la question P11 (GIF de 10 ms)** : l'erreur de cumul d'arrondis ([asciinema #712](https://github.com/asciinema/asciinema/issues/712)) et la plainte sur la durée totale ([agg #5](https://github.com/asciinema/agg/issues/5)) montrent que les utilisateurs remarquent un décalage de durée totale. Quantifier les délais au centième de seconde du GIF en reportant le reste d'une frame à l'autre évite ce cumul. Aucune source lue ne parle du ralentissement d'Edge sur les délais courts.
- Les jours entre blocs pleins et la taille incohérente de ■ ([agg #108](https://github.com/asciinema/agg/issues/108) et [#119](https://github.com/asciinema/agg/issues/119)) montrent un vrai dilemme pour un export d'art texte en image : dessiner la géométrie des cellules ou suivre la police. Le choix doit être cohérent et vérifiable par des images de référence.
- Personne ne fournit à la fois les **frames en texte**, un **GIF fidèle**, de la **vidéo**, et un **composant web autonome** qui respecte `prefers-reduced-motion` et reste du texte copiable. Chaque outil en fait un ou deux, et le reste est refusé (agg) ou bricolé (ffmpeg). ascii.rest prouve une forte demande d'animations ASCII pour le web, et ses lecteurs demandent un outil de création.
- Le pilotage par agent IA (MCP) est un nouveau segment d'usage. Sa première exigence est une seule source de vérité, avec des opérations acquittées.

### Gaps
- Pelure d'oignon, réglages de boucle et cadence dans ASCII Motion : rien de nouveau depuis l'audit précédent.
- Aucune plainte trouvée sur l'animation de Playscii ou sur les tailles de fichier ANSI animé. Les pages itch.io n'ont pas été relues (403 lors de l'audit précédent).
- Aucun fil de game jam ASCII avec plaintes précises dans les sources accessibles.

## 3. Reproches rares mais précis

### Takeaway
Plusieurs points uniques sont directement transposables à Asciitect. Ils touchent aux réglages fantômes entre outils, à une couleur modifiée par arrondi, à l'interprétation automatique du texte, à un format de projet migré sans test, et à un export qui écrase silencieusement le fichier maître.

### Cited Findings
- ASCII Motion : les réglages d'effilement de la Bézier restent actifs sur rectangle et ellipse, mais « the user cannot remove or change the taper values » — [#109](https://github.com/CameronFoxly/Ascii-Motion/issues/109)
- (ancien) asciiflow : un « v » tapé devient « ^ » à la réouverture (r=8, doublons #55, #103, #109) — [#52](https://github.com/lewish/asciiflow/issues/52). Deux boîtes côte à côte fusionnent leurs bords (r=5, plus #272 r=8) — [#199](https://github.com/lewish/asciiflow/issues/199)
- Durdraw : enregistrer en .ans a écrasé le .dur, « I wasn't expecting it to overwrite the old file ». L'auteur conseille de garder un .dur maître — [#72](https://github.com/durdraw/durdraw/issues/72). Un ANSI 256 couleurs se rouvre en gris ([#123](https://github.com/durdraw/durdraw/issues/123)). Des couleurs se décalent là où des caractères larges ont été utilisés ([#61](https://github.com/durdraw/durdraw/issues/61)). Un ANSI 16 couleurs chargé après le mode 256 a de mauvaises couleurs ([#142](https://github.com/durdraw/durdraw/issues/142), 2026-09). Le binaire plantait après le renommage d'une clé du format ([#131](https://github.com/durdraw/durdraw/issues/131)). La gomme était décalée d'une cellule ([#116](https://github.com/durdraw/durdraw/issues/116))
- MonoSketch : des espaces posés sur une ligne la trouent en pointillés (espace opaque ou transparent ?) — [#299](https://github.com/tuanchauict/MonoSketch/issues/299)
- asciinema-player (ancien) : la barre de contrôle cachait la dernière ligne, « often the most important » (r=9, doublons #130 et #153) — [#90](https://github.com/asciinema/asciinema-player/issues/90)
- Licences absentes qui bloquent forks et hébergement : ASCII Art Paint ([#7](https://github.com/Kirilllive/ASCII_Art_Paint/issues/7)) et lvllvl ([#1](https://github.com/jaammees/lvllvl/issues/1)). Le cœur libre d'ASCII Motion importait du code premium fermé ([#92](https://github.com/CameronFoxly/Ascii-Motion/issues/92))
- fetch (logo ASCII 3D animé) : des caractères larges (kana) pour l'ombrage cassent la mise en forme — [#88](https://github.com/areofyl/fetch/issues/88)

### Inferences
- Plusieurs points relèvent de la conception, pas du correctif ponctuel : un paramètre partagé doit être visible partout où il agit ; une couleur doit être stockée exactement et arrondie seulement à l'affichage ; le texte saisi ne doit jamais être réinterprété ; chaque migration de format doit avoir un test ; un export ne doit jamais remplacer le fichier projet sans prévenir.

### Gaps
- Product Hunt : la recherche n'a trouvé que des miroirs (hunted.space) d'outils de conversion à très faible audience. Ces commentaires n'ont pas été lus.
- Reddit : PullPush a répondu « Rate limit exceeded » et indique ne pas fournir de collecte gratuite pour les agents. Je n'ai donc pas insisté. reddit.com renvoie 403, et WebFetch ne peut pas lire old.reddit.com. Les fils r/ASCII, r/asciiart, r/proceduralgeneration et r/webdev n'ont pas pu être lus au-delà d'une liste de titres. **C'est le principal trou de cette recherche.**
- asciiflow, MonoSketch et ASCII Motion n'ont presque pas de tickets postérieurs au 2026-10-10 : seul asciiflow #374 date du 2026-10-13.
- Les tickets fermés sans explication sont marqués « inconnu » plutôt que « corrigé ».
