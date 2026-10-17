# Reproches des utilisateurs : éditeurs de pixel art et d'animation de sprites pour ordinateur, hors Aseprite (état au 16 octobre 2026)

Périmètre : Pixelorama, LibreSprite, Pyxel Edit, GraphicsGale, Cosmigo Pro Motion NG, GrafX2, PikoPixel, Pixen, Krita, GIMP et Photoshop employés pour le pixel art, plus les outils récents trouvés (PixiEditor 2.x, Pixel Studio version Steam, Pixel Composer, PixelOver, Stipple Effect, Besprited) et trois outils voisins vendus sur Steam (Pixelmash, Marmoset Hexels 3, Pixel FX Designer).

Base structurée : `base/pixel_bureau_autres.jsonl`, **225 lignes** (une ligne par reproche distinct). Le fichier se charge ligne par ligne sans erreur, les valeurs des champs à liste fermée sont valides et il n'y a pas de doublon (même URL et même reproche). Chaque citation marquée « brut » ou « archive » a été comparée mot pour mot au texte récupéré. Deux citations, vérifiées à la main dans la sortie de l'outil, n'ont pas pu passer ce contrôle automatique. Les lignes marquées « résumé » (Photoshop, GrafX2) viennent d'un outil de lecture qui résume les pages : leurs citations sont à revérifier.

Répartition : 137 lignes transposables à un éditeur ASCII animé (« oui »), 61 en partie (« partiel »), 27 non. Thèmes les plus fournis : animation et timeline (38), export (26), stabilité et performance (22), maintenance du projet (15), plate-forme et installation (14).

Sources lues :
- l'API de recherche GitHub, triée par réactions puis par commentaires (Pixelorama, LibreSprite, PixiEditor, Pixen, Stipple Effect) ;
- l'API REST de bugs.kde.org (Krita, composant Animation) ;
- l'API GitLab de GNOME (GIMP) ;
- l'API JSON des avis Steam, avec tous les avis négatifs pour 13 applications ;
- les forums Discourse de Cosmigo (community.cosmigo.com) et de Krita-Artists ;
- l'archive statique du forum Pyxel Edit ;
- l'archive Reddit PullPush (recherche générale ; les requêtes ciblées ont été bloquées par une erreur 429) ;
- les pages officielles (graphicsgale.com, pyxeledit.com, docs.krita.org) et l'API Homebrew.

---

## Question 1 : les principaux reproches, outil par outil

### À retenir
Les reproches suivent la maturité de chaque outil :
- **Pixelorama** : peu d'avis négatifs, surtout des bogues ponctuels d'export et de plate-forme.
- **LibreSprite** : retard sur Aseprite et application qui ne s'ouvre pas sur Mac.
- **PixiEditor 2.x** : régressions de performance, plantages et animation encore fragile.
- **Pro Motion NG** : courbe d'apprentissage et timeline commune à tous les calques.
- **Pyxel Edit** : abandon.
- **Krita, GIMP, Photoshop** : outils non pensés pour les frames de pixel art.
- **Outils récents vendus sur Steam** (Pixel Composer, PixelOver, Pixel FX Designer) : instabilité et documentation absente.

### Constats sourcés

**Signaux de volume sur Steam (avis négatifs sur le total, au 16/10/2026)**
- Pixelorama : 4 sur 87.
- Pro Motion NG : 10 sur 144.
- Pixel Studio : 281 sur 6 228.
- PixiEditor : 42 sur 296.
- Pixel Composer : 64 sur 296.
- PixelOver : 30 sur 211.
- Pixelmash : 19 sur 64.
- Marmoset Hexels 3 : 29 sur 333.
- Pixel FX Designer : 31 sur 149.

Source : [API des avis Steam, Pixelorama](https://store.steampowered.com/appreviews/2779170?json=1&language=all&num_per_page=0). Même requête avec les identifiants 671190, 1204050, 2218560, 2299510, 1762550, 958210, 428340 et 939360.

**Pixelorama**
- Les réactions sur GitHub sont faibles : le maximum est +7, pour [« Snap app is broken »](https://github.com/Orama-Interactive/Pixelorama/issues/1062). Le dépôt compte 10 563 étoiles et 84 issues ouvertes, avec des versions toutes les quelques semaines (1.2.3 le 15/09/2026). Source : [versions](https://github.com/Orama-Interactive/Pixelorama/releases).
- Perte de données : réordonner les onglets puis enregistrer « renames files and overwrites without confirmation » — [#901](https://github.com/Orama-Interactive/Pixelorama/issues/901) (2023, corrigé).
- Lecture de l'animation et aperçu des GIF/APNG plus lents que les durées réglées — [#1001](https://github.com/Orama-Interactive/Pixelorama/issues/1001), 19 commentaires.
- Échecs d'export GIF récurrents — [#1595](https://github.com/Orama-Interactive/Pixelorama/issues/1595) (2026, ouvert), [#650](https://github.com/Orama-Interactive/Pixelorama/issues/650), [#1260](https://github.com/Orama-Interactive/Pixelorama/issues/1260).
- Exporter en vidéo suppose de télécharger FFmpeg et d'en saisir le chemin à la main — [Reddit, réponse d'un contributeur](https://www.reddit.com/r/PixelArtTutorials/comments/1u5g5tf/how_to_export_pixel_animation_in_pixelorama_to_mp4/orqg8te/).
- Calques et timeline sont fusionnés en un seul panneau : masquer l'un cache l'autre — [#1610](https://github.com/Orama-Interactive/Pixelorama/issues/1610).
- Défilement de la barre de frames devenu très lent en 1.1.7 — [#1392](https://github.com/Orama-Interactive/Pixelorama/issues/1392).
- L'avis Steam négatif le mieux noté (4 votes) dit « Confusing and un intuitive. » — [Steam](https://steamcommunity.com/app/2779170/reviews/?browsefilter=toprated). Le lien précis de l'avis est dans la base.

**LibreSprite**
- Le groupe de plaintes le plus volumineux concerne macOS sur puces Apple : l'application est déclarée « damaged » ou plante au lancement.
  - [#557](https://github.com/LibreSprite/LibreSprite/issues/557) : 17 commentaires.
  - [#552](https://github.com/LibreSprite/LibreSprite/issues/552) : +3, 18 commentaires.
  - [#531](https://github.com/LibreSprite/LibreSprite/issues/531) : +5.
  - [#540](https://github.com/LibreSprite/LibreSprite/issues/540) : 24 commentaires.
  - [#230](https://github.com/LibreSprite/LibreSprite/issues/230) : 23 commentaires, toujours ouvert.
- Le discours dominant sur Reddit : « it won't have any of the newer Aseprite features. » — [Reddit 2026](https://www.reddit.com/r/DigitalArt/comments/1wf8mnj/getting_started_with_pixel_art_continue_using/p9l56hb/).
- Le curseur ne montre pas l'empreinte du pinceau — [#582](https://github.com/LibreSprite/LibreSprite/issues/582), +6 (le plus soutenu des issues récents).
- Rendu des polices TTF cassé en 1.2-dev — [#560](https://github.com/LibreSprite/LibreSprite/issues/560).
- Blocage complet avec certains noms de calques — [#503](https://github.com/LibreSprite/LibreSprite/issues/503).

**PixiEditor (version 2.0 sortie en 2025)**
- Avis négatif le plus voté (25 votes) : « Severely lacks basic features » — pas de règles, de guides ni d'outil polygone. Source : [Steam](https://steamcommunity.com/app/2218560/negativereviews/).
- Lenteur et plantages après les mises à jour 2.x (avis russe, turc et anglais, 2025-2026) ; changements de calque et créations de calques automatiques — avis détaillés dans la base.
- Issues GitHub les plus soutenues :
  - paquet Flathub : [#772](https://github.com/PixiEditor/PixiEditor/issues/772), +21 ;
  - paquet Flatpak/AppImage : [#1002](https://github.com/PixiEditor/PixiEditor/issues/1002), +17 ;
  - palette indexée et tramage : [#1034](https://github.com/PixiEditor/PixiEditor/issues/1034), +11 ;
  - fenêtre décalée sous Windows : [#1023](https://github.com/PixiEditor/PixiEditor/issues/1023), 36 commentaires.
- Le dépôt compte 287 issues ouvertes et publie une version presque chaque mois.

**Pixel Studio (application d'abord mobile, portée sur Steam)**
- Méfiance liée à l'IA : les œuvres publiées dans la galerie servent à l'entraîner. Avis négatif le plus voté : 29 votes, puis 16, 13 et 9 votes — [Steam](https://steamcommunity.com/app/1204050/negativereviews/).
- Fonctions passées derrière un abonnement Pro :
  - mode sombre (18 votes) ;
  - export au-delà de 1024 px ;
  - palettes de plus de 50 couleurs.
- Interface de téléphone sur ordinateur : « treats my computer like its a phone ».

**Pro Motion NG**
- L'avis le plus voté (73 votes, 2018) le juge puissant mais encombrant face à Aseprite et Pyxel Edit — [Steam](https://steamcommunity.com/app/671190/negativereviews/).
- Forum : sujet le plus soutenu en demandes animation, des frames contrôlables calque par calque — [t/349](https://community.cosmigo.com/t/349.json) : 25 messages, 12 « j'aime », 4 743 vues.
- Problèmes Mac et HiDPI — [t/1307](https://community.cosmigo.com/t/1307.json) : 45 messages, 6 404 vues.

**Pyxel Edit**
- Sur l'archive du forum (« read-only archive… (2013–2022) »), voici les fils les plus actifs.
  - [« Is Pyxel Edit Dead? »](https://pyxeledit.com/forum/thread/1875-is-pyxel-edit-dead.html) : 20 réponses, 8 612 vues.
  - [Wacom, à-coup en début de trait](https://pyxeledit.com/forum/thread/382-wacom-bamboo-tablet-initial-stroke-hiccup.html) : 26 497 vues.
  - [Boîte de sauvegarde gelée sous Catalina](https://pyxeledit.com/forum/thread/1916-macos-catalina-save-dialog-freeze.html) : 45 réponses.

**GraphicsGale**
- Peu de plaintes en ligne. Reddit relève des gels à l'ouverture d'un fichier ([2024](https://www.reddit.com/r/PixelArtTutorials/comments/1fjlzdv/graphicsgale_freezes_when_i_try_to_open_a_file/), [2025](https://www.reddit.com/r/PixelArtTutorials/comments/1kzimsr/help_graphicsgale_freezes_when_opening_multiple/)), des planches de sprites corrompues ([2023](https://www.reddit.com/r/software/comments/11y07bm/im_using_graphicsgale_and_it_wont_export/)) et l'usage de Wine sous Linux.

**GrafX2**
- Calques et animation s'excluent : le code partage les mêmes structures, et le format GIF sert aux deux — [liste de diffusion, 2023](https://groups.google.com/g/GrafX2/c/kjrlRmIDws8) (résumé).

**PikoPixel et Pixen**
- PikoPixel : dernière version 1.0b10 en janvier 2021. Son paquet Homebrew est désactivé depuis le 01/09/2026 (« fails_gatekeeper_check ») — [Homebrew](https://formulae.brew.sh/cask/pikopixel).
- Pixen : dernier commit en septembre 2016, issues désactivées — [GitHub](https://github.com/Pixen/Pixen).

**Krita**
- L'équipe écrit « pixel art definitely is not in our vision statement » — [Krita-Artists 2020](https://krita-artists.org/t/krita-for-pixel-art/11584).
- Récit d'animation le plus soutenu (16 « j'aime » pour le message, 60 pour le sujet) : même 18 frames donnent « a horrible experience » — [Krita-Artists 2024](https://krita-artists.org/t/krita-animation-workflow-notes-when-i-animated/95869).

**GIMP**
- La durée de chaque frame s'écrit dans le nom du calque, sous la forme « (100ms) ». Le filtre Optimiser réécrit ces noms et efface les durées personnalisées — [GIMP #3885](https://gitlab.gnome.org/GNOME/gimp/-/issues/3885).
- Le délai réglé en millisecondes ne fonctionne pas à l'export — [GIMP #8285](https://gitlab.gnome.org/GNOME/gimp/-/issues/8285).

**Photoshop**
- Fil « Photoshop Timeline is Completely Unintuitive » (2017, 2 698 vues, réponses jusqu'en 2024). On y lit : une frame ne crée pas de calque, durée par défaut de 5 secondes, frames empilées au passage à la timeline vidéo — [Adobe Community](https://community.adobe.com/t5/photoshop-ecosystem-discussions/photoshop-timeline-is-completely-unintuitive/td-p/8914274) (résumé).

**Outils récents vendus sur Steam**
- Pixel Composer :
  - l'avis le plus voté (34 votes, 1 878 h) cite « insane amount of bugs and crashes » ;
  - un avis (19 votes) rapporte que la sauvegarde efface l'ancien fichier avant d'écrire le nouveau, si bien qu'un plantage pendant Ctrl+S détruit le projet ;
  - source : [Steam](https://steamcommunity.com/app/2299510/negativereviews/).
- PixelOver : gels, lenteur, aucune documentation, export GIF qui échoue — [Steam](https://steamcommunity.com/app/1762550/negativereviews/).

### Ce que j'en déduis
- Pour les outils libres et actifs (Pixelorama, PixiEditor), les reproches sont des bogues précis, déposés et souvent corrigés vite. Pour les outils figés (Pyxel Edit, Hexels, Pixen), le reproche unique devient « abandonné ».
- Les avis Steam négatifs les mieux notés visent presque toujours une rupture de confiance : perte de données, fonctions retirées vers une version payante, IA, abandon. Les fonctions manquantes passent après.

### Lacunes
- Votes Bugzilla de Krita : le champ est revenu vide par l'API. L'ordre des bugs n'est donc pas pondéré par les votes.
- GrafX2 : l'API GitLab ne liste pas les issues publiques. Il manque les plaintes d'utilisateurs ordinaires, seule la liste de diffusion a été lue.
- Reddit : seules les recherches générales ont abouti (PullPush a renvoyé l'erreur 429 sur toutes les requêtes ciblées). Le volume réel de Reddit est sous-représenté, surtout pour Krita, GIMP et Photoshop.

---

## Question 2 : la santé des projets et son effet sur la confiance

### À retenir
L'abandon, réel ou supposé, est le reproche qui fait fuir le plus sûrement. Pyxel Edit et Hexels perdent leurs utilisateurs pour cette seule raison. LibreSprite pâtit de son image de « vieil Aseprite figé ». GraphicsGale est jugé daté alors qu'il reçoit encore des mises à jour en 2026.

### Constats sourcés
- **Pyxel Edit**
  - Le développeur écrit en 2019 que son emploi lui prend son énergie et cite « issues with the platform (Adobe Air) that I don't know how to work around » — [forum](https://pyxeledit.com/forum/thread/1875-is-pyxel-edit-dead.html).
  - En 2022, une version 0.5.0 est promise « soonish », puis « Sorry, not yet. » — [forum](https://pyxeledit.com/forum/thread/2051-pyxeledit-update-0-5-0.html).
  - Le forum est passé en lecture seule (2013–2022) — [archive](https://pyxeledit.com/forum/).
  - Achat direct impossible à cause des règles fiscales européennes, l'achat passe par Humble — [page d'achat](https://pyxeledit.com/get.php).
  - En 2024-2025, Reddit le déconseille : « not updated anymore » ([2025](https://www.reddit.com/r/PixelArtTutorials/comments/1oyq2rb/is_there_any_pixel_animation_app_that_isnt/nptc4ns/)), Aseprite « updated faster and better » ([2025](https://www.reddit.com/r/PixelArtTutorials/comments/1omrm3i/best_softwaretools/nn9ikmu/)).
- **LibreSprite**
  - Versions stables : 1.0 (11/2021), 1.1 (12/2023), 1.2 restée en préversion (03/2025), 1.3 (02/10/2026) — [versions](https://github.com/LibreSprite/LibreSprite/releases).
  - Un fork, Besprited, est créé en janvier 2026 — [GitHub](https://github.com/veritaware/Besprited) ; 26 étoiles.
  - Le reproche habituel : « a little behind feature-wish » — [Reddit 2026](https://www.reddit.com/r/PokemonRMXP/comments/1x0hdml/what_website_or_software_is_used_for_sprite_work/pelcvke/).
- **GraphicsGale**
  - Seulement pour Windows, gratuit depuis 2017.
  - L'historique officiel montre des versions 2.09 (2023), 2.10 (07/2024) et 2.11.00 à 2.11.03 (avril-mai 2026, avec « Extract Sprites ») — [historique](https://graphicsgale.com/files/historyEN.txt).
  - Il reste présenté comme un vieux programme à « die hard fans » — [Reddit 2026](https://www.reddit.com/r/PixelArt/comments/1uuhjub/aseprite_alternative/ox3ifme/).
  - Les sources se contredisent : la perception (« daté ») et les faits (« maintenu ») divergent.
- **Pro Motion NG**
  - Le développeur reconnaît en mars 2026 : « Another, bigger task being still open is redoing the timeline. » — [t/1692](https://community.cosmigo.com/t/1692.json).
  - La timeline par calque est promise depuis 2018 — [t/349](https://community.cosmigo.com/t/349.json).
- **Marmoset Hexels 3** : « So sad to see a masterpiece of a software getting abandoned like this! » (46 votes) ; « no longer gets any updates » (35 votes) — [Steam](https://steamcommunity.com/app/428340/negativereviews/).
- **Krita** : le refus explicite de viser le pixel art (2020) — [Krita-Artists](https://krita-artists.org/t/krita-for-pixel-art/11584) — se lit encore en 2026 : un bogue de cercle connu depuis 2017 n'est « not a real problem for them » — [Reddit](https://www.reddit.com/r/krita/comments/1929v0h/how_do_i_get_krita_to_do_a_perfect_circle_with/p3sx4mr/).
- **Pixel Composer** : « More new things than actual bug fixing. » (11 votes). Les mises à jour cassent les anciens projets (10 votes) — [Steam](https://steamcommunity.com/app/2299510/negativereviews/).
- **Pixel FX Designer** : « it always been discontinued », à propos de l'éditeur CodeManu — [Steam](https://steamcommunity.com/app/939360/negativereviews/).
- **macOS récents**
  - Pixelorama et PikoPixel ont perdu leur paquet Homebrew le 01/09/2026 pour échec de Gatekeeper — [Pixelorama](https://formulae.brew.sh/cask/pixelorama), [PikoPixel](https://formulae.brew.sh/cask/pikopixel).
  - LibreSprite est déclaré « endommagé » sur Mac à puce Apple (issues listées en question 1).

### Ce que j'en déduis
- La confiance dépend de signes visibles : une date de dernière version, un forum qui répond, une signature Mac valide. Un outil sans activité visible depuis plus d'un an est présenté comme mort, même s'il marche.
- Pour Asciitect, publier des versions régulières, signées et notées, et tenir un journal des changements public, protège contre ce reproche autant que les fonctions elles-mêmes.

### Lacunes
- Le numéro de la dernière version de Pyxel Edit n'est pas confirmé : le forum mentionne une 0.4.8 en 2019, et aucune 0.5 n'a été trouvée.
- Aucune donnée de ventes ni de nombre d'utilisateurs pour mesurer l'effet réel de l'abandon.

---

## Question 3 : les difficultés propres à l'animation

### À retenir
Six familles de reproches reviennent :
- **Calques de longueurs ou de cadences différentes** : demande très forte, rarement satisfaite.
- **Organisation en boucles nommées (tags)** : demandée partout où elle manque.
- **Onion skin** :
  - pas de couleurs distinctes pour le passé et le futur ;
  - affiché pendant la lecture ;
  - ne boucle pas ;
  - disparaît après une transformation.
- **Fidélité des durées** : lecture plus lente que réglé, GIF faussé, dernière frame retenue trop longtemps.
- **Export GIF et planches de sprites** : échecs, réglages oubliés, export par lots absent.
- **Longues animations** : insérer ou décaler une frame est fastidieux.

### Constats sourcés
**Timing par calque**
- Pro Motion : tous les calques suivent la même suite de frames (« the layers are all linked together for animation », [t/349](https://community.cosmigo.com/t/349.json)) ; demande d'une timeline par calque ([t/1197](https://community.cosmigo.com/t/1197.json), 2022).
- Pyxel Edit : une balle de 2 frames et un fond de 5 frames ne bouclent pas chacun à son rythme ; réponse : « You can't solve this in pyxel edit. » — [Reddit 2025](https://www.reddit.com/r/gamedev/comments/1j8hf9w/help_i_dont_know_how_to_seperate_my_animations_on/mh64qvx/).
- Photoshop : une queue qui a plus de frames que le corps oblige à des allers-retours d'export — [Reddit 2026](https://www.reddit.com/r/gamedev/comments/1wiqfkg/our_animation_pipeline_is_insanely_labor/).
- GrafX2 : calques et animation impossibles à combiner — [liste de diffusion](https://groups.google.com/g/GrafX2/c/kjrlRmIDws8).

**Tags et boucles nommées**
- Pro Motion : groupes de frames « prévus, sans date » — [t/1510](https://community.cosmigo.com/t/1510.json).
- PixiEditor : plusieurs animations par fichier ([#1482](https://github.com/PixiEditor/PixiEditor/issues/1482)) et lecture en boucle sur une plage ([#1423](https://github.com/PixiEditor/PixiEditor/issues/1423)).
- Krita : étiquettes de frames ([518079](https://bugs.kde.org/show_bug.cgi?id=518079)), interpolation et boucles ([495071](https://bugs.kde.org/show_bug.cgi?id=495071)).
- Pixelorama a dû l'ajouter après une demande « comme Aseprite » ([#127](https://github.com/Orama-Interactive/Pixelorama/issues/127), 2020).

**Onion skin**
- PixiEditor :
  - pas de couleurs passé/futur (Steam, 4 votes) et pas de réglage séparé avant/après ([#1116](https://github.com/PixiEditor/PixiEditor/issues/1116)) ;
  - affiché pendant la lecture ([#1632](https://github.com/PixiEditor/PixiEditor/issues/1632)) ;
  - inopérant sur fond blanc ([#1633](https://github.com/PixiEditor/PixiEditor/issues/1633)).
- Krita :
  - disparaît après une transformation ([510957](https://bugs.kde.org/show_bug.cgi?id=510957)) ;
  - ne boucle pas ([510845](https://bugs.kde.org/show_bug.cgi?id=510845)) ;
  - mal composité ([405753](https://bugs.kde.org/show_bug.cgi?id=405753), confirmé depuis 2019) ;
  - pas d'option pour l'afficher au-dessus du dessin ([486808](https://bugs.kde.org/show_bug.cgi?id=486808)).
- Pixelorama : pas d'aperçu des frames visées par un remplissage sur plusieurs frames ([#1499](https://github.com/Orama-Interactive/Pixelorama/issues/1499)).

**Fidélité des durées**
- Pixelorama : lecture plus lente que réglé ([#1001](https://github.com/Orama-Interactive/Pixelorama/issues/1001)).
- Krita :
  - dernière frame retenue trop longtemps au redémarrage de la boucle ([523112](https://bugs.kde.org/show_bug.cgi?id=523112), 2026) ;
  - GIF au-delà de 50 fps irréguliers, sans avertissement, à cause du pas de 10 ms ([403873](https://bugs.kde.org/show_bug.cgi?id=403873)).
- Pro Motion : durées GIF faussées dès qu'il y a plusieurs calques ([t/1369](https://community.cosmigo.com/t/1369.json)) ; plantage avec une cadence de 0 fps ([t/1547](https://community.cosmigo.com/t/1547.json)).
- GIMP : délai ignoré ([#8285](https://gitlab.gnome.org/GNOME/gimp/-/issues/8285)) ; durées perdues après Optimiser ([#3885](https://gitlab.gnome.org/GNOME/gimp/-/issues/3885)).
- Photoshop : 5 secondes par frame par défaut ([Adobe Community](https://community.adobe.com/t5/photoshop-ecosystem-discussions/photoshop-timeline-is-completely-unintuitive/td-p/8914274), résumé).
- Pixel FX Designer : options de délai sans effet ([Steam](https://steamcommunity.com/app/939360/negativereviews/)).

**Export**
- Pixelorama : GIF en échec ([#1595](https://github.com/Orama-Interactive/Pixelorama/issues/1595)) ; réglages de planche non mémorisés ([#1503](https://github.com/Orama-Interactive/Pixelorama/issues/1503)).
- PixiEditor : GIF qui clignote ([#1613](https://github.com/PixiEditor/PixiEditor/issues/1613)).
- Pro Motion : pas d'export par lots, ce qui coûte « hours » ([t/1239](https://community.cosmigo.com/t/1239.json)).
- Krita :
  - plantages au rendu ([Reddit 2025](https://www.reddit.com/r/krita/comments/1l78mey/made_this_pixel_animation_on_krita_oc/)) ;
  - chemins en chinois qui font échouer l'export ([506896](https://bugs.kde.org/show_bug.cgi?id=506896)) ;
  - réglages de rendu réinitialisés ([499283](https://bugs.kde.org/show_bug.cgi?id=499283)) ;
  - le FFmpeg intégré ne couvre que WebM, Matroska et OGG, donc le GIF demande encore l'installation de FFmpeg — [manuel](https://docs.krita.org/en/reference_manual/render_animation.html). C'est une déduction : la liste des formats intégrés ne cite pas le GIF.
- Pixel FX Designer : pas de planche sur une seule ligne ; une boucle impose 60 frames.
- Pyxel Edit : GIF limité à 256 couleurs ([forum](https://pyxeledit.com/forum/thread/369-animated-gif-limitation.html)).
- Pixel Studio : « encoding limit » quand l'animation a trop de frames ([Reddit 2026](https://www.reddit.com/r/u_Inkashes24/comments/1vv91kl/wip/p61k7p4/)).

**Longues animations**
- Pyxel Edit : insérer une frame dans une animation à plusieurs calques oblige à recopier chaque calque ([forum t/792](https://pyxeledit.com/forum/thread/792-frame-management-improvements.html)).
- Pro Motion : sur 60 à 200 frames, dupliquer avec décalage, peindre ou déplacer sur plusieurs frames est répétitif ([t/1389](https://community.cosmigo.com/t/1389.json)).
- Krita : impossible d'insérer une frame où l'on veut, logique des frames vides jugée absurde ([Reddit 2025](https://www.reddit.com/r/animation/comments/1ku74j4/best_apps_for_animation_in_2025/)) ; trois heures pour une boucle de 6 frames ([Reddit 2025](https://www.reddit.com/r/IndieDev/comments/1ph8hzc/animated_cover_art_is_finished_for_devlog_release/)).

**Cohérence du modèle**
- PixiEditor :
  - frame fantôme après rechargement ([#789](https://github.com/PixiEditor/PixiEditor/issues/789)) ;
  - dupliquer un calque ne copie pas son animation ([#826](https://github.com/PixiEditor/PixiEditor/issues/826)) ;
  - ajouter une frame pendant qu'une forme n'est pas validée met la forme dans la mauvaise frame ([#1404](https://github.com/PixiEditor/PixiEditor/issues/1404)).
- PixelOver : nœuds de maillage perdus quand la tête de lecture bouge (Steam).

### Ce que j'en déduis
- Le besoin le plus précis et le moins servi est **une longueur de boucle par calque**, par exemple un fond sur 5 frames et un personnage sur 2. Un éditeur ASCII qui composerait des calques à cycles indépendants répondrait à une demande que Pro Motion, Pyxel Edit, Photoshop et GrafX2 ne satisfont pas.
- Plusieurs défauts de durée se vérifient sans humain : comparer, à la lecture et dans le GIF produit, la durée mesurée de chaque frame à la durée réglée.
- Valider les durées saisies (0 fps fait planter Pro Motion) et prévenir quand le GIF arrondit à 10 ms (Krita 403873) rejoint directement la question P11 d'Asciitect (les GIF à 10 ms).

### Lacunes
- Krita sans durée par frame en millisecondes (cadence fixe et frames maintenues) : je n'ai pas trouvé de reproche explicite et sourcé, donc rien n'est dans la base.
- Pas de données sur la lecture en aller-retour (ping-pong) ou les plages de lecture dans GraphicsGale et GrafX2.

---

## Question 4 : l'ergonomie (échelle de l'interface, apprentissage, raccourcis, tablette, performance, plantages, autosave)

### À retenir
Trois sujets dominent :
- **la perte de données** : sauvegarde non atomique, autosave absent ou cassé, projets cassés par les mises à jour ;
- **la lenteur** : sur grande toile, avec la grille affichée, ou après une mise à jour ;
- **l'apprentissage** : interfaces qui ignorent les conventions (Pro Motion), interfaces de téléphone (Pixel Studio), nœuds peu accessibles (PixiEditor, Pixel Composer), documentation absente (PixelOver, Pixel Composer, Pixel FX Designer).

L'échelle de l'interface et la tablette graphique sont des irritants constants mais de faible volume.

### Constats sourcés
**Perte de données**
- Pixel Composer efface l'ancien fichier avant d'écrire le nouveau, même pour l'autosave (19 votes, [Steam](https://steamcommunity.com/app/2299510/negativereviews/)).
- PixiEditor :
  - pas d'autosave et bouton de récupération cassé (8 votes, 2023) ;
  - projet détruit après 20 h (2026) ;
  - œuvres disparues après la 2.0 ([Steam](https://steamcommunity.com/app/2218560/negativereviews/)).
- Pixelorama écrase des fichiers après réordonnancement des onglets ([#901](https://github.com/Orama-Interactive/Pixelorama/issues/901)).
- Pro Motion : projet illisible après un plantage pendant l'enregistrement ([t/1072](https://community.cosmigo.com/t/1072.json)).
- Krita : frames perdues après un plantage pendant l'enregistrement ([522496](https://bugs.kde.org/show_bug.cgi?id=522496)).
- Pyxel Edit : sauvegarde impossible sous Catalina, seul l'export d'image reste, sans calques ni animation ([forum](https://pyxeledit.com/forum/thread/1916-macos-catalina-save-dialog-freeze.html)).
- Pixelmash : n'ouvre pas ses propres fichiers.
- Hexels : travail « irrecuperabile ».

**Performance**
- PixiEditor :
  - toile 4K trop lente ([#685](https://github.com/PixiEditor/PixiEditor/issues/685)) ;
  - lenteur après les mises à jour, avis le plus fréquent de 2025-2026 sur Steam.
- Pixelorama :
  - grille sur grande toile ([#415](https://github.com/Orama-Interactive/Pixelorama/issues/415)) ;
  - processeur occupé au repos ([#85](https://github.com/Orama-Interactive/Pixelorama/issues/85), ouvert depuis 2019) ;
  - mémoire de l'annulation ([#883](https://github.com/Orama-Interactive/Pixelorama/issues/883)).
- LibreSprite : curseur en retard ([#310](https://github.com/LibreSprite/LibreSprite/issues/310)).
- Pro Motion : dézoom inutilisable sur gros projet ([t/1537](https://community.cosmigo.com/t/1537.json)).
- Pixel Studio : latence due au moteur Unity (6 votes).
- PixelOver : plus lent quand l'interface n'est pas en anglais (16 votes).
- Stipple Effect : la grille de pixels était la première source de plantages (note de version 1.2.3, [itch.io](https://itch.io/devlog/877644/stipple-effect-v123-out-now.amp)).

**Échelle de l'interface et accessibilité**
- PixiEditor : pas de réglage de taille ([#1107](https://github.com/PixiEditor/PixiEditor/issues/1107), 15 commentaires).
- LibreSprite : interface trop grande ([#598](https://github.com/LibreSprite/LibreSprite/issues/598)).
- Pro Motion : interface minuscule en HiDPI sur Mac ([t/1307](https://community.cosmigo.com/t/1307.json)).
- PikoPixel : texte trop petit en HiDPI sous Linux (Reddit 2022).
- Pixel Studio : mode sombre payant alors que c'est un besoin d'accessibilité (18 votes).
- Pro Motion : pas d'interface en chinois ([t/1692](https://community.cosmigo.com/t/1692.json)).

**Raccourcis et tablette**
- Pixelorama :
  - la toile défile au contact du stylet sous OpenTabletDriver ([#1133](https://github.com/Orama-Interactive/Pixelorama/issues/1133)) ;
  - pas de touche pour échanger l'outil gauche et l'outil droit ([#1153](https://github.com/Orama-Interactive/Pixelorama/issues/1153)) ;
  - Maj reste collée ([#1627](https://github.com/Orama-Interactive/Pixelorama/issues/1627)).
- LibreSprite : barre d'espace inopérante comme raccourci ([#397](https://github.com/LibreSprite/LibreSprite/issues/397)).
- PixelOver : l'espace sert à la fois à la lecture et à l'outil main (16 votes).
- Krita :
  - ajouter une frame demande trop de clics ([Reddit 2026](https://www.reddit.com/r/krita/comments/1qrfgen/animation_shortcuts/)) ;
  - la timeline n'a pas de focus clavier propre ([377098](https://bugs.kde.org/show_bug.cgi?id=377098)) ;
  - la barre suit en retard les raccourcis frame suivante/précédente ([518475](https://bugs.kde.org/show_bug.cgi?id=518475)).
- Pyxel Edit : à-coup en début de trait avec une Wacom (26 497 vues).

**Apprentissage**
- Pro Motion : « not intuitive at all » ; conventions ignorées (20 votes) ; on cherche sur Internet comment faire (12 votes).
- Pixel Studio : « treats my computer like its a phone ».
- PixiEditor :
  - documentation qui ressemble à un résumé automatique ;
  - le guide n'explique pas comment faire un GIF ;
  - flux à nœuds difficile.
- PixelOver : « lack of documentation » (16 votes).
- GIMP : « janky and has a steep learning curve ».
- Photoshop : « some fiddling » avant de faire du pixel art.

### Ce que j'en déduis
- Dans les avis négatifs, la perte de données revient avec une colère sans commune mesure avec sa fréquence. Pour Asciitect, une sauvegarde atomique (fichier temporaire puis remplacement), un autosave et une récupération vérifiés par des tests automatisés sont prioritaires.
- Les reproches de lenteur visent surtout la grille et les grandes toiles. Une grille de cellules ASCII est toujours affichée : son coût de rendu doit être mesuré dès le départ.
- La barre d'espace (lecture ou panoramique) est un conflit classique des éditeurs d'animation à trancher explicitement.

### Lacunes
- Pas de mesure chiffrée de la lenteur, seulement des témoignages.
- Peu de données sur les lecteurs d'écran et la navigation entièrement au clavier pour ces outils.

---

## Question 5 : pourquoi les utilisateurs changent d'outil, et quel manque les fait partir

### À retenir
Les départs observés suivent presque tous l'un de ces cinq déclencheurs :
- **l'abandon perçu**, qui pousse vers Aseprite ;
- **la perte de confiance** : IA, fonctions retirées vers une version payante, perte de travail ;
- **un problème de plate-forme qui bloque tout** : Wayland, Mac « endommagé », Windows seulement ;
- **un manque précis**, qui revient souvent :
  - le cisaillement (skew) ;
  - la palette indexée ;
  - les durées par calque ;
  - les tags ;
  - le cercle pixel parfait ;
- **la lourdeur de l'animation**, qui pousse vers OpenToonz ou Aseprite.

La destination la plus citée est Aseprite. Pixelorama gagne les déçus de LibreSprite, de PixiEditor et de Krita.

### Constats sourcés
**Vers Aseprite**
- Pyxel Edit : départs à cause des mises à jour lentes ([Reddit 2025](https://www.reddit.com/r/PixelArtTutorials/comments/1omrm3i/best_softwaretools/nn9ikmu/) ; [forum 2019](https://pyxeledit.com/forum/thread/1875-is-pyxel-edit-dead.html), deux bascules).
- LibreSprite : fonctions avancées manquantes ([Reddit 2026](https://www.reddit.com/r/GiftofGames/comments/1u2duk9/request_steam_aseprite_1999/)).
- Pixel Studio : par rejet de l'IA (« Once Aseprite goes on sell I'm planning to switch over », [Steam](https://steamcommunity.com/app/1204050/negativereviews/)).
- Hexels : protection anticopie (DRM) et abandon (« Buy Aseprite instead »).
- Pro Motion : jugé trop encombrant (73 votes).

**Vers Pixelorama**
- Depuis PixiEditor : collage qui crée un calque, sélection qui déforme (« switched to Pixelorama (even if its UI is less slick) », [Steam](https://steamcommunity.com/app/2218560/negativereviews/)).
- Depuis Krita : bogue de cercle non corrigé ([Reddit 2026](https://www.reddit.com/r/krita/comments/1929v0h/how_do_i_get_krita_to_do_a_perfect_circle_with/p3sx4mr/)).
- Depuis LibreSprite : problèmes Wayland ([Reddit 2026](https://www.reddit.com/r/gamedev/comments/1ujget1/how_can_i_create_sprites_for_a_2d_game_that_i/oup155c/)).

**Vers d'autres outils**
- Krita vers OpenToonz pour l'animation ([Krita-Artists 2024](https://krita-artists.org/t/krita-animation-workflow-notes-when-i-animated/95869)).
- Hexels vers Pro Motion parce que l'animation rame et plante (Steam, 2018).
- PixiEditor vers Photoshop ou GIMP, faute de fonctions de base (« I always find myself going back to the photoshop or gimp »).

**Ce qui retient malgré tout**
- Pyxel Edit garde ses fidèles grâce aux tuiles ; certains combinent Pyxel Edit pour les tuiles et Aseprite pour l'animation ([forum](https://pyxeledit.com/forum/thread/1875-is-pyxel-edit-dead.html)).
- Pro Motion garde les siens grâce à la recoloration globale de palette, jugée « irreplaceable » ([t/1692](https://community.cosmigo.com/t/1692.json)).

**Manques qui suffisent à faire partir**
- Cisaillement (LibreSprite).
- Palette indexée et vérification des couleurs parasites (Krita, PixiEditor #1034 avec +11).
- Timing par calque (Pro Motion, Pyxel Edit).
- Copier-coller avec d'autres programmes (Pixelorama #759, PixiEditor sous Linux).
- Rendu fidèle d'une police bitmap : aucun éditeur Linux trouvé, PixiEditor la rend « all pixely, but completely in the wrong way » ([Reddit 2026](https://www.reddit.com/r/linux4noobs/comments/1vhpcj1/help_with_finding_an_alternative_for_mspaint_or_a/)).

### Ce que j'en déduis
- Aseprite sert de référence de comparaison dans presque tous les fils. Pour un outil qui s'en inspire, la question n'est pas « a-t-on toutes ses fonctions ? » mais « supprime-t-on une raison de partir ? » : fiabilité des fichiers, mises à jour visibles, paquets qui s'installent.
- Deux manques concernent directement Asciitect : le rendu fidèle des glyphes et polices bitmap, et le copier-coller de texte avec les autres programmes. Ils font changer d'outil et peu d'éditeurs de pixel art y répondent.

### Lacunes
- Je n'ai trouvé aucune enquête quantitative sur les raisons de changer d'outil. Tout repose sur des témoignages, avec un biais vers ceux qui écrivent des avis négatifs.
- HN Algolia n'a pas été interrogé (manque de temps). Les requêtes Reddit ciblées par sous-forum ont échoué (erreur 429), ce qui laisse sous-évalués les reproches faits à Photoshop et à GIMP.
