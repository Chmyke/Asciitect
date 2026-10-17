# Reproches des animateurs et des exportateurs (pixel art, frame-by-frame, ASCII) — classés par problème

État au 16 octobre 2026. Base structurée associée : `base/animation_export.jsonl` (201 lignes, une plainte distincte par ligne, validée ligne à ligne en Python, UTF-8 sans BOM).
Les plaintes datées d'avant 2023 portent la mention « (ancien) ». Les citations sont verbatim, 15 mots maximum, sans nom d'utilisateur.

Méthode et limites des sources :
- GitHub (API authentifiée, GET seulement) : aseprite/aseprite, Orama-Interactive/Pixelorama, piskelapp/piskel, LibreSprite/LibreSprite, durdraw/durdraw, CameronFoxly/Ascii-Motion, asciinema/agg, charmbracelet/vhs, plus quelques dépôts de plateformes (Mastodon, Bluesky, Flutter). Corps d'issues lus en brut.
- Forum officiel Aseprite (API JSON Discourse, 33 requêtes) : les citations viennent des extraits renvoyés par la recherche (provenance « extrait-recherche »). Ce sont des extraits verbatim, mais parfois tronqués.
- Bugzilla KDE (API REST) pour Krita, forum krita-artists.org (JSON).
- HN (API Algolia).
- Code source de Chromium, Firefox (searchfox) et WebKit, lu directement (branches principales, octobre 2026).
- **Reddit inaccessible** : l'API PullPush renvoie 429 et refuse explicitement les agents (« Rate limit exceeded… »). Aucune plainte Reddit dans la base.
- **Procreate, Pro Motion NG, GraphicsGale** : aucune plainte précise et sourçable trouvée (voir Gaps). GraphicsGale n'apparaît que comme référence enviée par un utilisateur d'Aseprite.

---

## 1. Délais d'image GIF : que deviennent 0, 10 et 20 ms dans Edge/Chrome, Firefox et Safari ? Quel minimum est sûr ?

### Takeaway
Les trois moteurs appliquent la même règle, toujours en vigueur en octobre 2026 : **un délai de 10 ms ou moins (donc 0 et 10 ms en GIF) est remplacé par 100 ms**, et **20 ms est respecté**. Edge, Chrome, les applications Electron (Discord et Slack sur ordinateur) et Safari ralentissent donc tous un GIF à 10 ms d'un facteur 10. Le minimum sûr partout est **20 ms (valeur 2 en centièmes)**. L'affichage reste ensuite calé sur le rafraîchissement de l'écran, ce qui crée de petites irrégularités (jitter).

### Cited Findings
**Format**
- Dans un GIF89a, le délai est un entier en **centièmes de seconde** (« number of hundredths (1/100) of a second »), interprété seulement s'il est non nul. Une durée en millisecondes est donc toujours arrondie à 10 ms près. — [W3C, spécification GIF89a](https://www.w3.org/Graphics/GIF/spec-gif89a.txt)

**Chromium (Chrome, Edge, Electron)**
- Code actuel (branche main, oct. 2026), `DeferredImageDecoder::FrameDurationAtIndex` : `if (duration <= base::Milliseconds(10)) duration = base::Milliseconds(100);`. Le commentaire justifie : « Many annoying ads specify a 0 duration… We follow Firefox's behavior ». — [Chromium, deferred_image_decoder.cc](https://chromium.googlesource.com/chromium/src/+/refs/heads/main/third_party/blink/renderer/platform/graphics/deferred_image_decoder.cc)
- La règle vit dans le décodeur différé générique, pas dans le décodeur GIF. Elle s'applique donc aussi aux images animées APNG et WebP décodées par Blink. C'est une inférence tirée de l'emplacement du code. — même source
- Le contrôleur d'animation cale chaque changement d'image sur un « tick » de BeginFrame, c'est-à-dire l'intervalle de rafraîchissement (`SnappedToNextTick(args.frame_time, args.interval)`). S'il est en retard, il **avance plusieurs images en un tick** pour rattraper (`last_num_frames_skipped_`). Si l'image se charge plus lentement que sa propre animation pendant la première boucle, il **repart de l'image 0** au lieu de sauter des images. Le commentaire reconnaît que l'animation devient « less accurate » pour qui la synchronise avec du son. — [Chromium, cc/trees/image_animation_controller.cc](https://chromium.googlesource.com/chromium/src/+/refs/heads/main/cc/trees/image_animation_controller.cc)

**Firefox**
- `FrameTimeout::FromRawMilliseconds` : un délai de 0 à 10 ms devient 100 ms, un délai négatif devient « Forever », au-delà de 10 ms la valeur est gardée. Commentaire : « we don't want to burn energy redrawing animated images extremely fast ». Il évoque aussi IE (10 à 50 ms normalisés à 100 ms), sans que Firefox applique cette plage. — [mozilla-central, image/FrameTimeout.h](https://searchfox.org/mozilla-central/source/image/FrameTimeout.h)
- `FrameAnimator::RequestRefresh` avance en boucle `while (currentFrameEndTime <= aTime)` : il saute des images pour rattraper l'horloge. Il peut même sauter des boucles entières. — [mozilla-central, FrameAnimator.cpp](https://searchfox.org/mozilla-central/source/image/FrameAnimator.cpp) (lu via un outil de résumé)

**WebKit / Safari**
- `ImageDecoderCG.cpp` (plateformes Apple, dernier commit le 2026-10-04) lit d'abord `kCGImagePropertyGIFUnclampedDelayTime`. Ensuite, `if (duration < 11_ms) return 100_ms;`. Le commentaire est le même que dans Chromium et renvoie au bogue webkit.org/b/36082. — [WebKit, ImageDecoderCG.cpp](https://github.com/WebKit/WebKit/blob/main/Source/WebCore/platform/graphics/cg/ImageDecoderCG.cpp)
- La même règle se trouve dans `ScalableImageDecoder.cpp` (décodeurs non-CG). — [WebKit, ScalableImageDecoder.cpp](https://github.com/WebKit/WebKit/blob/main/Source/WebCore/platform/image-decoders/ScalableImageDecoder.cpp)
- Origine : bogue WebKit 36082 (2010-03-13), « GIF animates much more slowly in Safari than Firefox », résolu comme doublon. Safari s'est alors aligné sur Firefox. — [WebKit Bugzilla 36082](https://bugs.webkit.org/show_bug.cgi?id=36082)
- **Contradiction** : un tableau d'éditeur donne 60 ms minimum pour Safari et IE. Le code WebKit actuel le contredit (20 ms est respecté), comme un test MathWorks de 2022 où 0,02 s anime nettement plus vite dans Safari. Le tableau est obsolète. — [Flexitive](https://support.flexitive.com/support/solutions/articles/12000025492-images-and-videos-using-gifs) ; [MathWorks blog, 2022-03-23](https://blogs.mathworks.com/steve/2022/03/23/puzzles-about-gif-delaytime/)

**Applications natives et autres environnements**
- ImageIO d'Apple : la clé `kCGImagePropertyGIFDelayTime` est « clamped to a minimum of 100 milliseconds » ; la clé `…UnclampedDelayTime` ne l'est pas. Toute application Apple qui lit la clé « clampée » afficherait donc à 100 ms **toute** image plus courte, pas seulement celles de 10 ms. Voir Gaps pour savoir quelles applications. — [Apple, kCGImagePropertyGIFDelayTime](https://developer.apple.com/documentation/imageio/kcgimagepropertygifdelaytime) ; [Unclamped](https://developer.apple.com/documentation/imageio/kcgimagepropertygifunclampeddelaytime)
- Article de synthèse du 2022-02-19 : « nobody supports 0 delay » (Firefox, Edge, IE, Chrome, Explorateur Windows, applications Electron, applications Qt). Qt 6.2.2 utilise aussi un délai minimum. Conseil donné : « set your frame delay to 20ms instead of 10ms ». — [B. Phelps, The Fastest GIF Does Not Exist](https://www.biphelps.com/blog/The-Fastest-GIF-Does-Not-Exist) ; discussion [HN, 657 points](https://news.ycombinator.com/item?id=30405815)
- Contre-exemple : Flutter lit les GIF plus vite que prévu (issue ouverte depuis 2019, 29 réactions). Tous les lecteurs n'appliquent donc pas la règle des 100 ms. — [flutter#29130](https://github.com/flutter/flutter/issues/29130)

**Plaintes « mon GIF est plus lent que dans l'éditeur »**
- « the frames with <20ms looked much longer for some reason » (2017, ancien) : Aseprite a ensuite ajouté un avertissement de durée à l'export GIF. — [aseprite#1504](https://github.com/aseprite/aseprite/issues/1504)
- Un GIF à 15 ms par image, dans la visionneuse photo de Windows : « it moves like a snail and is quite fuzzy » (2017, ancien). — [forum Aseprite 377](https://community.aseprite.org/t/gif-doesnt-move-the-same-as-it-does-inside-asesprite/377)
- « the speed of the frames is not what I set in Aseprite » (2022, ancien). — [forum 13879](https://community.aseprite.org/t/export-gif-frame-duration-issues/13879)
- Arrondi : 67 ms exporté en 60 ms (2018, ancien) ; 64 ms rendu inexportable, « .gif only does multiples of 10 milliseconds » (2024). — [forum 1181](https://community.aseprite.org/t/animated-gif-export-rounding-frame-durations/1181) ; [forum 22575](https://community.aseprite.org/t/i-dont-get-exporting/22575)
- Images sautées : « If a speed below 35-39 or so is used, then frames are skipped semi randomly » (2021, ancien). — [forum 8132](https://community.aseprite.org/t/frames-are-skipped-at-high-speeds-when-they-shouldnt-be/8132)
- Option « Export for Twitter » : l'export est plus rapide que la lecture dans l'éditeur, car l'option raccourcit la dernière image au quart (2021, ancien). — [forum 7953](https://community.aseprite.org/t/exported-animation-is-faster-when-using-export-for-twitter/7953) ; [forum 16217](https://community.aseprite.org/t/export-for-twitter/16217/2)
- Pixelorama : l'export des seules images sélectionnées en GIF ou APNG est lu au ralenti (2024, corrigé). — [Pixelorama#1001](https://github.com/Orama-Interactive/Pixelorama/issues/1001)
- VHS (enregistreur de terminal) : la démo officielle sort « at 2x speed » (2022, ancien, 48 commentaires). — [vhs#88](https://github.com/charmbracelet/vhs/issues/88)

### Inferences
- **Réponse à P11 (Asciitect)** : oui, Edge ralentit les GIF à 10 ms. Le code Chromium actuel les passe à 100 ms, comme Firefox et Safari. Le point 7 de la partie 9.5 confirmera seulement ce que le code montre déjà. Recommandation : n'encoder **jamais moins de 20 ms**, et prévenir l'utilisateur (comme le fait Aseprite) quand une durée sera arrondie au centième ou portée à 20 ms.
- À 60 Hz, une image de 20 ms ne disparaît jamais, mais reste affichée tantôt 16,7 ms, tantôt 33,3 ms. Le rythme moyen est juste, le rythme instantané irrégulier. Des images plus courtes que l'intervalle de rafraîchissement (possibles en APNG/WebP, de 11 à 16 ms) peuvent être sautées. Pour un affichage image par image fidèle à 60 Hz, viser des multiples d'environ 16,7 ms ; en GIF, 20, 30, 40 ou 50 ms sont les choix honnêtes.
- L'aperçu d'Asciitect dans le navigateur, s'il est piloté par `requestAnimationFrame`, subit la même quantification que le GIF exporté. Afficher la durée réelle « vue par l'écran » (ex. « 20 ms ≈ 1-2 rafraîchissements ») éviterait le « plus lent que dans l'éditeur ».
- Plus un format est précis (APNG, WebP à la ms), plus l'écart avec l'aperçu peut surprendre, puisque le clamp ≤ 10 ms s'applique aussi à ces formats dans les trois moteurs.

### Gaps
- Windows Photos (application Photos de Windows 11) : aucune source primaire sur son traitement des délais. Seuls des témoignages de forum disent que des GIF y jouent différemment des navigateurs ([Adobe Community](https://community.adobe.com/t5/photoshop-ecosystem-discussions/gif-plays-fine-in-save-for-web-window-but-too-fast-outside-of-photoshop-20-0-5-on-windows-10/td-p/10540891)).
- On ne sait pas quelles applications Apple (Aperçu, Coup d'œil, Photos) lisent la clé ImageIO clampée à 100 ms plutôt que la clé non clampée. Non vérifiable depuis Windows.
- Discord, Slack, X : leur client web et leur client Electron héritent de Chromium (inférence). Mais je n'ai trouvé aucune source officielle sur un réencodage côté serveur des GIF par Discord ou Slack.
- Le bogue Chromium d'origine (crbug) n'a pas été retrouvé : issues.chromium.org n'est pas interrogeable sans navigateur.

---

## 2. Qualité GIF : palette, tramage, transparence, disposition, poids, limites et réencodage des plateformes

### Takeaway
La plainte n° 1 après la vitesse : **« les couleurs scintillent, bavent ou disparaissent à l'export »**. Elle a trois causes techniques mal comprises des utilisateurs : 256 couleurs au plus par table, transparence sur un seul bit, méthodes de disposition. Les plateformes aggravent ensuite le résultat : conversion en MP4 (X, Mastodon), agrandissement filtré (Bluesky, Giphy, Discord), corruption sur Discord.

### Cited Findings
**Faits techniques**
- Une table de couleurs GIF (globale ou locale) a au plus 2^(7+1) = 256 entrées. Une table locale par image est permise. La transparence est un **index** unique, sans alpha partiel. La disposition vaut 0 (non précisée), 1 (laisser), 2 (restaurer le fond) ou 3 (restaurer l'image précédente) ; le mode 3 « imposes severe demands on the decoder ». — [GIF89a](https://www.w3.org/Graphics/GIF/spec-gif89a.txt)

**Palette et scintillement**
- Palette réévaluée à chaque image : « this causes visible color flickering across frames, as the palette is reevaluated » (2020, ancien). — [forum 6126](https://community.aseprite.org/t/cant-find-a-simple-workflow-for-exporting-pixel-art-animations/6126)
- Autres cas : une tête d'émote qui scintille (2023) [forum 17741](https://community.aseprite.org/t/sprite-has-flickering-colors-in-exported-gif/17741) ; des couleurs qui « flash » sur une grande animation (2020, ancien), où la semi-transparence multiplie les couleurs [forum 7629](https://community.aseprite.org/t/exporting-large-animation-makes-colors-go-crazy/7629) ; des lueurs en escalier qui poussent à vouloir de la vidéo (2026) [forum 28237](https://community.aseprite.org/t/export-gif-with-transparent-layers/28237/2).
- Quantification : la conversion RGB → indexé écrase les nuances proches ([aseprite#1385](https://github.com/aseprite/aseprite/issues/1385), ancien, 20 commentaires) ; l'Octree attribue de mauvais index (2024) [forum 21675](https://community.aseprite.org/t/octree-can-cause-incorrect-palette-mappings/21675) ; une couleur s'ajoute en indexé 16 couleurs (2023) [forum 20829](https://community.aseprite.org/t/aseprite-adding-an-extra-colour-when-exporting/20829). L'équipe Aseprite tient une liste de suivi, toujours ouverte : [aseprite#2754](https://github.com/aseprite/aseprite/issues/2754).
- Palette par image ni lue ni écrite en GIF (étiquette « critical priority », ouvert) : [aseprite#1731](https://github.com/aseprite/aseprite/issues/1731). Pixelorama exportait parfois un GIF d'une seule couleur au-delà de 256 couleurs : [Pixelorama#697](https://github.com/Orama-Interactive/Pixelorama/issues/697).
- Krita passe par FFmpeg (palettegen) : « Gif Smearing colors » alors que les PNG sont corrects (2024, 491 vues). — [krita-artists 82294](https://krita-artists.org/t/gif-smearing-colors/82294) ; la doc Krita exige FFmpeg ≥ 2.6 pour palettegen — [docs.krita.org](https://docs.krita.org/Render_Animation) (lu via résumé de recherche)

**Transparence et halos**
- Piskel (gif.js) : avec plus de 256 couleurs, « Some pixels of the orange roof got assimilated as the transparent color » (ancien). — [piskel#358](https://github.com/piskelapp/piskel/issues/358)
- Fond transparent perdu : fond blanc [piskel#875](https://github.com/piskelapp/piskel/issues/875), fond jaune [piskel#992](https://github.com/piskelapp/piskel/issues/992), refus de la transparence pour « trop de couleurs » [piskel#1114](https://github.com/piskelapp/piskel/issues/1114) (2023).
- Aseprite : seuil alpha silencieux (sous 130 d'opacité, pixel non enregistré) [forum 6625](https://community.aseprite.org/t/trying-to-save-an-animated-gif-with-opacity-less-than-130-will-result-in-no-transparency-saved/6625) ; alpha d'un PNG indexé perdu sans avertissement [aseprite#2590](https://github.com/aseprite/aseprite/issues/2590) ; calque Background masqué qui casse la transparence [forum 4631](https://community.aseprite.org/t/background-layer-breaks-transparency-in-gif-export/4631).
- Halos : un contour coloré apparaît quand Giphy ou Discord/Twitch redimensionnent l'image, car ils interpolent sans tenir compte de la transparence (2021, 2025). — [forum 8615](https://community.aseprite.org/t/sprites-have-a-colored-outline-when-uploading-to-giphy/8615) ; [forum 24523](https://community.aseprite.org/t/weird-colored-outline-around-animated-emotes/24523)

**Disposition**
- Traînées avec un fond semi-transparent (corrigé en 2025) [aseprite#5226](https://github.com/aseprite/aseprite/issues/5226) ; images non effacées avec pixels translucides (2025) [forum 25276](https://community.aseprite.org/t/gif-disposal-for-source-sprites-with-translucent-pixels/25276) ; régression en 2021 [aseprite#2806](https://github.com/aseprite/aseprite/issues/2806).
- Image de maintien dupliquée quand on exporte une boucle qui n'est pas la dernière de la timeline (2026, ouvert). — [aseprite#5908](https://github.com/aseprite/aseprite/issues/5908)

**Compatibilité et plateformes**
- En-tête GIF87a au lieu de GIF89a : Facebook traitait ces fichiers autrement (2024, corrigé). — [aseprite#4746](https://github.com/aseprite/aseprite/issues/4746)
- Discord : GIF « glitching » de 2022 à 2025, contourné en « désoptimisant » le fichier ailleurs. — [forum 12842](https://community.aseprite.org/t/weird-glitches-with-discord-and-aseprite/12842) ; [forum 25481](https://community.aseprite.org/t/exported-gifs-glitch-in-discord/25481). Limite des émojis : 256 Ko (plusieurs sources tierces et un fil du support Discord) — [Discord support](https://support.discord.com/hc/en-us/community/posts/360030679412-Gif-filesize-limits)
- X (API) : GIF ≤ 15 Mo, ≤ 1280×1080, ≤ 350 images, ≤ 300 millions de pixels (largeur × hauteur × images), un seul GIF par post. Un GIF conforme « may fail during Post creation ». — [docs.x.com, media best practices](https://docs.x.com/x-api/media/quickstart/best-practices). La conversion en MP4 muet est affirmée par un éditeur tiers ([superx.so](https://superx.so/blog/how-to-upload-gifs-to-twitter)) et par des réponses du forum Aseprite ; je n'ai pas trouvé de source officielle.
- GitHub (README, issues) : 10 Mo maximum pour images et GIF. — [docs.github.com, attaching files](https://docs.github.com/en/get-started/writing-on-github/working-with-advanced-formatting/attaching-files)
- Mastodon convertit les GIF en vidéo : « Videos really make a mess of nice pixel art » (2018, ancien, refusé). — [mastodon#6403](https://github.com/mastodon/mastodon/issues/6403)
- Bluesky : pixel art « extremely blurry » dans le fil, même posté agrandi 4x (2026, ouvert, 8 réactions). — [social-app#10107](https://github.com/bluesky-social/social-app/issues/10107)
- MMS : une couleur disparaît d'un GIF envoyé par SMS (2020, ancien). — [forum 7454](https://community.aseprite.org/t/color-missing-in-exported-gifs/7454)

### Inferences
- Pour Asciitect, l'avantage est structurel : un art ASCII a peu de couleurs et aucune semi-transparence. Une palette **globale unique et stable** (pas de requantification par image), sans tramage, rend la plupart de ces plaintes impossibles. Si une couleur de fond « transparente » existe, il faut une couleur cachée neutre ou un fond opaque par défaut, pour éviter les halos des plateformes qui interpolent.
- La disposition la plus sûre pour un rendu par cellules est l'image complète à chaque trame, ou la disposition 1 avec rectangles de différence opaques. Elle évite les bogues de lecteurs sur le mode 3 et sur la transparence.
- Écrire systématiquement GIF89a (extension de boucle NETSCAPE incluse) et prévoir un test qui le vérifie.

### Gaps
- Pas de source primaire sur le réencodage des GIF par Discord, Reddit ou Slack (taille, images, conversion) en 2026.
- Pas de chiffres officiels Reddit (taille maximale, conversion MP4) : Reddit est resté inaccessible.

---

## 3. Autres formats demandés (APNG, WebP animé, MP4/WebM, planches + JSON, séquences PNG) et pourquoi

### Takeaway
Les utilisateurs veulent sortir du GIF pour quatre raisons : **vraies couleurs et alpha** (APNG, WebP), **montage vidéo** (MP4 sans boucle forcée, cadence exacte), **poids** (WebP, AVIF), **intégration moteur** (planche + JSON, séquence PNG). Chaque format ajouté a ensuite apporté ses propres bogues : plage d'images ignorée, ping-pong ignoré, alpha absent.

### Cited Findings
- Prise en charge navigateur (caniuse, données de 2026) : APNG depuis Chrome 59, Edge 79, Firefox 3, Safari 8 ; WebP animé depuis Chrome 32, Edge 18, Firefox 65, Safari 16 (Safari 14 à 15.6 avec macOS 11+). — [caniuse apng.json](https://github.com/Fyrd/caniuse/blob/main/features-json/apng.json) ; [caniuse webp.json](https://github.com/Fyrd/caniuse/blob/main/features-json/webp.json)
- APNG : demandé depuis 2013 dans Aseprite ([#246](https://github.com/aseprite/aseprite/issues/246), 22 réactions, ouvert). Argument d'un utilisateur : « these .png/.apng files can also handle 8P and 24b palettes better than .gifs » (ancien). — [aseprite#1702](https://github.com/aseprite/aseprite/issues/1702)
- MP4 : « Not being able to export as .mp4 is a deal breaker for me » (2022, ancien) [forum 13743](https://community.aseprite.org/t/not-being-able-to-export-as-mp4-is-a-deal-breaker-for-me/13743) ; issue [aseprite#629](https://github.com/aseprite/aseprite/issues/629) ouverte depuis 2015. Piskel : les monteurs vidéo bouclent un GIF même quand la boucle est désactivée (2025) [piskel#1222](https://github.com/piskelapp/piskel/issues/1222). Le GIF est aussi refusé comme intermédiaire de montage (Premiere, 2024) [forum 22227](https://community.aseprite.org/t/exporting-aseprite-for-adobe-premiere/22227).
- WebP : alpha absent du dialogue Aseprite [#2626](https://github.com/aseprite/aseprite/issues/2626) ; tag ignoré, tout est exporté [#3622](https://github.com/aseprite/aseprite/issues/3622) et [#2503](https://github.com/aseprite/aseprite/issues/2503) ; ping-pong ignoré [#2822](https://github.com/aseprite/aseprite/issues/2822). Côté poids : « the same as WebP was just 13 KB » contre 171 Ko en GIF [vhs#50](https://github.com/charmbracelet/vhs/issues/50) ; demande d'AVIF, « I think GIF has been a mistake » [vhs#687](https://github.com/charmbracelet/vhs/issues/687).
- Vidéo par FFmpeg externe : FFmpeg à installer et lier, sinon le menu reste grisé (Krita, 2021, ancien) [krita-artists 32342](https://krita-artists.org/t/issue-with-ffmpeg-installation-render-animation-option-in-file-is-greyed-out/32342). Krita embarque une partie de FFmpeg depuis 5.2 ([docs.krita.org](https://docs.krita.org/Render_Animation), via résumé). Ce FFmpeg embarqué échoue en haute résolution et sur les chemins CJK (2026) [KDE 515796](https://bugs.kde.org/show_bug.cgi?id=515796). Pixelorama : export FFmpeg cassé sur Steam Linux [#1409](https://github.com/Orama-Interactive/Pixelorama/issues/1409).
- Séquences PNG : on ne trouve pas comment exporter image par image (LibreSprite, 2023) [LibreSprite#423](https://github.com/LibreSprite/LibreSprite/issues/423) ; il n'y avait pas de choix de plage (ancien) [aseprite#1080](https://github.com/aseprite/aseprite/issues/1080) ; sous Android, un seul fichier « (invalid).png » est produit (2026) [Pixelorama#1452](https://github.com/Orama-Interactive/Pixelorama/issues/1452).
- Planches et JSON : chemin absolu dans `meta.image` (ancien, 11 réactions, corrigé en 1.2.11) [#1606](https://github.com/aseprite/aseprite/issues/1606) ; ping-pong et reverse ignorés en CLI [#2402](https://github.com/aseprite/aseprite/issues/2402) ; fusion des doublons forcée en mode Packed [#2375](https://github.com/aseprite/aseprite/issues/2375) ; échelle fausse dans le JSON [forum 11916](https://community.aseprite.org/t/output-size-wrong-with-cli-scale/11916) ; réglages de planche non sauvegardés dans le projet [Pixelorama#1503](https://github.com/Orama-Interactive/Pixelorama/issues/1503).
- Outils de terminal ASCII : enregistrements impossibles à intégrer dans un README, d'où le besoin de GIF (asciinema, 2015, ancien, 14 réactions) [asciinema-server#187](https://github.com/asciinema/asciinema-server/issues/187).

### Inferences
- Pour Asciitect, le **texte brut** est un atout que les outils pixel n'ont pas. Les plaintes sur la conversion et le flou n'existent pas pour un export texte. La sortie animée texte (séquence de trames avec durées) mérite donc d'être un format de premier rang.
- Une sortie APNG serait la réponse directe aux plaintes d'alpha et de couleurs. Elle subit pourtant la même règle des ≤ 10 ms → 100 ms dans les navigateurs (inférence, voir question 1).
- Chaque nouvel encodeur doit passer les **mêmes tests de contrat** que le GIF : plage ou tag exporté, direction ping-pong ou reverse, nombre de boucles, durées. Les bogues WebP d'Aseprite viennent précisément d'encodeurs qui ne partagent pas ce contrat.

### Gaps
- Pas trouvé de plaintes précises sur l'APNG ou le WebP dans les clients de messagerie (Discord, Slack, X), ni sur leurs limites.

---

## 4. Mise à l'échelle à l'export : voisin le plus proche, flou des plateformes, toiles de taille impaire

### Takeaway
L'export agrandi au **facteur entier** est devenu la norme : Aseprite l'a ajouté parce qu'il fallait sinon « open another ImageEditor ». Mais il heurte trois murs : **les plateformes réagrandissent avec filtrage** (flou, halos), **la mémoire** (plantage à 1000 %), **les pixels non carrés**. Ce dernier point concerne directement des cellules de caractères.

### Cited Findings
- Prise en charge de `image-rendering: pixelated` : Chrome 41, Firefox 93, Safari 10 (caniuse, fichier mis à jour le 2026-10-13). — [caniuse css-crisp-edges.json](https://github.com/Fyrd/caniuse/blob/main/features-json/css-crisp-edges.json)
- Les réseaux floutent : « Instagram (and Twitter, Facebook, etc) upscales your art and makes it a blurry mess » (2020, ancien). — [forum 7403](https://community.aseprite.org/t/canvas-size-quality-problem/7403/2) ; Bluesky reste flou même à 4x (2026) — [social-app#10107](https://github.com/bluesky-social/social-app/issues/10107)
- Agrandir alourdit : « increasing the scale makes it sharper but also unnecessarily increases the file size » (Piskel, 2020, ancien). — [piskel#936](https://github.com/piskelapp/piskel/issues/936)
- Mémoire : un GIF de 480×270 exporté à 1000 % fait planter Aseprite. La correction a consisté à réécrire les encodeurs pour qu'ils agrandissent « on the fly » ligne par ligne au lieu d'agrandir l'image en mémoire. — [aseprite#3194](https://github.com/aseprite/aseprite/issues/3194) ; [aseprite#3008](https://github.com/aseprite/aseprite/issues/3008) ; des demandes vont jusqu'à 10 000 % [#3007](https://github.com/aseprite/aseprite/issues/3007)
- L'échelle est ignorée pour l'export d'une seule image (Piskel hors ligne, 2024). — [piskel#1135](https://github.com/piskelapp/piskel/issues/1135) ; durées faussées dans un GIF agrandi (Aseprite, 2022, ancien) [aseprite#3387](https://github.com/aseprite/aseprite/issues/3387)
- Pixels non carrés : demande de rapports d'aspect libres (Doom, 320×200 étiré ; 11 réactions, ouvert). — [aseprite#1489](https://github.com/aseprite/aseprite/issues/1489)
- Spécifique au rendu de caractères : dans le GIF de agg, le bloc plein « only taking 99% » de la cellule laisse des interstices (2026) [agg#108](https://github.com/asciinema/agg/issues/108) ; texte flou dans VHS [vhs#625](https://github.com/charmbracelet/vhs/issues/625) ; demande de dimensionner en lignes et colonnes plutôt qu'en pixels [vhs#578](https://github.com/charmbracelet/vhs/issues/578).

### Inferences
- Pour Asciitect, l'échelle d'export devrait s'exprimer en **pixels par cellule** (largeur × hauteur de glyphe entiers), pas en pourcentage. Cela règle l'aspect non carré et garantit des blocs jointifs. Il faut un test qui vérifie qu'un bloc plein (█) couvre 100 % de sa cellule dans le PNG et le GIF.
- Encoder en flux ligne par ligne, comme la correction d'Aseprite, évite les plantages mémoire, crucial en WebAssembly où la mémoire est plus contrainte.
- Une option « préparer pour réseaux » (multiple entier visant ~512 à 1080 px de large) répond au flou des plateformes, mieux qu'un préréglage nommé d'après une plateforme qui devient obsolète (cas « Export for Twitter »).

### Gaps
- Pas de source sur les tailles de toile impaires (centrage d'un agrandissement non entier) au-delà des plaintes générales.

---

## 5. Douleurs du flux d'animation (durées, pelure d'oignon, lecture, tags, cels liés, timeline longue, annulation, interpolation, son, référence vidéo)

### Takeaway
Les plaintes les plus récurrentes portent sur **les durées** : pas de FPS, millisecondes incomprises, édition multiple cassée depuis 2019 et encore en 2025, pas de multiplicateur. Viennent ensuite **la pelure d'oignon** (place par rapport au fond, couleurs, boucle, réglage de plage), puis **les tags** (perdus au déplacement, superposés, « gloutons ») et **la navigation sur les longues timelines**. Son et interpolation sont des demandes anciennes, très soutenues, jamais satisfaites nativement.

### Cited Findings
**Durées**
- Pas d'unité FPS ou « images » : [aseprite#662](https://github.com/aseprite/aseprite/issues/662), [#496](https://github.com/aseprite/aseprite/issues/496) (« doing a bunch of math to convert ms into frames », ancien) ; « I can only change the “miliseconds” but I don’t get what it means » (2020, ancien) [forum 4764](https://community.aseprite.org/t/changing-frame-rate-when-animating/4764) ; Pixelorama ne proposait que des FPS globaux [#267](https://github.com/Orama-Interactive/Pixelorama/issues/267) ; Piskel n'a pas de durée par image [#670](https://github.com/piskelapp/piskel/issues/670).
- Précision insuffisante : la milliseconde entière ne représente pas 1/60 s [aseprite#1773](https://github.com/aseprite/aseprite/issues/1773) ; demande de durées sous la milliseconde pour la vidéo [forum 9771](https://community.aseprite.org/t/sub-millisecond-frame-durations/9771).
- Édition multiple cassée : la durée ne s'applique qu'à la première image [#1966](https://github.com/aseprite/aseprite/issues/1966) (2019), ou seulement à la première et à la dernière [#3111](https://github.com/aseprite/aseprite/issues/3111) (2021). Encore en 2025 : « only the first frame and last frame in the selection gets updated » [forum 25626](https://community.aseprite.org/t/multiple-frames-properties-broken/25626).
- Opérations manquantes : multiplier les durées en gardant leurs écarts, viser une durée totale [#1930](https://github.com/aseprite/aseprite/issues/1930) ; multiplicateur de vitesse à l'export [#2311](https://github.com/aseprite/aseprite/issues/2311) ; « exposition » à la feuille X, « extremely infuriating that Aseprite doesn’t have it » [forum 13788](https://community.aseprite.org/t/add-exposure-to-selected-frame-s-in-the-timeline-without-affecting-the-exposure-of-other-existing-frames-in-the-timeline/13788) ; dupliquer en 1 1 2 2 au lieu de 1 2 1 2 [forum 14420](https://community.aseprite.org/t/shourtcut-for-slow-down-the-animation-without-changing-the-frame-duration/14420/2).
- Durées perdues ou décalées (bogues anciens, corrigés) : en supprimant une image [#212](https://github.com/aseprite/aseprite/issues/212), en copiant entre documents [#1023](https://github.com/aseprite/aseprite/issues/1023), une durée qui contamine l'image suivante [#242](https://github.com/aseprite/aseprite/issues/242).
- Calques à vitesses différentes : timeline en images, pas en temps [#1342](https://github.com/aseprite/aseprite/issues/1342) ; contournement par le PGCD des durées [#3985](https://github.com/aseprite/aseprite/issues/3985).

**Lecture**
- Options cachées dans un menu contextuel du bouton Play : « I spent about twenty minutes the other day re-finding the context menu » [#1565](https://github.com/aseprite/aseprite/issues/1565) ; pas de lecture unique sans boucle [#1545](https://github.com/aseprite/aseprite/issues/1545) ; impossible de lire une section [piskel#476](https://github.com/piskelapp/piskel/issues/476) ; pas de pause [piskel#238](https://github.com/piskelapp/piskel/issues/238) ; l'aperçu permanent vide la batterie [piskel#832](https://github.com/piskelapp/piskel/issues/832).
- Bogues de ping-pong : direction oubliée en déplaçant la vue [forum 18963](https://community.aseprite.org/t/using-loop-section-with-ping-pong-and-moving-camera-causes-it-to-forget-which-direction-its-going/18963) ; tags imbriqués [#4271](https://github.com/aseprite/aseprite/issues/4271) ; ping-pong qui joue toujours en avant (v1.2.19) [forum 6001](https://community.aseprite.org/t/ping-pong-funtion-not-working-on-v1-2-19-2/6001) ; lecture ralentie à 0,5x ou 0,25x avec des pauses [forum 3766](https://community.aseprite.org/t/problem-with-gif-playback-1-2-13/3766).
- ASCII : Durdraw ne laisse pas quitter la visionneuse avant la fin d'un délai qui peut durer deux minutes [durdraw#96](https://github.com/durdraw/durdraw/issues/96) ; en lecture, les modifications s'appliquent à toutes les images sans que ce soit documenté, et le jeu de caractères ne peut pas changer [durdraw#64](https://github.com/durdraw/durdraw/issues/64).

**Tags et organisation**
- Tags détruits en déplaçant un groupe d'images [#4353](https://github.com/aseprite/aseprite/issues/4353) (et forum 22439, 2024) ; tags « gloutons » [#1656](https://github.com/aseprite/aseprite/issues/1656) ; tags superposés et inaccessibles [#920](https://github.com/aseprite/aseprite/issues/920) (30 commentaires) ; tags d'une seule image illisibles [#1679](https://github.com/aseprite/aseprite/issues/1679) ; tags servant de repères musicaux qui perturbent la navigation [#1934](https://github.com/aseprite/aseprite/issues/1934) ; besoin d'un nombre de répétitions plutôt que d'images dupliquées [#1275](https://github.com/aseprite/aseprite/issues/1275).

**Cels liés et duplication**
- Liens limités à des cels consécutifs [#2170](https://github.com/aseprite/aseprite/issues/2170) ; pas de décalage de position par image, demande récurrente en 2019, 2021 et 2026 [forum 4000](https://community.aseprite.org/t/linked-cels-with-unique-separate-xy-offsets/4000) ; lien perdu quand on vide le cel [forum 13407](https://community.aseprite.org/t/link-empty-cells/13407) ; la doc montre une copie liée qui ne l'est pas [#3483](https://github.com/aseprite/aseprite/issues/3483) ; coller sur la dernière image insère avant elle [#2423](https://github.com/aseprite/aseprite/issues/2423) ; Piskel n'a pas de références d'images [#886](https://github.com/piskelapp/piskel/issues/886).

**Navigation sur les longues timelines**
- « Graphics Gale is still so much better for animation » : il manque une molette assignable pour changer d'image [#1789](https://github.com/aseprite/aseprite/issues/1789) ; défilement devenu « absurdly slow » en 1.1.7 [Pixelorama#1392](https://github.com/Orama-Interactive/Pixelorama/issues/1392) ; pas de défilement horizontal au trackpad [Pixelorama#1398](https://github.com/Orama-Interactive/Pixelorama/issues/1398) ; timeline trop encombrante [forum 27949](https://community.aseprite.org/t/request-timeline-in-a-separate-window/27949) ; pas de filtre de calques par nom [#4591](https://github.com/aseprite/aseprite/issues/4591) ; pas de couleur par ligne [#4469](https://github.com/aseprite/aseprite/issues/4469) ; calques et timeline dans le même panneau [Pixelorama#1610](https://github.com/Orama-Interactive/Pixelorama/issues/1610) ; Piskel plante au-delà de 100 images [piskel#1131](https://github.com/piskelapp/piskel/issues/1131) ; Krita : sélection multiple d'images peu claire [KDE 474975](https://bugs.kde.org/show_bug.cgi?id=474975), glisser difficile avec le défilement cinétique [KDE 455356](https://bugs.kde.org/show_bug.cgi?id=455356) ; LibreSprite Android : impossible de réordonner les images [#548](https://github.com/LibreSprite/LibreSprite/issues/548).

**Pelure d'oignon**
- Devant le dessin, trop bruitée : « I have to turn off the onion skin » [#526](https://github.com/aseprite/aseprite/issues/526) ; derrière, cachée par le fond [#1458](https://github.com/aseprite/aseprite/issues/1458), [#2353](https://github.com/aseprite/aseprite/issues/2353) ; couleurs de teinte non réglables [forum 6986](https://community.aseprite.org/t/onion-skin-color/6986) (7 likes) ; teinte inopérante sur le noir [#1125](https://github.com/aseprite/aseprite/issues/1125) ; demande d'un mode silhouette [forum 25223](https://community.aseprite.org/t/flat-color-onion-skin-siluet-only/25223).
- Boucle : rien sur la dernière image [#813](https://github.com/aseprite/aseprite/issues/813) ; « Loop through tag frames » cassé en 1.3 [#3739](https://github.com/aseprite/aseprite/issues/3739) ; marqueurs faux [#1382](https://github.com/aseprite/aseprite/issues/1382) ; Krita n'a pas de boucle [KDE 510845](https://bugs.kde.org/show_bug.cgi?id=510845).
- Réglage de plage par poignées « finiky » (2018, 2024, 2026) [forum 28149](https://community.aseprite.org/t/setting-how-many-preframes-and-postframes-for-onion-skin/28149) ; plage et opacité non réglables dans Piskel [#619](https://github.com/piskelapp/piskel/issues/619), [#943](https://github.com/piskelapp/piskel/issues/943) ; fantômes imposés sans note de version [#1030](https://github.com/piskelapp/piskel/issues/1030) ; réglages oubliés au redémarrage [Pixelorama#757](https://github.com/Orama-Interactive/Pixelorama/issues/757) ; le champ garde le focus et bloque Ctrl+Z [Pixelorama#167](https://github.com/Orama-Interactive/Pixelorama/issues/167) ; remplissage multi-images « bilndly » [Pixelorama#1499](https://github.com/Orama-Interactive/Pixelorama/issues/1499) ; opacités cumulées sur les calques superposés [forum 3365](https://community.aseprite.org/t/onion-skin-on-overlaping-cells-looks-bad/3365).

**Annulation, interpolation, son, référence**
- L'historique d'annulation stocke une image complète par modification [Pixelorama#883](https://github.com/Orama-Interactive/Pixelorama/issues/883).
- Interpolation absente : « some plug-ins for sale, is that the only option? » (2025) [forum 24792](https://community.aseprite.org/t/motion-tween-with-aseprite/24792) ; [#96](https://github.com/aseprite/aseprite/issues/96) ouvert, 11 réactions.
- Son : lip-sync impossible [#70](https://github.com/aseprite/aseprite/issues/70) (28 réactions, ouvert) ; Krita : son joué une seule fois [KDE 514926](https://bugs.kde.org/show_bug.cgi?id=514926), grésillements en déplaçant la tête de lecture [KDE 472983](https://bugs.kde.org/show_bug.cgi?id=472983).
- Référence vidéo : Ascii-Motion plafonnait l'import vidéo à 300 images [#96](https://github.com/CameronFoxly/Ascii-Motion/issues/96).

### Inferences
- **Durées, priorité Asciitect** : afficher et saisir en ms **et** en FPS ou nombre d'images de projet. Prévoir des opérations de lot testables (fixer, multiplier, répartir une durée totale, exposition +1). Le bogue « première et dernière image seulement » d'Aseprite montre que la sélection multiple doit être un chemin unique couvert par un test, pas un cas particulier du dialogue.
- **Pelure d'oignon** : les attentes sont stables d'un outil à l'autre (avant/après séparés, nombre réglable au clavier, couleurs choisies, boucle de tag, au-dessus ou en dessous du calque courant, mémorisée). En ASCII, une teinte sur la couleur du glyphe ou un glyphe « fantôme » dans une autre couleur remplace la transparence.
- Tags : ils doivent suivre les images quand on les déplace. Un type « repère » qui n'influe pas sur la lecture répond à #1934.
- Le son et l'interpolation sont des demandes fortes mais coûteuses. Ce sont des candidats à « plus tard », à déclarer comme tels.

### Gaps
- Procreate (Animation Assist) : aucune plainte précise trouvée. Seuls des faits officiels : maintien d'image limité à 120 images, exports GIF, APNG, MP4 et HEVC ([aide Procreate](https://help.procreate.com/procreate/handbook/animation/animation-options), lue via résumé de recherche).
- Pro Motion NG et GraphicsGale : aucune source de plaintes accessible (pas de dépôt public de tickets trouvé).
- Reddit (r/PixelArt, r/aseprite) : inaccessible, ce qui sous-représente sans doute les plaintes de débutants.

---

## 6. Couleur à l'export : sRGB, gamma, profils, éditeur vs navigateur

### Takeaway
Les décalages de couleur viennent surtout de **la gestion des couleurs de l'éditeur**, pas du format : profil d'écran mal appliqué, sRGB retiré des choix, régression Display P3 en 2025, PNG différent après un changement de profil macOS. Ces plaintes sont récurrentes en 2024-2025 dans Aseprite.

### Cited Findings
- PNG exporté différent dans les autres visionneuses après un changement de profil d'écran macOS, tant que l'application n'est pas relancée (2024, ouvert, priorité haute). — [aseprite#4576](https://github.com/aseprite/aseprite/issues/4576)
- sRGB n'apparaît plus comme espace de travail sur macOS 15.5 : « colors in Aseprite look different than they used to » (2025, corrigé). — [aseprite#5297](https://github.com/aseprite/aseprite/issues/5297)
- Régression de la gestion des couleurs avec un profil Display P3 (2025, priorité critique, corrigé). — [aseprite#5333](https://github.com/aseprite/aseprite/issues/5333) ; liste de suivi des problèmes de gestion des couleurs [aseprite#4423](https://github.com/aseprite/aseprite/issues/4423) (ouvert, critique)
- Couleurs délavées après export malgré sRGB partout (2025) [forum 24614](https://community.aseprite.org/t/colors-look-washed-out-after-exporting-in-aseprite-srgb-mode/24614) ; couleurs désaturées sur téléphone (2025) [forum 25004](https://community.aseprite.org/t/sprites-are-desaturated-when-exporting-to-my-phone/25004) ; panneau et toile qui ne concordent pas (2022, ancien) [forum 15751](https://community.aseprite.org/t/color-on-palette-panel-didnt-same-as-drawing-on-the-canvas-when-use-color-management/15751/3) ; profil ignoré sur l'écran externe (ancien) [#1913](https://github.com/aseprite/aseprite/issues/1913).
- Depuis la 1.2.11, Aseprite écrit un bloc de profil couleur (sRGB par défaut) dans ses fichiers. Des outils anciens le refusent (« chunk type 8199 »). — [forum 3163](https://community.aseprite.org/t/exporting-png-files-in-build-1-2-11/3163/2)
- Piskel (galerie en ligne) : après sauvegarde, un noir pur devient « various shades of black » (2021, ancien, refusé). — [piskel#1016](https://github.com/piskelapp/piskel/issues/1016)

### Inferences
- Pour Asciitect, le plus sûr est de **ne jamais convertir** : travailler et exporter en sRGB, valeurs RGB écrites telles quelles. Un test peut vérifier qu'un pixel de couleur #RRGGBB ressort identique dans le PNG et dans la palette GIF. L'aperçu web dans le navigateur affiche alors le même rendu que l'export (canvas sRGB par défaut).
- Un bloc sRGB explicite dans les PNG n'est utile que s'il est cohérent. Un profil d'écran embarqué par erreur produirait exactement les plaintes d'Aseprite.

### Gaps
- Pas de source primaire, dans cette recherche, sur la façon dont Chrome, Firefox et Safari traitent en 2026 un PNG sans profil ou un PNG avec gAMA. Le cas des PNG avec gAMA est une cause classique de décalage, à vérifier si Asciitect écrit ce bloc.
- Pas de plainte trouvée sur la couleur dans les éditeurs ASCII (terminal, web).
