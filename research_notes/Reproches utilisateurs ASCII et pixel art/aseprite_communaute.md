# Reproches à Aseprite hors de son tracker et de son forum (Steam, Reddit, HN, blogs) — état au 16 octobre 2026

Périmètre et méthode. Sources lues : tous les avis Steam négatifs de l'app 431730, toutes langues (292 au total, récupérés via l'API JSON publique), plus ~1 600 avis positifs anglais (les plus utiles et les plus récents), dont 175 contiennent un « mais » ; ~1 100 commentaires Reddit tirés de l'archive PullPush ; ~320 commentaires et sujets Hacker News (API Algolia) ; quelques articles et devlogs d'alternatives. Le forum officiel et GitHub n'ont pas été fouillés (autre chercheur). Le forum « Discussions Steam » de l'app n'a été effleuré que par trois titres de fils.

Base structurée : `base/aseprite_communaute.jsonl`, 231 lignes, toutes chargées sans erreur par Python, UTF-8 sans BOM. Chaque citation tirée de Steam, Reddit ou HN a été vérifiée par script : c'est bien une sous-chaîne du texte source, d'au plus 15 mots. Répartition : 174 Steam, 44 Reddit (archive), 8 HN, 5 blog ou itch ; 214 lignes datées de 2023 ou après ; 188 transposables à un éditeur ASCII.

Convention : (ancien) = antérieur à 2023, conservé parce que probablement encore valable. Pour les avis Steam, « v » donne le nombre de votes « utile » et « h » le temps de jeu.

## 1. Que disent les avis Steam négatifs et mitigés ?

### Takeaway
Les avis négatifs sont rares : 292 sur 27 157, soit 1,1 %, note « Overwhelmingly Positive ». Mais 216 d'entre eux datent de 2023 ou après, donc la critique est actuelle. Elle porte d'abord sur l'ergonomie (interface jugée peu intuitive, police pixel, échelle HiDPI), puis sur le rapport prix/gratuit (LibreSprite, compiler soi-même). Viennent ensuite les manques de calques (clipping mask, masques, effets), la manipulation multi-calques et multi-frames, l'animation limitée à l'image par image, l'export confus, des plantages avec perte de données et les contraintes propres à Steam. Les avis positifs disent « mais » sur les mêmes points.

### Cited Findings
**Volume**
- Steam compte 26 865 avis positifs et 292 négatifs (`query_summary` de l'API, relevé le 2026-10-16). Les négatifs se répartissent ainsi : 2026 = 62, 2025 = 71, 2024 = 50, 2023 = 33, 2016-2022 = 76. 187 ont au moins un vote « utile », seuls 106 dépassent 150 caractères, et beaucoup sont des blagues (« ce n'est pas un jeu », « je ne sais pas dessiner ») — [API Steam](https://store.steampowered.com/appreviews/431730?json=1&language=all&review_type=all&purchase_type=all&num_per_page=0)
- Un classement par mots-clés, approximatif, des 292 négatifs (un avis peut compter plusieurs fois, et le filtre « calques » est gonflé par le russe) donne : UI/intuitif 52 ; prix, gratuit ou compilation 41 ; calques 41 ; crash, bug ou perte 32 ; animation ou frames 32 ; export, import ou sauvegarde 31 ; palette 25 ; Steam (client, partage, cloud) 19 ; tablette 15 ; HiDPI ou police d'UI 13 ; rotation ou transformation 11 ; Linux, Mac ou Deck 11 ; masques ou effets 9 ; langue 7 ; texte 4. Calcul du chercheur sur les données de l'API.

**UI et apprentissage**
- « it puts form before function and I hate that. » : marges larges, l'UI « dans la figure », réduire l'échelle n'aide qu'en partie (2023, v21) — [avis](https://steamcommunity.com/profiles/76561198345005826/recommended/431730/)
- « The UI is either tiny at 100% scaling or comically large at 200%. » sur un écran 1440p (2025) — [avis](https://steamcommunity.com/profiles/76561198064927274/recommended/431730/)
- La police pixel est partout. La remplacer garde un filtre pixel, et l'agrandir casse la mise en page. La barre d'outils est collée à droite, ce qui gêne les gauchers. L'auteur donne un contournement : Screen 100 % + UI 200 % + police système (2025) — [avis](https://steamcommunity.com/profiles/76561198099310891/recommended/431730/)
- Les fonctions sont introuvables : « it might as well come with an instruction manual » (2026) — [avis](https://steamcommunity.com/profiles/76561198295813572/recommended/431730/). Autre avis : il faut des vidéos YouTube pour chaque fonction vantée, et il n'y a pas de partage familial (2026) — [avis](https://steamcommunity.com/profiles/76561198014069616/recommended/431730/)
- Avis de 790 h en 2026 : « artificial "gotchas" and limitations due perhaps to poor planning ». Aseprite « n'excelle dans aucun domaine » en 2026 face à des éditeurs moins chers, notamment sur iPad — [avis](https://steamcommunity.com/profiles/76561197976223239/recommended/431730/)
- La grille réglée disparaît à chaque nouveau fichier, et c'est la raison d'un remboursement (pt, 2024) — [avis](https://steamcommunity.com/profiles/76561198066158302/recommended/431730/)
- Pas de rotation libre de la vue, seulement 90/180° via les menus. L'aperçu flottant n'est pas ancrable. Pas de miroir de vue (ru 2025 et 2026) — [avis 2025](https://steamcommunity.com/profiles/76561198316545610/recommended/431730/)
- La timeline n'a pas de vignettes par frame, il n'y a pas de vue auxiliaire de référence, et le zoom semble bloqué entre 100 et 200 % (zh, 2026-10-15) — [avis](https://steamcommunity.com/profiles/76561199195239434/recommended/431730/)
- Raccourcis en clavier cyrillique : la touche « У », réglée sur la gomme, déclenche Canvas Size (« C »). Le même avis signale qu'« Exporter sous » ne laisse pas choisir le dossier et que la sélection calques/frames est incohérente (ru 2026) — [avis](https://steamcommunity.com/profiles/76561198963516206/recommended/431730/)
- Avec une souris de 4 000 à 8 000 Hz, le curseur est deux fois plus lent depuis 1.3.8 à cause d'un correctif tablette. Le contournement consiste à désactiver le pointeur Windows 8/10 (2024, v16) — [avis](https://steamcommunity.com/profiles/76561198074415908/recommended/431730/)
- Le pot de peinture a le même curseur que le pinceau, d'où « i accidentally fill my canvas 200 times a day » (2025) — [avis](https://steamcommunity.com/profiles/76561198008715312/recommended/431730/)

**Calques et multi-calques**
- Clipping mask : « No clipping mask, I'm forking this on the github just to add clipping mask » (2026-07) — [avis](https://steamcommunity.com/profiles/76561199889909874/recommended/431730/) ; « The lack of a proper clipping mask really kills this software for me. » (2024) — [avis](https://steamcommunity.com/profiles/76561199076040994/recommended/431730/)
- Avis zh de 699 h (2025). On ne peut déplacer un calque qu'en visant son bord. Maj sélectionne un seul calque au lieu d'une plage. Pas de masque ni d'opacité de groupe. Le texte devient non éditable une fois validé. La sélection suit l'axe de symétrie — [avis](https://steamcommunity.com/profiles/76561198863936957/recommended/431730/)
- Il n'y a pas de fusion des calques sélectionnés. Un clic raté sur le bord d'une frame la glisse sur une autre et « completely erasing a frame ». Le renommage ne garde que le premier caractère. Pas de miroir de vue (2024) — [avis](https://steamcommunity.com/profiles/76561198363191414/recommended/431730/)
- Avis positifs mais critiques. Il manque la fusion d'un groupe et le verrou des pixels transparents (2026, v29) — [avis](https://steamcommunity.com/profiles/76561198853337510/recommended/431730/). En transformation multi-calques, un seul calque bouge à l'écran jusqu'à la validation (2026, v11) — [avis](https://steamcommunity.com/profiles/76561198295184397/recommended/431730/). Rien n'indique qu'on est sur le mauvais calque (2026) — [avis](https://steamcommunity.com/profiles/76561199417331992/recommended/431730/)
- « I WANT TO MOVE A SINGLE SPRITE ON A SINGLE FRAME NOT EVERY FRAME ». Dans le même avis, « Pivoter 90° » tourne tout le canevas alors qu'une sélection est active (2025) — [avis](https://steamcommunity.com/profiles/76561198043764455/recommended/431730/)

**Animation**
- Pas d'interpolation : « you have to download mods to use things such as tween frames » (2024) — [avis](https://steamcommunity.com/profiles/76561198953269990/recommended/431730/)
- Animer une scène complète est un enfer : « the sheer lack of ANY QoL systems for animating » (2025) — [avis](https://steamcommunity.com/profiles/76561198038700201/recommended/431730/)

**Export, formats, Steam, prix**
- Le JSON des planches est « severly limited », sans options de structure, et ne relie pas les calques aux tags. Il est jugé figé depuis 2013 (2025, 328 h) — [avis](https://steamcommunity.com/profiles/76561198029220025/recommended/431730/)
- Dossier d'export : « I have no way to know where it goes. » (2024, 4356 h) — [avis](https://steamcommunity.com/profiles/76561198051064588/recommended/431730/) ; « it saved all my work in some random place » (2026) — [avis](https://steamcommunity.com/profiles/76561199008989179/recommended/431730/)
- En CLI, la combinaison `--layer` + `--tag` est cassée dans la version Steam. L'acheteur Steam n'a plus accès à la version autonome sans racheter (2025) — [avis](https://steamcommunity.com/profiles/76561198100462860/recommended/431730/)
- Steam et deuxième machine : un conflit de licence apparaît dès qu'on joue sur une autre machine. D'où la consigne de ne pas acheter d'outils sur Steam (ja 2026, v12) — [avis](https://steamcommunity.com/profiles/76561198051669123/recommended/431730/). Le client Steam doit démarrer à chaque ouverture (2023) — [avis](https://steamcommunity.com/profiles/76561198051800225/recommended/431730/). Pas de sauvegarde cloud et des mises à jour sans notes de version (2026) — [avis](https://steamcommunity.com/profiles/76561198866051157/recommended/431730/)
- Prix : « Overpriced for something you could get for free » (2026) — [avis](https://steamcommunity.com/profiles/76561198252838158/recommended/431730/) ; LibreSprite, « the same exact thing as this but free » (2026) — [avis](https://steamcommunity.com/profiles/76561198357537692/recommended/431730/) ; hausse du prix régional russe (2026, v13) — [avis](https://steamcommunity.com/profiles/76561198175857946/recommended/431730/) ; compilation perçue comme rendue volontairement pénible (avis positif, 2026, v9) — [avis](https://steamcommunity.com/profiles/76561198100814811/recommended/431730/)
- Licence : l'avis négatif le plus voté depuis 2023 (v59) déconseille de bâtir un flux professionnel sur Aseprite. Il rappelle qu'Aseprite est passé de la GPL à un EULA en 2016, avec une justification écologique jugée peu sincère — [avis](https://steamcommunity.com/profiles/76561197995603452/recommended/431730/)

**Stabilité et perte de données**
- Après un patch, des projets multicalques n'ont été sauvegardés qu'avec un seul calque (2025) — [avis](https://steamcommunity.com/profiles/76561198083622653/recommended/431730/)
- Une toile de 3 000 x 3 000 gèle à chaque zoom (2025) — [avis](https://steamcommunity.com/profiles/76561199084824932/recommended/431730/)
- Avis chinois de 2023 à 2025 : plantage à la sauvegarde, calque disparu après crash, récupération inopérante. Ajout de 2026 à un avis : aucune sauvegarde versionnée. Liens dans la base JSONL.

**Texte**
- Avis positifs : « I wish that it had a working text edit function though. » (2026) — [avis](https://steamcommunity.com/profiles/76561198346425153/recommended/431730/) ; « especially when it comes to text editing » (2026, 2552 h) — [avis](https://steamcommunity.com/profiles/76561198133321939/recommended/431730/)

### Inferences
- La critique Steam est peu nombreuse mais précise. Les avis les plus utiles viennent d'utilisateurs de longue date (de 300 à 5 500 h), qui restent malgré les défauts « faute d'alternative » pour l'animation par cels liés.
- Trois familles dominent : l'ergonomie de base (sélection, glisser-déposer, échelle d'UI), le manque d'outils non destructifs (masques, effets, transformations), et l'absence d'outils d'animation au-delà de l'image par image.
- Une part notable des reproches vise des fonctions qui existent mais qu'on ne trouve pas (remplacer une couleur, contour, export par calques). C'est un problème de découvrabilité autant que de manque.

### Gaps
- Le classement par thème repose sur des mots-clés et une lecture manuelle, sans double codage. Les chiffres donnent un ordre de grandeur.
- Les avis positifs non anglais n'ont pas été fouillés.
- Le texte complet des 292 négatifs a été lu, mais tronqué à 700 caractères, sauf 19 longs avis relus en entier.

## 2. Frustrations sur Reddit et Hacker News

### Takeaway
Sur Reddit, mêmes thèmes que sur Steam, avec quatre accents propres. D'abord le texte : outil faible, pas de retour à la ligne, petites polices à dessiner à la main. Ensuite le tweening et les images clés, la gestion de palette et de tuiles, et l'intégration aux moteurs (Unity, Godot). Sur HN, le débat est presque entièrement juridique : licence source-available, compilation pénible (Skia), impossibilité d'empaqueter Aseprite dans les distributions Linux.

### Cited Findings
- Comparaison avec Photoshop : « Aseprite has some clever animation tools but the workflow is clunky, it lacks basic editing, masks, and layering features, the palette management is incomprehensible » (r/PixelArt, 2025-03-15) — [commentaire](https://www.reddit.com/r/PixelArt/comments/1iyg0qc/1bit_animation/mi02o8p/)
- Avis d'un artiste professionnel : « the UI, layer system, and animation system is clunky compared to programs like Photoshop and Clip Studio paint » (r/gamedev, 2024-11-08) — [commentaire](https://www.reddit.com/r/gamedev/comments/1gmpe2j/looking_for_closed_beta_testers_for_my_foss/lw5n1w8/)
- Pas de retour à la ligne dans l'outil texte : il faut écrire chaque ligne et les placer à la main. « Aseprite is still missing a lot of features that I personally consider to be fundamental » (r/aseprite, 2026-01-04) — [commentaire](https://www.reddit.com/r/aseprite/comments/1kcwpsb/how_do_i_use_enter_with_text_tool/nxkbnbt/)
- « Aseprite's built-in text tool annoyed me so much that I ended up making my own. » (r/aseprite, 2026-09-06) — [commentaire](https://www.reddit.com/r/aseprite/comments/1w949na/text_movement_when_writting/p889ivj/) ; petites inscriptions de carte à dessiner à la main, car « the text tool isn't good enough » (r/osr, 2026-09-14) — [commentaire](https://www.reddit.com/r/osr/comments/1wfj6cs/oc_i_made_a_minimalist_systemneutral_pixel_art/p9nvc7l/) ; une extension tierce sert à insérer du texte en polices bitmap (r/aseprite, 2026-04-17) — [commentaire](https://www.reddit.com/r/aseprite/comments/1so8w7n/i_made_a_plugin_for_using_bitmap_fonts/ogrba9w/)
- Tweening : « Aseprite is a cel based animation software... a function of keyframes, thing that Aseprite lacks » (r/aseprite, 2023-11-25) — [commentaire](https://www.reddit.com/r/aseprite/comments/1835qmd/how_do_you_use_motion_tweens_in_aseprite/kangp8f/). Liste d'un utilisateur assidu : opacité et fusion des groupes, motion tweening, images clés d'opacité, transformations non destructives (r/godot, 2026-09-09) — [commentaire](https://www.reddit.com/r/godot/comments/1wabqiw/odixel_studio_massive_update/p8oxbna/)
- Le développeur d'un éditeur concurrent dit avoir lu les plaintes Steam et les plugins itch les plus installés : il en sort une liste « layer effects, clipping layers, tweening » (r/itchio, 2026-05-22) — [commentaire](https://www.reddit.com/r/itchio/comments/1tjsrm5/building_a_pixel_art_editor_for_indie_game_devs/on5mq1u/)
- Pas de vue d'ensemble des frames alignées. Pyxel Edit est jugé meilleur pour l'animation lourde (r/gamemaker, 2023-02-10, artiste pro) — [commentaire](https://www.reddit.com/r/gamemaker/comments/10yz1gh/need_help_with_pixel_art/j812x2p/)
- La durée par défaut de 100 ms (10 i/s) est jugée « one of the worst frame rates » (r/PixelArt, 2025-03-19) — [commentaire](https://www.reddit.com/r/PixelArt/comments/1jehjo2/which_is_better_faster_or_slower/mindqq8/)
- L'historique d'annulation est perdu à la fermeture (2025-12-12) — [commentaire](https://www.reddit.com/r/LookOutsideGame/comments/1pjpq84/windowwasher_enemy_concept_oc_plus_some_ronn/ntkmill/)
- Pas de rotation de la toile, donc esquisse dans Krita (r/PixelArt, 2025-04-10) — [commentaire](https://www.reddit.com/r/PixelArt/comments/1jvddtj/hair_physics_on_my_pixel_art_vtuber/mmdkgaf/)
- Aseprite est jugé « clunky on modern big-ass screens » (r/SoloDevelopment, 2026-08-21) — [commentaire](https://www.reddit.com/r/SoloDevelopment/comments/1vu9s5w/developing_a_pixel_editor_is_it_worth_while/p50geiv/). La police pixel est « My biggest complaint » (2025-11-20) — [commentaire](https://www.reddit.com/r/PixelArtTutorials/comments/1oyq2rb/is_there_any_pixel_animation_app_that_isnt/npuehz3/)
- Palette et tuiles. La palette de tuiles est une grille rigide (2025-08-28) — [commentaire](https://www.reddit.com/r/PixelArt/comments/1n2cdyg/question_when_youre_exporting_your_tilemap_do_you/nb675nc/). Aucun tri de palette ne donne l'ordre voulu (score 15, 2026-03-08) — [commentaire](https://www.reddit.com/r/PixelArt/comments/1roke04/how_do_you_sort_your_pallet_so_the_right_colors/o9eirnm/). La profondeur de couleur n'est pas réglable, contrairement à GraphicsGale et Pro Motion (2025-04-27) — [commentaire](https://www.reddit.com/r/RPGMaker/comments/1k8zkw5/ah_finally_made_it_not_a_game_no_but_something/mpagofs/)
- Moteurs. L'importeur Unity décale tous les pivots quand on ajoute des frames (score 4, 2024-07-11) — [commentaire](https://www.reddit.com/r/gamedev/comments/1e0vtym/what_are_your_gamedev_pet_peeves/lcqfy24/). Un changement du format `.aseprite` en 1.3.5 a cassé l'import Unity (2024-03-15) — [commentaire](https://www.reddit.com/r/Unity2D/comments/1b89oy6/aseprite_import_suddenly_not_working/kuzf078/)
- Steam signale « jeu en cours » quand on lance un jeu sur un autre PC alors qu'Aseprite tourne (score 4, 2025-12-01) — [commentaire](https://www.reddit.com/r/godot/comments/1pb8b6u/hi_2nd_day_of_learning_godot_and_want_to_create_a/nrpldr3/)
- Linux. Aseprite ne peut pas entrer dans Debian puisque la redistribution est interdite (2025-12-15) — [commentaire](https://www.reddit.com/r/debian/comments/1pmw4kk/pressing_enter_on_this_would_be_a_terrible_idea/nu4pa0h/). Le glisser-déposer entre X et Wayland échoue (2026-05-23) — [commentaire](https://www.reddit.com/r/framework/comments/1tl3p2y/what_sacrifices_could_i_expect_running_mint_on/ondgdeu/)
- HN, licence. Un indé craint que la simple lecture du code d'un logiciel sous EULA source-available l'expose juridiquement, et étend le reproche à Aseprite (2024-08-13) — [HN](https://news.ycombinator.com/item?id=41240784)
- HN, compilation : « I had to build Skia once in order to build Aseprite from source... I gave up » (2024-02-20) — [HN](https://news.ycombinator.com/item?id=39447995) ; une heure passée sans réussir à compiler sous Windows (2023-05-01) — [HN](https://news.ycombinator.com/item?id=35776016) ; dépendances lourdes, dont un fork spécial de Skia (2025-08-12) — [HN](https://news.ycombinator.com/item?id=44874054)
- HN, défense. Dans le fil LibreSprite de mars 2026, une partie des commentaires défend la licence au nom de la viabilité : « Aseprite is absolutely worth paying for » — [HN](https://news.ycombinator.com/item?id=47274147). D'autres préfèrent par principe l'ancienne version GPL — [HN](https://news.ycombinator.com/item?id=47274162)
- HN, animation : Aseprite ne convient que si l'on aime « paint pixel by pixel every frame ». Pas de calques non destructifs, d'os 2D ni de pipeline 3D vers pixel (2026-03-08) — [HN](https://news.ycombinator.com/item?id=47297236)

### Inferences
- Le texte est le point le plus directement utile pour Asciitect. Côté Aseprite, c'est un manque reconnu et récent : retour à la ligne absent, texte figé après validation, saisie dans une fenêtre, polices bitmap seulement via extension.
- Le reproche « image par image seulement » est structurel, et accepté par les puristes. Pourtant il revient comme la demande d'animation n° 1 : tweening, images clés d'opacité, cycle de palette.
- La licence divise sans peser sur l'usage. Elle crée surtout de la friction pratique : compilation, empaquetage Linux, Steam.

### Gaps
- PullPush a rejeté (HTTP 429) toutes les requêtes de sujets et les fils complets. Seuls des commentaires trouvés par recherche plein texte sont disponibles, sans le contexte des fils (titres de sujets, votes globaux). La recherche plein texte ramène aussi beaucoup de bruit hors sujet.
- Aucune donnée directe de r/linux_gaming spécifique à Aseprite au-delà de quelques mentions.
- Le statut actuel de l'outil texte (refait en 2025-2026 selon certains commentaires) et de l'import PSD n'a pas été vérifié sur les notes de version.

## 3. Pourquoi choisir une alternative (Pixelorama, LibreSprite, Pyxel Edit, Pro Motion, Krita…) ?

### Takeaway
On part d'Aseprite pour quatre raisons : le gratuit et le libre (LibreSprite, Pixelorama), l'élan de développement (Pixelorama), les tuiles et l'interface (Pyxel Edit), la puissance « Deluxe Paint » (Pro Motion NG). S'y ajoutent le dessin et la peinture (Krita, Photoshop, CSP), le web et le Chromebook (Piskel, Pixelorama web), et le désir de ne pas tout dessiner à la main (outils IA, pipelines 3D). Aseprite garde l'avantage reconnu de l'animation par cels liés.

### Cited Findings
- Pixelorama : « Pixelorama is Waaay better than this. », l'interface d'Aseprite étant jugée pataude (2025) — [avis](https://steamcommunity.com/profiles/76561198068321046/recommended/431730/) ; passage à Pixelorama parce que le développement d'Aseprite « got a bit stale » (HN, 2025-05-04) — [HN](https://news.ycombinator.com/item?id=43885646) ; passage à Pixelorama pour ne pas racheter une licence après la perte de l'e-mail lié (2026-01-01) — [commentaire](https://www.reddit.com/r/gamedev/comments/1q0dhmf/aseprite_or_libresprite/nx0e2n3/)
- LibreSprite, recommandé comme équivalent gratuit — [avis](https://steamcommunity.com/profiles/76561198357537692/recommended/431730/). Mais LibreSprite « lacks quite a few features » des versions récentes (r/PixelArt, 2025-09-17) — [commentaire](https://www.reddit.com/r/PixelArt/comments/1nj22ry/isnt_libresprite_an_exact_copy_of_aseprite/neoiwzh/)
- Pyxel Edit. « Aseprite feels clunky to me » : l'utilisateur ne s'en sert que pour ce qui manque à Pyxel Edit (2025-05-20) — [commentaire](https://www.reddit.com/r/PixelArtTutorials/comments/1kr1olz/aseprite_vs_pyxel_edit/mta9b14/). Pyxel Edit, à 9 $, est recommandé pour les tilesets et le level design, jugés trop compliqués dans Aseprite (tr, 2025) — [avis](https://steamcommunity.com/profiles/76561198105973240/recommended/431730/). Des utilisateurs venus de Pyxel Edit regrettent sa palette plus malléable et ses tuiles moins obscures (2025) — voir la base
- Pro Motion NG : « pro motion ng(alot better than Aseprite) » (r/RPGMaker, 2025-11-27) — [commentaire](https://www.reddit.com/r/RPGMaker/comments/1p7q6ef/asset_creation_guidance/nqzry8x/). Pro Motion est plus complet mais plus complexe (2025-06-15) — [commentaire](https://www.reddit.com/r/PixelArt/comments/1lb7ntp/any_benefit_to_switching_to_aesprite_over_using/mxun2yx/). Un acheteur bloqué par un écran noir passe à Pro Motion NG, « Um Welten besser » (de, 2023) — [avis](https://steamcommunity.com/profiles/76561197974003269/recommended/431730/)
- Krita, CSP, GIMP, Paint.net. « For $20, get Krita instead. » (2025) — [avis](https://steamcommunity.com/profiles/76561198120749753/recommended/431730/). Krita + extensions de tramage conseillé pour le pixel art HD indexé (zh, 2026) — voir la base
- Article d'alternatives d'un éditeur IA (2026-08-19) : on part rarement à cause du prix, plutôt à cause du temps passé à dessiner chaque frame. Aseprite ne s'installe pas sur Chromebook ni sur les PC d'école. Lu via un outil de résumé — [article](https://www.sprite-ai.art/blog/aseprite-alternatives)
- Devlog d'un concurrent (Manabit), « 5 Reasons Why I Outgrew Aseprite », lu via un extrait de recherche car la page est derrière Cloudflare : formes aplaties en pixels figés, jeu de formes minimal, effets destructifs — [devlog](https://coldfox-co.itch.io/manabit/devlog/1641051/5-reasons-why-i-outgrew-aseprite)
- Article d'un générateur de planches (2026) : l'export de planche ne marche que sur le document ouvert, et il n'existe pas de sortie Godot SpriteFrames, Tiled .tsj ni Sparrow XML. Lu via un outil de résumé — [article](https://spritesheetgenerator.online/blog/best-pixel-art-software-2026)
- Contrepoint. Des intervenants Reddit jugent Aseprite « one of the more intuitive ones » parmi les éditeurs pixel (2026-07-12) — [commentaire](https://www.reddit.com/r/PixelArt/comments/1uuhjub/aseprite_alternative/ox3ifme/). L'animation par cels liés est saluée même par des détracteurs, dans un avis de 2022 (ancien) — voir la base

### Inferences
- Pour qui quitte Aseprite par principe ou par prix, LibreSprite et Pixelorama sont les points de chute. Pour qui part pour l'ergonomie ou la profondeur d'outils, ce sont Pyxel Edit, Pro Motion et Krita. La raison d'animation n'est presque jamais citée : c'est le point fort qui retient.

### Gaps
- Les sites comparatifs trouvés (alternativeto, saashub, TourBox, builder.io) sont pauvres ou générés automatiquement. Aucun n'a été retenu comme source de reproche, sauf les trois articles cités.
- Aucun chiffre de migration (part d'utilisateurs partis vers X) n'a été trouvé.

## 4. Reproches transposables à un éditeur à cellules ou à glyphes (grille, tuiles, polices, texte, mise à l'échelle)

### Takeaway
Plusieurs reproches tombent pile sur le périmètre d'Asciitect :
- **Texte** : édition figée, pas de multi-ligne, polices bitmap absentes, petites tailles illisibles.
- **Glyphes CJK** : caractères tassés ou « déchirés » selon la police.
- **Grille** : réglages non conservés d'un document à l'autre ; tuiles rangées dans une grille rigide.
- **Échelle d'UI** : par paliers grossiers (100 / 200 %), avec du flou au dézoom.
- **Durées** : la valeur par défaut de 100 ms est jugée mauvaise.
- **Timeline** : pas de vignettes ni de vue d'ensemble des frames.
- **Export** : JSON de métadonnées pauvre.
- **Raccourcis** : cassés en disposition de clavier non latine.
- **Outil actif** : rien ne le distingue (curseur du seau identique à celui du pinceau).

### Cited Findings
- Après une mise à jour, le chinois de l'interface est tassé (zh, 2025, 3130 h) — voir la base, avis 196970248. Les glyphes chinois des annotations sont « déchirés » avec la police par défaut (zh, 2026) — voir la base, avis 236619280.
- Outil texte : retour à la ligne absent (2026) — [commentaire](https://www.reddit.com/r/aseprite/comments/1kcwpsb/how_do_i_use_enter_with_text_tool/nxkbnbt/) ; texte non éditable après validation (2025) — [avis](https://steamcommunity.com/profiles/76561198863936957/recommended/431730/) ; saisie dans une fenêtre au lieu de l'édition en place (HN 2024) — [HN](https://news.ycombinator.com/item?id=40522928) ; petites polices à dessiner à la main (2026) — [commentaire](https://www.reddit.com/r/osr/comments/1wfj6cs/oc_i_made_a_minimalist_systemneutral_pixel_art/p9nvc7l/)
- Grille et tuiles : la grille n'est pas conservée d'un document à l'autre (2024) — [avis](https://steamcommunity.com/profiles/76561198066158302/recommended/431730/) ; la palette de tuiles est une grille rigide (2025) — [commentaire](https://www.reddit.com/r/PixelArt/comments/1n2cdyg/question_when_youre_exporting_your_tilemap_do_you/nb675nc/) ; tilesets compliqués (2025) — [avis](https://steamcommunity.com/profiles/76561198105973240/recommended/431730/)
- Échelle et netteté : l'UI est soit minuscule soit énorme, sans palier intermédiaire (2025) — [avis](https://steamcommunity.com/profiles/76561198064927274/recommended/431730/). Le zoom procède par paliers et l'image devient floue au dézoom (pt, 2026, 605 h) — voir la base, avis 235848366.
- Timeline et durées : pas de vignettes (2026) — [avis](https://steamcommunity.com/profiles/76561199195239434/recommended/431730/) ; 100 ms par défaut (2025) — [commentaire](https://www.reddit.com/r/PixelArt/comments/1jehjo2/which_is_better_faster_or_slower/mindqq8/)
- Export : JSON limité (2025) — [avis](https://steamcommunity.com/profiles/76561198029220025/recommended/431730/) ; destination d'export introuvable (2024, 2026) — voir plus haut
- Raccourcis en cyrillique (2026) — [avis](https://steamcommunity.com/profiles/76561198963516206/recommended/431730/) ; curseur du seau identique à celui du pinceau (2025) — [avis](https://steamcommunity.com/profiles/76561198008715312/recommended/431730/)
- Peu de motifs de tramage, comparé à Pro Motion (2026) — [commentaire](https://www.reddit.com/r/aseprite/comments/1ukby0y/my_first_dive_into_pixel_art/ouvpczd/). La transposition naturelle serait un jeu de caractères de trame (░▒▓).

### Inferences
- Un éditeur de caractères a l'occasion de faire du texte un citoyen de premier rang : saisie en place, multi-ligne, éditable après coup, polices bitmap natives, chasse CJK maîtrisée. C'est précisément le point le plus faible d'Aseprite, cité par des utilisateurs par ailleurs fidèles.
- Plusieurs reproches portent sur des valeurs par défaut (durée de frame, grille, dossier d'export, curseur). Ce sont des décisions bon marché et très visibles.
- Les reproches multi-calques et multi-frames (transformation qui ne s'affiche que sur un calque, déplacement qui touche toutes les frames, sélection de plage incohérente) sont à regarder de près. Asciitect reprend le modèle calques × frames d'Aseprite.

### Gaps
- Aucune plainte publique spécifique à l'export GIF d'Aseprite n'est remontée hors du tracker. En dehors du ratio de pixel, absent pour les planches (ancien, 2021), il n'y a rien sur la qualité ni sur les durées minimales des GIF.
- Le forum Steam « Discussions » de l'app n'a pas été lu au-delà des titres. Il contient vraisemblablement d'autres rapports (flou, échelle 200 %, outil texte 2024-2025).
