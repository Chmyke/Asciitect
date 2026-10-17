# Reproches et demandes des utilisateurs d'Aseprite (GitHub officiel + forum community.aseprite.org)

État au 16 octobre 2026. Base structurée : `base/aseprite_officiel.jsonl` (230 lignes, une plainte distincte par ligne, toutes les citations vérifiées mot pour mot contre le texte récupéré par l'API).

Méthode, en bref : requêtes GET `gh api` (recherche triée par 👍 pages 1-3, par commentaires pages 1-2, `reason:"not planned"`, label `wontfix`, 18 recherches par thème, lecture des corps et des commentaires de l'équipe pour ~85 issues) ; API JSON Discourse du forum (top « all time » et « yearly » des catégories Features, Bugs, Help ; ~80 fils lus avec les réponses de l'équipe) ; notes de version GitHub de v1.3 (2023-11) à v1.3.18.6 (2026-09). Tout est « brut » (lu via API), aucun outil de résumé.

Avertissements utiles au rédacteur :
- Le signal GitHub d'Aseprite est **faible en valeur absolue** : l'issue la plus votée a 101 👍 (#977, tilemaps). Le tri par commentaires est dominé par des problèmes de compilation. Le dev dit trier ses priorités au nombre de 👍 ([#1365](https://github.com/aseprite/aseprite/issues/1365), [#1230](https://github.com/aseprite/aseprite/issues/1230)).
- Seules **10 issues** sont fermées « not planned », presque toutes sans intérêt produit. Les vrais refus passent par des commentaires.
- Le forum a vieilli : les fils « top » datent surtout de 2017-2022. Ceux de 2025-2026 font des dizaines ou centaines de vues, contre des dizaines de milliers avant. Le top des vues mesure donc surtout ce que les débutants cherchent sur Google.
- Le modèle de version d'Aseprite : une fonction arrive en `vX-beta` puis passe en stable plus tard (ex. outil texte en v1.3.11-beta1, 2024-11 ; stable vers v1.3.14, 2025-06 : je l'ai **déduit** de la suite des notes, sans le vérifier sur un changelog stable).

## 1. Issues GitHub les plus votées et les plus commentées : ce qu'elles demandent et ce qu'elles sont devenues

### Takeaway
Les demandes les plus votées portent sur la structure de travail (tilemaps, panneaux déplaçables, masques de calque, isométrie, audio, Wayland, slices, APNG, déformation libre) plus que sur des bugs. Les deux premières (tilemaps, docking) ont été livrées. Masques/écrêtage, isométrie, audio, tweening, APNG et déformation libre restent ouverts depuis 2014-2017. Aucun refus net sur ces gros sujets. Les refus explicites touchent des points précis : format de fichier, icônes du thème sombre, double sauvegarde, licence.

### Cited Findings
**Top par 👍 (open + closed), avec le statut :**
- #977 Éditeur de tilemaps : 👍 101, 103 commentaires. Livré en v1.3 (2023-11), mais l'issue reste ouverte (jalon v1.3.x-review) pour les extensions (tuiles isométriques, etc.). Le dev, en 2020, sur la difficulté : il faut créer quelque chose qui « feels right ». — [#977](https://github.com/aseprite/aseprite/issues/977)
- #518 Rendre tous les panneaux ancrables, déplaçables et redimensionnables : 👍 58, ouverte de 2014 à 2025. Livré en v1.3.16-beta1 (2025-09), stable v1.3.16 (2025-12-10). En 2021, le dev excluait les fenêtres flottantes car « too much code that depends on the main window ». La suite (fenêtres flottantes au détachement) est dans [#5327](https://github.com/aseprite/aseprite/issues/5327) (v1.4-beta1). — [#518](https://github.com/aseprite/aseprite/issues/518), [notes v1.3.16-beta2](https://github.com/aseprite/aseprite/releases/tag/v1.3.16-beta2)
- #459 Calques masques + verrou des pixels transparents : 👍 53, **ouvert depuis 2014**. — [#459](https://github.com/aseprite/aseprite/issues/459)
- #720 Outils isométriques : 👍 41, 24 commentaires, ouvert (v1.4-beta1). Un patch de grille iso était en revue en 2024-10. Un utilisateur a acheté le logiciel pour l'iso sans savoir qu'il n'y avait rien. — [#720](https://github.com/aseprite/aseprite/issues/720)
- #70 Audio (lip-sync) : 👍 28, ouvert depuis 2012. « Nobody is working on this » (2026-07) malgré les brouillons #5347/#5683. — [#70](https://github.com/aseprite/aseprite/issues/70)
- #3448 Wayland : 👍 26. 2022 : « no plans in the short term ». 2026-02 : « We'll try to give more priority to Wayland now ». — [#3448](https://github.com/aseprite/aseprite/issues/3448)
- #645 Exporter la sélection : 👍 24, corrigé en v1.3-beta21 (2022). — [#645](https://github.com/aseprite/aseprite/issues/645)
- #721 Outil Slice : 👍 22. En 2026, les slices par frame sont **retirées** (#5580) au profit d'un futur calque « hitbox » ; deux fils du forum s'en plaignent. — [#721](https://github.com/aseprite/aseprite/issues/721), [t/28777](https://community.aseprite.org/t/28777)
- #246 APNG : 👍 22, ouvert depuis 2013. Le dev attend une implémentation libpng officielle. — [#246](https://github.com/aseprite/aseprite/issues/246)
- #2184 Rectangle arrondi : 👍 22, livré en v1.3.17 (2026-02). — [#2184](https://github.com/aseprite/aseprite/issues/2184), [notes v1.3.17-beta2](https://github.com/aseprite/aseprite/releases/tag/v1.3.17-beta2)
- #1437 Déformation libre (coins/perspective) : 👍 22, ouvert. Les utilisateurs passent par PixiEditor ou After Effects. — [#1437](https://github.com/aseprite/aseprite/issues/1437)
- #131 Importer une image comme calque : 👍 19, livré en v1.3.11-beta1 (dépôt sur la timeline, Windows et macOS seulement). — [#131](https://github.com/aseprite/aseprite/issues/131), [notes v1.3.11-beta1](https://github.com/aseprite/aseprite/releases/tag/v1.3.11-beta1)
- Autres demandes ouvertes notables : polices bitmap #1472 (👍 15), calque de référence #1321 (👍 18), formes de pinceau #175 (👍 18), espacement de grille #2524 (👍 18), extensions #1403 (👍 16), dessiner pendant la lecture #1320 (👍 15), ratios de pixel libres #1489 (👍 11, 24 commentaires), tweening #96 (👍 11), sauvegarde de session avec historique #1324 (👍 11), verrouiller des frames #1230 (👍 11), OkLCH #5398 (👍 14, 2025), JPEG XL #4682 (👍 16, 2024). — [recherche par 👍](https://github.com/aseprite/aseprite/issues?q=is%3Aissue+sort%3Areactions-%2B1-desc)

**Top par commentaires, hors compilation :**
- #5028 Lenteur sous Linux, 40 commentaires (2025, ouvert). Correctif du redimensionnement annoncé pour v1.3.19-beta1, et rendu par tuiles/GPU expérimental pour v1.4. — [#5028](https://github.com/aseprite/aseprite/issues/5028)
- #4799 Curseur bloqué sur macOS (34) et #4681 désélection de l'interface sur macOS (31). Corrigés en v1.3.14 ; la cause venait d'applis tierces (NotchNook, BetterDisplay). — [#4681](https://github.com/aseprite/aseprite/issues/4681)
- #3176 Tablette/stylet sous Linux (30) : contourné par `x11_stylus_id` dans aseprite.ini. — [#3176](https://github.com/aseprite/aseprite/issues/3176)
- #920 Replier les tags (30, rouverte en 2023). — [#920](https://github.com/aseprite/aseprite/issues/920)
- #477 Instance unique sous Linux (28). Le dev, en 2025 : basse priorité « given the low number of users we have on Linux ». — [#477](https://github.com/aseprite/aseprite/issues/477)
- #1741 Remplacer une couleur sur une animation RVB (21) ; #1385 conversion RVB→indexé (20) ; #2002 édition multi-cels (18) ; #1731 palette par frame dans les GIF (16). — [#1741](https://github.com/aseprite/aseprite/issues/1741), [#2002](https://github.com/aseprite/aseprite/issues/2002)
- #1242 Changement de licence (41 commentaires, 2016, ancien) et #2093 double licence : « no plans to change the license in the short-term ». — [#2093](https://github.com/aseprite/aseprite/issues/2093)

**Refus et contre-arguments de l'équipe :**
- #183 Refonte du format .aseprite en zip/XML : fermée « not planned » le **2026-10-06**, car « too many external tools depend on `.aseprite` format now ». Renvoi vers .ora (#6085). — [#183](https://github.com/aseprite/aseprite/issues/183)
- #3717 Icônes plus claires pour le thème sombre : « We took a look and decided to keep the icons as is ». — [#3717](https://github.com/aseprite/aseprite/issues/3717)
- #5097 Double sauvegarde sur deux disques : le dev y voit un disque corrompu et dit que la récupération « is already doing the best we can ». — [#5097](https://github.com/aseprite/aseprite/issues/5097)
- #5650 La version d'essai permet de copier-coller vers un autre logiciel : « expected behavior » (not planned). — [#5650](https://github.com/aseprite/aseprite/issues/5650)
- #3367 Le dossier d'enregistrement par défaut devient celui de la police : fermée « not planned » alors que le dev jugeait l'idée bonne. — [#3367](https://github.com/aseprite/aseprite/issues/3367)
- Extensions (#1403), réserve de 2017 : « extensions = more maintenance = code complexity = more bugs ». — [#1403](https://github.com/aseprite/aseprite/issues/1403)
- Multi-écran (forum) : « the more “do it” I hear, the less I want to work on it ». — [t/2536](https://community.aseprite.org/t/2536)
- Format GIF : l'arrondi au centième est « a .gif limitation, not an Aseprite limitation » ; un avertissement a été ajouté. — [t/1181](https://community.aseprite.org/t/1181)

### Inferences
- L'équipe refuse rarement une fonction, mais laisse des demandes « high priority » ouvertes 8 à 12 ans (#1011 symétrie, #96 tweening, #145 dessin au clavier, #2002 multi-cels). Les relances agacées (« what is blocking this for so long », [#518](https://github.com/aseprite/aseprite/issues/518#issuecomment-2351037633)) sont un reproche à part entière.
- Le Linux est explicitement de second rang (#477, #3448, #3176, lenteurs #5028) : c'est un poste de plaintes durable.

### Gaps
- Le nombre de 👍 par commentaire n'a été lu que sur l'échantillon de ~85 issues. Je n'ai pas fait de passage exhaustif des 6 000+ issues.
- Les issues fermées comme doublons (label `duplicate`) n'ont pas été exploitées. Elles cachent sans doute du volume pour certains thèmes.

## 2. Ce que disent les fils les plus votés et les plus répondus du forum officiel

### Takeaway
Côté **Features**, les fils les plus aimés portent sur le multi-écran, la lisibilité du cadenas, le cycle de couleurs, la taille de pinceau sans molette, le tramage, l'audio, le repli des tags et l'export de sélection. Côté **Bugs**, ils portent sur le lag de dessin, l'arrondi des durées GIF, la grille par défaut, la transparence perdue à l'export (PNG/GIF) et la conversion en indexé. Côté **Help**, les plus vus montrent les écueils de découverte : fond transparent, cadence en FPS, remplacer une couleur sur toutes les frames, transformer tous les calques, coller sur plusieurs frames.

### Cited Findings
**Features (catégorie 7) :**
- Multi-écran : 52 likes, 21 posts, 10 268 vues. Mode multi-fenêtres expérimental en v1.3, désactivé par défaut depuis 1.3-rc1 car « there are a lot of issues to fix yet ». — [t/2536](https://community.aseprite.org/t/2536)
- Icône distincte pour l'état verrouillé : 39 likes. Plusieurs maquettes du dev en 2020, issue finale inconnue. — [t/6676](https://community.aseprite.org/t/6676)
- Cycle de couleurs : 25 likes, 27 posts. Prévu « for Aseprite v1.3 », toujours absent ; le dev, en 2026 : « We need the UI for this ASAP ». — [t/4137](https://community.aseprite.org/t/4137), [#1067](https://github.com/aseprite/aseprite/issues/1067)
- Repli des tags : 32 likes ; redimensionner un tag à la souris : 21 likes (livré en v1.3) ; saisie chiffrée échelle/rotation : 21 likes (livré en v1.3) ; opacité en % : 24 likes (livré en v1.3.3). — [t/3349](https://community.aseprite.org/t/3349), [t/3619](https://community.aseprite.org/t/3619), [t/3358](https://community.aseprite.org/t/3358), [t/1916](https://community.aseprite.org/t/1916)
- Taille de pinceau par modificateur + glisser (stylet sans molette) : 22 likes, 15 694 vues, livré en v1.3-beta12. — [t/2468](https://community.aseprite.org/t/2468)
- Grouper ou organiser les couleurs : t/445 (22 likes), t/372 (17), t/8080 (19), t/1641 tri par usage (18). — [t/445](https://community.aseprite.org/t/445)
- Écrêtage : t/8945 (16 likes). Le dev, en 2021 : plus compliqué qu'un simple mode de fusion. — [t/8945](https://community.aseprite.org/t/8945)
- Outil de tramage dédié : 25 518 vues. Export MP4 : 22 669 vues. Outline en propriété de calque : 20 615 vues. Aperçu CRT : 18 130 vues. — [t/2832](https://community.aseprite.org/t/2832), [t/8375](https://community.aseprite.org/t/8375), [t/11427](https://community.aseprite.org/t/11427), [t/2311](https://community.aseprite.org/t/2311)
- Échelle d'interface : « Screen scaling=150% is not possible at this moment » (réponse de l'équipe). — [t/536](https://community.aseprite.org/t/536)

**Bugs (catégorie 5) :**
- « Massive Drawing Lag » : 18 likes, 30 posts. Le dev n'arrivait pas à reproduire et soupçonnait les paquets Wintab. — [t/9509](https://community.aseprite.org/t/9509)
- Durées GIF arrondies (67 → 60 ms) : 9 580 vues. — [t/1181](https://community.aseprite.org/t/1181)
- Grille non appliquée aux nouveaux documents (13 et 10 likes), aimantation qui laisse un pixel (10 likes). — [t/3303](https://community.aseprite.org/t/3303), [t/13427](https://community.aseprite.org/t/13427)
- Transparence perdue : PNG en indexé (9 408 vues), GIF avec calque de fond (5 058 vues). — [t/1848](https://community.aseprite.org/t/1848), [t/4631](https://community.aseprite.org/t/4631)
- Fichier rempli d'octets nuls (Windows, Dropbox Smart Sync) : le dev a noté une piste de correctif (appeler FlushFileBuffers après l'enregistrement), sans que la suite soit visible. — [t/31](https://community.aseprite.org/t/31)
- Aperçu qui saute des frames sous ~35 ms. — [t/8132](https://community.aseprite.org/t/8132)
- 2025-2026 : plus de sauts de ligne dans le nouvel outil texte ([t/25983](https://community.aseprite.org/t/25983)), gui.xml introuvable après une mise à jour Steam ([t/27734](https://community.aseprite.org/t/27734)), slices devenues globales ([t/28777](https://community.aseprite.org/t/28777)), frame doublée en fin de boucle GIF ([t/28532](https://community.aseprite.org/t/28532)), condition de course à l'écriture de la config ([t/28702](https://community.aseprite.org/t/28702)).

**Help (catégorie 9), les plus vus :**
- Rendre le fond transparent (51 452 vues) ; tablette (36 754) ; 60 fps (40 473) ; dark mode (35 131) ; dégradé (35 590) ; opacité de calque (36 048) ; remplacer une couleur sur toutes les frames (32 165 et 22 586) ; changer la cadence (31 782) ; tourner sans redessiner (29 780) ; grille isométrique (28 373) ; transformer tous les calques (22 554, « driving me crazy ») ; coller sur plusieurs frames (16 826). — [t/6153](https://community.aseprite.org/t/6153), [t/1224](https://community.aseprite.org/t/1224), [t/12248](https://community.aseprite.org/t/12248), [t/3666](https://community.aseprite.org/t/3666)

### Inferences
- La plupart des plaintes « Help » les plus vues ne sont pas des bugs : ce sont des concepts mal exposés (calque Background opaque, durées en ms sans FPS, sélection de timeline pour agir sur plusieurs frames). C'est le coût en apprentissage le plus massif observé.

### Gaps
- Les votes Discourse (plugin « votes ») ne sont pas exposés dans le JSON. J'ai classé par likes, posts et vues.
- Je n'ai pas lu la catégorie « Scripts » (468 fils) en détail.

## 3. Plaintes par domaine

### Takeaway
La timeline et l'animation concentrent le plus de plaintes distinctes (30 lignes) : tags, durées, pelure d'oignon, absence d'interpolation, cels liés rigides, édition multi-cels impossible. Viennent ensuite l'ergonomie de l'interface, les outils, la palette, l'export (transparence, GIF, vidéo absente) et les calques (masques). La plupart se transposent à un éditeur ASCII animé (163 lignes « oui » sur 230).

### Cited Findings
- **Timeline/animation** : pas de tweening depuis 2012 ([#96](https://github.com/aseprite/aseprite/issues/96)). Cels liés sans décalage propre ([t/11469](https://community.aseprite.org/t/11469)). Calques à vitesses différentes impossibles ([#1342](https://github.com/aseprite/aseprite/issues/1342)). Tags qui se chevauchent ([#920](https://github.com/aseprite/aseprite/issues/920)) ou se perdent au déplacement ([#4353](https://github.com/aseprite/aseprite/issues/4353)). Boucles imbriquées incohérentes ([#5915](https://github.com/aseprite/aseprite/issues/5915)). Aperçu, lecture et export GIF divergents ([#6061](https://github.com/aseprite/aseprite/issues/6061)). Durée de plusieurs frames appliquée à la première et à la dernière seulement ([#3111](https://github.com/aseprite/aseprite/issues/3111)). Durée en ms incapable de représenter 1/60 s ([#1773](https://github.com/aseprite/aseprite/issues/1773)). Pelure d'oignon masquée par le fond ([#2353](https://github.com/aseprite/aseprite/issues/2353)) et pauvre en options ([t/28149](https://community.aseprite.org/t/28149)). Pas de nom ni de notes sur les frames ([t/27978](https://community.aseprite.org/t/27978)). Molette non assignable au changement de frame ([#1789](https://github.com/aseprite/aseprite/issues/1789)).
- **Calques** : masques/écrêtage ([#459](https://github.com/aseprite/aseprite/issues/459)). Opacité de groupe seulement en option expérimentale ([v1.3.11-beta1](https://github.com/aseprite/aseprite/releases/tag/v1.3.11-beta1)). Fusion qui ignore la sélection ([t/28705](https://community.aseprite.org/t/28705)). Calque de référence limité ([#1321](https://github.com/aseprite/aseprite/issues/1321)). Z-index confus ([t/28085](https://community.aseprite.org/t/28085)).
- **Sélection/transformation** : édition multi-cels ([#2002](https://github.com/aseprite/aseprite/issues/2002)). Aperçu limité au calque actif quand on transforme plusieurs calques ([t/12248](https://community.aseprite.org/t/12248)). Rotation qui déforme, même avec RotSprite ([t/10599](https://community.aseprite.org/t/10599)). Réduction qui perd des pixels ([#1365](https://github.com/aseprite/aseprite/issues/1365)). Pas de déformation libre ([#1437](https://github.com/aseprite/aseprite/issues/1437)). Aimantation à la grille décalée ([t/13427](https://community.aseprite.org/t/13427), corrigée en partie en [v1.3.18.4](https://github.com/aseprite/aseprite/releases/tag/v1.3.18.4)).
- **Outils** : lignes « parfaites » ([#1641](https://github.com/aseprite/aseprite/issues/1641)). Trois formes de pinceau seulement ([#175](https://github.com/aseprite/aseprite/issues/175)). Pinceau impossible à retourner ([t/1854](https://community.aseprite.org/t/1854)). Tramage par fabrication de pinceaux ou d'extensions ([t/2832](https://community.aseprite.org/t/2832), [t/1627](https://community.aseprite.org/t/1627)). Pas d'iso ([#720](https://github.com/aseprite/aseprite/issues/720)). Pas de dessin pendant la lecture ([#1320](https://github.com/aseprite/aseprite/issues/1320)).
- **Palette et modes de couleur** : conversion en indexé imprécise (corrigée en v1.3 et v1.3.9, [#1385](https://github.com/aseprite/aseprite/issues/1385)). Index 0 forcé transparent, le noir disparaît ([t/7736](https://community.aseprite.org/t/7736), [#3207](https://github.com/aseprite/aseprite/issues/3207)). Couleurs impossibles à grouper ou nommer ([t/445](https://community.aseprite.org/t/445), [t/27698](https://community.aseprite.org/t/27698)). Gestion ICC incohérente ([#4423](https://github.com/aseprite/aseprite/issues/4423)). Contraintes rétro absentes ([t/28501](https://community.aseprite.org/t/28501)).
- **Tilemaps** : copier-coller de tuiles cassé jusqu'en v1.3.18.4/18.6. Export de tileset ([t/9398](https://community.aseprite.org/t/9398)). Pas de tilesets externes ([t/9424](https://community.aseprite.org/t/9424)). Tuiles identiques vues comme différentes ([t/27700](https://community.aseprite.org/t/27700)).
- **Interface** : échelle d'UI entière seulement ([#712](https://github.com/aseprite/aseprite/issues/712), [t/4251](https://community.aseprite.org/t/4251)). Sprite flou en 200 % ([#2862](https://github.com/aseprite/aseprite/issues/2862)). Contraste du thème sombre ([#5505](https://github.com/aseprite/aseprite/issues/5505)). Boutons bascule illisibles ([t/27793](https://community.aseprite.org/t/27793)). Popup de couleur qui se ferme ([#1593](https://github.com/aseprite/aseprite/issues/1593)). Molette trop sensible ([#3171](https://github.com/aseprite/aseprite/issues/3171)). Zoom par paliers ([t/9408](https://community.aseprite.org/t/9408)).
- **Raccourcis et entrées** : pas de dessin au clavier ([#145](https://github.com/aseprite/aseprite/issues/145)). Pas une même touche pour deux actions ([#3621](https://github.com/aseprite/aseprite/issues/3621)). Régressions de raccourcis en 2025-2026 ([#5686](https://github.com/aseprite/aseprite/issues/5686), [#5623](https://github.com/aseprite/aseprite/issues/5623)). IME CJK (Windows corrigé en 2025, [#1767](https://github.com/aseprite/aseprite/issues/1767)).
- **Tablette** : pilotes qui ne tracent que des points ([t/5695](https://community.aseprite.org/t/5695)). Détection sous Linux ([#3176](https://github.com/aseprite/aseprite/issues/3176)). Réglages de pression fragiles en 2026 ([t/28292](https://community.aseprite.org/t/28292)).
- **Performance et crashs** : Linux ([#5028](https://github.com/aseprite/aseprite/issues/5028)). Ralentissement après des heures sur macOS (corrigé en v1.3.18.3, [#3256](https://github.com/aseprite/aseprite/issues/3256)). Dialogue de fichiers Windows, « the most common crash » (corrigé en v1.3.16-beta3, [#4412](https://github.com/aseprite/aseprite/issues/4412)). Crashs des filtres ([#5223](https://github.com/aseprite/aseprite/issues/5223)).
- **Perte de données** : pas d'autosauvegarde à intervalle ([#1872](https://github.com/aseprite/aseprite/issues/1872)). Récupération qui propose une session vieille de 5 jours ([t/27824](https://community.aseprite.org/t/27824)). Historique d'annulation non persistant ([#1324](https://github.com/aseprite/aseprite/issues/1324)). Annuler qui rate un déplacement accidentel ([t/14633](https://community.aseprite.org/t/14633)). Propriétés de types mixtes qui corrompent le fichier ([#3677](https://github.com/aseprite/aseprite/issues/3677)). Fichiers remplis de zéros ([t/31](https://community.aseprite.org/t/31)).
- **Export** : durées GIF au centième ([t/1181](https://community.aseprite.org/t/1181)). Frame doublée en fin de boucle ([t/28532](https://community.aseprite.org/t/28532)). GIF agrandi qui accélère une frame ([#3387](https://github.com/aseprite/aseprite/issues/3387)). Pas d'APNG ni de vidéo ([#246](https://github.com/aseprite/aseprite/issues/246), [#629](https://github.com/aseprite/aseprite/issues/629)). Opacité perdue en PNG indexé ([t/1848](https://community.aseprite.org/t/1848)). Réglages d'export perdus quand on déplace le fichier ([#4878](https://github.com/aseprite/aseprite/issues/4878)). JSON qui diffère selon l'OS ([#5340](https://github.com/aseprite/aseprite/issues/5340)).
- **Texte et polices** : pas de polices bitmap ([#1472](https://github.com/aseprite/aseprite/issues/1472)). Nouvel outil texte sans sauts de ligne ([t/25983](https://community.aseprite.org/t/25983)), qui ignore le crénage ([#5112](https://github.com/aseprite/aseprite/issues/5112)), qui casse l'arabe ([#4942](https://github.com/aseprite/aseprite/issues/4942)) et rend mal une police pixel ([#5757](https://github.com/aseprite/aseprite/issues/5757)).
- **Scripts Lua** : événements de cycle de vie arrivés tard (save/beforesave en v1.3.18.2). Commandes à effets de bord ([t/27760](https://community.aseprite.org/t/27760)). Pas de débogueur ([#1967](https://github.com/aseprite/aseprite/issues/1967)). Pas de widgets dans les panneaux natifs ([#5201](https://github.com/aseprite/aseprite/issues/5201)).

### Inferences
- **Ce qui recoupe directement les choix d'Asciitect** :
  - Ratio de cellule libre ([#1489](https://github.com/aseprite/aseprite/issues/1489)), qui correspond au ratio largeur/hauteur des caractères.
  - Polices bitmap et édition de glyphes ([#1472](https://github.com/aseprite/aseprite/issues/1472)).
  - Grille par défaut et espacement ([t/3303](https://community.aseprite.org/t/3303), [#2524](https://github.com/aseprite/aseprite/issues/2524)).
  - Dessin au clavier ([#145](https://github.com/aseprite/aseprite/issues/145)), naturel en ASCII.
  - Durées par frame : précision, saisie en FPS, application à plusieurs frames, annulation ([#4281](https://github.com/aseprite/aseprite/issues/4281)).
  - Durées GIF au centième et aperçu qui saute des frames rapides ([t/8132](https://community.aseprite.org/t/8132)). C'est la question P11 (GIF à 10 ms) du projet.
  - Cohérence aperçu / lecture / export des répétitions ([#6061](https://github.com/aseprite/aseprite/issues/6061)).
  - Écriture concurrente de la config ([t/28702](https://community.aseprite.org/t/28702)) et « commande déjà en cours » ([t/20762](https://community.aseprite.org/t/20762)), à rapprocher du travail récent d'Asciitect sur les fermetures et le verrou.
  - Récupération de session ([t/27824](https://community.aseprite.org/t/27824)).
- Retourner un pinceau ou un sprite en ASCII exige de « retourner » aussi les glyphes (`/`↔`\`, `(`↔`)`). Le reproche [t/1854](https://community.aseprite.org/t/1854) se transpose, mais avec une difficulté propre.
- La « déformation » des rotations (RotSprite) a son équivalent en ASCII : faire pivoter des caractères. C'est noté « partiel ».

### Gaps
- Pas de plainte spécifique trouvée sur les très grands canevas (seulement des crashs du remplissage sur grand canevas, corrigés en v1.3.8). Les plaintes de performance portent sur la durée d'utilisation et l'OS, pas sur la taille.
- La collaboration et le partage sont presque absents des canaux officiels (une seule demande, sync Steam Cloud).

## 4. Ce qu'Aseprite a changé en 2024-2026 en réponse

### Takeaway
2024-2026 (v1.3.2 → v1.3.18.6) a surtout livré des demandes anciennes de second rang : outil texte, import par dépôt sur la timeline, symétrie diagonale, docking, Run Command, IME Windows, boutons de souris, rectangle arrondi, solo layer, recherche dans les préférences, undo plus rapide, API d'événements et de formats. Ce furent aussi beaucoup de corrections de régressions (raccourcis, macOS, filtres). Les gros chantiers votés restent ouverts : masques, tweening, audio, iso, APNG/vidéo, Wayland. Ils sont reportés à v1.4, où un nouveau rendu par tuiles/GPU est en cours.

### Cited Findings
- v1.3.3 (2024-02) : opacité intuitive (#1544). v1.3.5 : option Steam `-noinapp`. v1.3.6 : pipette hors fenêtre sous X11. — [v1.3.5](https://github.com/aseprite/aseprite/releases/tag/v1.3.5), [v1.3.6](https://github.com/aseprite/aseprite/releases/tag/v1.3.6)
- v1.3.8 (2024-08) : bouton d'aide « ? », correctifs de restauration de sessions. v1.3.9 : page Reset des préférences, nouveaux critères de correspondance RVB→palette (#2787). v1.3.10 : aimantation des cels à la grille, scripts de build. — [v1.3.8](https://github.com/aseprite/aseprite/releases/tag/v1.3.8), [v1.3.9](https://github.com/aseprite/aseprite/releases/tag/v1.3.9), [v1.3.10](https://github.com/aseprite/aseprite/releases/tag/v1.3.10)
- v1.3.11-beta1 (2024-11) : nouvel outil texte (T), symétrie diagonale, dépôt de fichiers sur la timeline, composition séparée des groupes (expérimentale). v1.3.11 : index de cellule de grille dans la barre d'état. — [v1.3.11-beta1](https://github.com/aseprite/aseprite/releases/tag/v1.3.11-beta1), [v1.3.11](https://github.com/aseprite/aseprite/releases/tag/v1.3.11)
- v1.3.12-beta1 (2025-01) : bouton « Apply » dans les effets. v1.3.13-beta1 : `app.clipboard`. v1.3.14-beta1 : polices d'UI personnalisables (#712), UUID de calque, sauvegarde .aseprite sans compression. v1.3.14 (2025-06) : épingle sur les préréglages de palette, options par défaut de la timeline, retour de la compatibilité Windows 7. — [v1.3.14-beta1](https://github.com/aseprite/aseprite/releases/tag/v1.3.14-beta1), [v1.3.14.2](https://github.com/aseprite/aseprite/releases/tag/v1.3.14.2)
- v1.3.15.x (2025-08) : correctifs de gestion des couleurs, crashs des filtres, « Ignore empty frames » à l'export. — [v1.3.15.4](https://github.com/aseprite/aseprite/releases/tag/v1.3.15.4)
- v1.3.16-beta1→3 (2025-09) : UI ancrable (#518), fenêtre Run Command (Ctrl+Espace), IME Windows (#1767), dialogue de fichiers dans un processus séparé (#4412). v1.3.16 (2025-12) : commande Solo Layer, recherche par raccourci, association de fichiers et vignettes Windows. — [v1.3.16-beta2](https://github.com/aseprite/aseprite/releases/tag/v1.3.16-beta2), [v1.3.16](https://github.com/aseprite/aseprite/releases/tag/v1.3.16)
- v1.3.17 (2026-02) : rectangles arrondis (#2184), boutons de souris X1/X2 assignables (#598), slices à keyframe unique (#5580, source des plaintes de 2026). — [v1.3.17](https://github.com/aseprite/aseprite/releases/tag/v1.3.17)
- v1.3.18 (2026-07) : undo/redo plus rapide, recherche dans les préférences, délai des infobulles, groupes mieux présentés dans la timeline, planches en puissance de deux, API de formats de fichiers personnalisés. v1.3.18.2 : événements save/beforesave. v1.3.18.3 : réticule mis à l'échelle, correction du ralentissement macOS dans la durée (#3256). v1.3.18.4 : copier-coller de tuiles, `.psd` par extension. v1.3.18.6 : raccourcis Ctrl sous X11. — [v1.3.18](https://github.com/aseprite/aseprite/releases/tag/v1.3.18), [v1.3.18.3](https://github.com/aseprite/aseprite/releases/tag/v1.3.18.3), [v1.3.18.4](https://github.com/aseprite/aseprite/releases/tag/v1.3.18.4), [v1.3.18.6](https://github.com/aseprite/aseprite/releases/tag/v1.3.18.6)
- En cours pour v1.4 : rendu par tuiles et GPU (branche beta, `-dev`), historique d'annulation persistant (#6022), nouveaux types de calques (audio, refactor #5347). — [#5028](https://github.com/aseprite/aseprite/issues/5028#issuecomment-5641532269), [#183](https://github.com/aseprite/aseprite/issues/183)

### Inferences
- Les livraisons récentes créent leurs propres plaintes : le nouvel outil texte (boîte à tracer, pas de saut de ligne, crénage, arabe), le changement des slices par frame, les régressions de raccourcis. Un changement de comportement non annoncé coûte autant qu'un manque.

### Gaps
- Les notes de la version v1.3 (2023-11-27) sont vides dans l'API GitHub. Le contenu de la 1.3 (tilemaps, thème sombre, multi-fenêtres expérimental) est connu par les commentaires d'issues, pas par une note lue.
- Le passage exact bêta → stable de l'outil texte et de l'import par la timeline est déduit, pas vérifié.
- La page aseprite.org/release-notes n'a pas été lue : je me suis tenu aux releases GitHub.
