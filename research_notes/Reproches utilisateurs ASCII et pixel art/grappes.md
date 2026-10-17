# Grappes de reproches : éditeurs ASCII et pixel art

État au 2026-10-17. 1520 lignes, 263 grappes. Base complète : `base/base_complete.jsonl` ; tableur : `reports/Reproches utilisateurs ASCII et pixel art base.xlsx` (et `.csv`). Produit par un script Python (consolidation des 7 fichiers `base/*.jsonl` et de l'audit du 2026-10-10).

Une **grappe** réunit les lignes qui expriment le même besoin, quel que soit l'outil. Le classement suit le nombre d'outils distincts, puis le nombre de lignes : un besoin cité dans beaucoup d'outils compte plus qu'un besoin répété dans un seul.

## Statistiques

**Lignes par origine**

| Origine | Lignes | Part |
|---|---:|---:|
| aseprite_officiel | 230 | 15 % |
| aseprite_communaute | 231 | 15 % |
| pixel_bureau_autres | 225 | 15 % |
| pixel_web_tablette | 223 | 15 % |
| ascii_bureau | 173 | 11 % |
| ascii_web_animation | 135 | 9 % |
| animation_export | 158 | 10 % |
| audit-2026-10-10 | 145 | 10 % |

**Lignes par famille**

| Valeur | Lignes | Part |
|---|---:|---:|
| pixel-bureau | 803 | 53 % |
| ascii-bureau | 228 | 15 % |
| ascii-web | 138 | 9 % |
| pixel-web | 119 | 8 % |
| pixel-tablette | 118 | 8 % |
| ascii-terminal | 82 | 5 % |
| transversal | 32 | 2 % |

**Lignes par thème**

| Valeur | Lignes | Part |
|---|---:|---:|
| export | 218 | 14 % |
| animation-timeline | 190 | 12 % |
| interface-ergonomie | 104 | 7 % |
| outils-dessin | 97 | 6 % |
| stabilite-performance | 97 | 6 % |
| plateforme-installation | 90 | 6 % |
| couleur-palette | 79 | 5 % |
| raccourcis-entrees | 78 | 5 % |
| perte-de-donnees | 65 | 4 % |
| calques | 61 | 4 % |
| typo-glyphes-caracteres | 58 | 4 % |
| selection-transformation | 57 | 4 % |
| fichiers-formats-projet | 47 | 3 % |
| prix-licence | 45 | 3 % |
| import | 44 | 3 % |
| maintenance-projet | 39 | 3 % |
| fidelite-texte | 30 | 2 % |
| decouverte-apprentissage | 29 | 2 % |
| documentation-aide | 24 | 2 % |
| collaboration-partage | 20 | 1 % |
| extensibilite-scripts | 19 | 1 % |
| autre | 16 | 1 % |
| accessibilite | 13 | 1 % |

**Lignes par outil (30 premiers)**

| Valeur | Lignes | Part |
|---|---:|---:|
| Aseprite | 558 | 37 % |
| Piskel | 83 | 5 % |
| asciiflow | 39 | 3 % |
| Moebius | 38 | 2 % |
| Krita | 37 | 2 % |
| ASCII Motion | 35 | 2 % |
| Durdraw | 35 | 2 % |
| Pixelorama | 35 | 2 % |
| Icy Draw | 34 | 2 % |
| PixiEditor | 32 | 2 % |
| Pixel Studio | 28 | 2 % |
| Monodraw | 27 | 2 % |
| PabloDraw | 27 | 2 % |
| Ascii Draw (GNOME) | 23 | 2 % |
| Pixquare | 23 | 2 % |
| Resprite | 21 | 1 % |
| MonoSketch | 20 | 1 % |
| Pixaki 4 | 20 | 1 % |
| Cosmigo Pro Motion NG | 19 | 1 % |
| LibreSprite | 19 | 1 % |
| REXPaint | 18 | 1 % |
| Pixilart | 17 | 1 % |
| Lospec Pixel Editor | 15 | 1 % |
| Playscii | 15 | 1 % |
| Pyxel Edit | 15 | 1 % |
| agg | 14 | 1 % |
| GIMP | 12 | 1 % |
| Moebius Beyond | 12 | 1 % |
| Procreate | 11 | 1 % |
| PixelOver | 10 | 1 % |

**Transposable à Asciitect**

| Valeur | Lignes | Part |
|---|---:|---:|
| oui | 1088 | 72 % |
| partiel | 335 | 22 % |
| non | 97 | 6 % |

**Provenance**

| Valeur | Lignes | Part |
|---|---:|---:|
| brut | 1308 | 86 % |
| archive | 125 | 8 % |
| extrait-recherche | 67 | 4 % |
| résumé | 20 | 1 % |

**Biais connus**

- Reddit est en grande partie inaccessible : PullPush a refusé les agents (HTTP 429, « pas de collecte gratuite pour les agents ») et reddit.com renvoie 403. Les lignes Reddit sont des extraits d'archive, sans le contexte des fils.
- Les réactions GitHub sont un signal faible : l'issue Aseprite la plus votée a 101 👍, et le tri par commentaires est dominé par les problèmes de compilation.
- Steam domine les lignes Aseprite hors tracker (174 des 231 lignes de `aseprite_communaute`).
- Les vues du forum Aseprite mesurent surtout ce que les débutants cherchent sur un moteur de recherche (fils « top » de 2017-2022).
- Aseprite pèse à lui seul plus du tiers de la base : un thème très fourni peut refléter l'effort de collecte autant que la gravité.
- Les lignes « résumé » et « extrait-recherche » ont des citations à revérifier avant de les reprendre mot pour mot.

## Toutes les grappes

Pour chaque grappe : thème dominant, nombre de lignes et d'outils, outils, familles, part transposable « oui », puis les reproches les plus précis avec leur identifiant.

### documentation absente, lacunaire ou creuse

Thème : documentation-aide · 16 lignes · 13 outils · transposable « oui » : 88 %

Outils : Aseprite, PixiEditor, Cosmigo Pro Motion NG, Pixel Composer, PixelOver, Piskel, Lospec Pixel Editor, Pixquare, Moebius, Durdraw, Asciline, Ascii Draw (GNOME), Éditeurs ANSI en ligne de commande (Linux). Familles : pixel-bureau, pixel-web, ascii-bureau, ascii-terminal, pixel-tablette, ascii-web.

- **R0519** (PixiEditor, 2025-10-29) : Le guide détaille chaque bouton mais n'explique pas comment assembler trois images en un GIF ; les aperçus ne marchent pas et une frame (« cel ») semble non éditable. — « not how to actually get three pictures into one gif. »
- **R0915** (Moebius, 2023-10-12) : Un débutant en ANSI ne trouve ni manuel de référence ni infobulles ni tutoriel vidéo ; il doit demander autour de lui pour comprendre les outils non évidents. — « for a complete beginner it begs for a lot of asking around »
- **R0652** (Pixel Composer, 2026-01-06) : Documentation incomplète, tutoriel intégré à 90 % vide, fonctions retirées sans dire par quoi elles sont remplacées. — « they just remove features without documenting what they're replaced it with »

### copier-coller d'images : entre fichiers, instances, programmes

Thème : animation-timeline · 16 lignes · 12 outils · transposable « oui » : 100 %

Outils : Aseprite, Pixelorama, PixiEditor, Pyxel Edit, PixelOver, Piskel, JS Paint, Pixquare, Resprite, Pixaki 4, Moebius (fork christiansacks, 256 couleurs / truecolor), Icy Draw. Familles : pixel-bureau, pixel-tablette, pixel-web, ascii-bureau.

- **R0960** (Moebius (fork christiansacks, 256 couleurs / truecolor), 2026-10-02) : Dans la dernière version sous macOS 27, copier-coller entre deux fenêtres de Moebius ne marche plus du tout, alors que l'original le permettait (mais ne sera plus pris en charge par macOS 28). — « copypaste between Moebius windows doesn't work on MacOS »
- **R0974** (Icy Draw, 2025-11-07) : Sous Linux, Ctrl+C/V/X ne marchaient pas (le collage insérait le mot « view ») ; en 0.4.2, coller une sélection rectangulaire perdait la dernière ligne et la dernière colonne. — « you actually have to select x+1 y+1 to get it all »
- **R0581** (Pyxel Edit, 2025-05-20) : On ne peut pas coller une capture d'écran : il faut passer par un autre éditeur ; une mise à jour avait aussi cassé le collage depuis le presse-papiers (2022). — « not being able to paste a screenshot »

### paquets Linux absents ou cassés

Thème : plateforme-installation · 15 lignes · 12 outils · transposable « oui » : 40 %

Outils : Playscii, Icy Draw, Aseprite, Pixelorama, PixiEditor, PikoPixel, Moebius, Moebius Beyond, Durdraw, Ascii Draw (GNOME), Textual Paint, Petmate9. Familles : ascii-bureau, pixel-bureau, ascii-terminal.

- **R0985** (Icy Draw, 2026-03-11) : Les paquets .deb et AppImage sont publiés dans des zip, ce qui empêche deb-get et contredit les consignes AppImage ; Icy View range toujours sa configuration dans %appdata% sans vrai mode portable. — « It would be nice if the release assets could be downloaded directly »
- **R1025** (Ascii Draw (GNOME), 2024-07-22) : Selon le paquet, l'application ne démarre pas (Snap sans dépendance gnome-46), ne peut pas enregistrer (Snap mal configuré), ou a des boutons inertes (Debian sans python3-gi-cairo, police figlet manquante). — « A sane package manager must resolve and make sure that all dependencies are installed. »
- **R0930** (Moebius, 2022-04-06) : Le paquet .deb exige libappindicator3-1 retiré de Debian, aucune version arm64 (AppImage incompatible Asahi), pas de Flatpak : chaque distribution récente demande un contournement. — « libappindicator3-1 has been removed from debian bullseye »

### fichiers relus de travers ou illisibles (y compris après mise à jour)

Thème : fichiers-formats-projet · 13 lignes · 12 outils · transposable « oui » : 100 %

Outils : Durdraw, PixiEditor, Pixel Composer, Pixelmash, Stipple Effect, Piskel, Pixaki 4, Pixel Studio, Moebius XBIN GJ! Edition, Moebius Beyond, Icy Draw, Petmate. Familles : pixel-bureau, ascii-bureau, pixel-tablette, ascii-terminal, pixel-web.

- **R0944** (Moebius Beyond, 2026-07-29) : Un premier plan de couleur 0 enregistré en XBin ou dans le format maison .mbd revient à la couleur par défaut à la réouverture : ce qui est enregistré n'est pas ce que l'on retrouve. — « what I saved is not what I get back with Moebius Beyond »
- **R1005** (Durdraw, 2023-11-05) : Un fichier .dur créé avec la version 0.11 (format pickle Python) fait planter les versions récentes à l'ouverture ; l'auteur doit convertir le fichier à la main pour l'utilisateur. — « Crash opening durdraw file created from 0.11 »
- **R0695** (Piskel, 2020-11-13) : Sur une animation de plus de 32 images, toutes les images au-delà de la 32e reviennent vides après enregistrement puis rechargement, quel que soit le mode d'enregistrement. — « All frames after frame 32 are empty every time i save/load »

### plantages fréquents en cours d'usage

Thème : stabilite-performance · 16 lignes · 11 outils · transposable « oui » : 69 %

Outils : Aseprite, Pixelorama, PixiEditor, Cosmigo Pro Motion NG, Pixel Composer, PixelOver, Pixel FX Designer, Pixquare, Pixaki 4, Pixel Studio, dotpict. Familles : pixel-bureau, pixel-tablette.

- **R0288** (Aseprite, 2024-03-13) : Un utilisateur cherche une alternative car il rencontre souvent des bugs, le pire faisant disparaître ses sprites (heures perdues). — « I very often run into bugs with aseprite, the worst one being my sprites disappear »
- **R0649** (Pixel Composer, 2025-11-09) : Les plantages sont si nombreux et sévères (pilote graphique en vrac, portable d'un collègue « briqué ») que l'outil est difficile à recommander. — « The insane amount of bugs and crashes unfortunately make it really hard to recommend. »
- **R0569** (Cosmigo Pro Motion NG, 2024-07-17) : Régler la cadence à 0 fps plante le programme ; une cadence très élevée gèle le démarrage de l'animation (t/1405). — « Application crash when framerate set to zero »

### projet abandonné ou à l'arrêt

Thème : maintenance-projet · 12 lignes · 11 outils · transposable « oui » : 0 %

Outils : Pyxel Edit, Pixen, Marmoset Hexels 3, Pixel FX Designer, Lospec Pixel Editor, JavE, Terminalizer, ASCIImator, Moebius, Monodraw, PabloDraw. Familles : pixel-bureau, ascii-bureau, pixel-web, ascii-terminal, ascii-web.

- **R1081** (JavE, 2023-02-11) : JavE vieillit : interface Swing façon Windows 9x, jeu de caractères limité au vrai ASCII, et personne ne trouve où télécharger ses sources pour le porter. — « Can anyone find a source download link? »
- **R0572** (Pyxel Edit, 2019-06-10) : Les utilisateurs demandent si le projet est mort ; le développeur invoque son emploi et une plate-forme (Adobe AIR) qu'il ne sait plus contourner. — « Has development on this product halted? »
- **R1218** (ASCIImator, 2016-03-16) : Le site d'animation ASCII en ligne était maintenu au minimum, sur un code « de 2006 » que le mainteneur n'a pas le temps de reprendre. — « It is largely kept in maintenance mode »

### grandes toiles et grille : lenteur ou gel

Thème : stabilite-performance · 12 lignes · 10 outils · transposable « oui » : 83 %

Outils : Aseprite, Lospec Pixel Editor, Pixelorama, PixiEditor, Cosmigo Pro Motion NG, Krita, Stipple Effect, Piskel, ascdraw, ASCII Motion. Familles : pixel-bureau, pixel-web, ascii-terminal, ascii-web.

- **R0281** (Aseprite, 2025-03-07) : Aseprite gère mal les très grandes tailles : ouvrir une toile géante et zoomer/défiler peut le faire planter de façon reproductible. — « you can actually reliably crash the software by just opening a giant canvas »
- **R0626** (Krita, 2025-08-05) : Un cache de frames limité fige la toile après la lecture ; le rendu des frames est plus lent que dans la version précédente. — « Limited cache frame size freezes canvas after animation playback »
- **R0760** (Lospec Pixel Editor, 2021-07-25) : Le chargement des grands sprites est très long et la grille de pixels pèse lourd sur les performances des grands fichiers. — « Loading big sprites takes a huge amount of time »

### annulation : absente, incomplète ou destructrice

Thème : perte-de-donnees · 14 lignes · 9 outils · transposable « oui » : 86 %

Outils : Aseprite, Pixel Studio, Piskel, Pixel FX Designer, JS Paint, Pixaki 4, Procreate, Icy Draw, ASCII Motion. Familles : pixel-bureau, pixel-tablette, pixel-web, ascii-bureau, ascii-web.

- **R0709** (Piskel, 2017-06-15) : Il n'y a pas de bouton annuler/rétablir à l'écran : sur tablette, téléphone ou portable pliable, sans clavier, une erreur est irréversible. — « there is no undo button and i just lost over an hour of work »
- **R0854** (Pixaki 4, 2025-07-27) : Après avoir tracé une ligne ou un pixel, l'application semble l'annuler immédiatement ; dans l'Intro, le dessin n'apparaît qu'à la sortie et ne s'annule plus. — « the app appears to immediately undo it »
- **R0896** (Procreate, 2024-03-18) : En supprimant un groupe pour le dégrouper, tous les calques de l'animation sont partis et l'application s'est fermée avant l'annulation. — « it kicked my out of the app so it’s all gone for good »

### raccourcis cassés : sans effet, régressés ou doubles

Thème : raccourcis-entrees · 13 lignes · 9 outils · transposable « oui » : 92 %

Outils : Aseprite, Pixelorama, LibreSprite, PixelOver, Piskel, Moebius, MoebiusXBIN, Moebius Beyond, asciiflow. Familles : pixel-bureau, ascii-bureau, pixel-web, ascii-web.

- **R0950** (Moebius Beyond, 2025-11-13) : Maj+molette change l'opacité de l'image de référence et fait défiler horizontalement en même temps ; Alt+molette règle l'opacité de la grille et fait défiler verticalement. — « Shift + mwheel does two things at once »
- **R0943** (MoebiusXBIN, 2026-06-12) : En mode clavier de la version 2.2.0, Ctrl+virgule, Ctrl+point, Ctrl+- et Ctrl+= changent de jeu ou de zoom mais tapent en même temps le caractère dans le dessin. — « you will respectively type a comma and a period when you don't intend to »
- **R0036** (Aseprite, 2025-12-10) : Après le dialogue des raccourcis, les menus ne répondaient plus, et plusieurs raccourcis de copie/outil rapide avaient régressé en bêta. — « Fixed not responding menus after using Keyboard Shortcuts dialog »

### enregistrement qui corrompt, vide ou écrase le fichier

Thème : perte-de-donnees · 12 lignes · 9 outils · transposable « oui » : 100 %

Outils : Aseprite, Pixelorama, Cosmigo Pro Motion NG, Pyxel Edit, Krita, Pixel Composer, Photopea, Pixaki 4, Durdraw. Familles : pixel-bureau, pixel-web, pixel-tablette, ascii-terminal.

- **R1158** (Durdraw, 2024-07-02) : Enregistrer en .ans a écrasé le fichier .dur et rouvert le dessin rétréci ; l'utilisateur ne savait pas que les deux étaient des fichiers distincts par leur contenu. — « I wasn't expecting it to overwrite the old file because of different extentions »
- **R0650** (Pixel Composer, 2023-12-13) : L'enregistrement supprime l'ancien fichier avant d'écrire le nouveau : un plantage pendant Ctrl+S efface tout le projet, et l'autosave subit le même sort. — « 保存时是直接先删了旧的工程文件再写新的 »
- **R0180** (Aseprite, 2025-04-04) : Des fichiers sauvés sur disque externe ou synchronisé (Dropbox Smart Sync) se retrouvent remplis d'octets nuls ; la double sauvegarde est refusée. — « it might be nice to be able to keep an extra copy on another drive »

### prise en main difficile, courbe d'apprentissage

Thème : decouverte-apprentissage · 11 lignes · 9 outils · transposable « oui » : 82 %

Outils : Aseprite, GIMP, Pixelorama, PixiEditor, Cosmigo Pro Motion NG, Resprite, Procreate, Animation ASCII (général), Playscii. Familles : pixel-bureau, pixel-tablette, transversal, ascii-bureau.

- **R0262** (Aseprite, 2022-06-19) : Interface jugée plus déroutante que la plupart des éditeurs pixel ; l'auteur recommande Piskel ou GraphicsGale aux débutants (ancien, 25 utiles). — « Aseprite's interface is more confusing than most pixel art applications »
- **R0462** (Pixelorama, 2025-01-05) : Un débutant ouvre le logiciel et ne parvient pas à dessiner tout de suite : l'interface lui paraît confuse et encombrée pour « juste une toile ». — « Confusing and un intuitive. »
- **R1203** (Animation ASCII (général), 2026-07-30) : Pour faire de l'animation ASCII générative, les débutants sont noyés sous les conseils de langages et d'outils, et le web ne parle que de conversion d'image. — « everyone has a million different suggestions for which coding language »

### projets ou calques qui disparaissent

Thème : perte-de-donnees · 11 lignes · 9 outils · transposable « oui » : 100 %

Outils : PixiEditor, Resprite, Aseprite, Cosmigo Pro Motion NG, Marmoset Hexels 3, Pixquare, Pixaki 4, dotpict, Procreate Dreams. Familles : pixel-tablette, pixel-bureau.

- **R0509** (PixiEditor, 2026-05-03) : Après 20 heures de travail, le projet a été détruit de façon irrécupérable par le programme ; lags et gels quels que soient la machine et la taille de toile. — « После 20 часов работы мой проект был безвозвратно уничтожен самой программой. »
- **R0834** (Resprite, 2025-01-19) : Une mise à jour a supprimé toutes les créations ; un changement de taille de toile a fait planter l'application et disparaître le fichier. — « New update just broke the app and all my stuff just deleted itself »
- **R0556** (Cosmigo Pro Motion NG, 2025-10-04) : Trop instable pour un usage pro : un bug a fait perdre le travail et les correctifs sont lents ; plus cher qu'Aseprite pour un loisir. — « 이상 버그로 작업물 날아간 사람. »

### signature et notarisation : alertes macOS et Windows

Thème : plateforme-installation · 11 lignes · 9 outils · transposable « oui » : 45 %

Outils : LibreSprite, Playscii, Aseprite, Pixelorama, PikoPixel, Pixel Composer, Moebius, Petmate, PabloDraw. Familles : pixel-bureau, ascii-bureau.

- **R1050** (Petmate, 2020-01-11) : Petmate n'est pas notarisé pour macOS : l'auteur refuse par principe de payer 100 dollars par an à Apple pour un logiciel gratuit, ce qui laisse les utilisateurs face aux avertissements du système. — « I don’t want to pay Apple 100 USD a year just to build »
- **R0919** (Moebius, 2024-02-15) : L'exécutable portable déclenche l'avertissement Windows Defender SmartScreen (éditeur inconnu) ; l'utilisateur craint qu'en réglage par défaut le fichier soit supprimé dès le téléchargement. — « I think by default Defender just removes the file »
- **R1052** (Playscii, 2026-04) : Sur Mac, l'application ne s'ouvre pas du tout (icône une seconde dans le Dock puis rien) ; un fan récent avertit carrément de ne pas l'utiliser sur Mac, et la version itch ne tourne pas sur puces M1/M2. — « DO NOT USE THIS ON MAC, it straight up just won't open. »

### plantage ou écran blanc au démarrage

Thème : stabilite-performance · 14 lignes · 8 outils · transposable « oui » : 21 %

Outils : PabloDraw, Aseprite, Icy Draw, Pixelorama, Moebius, Petmate9, Playscii, Durdraw. Familles : ascii-bureau, pixel-bureau, ascii-terminal.

- **R0921** (Moebius, 2025-05-08) : Sur Ubuntu 24.04 et Linux Mint, Moebius s'arrête au lancement (compositeur d'affichage qui plante, carte NVIDIA) ; il faut le lancer avec --no-sandbox ou --in-process-gpu. — « The display compositor is frequently crashing. Goodbye. »
- **R0274** (Aseprite, 2023-01-18) : Au lancement tout est noir, les éléments n'apparaissent qu'en remuant la souris ; non corrigé par la mise à jour, l'utilisateur achète Pro Motion NG. — « Habe mir ProMotionNG gekauft (auch auf Steam) Um Welten besser ! »
- **R1054** (Playscii, 2026-04) : Après des années d'usage, Playscii refuse de démarrer sous Windows avec « Fatal error detected / Failed to execute script playscii », sans cause identifiable. — « Failed to execute script playscii »

### plateformes de partage : GIF réencodé, flouté ou corrompu

Thème : export · 14 lignes · 8 outils · transposable « oui » : 86 %

Outils : Aseprite, Discord, plusieurs, Giphy, X (Twitter), Mastodon, Bluesky, Piskel. Familles : transversal, pixel-bureau, pixel-web.

- **R1410** (Piskel, 2016-02-22) : Twitter n'accepte les GIF que de façon limitée ; l'utilisateur doit deviner largeur et nombre de boucles qui passent bien. — « Twitter supports GIF but in a very limited way. »
- **R1288** (Bluesky, 2026-03-23) : Le pixel art apparaît très flou dans le fil Bluesky même posté agrandi 4x, alors qu'il est net en plein écran. — « Pixel arts in feed are extremely blurry even if you post them with 4x zoom. »
- **R1282** (Discord, 2025-05-20) : Le problème persiste en 2025 : une bonne partie des GIF exportés buggent dans Discord, réparés en les « désoptimisant » ailleurs. — « Some or most of exported GIFs are glitching in Discord. »

### transformations : rotation, échelle ou déformation de mauvaise qualité

Thème : selection-transformation · 13 lignes · 8 outils · transposable « oui » : 31 %

Outils : Aseprite, Photopea, LibreSprite, PixiEditor, Piskel, Pixilart, Procreate, Ascii Draw (GNOME). Familles : pixel-bureau, pixel-web, pixel-tablette, ascii-bureau.

- **R0068** (Aseprite, 2021-08-26) : Pivoter un sprite (même RotSprite) le déforme ; pivoter à répétition empire les dégâts, et la rotation à 45° ne donne pas ce qu'on voit chez les pros. — « How do you rotate objects without distorting them at 45 degree angles? »
- **R0780** (Photopea, 2025-02-27) : En redimensionnant du pixel art, Photopea lisse l'image ; l'option plus proche voisin disparaît ou n'est pas respectée sur les objets dynamiques. — « Automatic Nearest Neighbor Scaling Not An Option. »
- **R0803** (Pixilart, 2026-09-10) : Après la mise à jour, désélectionner un élément déplacé l'agrandit d'un pixel de chaque côté. — « it expands one pixel outwards »

### export : échelle, netteté et taille maximale

Thème : export · 12 lignes · 8 outils · transposable « oui » : 83 %

Outils : Aseprite, Piskel, Pixel Studio, Lospec Pixel Editor, Pixilart, Pixquare, dotpict, VHS. Familles : pixel-bureau, pixel-web, pixel-tablette, ascii-terminal.

- **R0385** (Aseprite, 2026-04-02) : Exporter une image à 400 % est facile, mais exporter plusieurs arts en animation à 400 % demande la ligne de commande ; demande ouverte depuis 2018. — « (Запрос на добавление этой фичи лежит на форуме с 18 года) »
- **R0725** (Piskel, 2024-08-08) : L'agrandissement à l'export n'existe pas pour tous les formats et la version hors ligne exporte une image seule toujours à 1x. — « does not scale the exported image when exporting a single frame »
- **R0801** (Pixilart, 2026-09-04) : Impossible de télécharger une création de plus de 300x300 pixels depuis l'application. — « anything that’s more than 300 x 300 pixels it won’t let you »

### fichiers et dossiers introuvables ou mal localisés

Thème : fichiers-formats-projet · 10 lignes · 8 outils · transposable « oui » : 80 %

Outils : Aseprite, Pixel Studio, Pixel FX Designer, Moebius, Durdraw, Petmate9, Playscii, REXPaint. Familles : pixel-bureau, ascii-bureau, ascii-terminal.

- **R1039** (Petmate9, 2025-07-01) : L'enregistrement n'ajoute pas l'extension .petmate et la boîte d'ouverture ne liste que ce type sans option « Tous les fichiers » : l'utilisateur ne retrouve plus ses propres fichiers. — « I had no idea what extension to put on files »
- **R0918** (Moebius, 2023-02-27) : Sans aperçu des fichiers avant ouverture, retrouver un écran de menu BBS parmi des dizaines de noms proches oblige à les ouvrir un par un ; PabloDraw offrait ce parcours à vignettes. — « being able to see the file before opening it up to edit »
- **R1069** (REXPaint, 2024-09-08) : Lancé depuis la recherche Windows, REXPaint n'affiche aucune image enregistrée dans l'onglet Parcourir (répertoire de travail = System32) ; l'auteur ne compte pas le corriger. — « Running rexpaint from windows search makes no saved images »

### couleurs 256 / 24 bits ou couleur absentes

Thème : couleur-palette · 9 lignes · 8 outils · transposable « oui » : 56 %

Outils : Moebius, MoebiusXBIN, ASCII Art Tool, asciiflow, Durdraw, ASCII Art Paint, MonoSketch, Monodraw. Familles : ascii-bureau, ascii-web, ascii-terminal.

- **R1106** (asciiflow, 2025-12-07) : Pas de couleur pour le texte et les traits, ni d'export en codes ANSI ou HTML ; un utilisateur a forké l'outil avec une IA pour l'ajouter. — « use colors for text and lines and later export them using ANSI escape codes »
- **R1072** (ASCII Art Tool, 2026-09-19) : Un acheteur trouve l'outil utilisable mais regrette de ne pas pouvoir travailler avec les couleurs ANSI. — « Schön wäre die Möglichkeit mit ANSI-Farben zu arbeiten. »
- **R1448** (Moebius, 2020-06-25) : Moebius ne gère ni 256 couleurs ni couleurs 24 bits ; aucun éditeur truecolor satisfaisant. — « I haven't been able to find a true color editor »

### mise à jour : régression sans retour possible

Thème : stabilite-performance · 9 lignes · 8 outils · transposable « oui » : 56 %

Outils : Aseprite, PixiEditor, Pyxel Edit, GIMP, Piskel, Pixilart, Icy Draw, ASCII Motion. Familles : pixel-bureau, pixel-web, ascii-bureau, ascii-web.

- **R0961** (Icy Draw, 2025-11-17) : Les mises à jour successives ont cassé tant de choses qu'un utilisateur fidèle n'a pas pu se servir d'Icy Draw pendant des mois ; les anciennes versions ne compilent plus et l'auteur conseille de garder sa vieille version. — « I haven’t been able to use it for several months now. I’m lost. »
- **R0701** (Piskel, 2025-08-23) : Le jour d'une mise à jour de la version web, le bouton d'ajout de calque ne fonctionnait plus ; l'utilisateur ne peut pas rester sur l'ancienne version. — « The button for adding another layer does not work on the newest update »
- **R0511** (PixiEditor, 2026-08-02) : Depuis les mises à jour 2.x, l'éditeur rame au point d'être inutilisable, même sur une machine puissante (Ryzen 7, RTX 3090 Ti). — « с обновлениями редактор начал лагать и пользоваться им стало невозможно. »

### export d'image : fichier corrompu, invalide ou incomplet

Thème : export · 8 lignes · 8 outils · transposable « oui » : 50 %

Outils : Aseprite, GraphicsGale, Krita, Piskel, JS Paint, Icy Draw, Glyph Drawing Club, Pixelorama. Familles : pixel-bureau, pixel-web, ascii-bureau, ascii-web, pixel-tablette.

- **R0972** (Icy Draw, 2025-02-26) : L'export en GIF ou JPG ne contient pas tout le dessin, alors que le même travail enregistré en .ans puis converti par ansilove donne une image correcte. — « When you export to a gif or jpg image it doesn't export completely »
- **R0591** (GraphicsGale, 2023-03-22) : L'export en planche de sprites produit des images corrompues alors que l'éditeur les affiche bien. — « it won't export spritesheets correctly anymore »
- **R1148** (Glyph Drawing Club, 2026-02-27) : L'export PNG échoue sous Chrome et Safari (pas Firefox) quand le canevas est grand. — « Export PNG on both beta & main branch fails this on both Chrome and Safari »

### fonctions cachées, introuvables ou méconnues

Thème : decouverte-apprentissage · 15 lignes · 7 outils · transposable « oui » : 93 %

Outils : Aseprite, Ascii Draw (GNOME), ASCII Art Paint, Vidéo vers ASCII (démo web, HN), asciiflow, Icy Draw, Durdraw. Familles : pixel-bureau, ascii-web, ascii-bureau, ascii-terminal.

- **R0029** (Aseprite, 2020-05-23) : Après avoir cliqué « Annuler » en fermant sans sauver, l'utilisateur croit avoir tout perdu : la fonction « Recover Files » de l'accueil n'est pas découverte. — « causing me to press cancel when closing my sprite. I felt defeated »
- **R1202** (Vidéo vers ASCII (démo web, HN), 2024-08-29) : Un lecteur cherchait à ne colorer que le texte sans le fond ; l'option existait mais il n'avait pas vu le panneau de contrôle. — « Is there anything like this where it's only coloring the text and not the background »
- **R1146** (ASCII Art Paint, 2024-11-23) : L'utilisateur croyait la conversion d'image absente : il fallait déposer l'image sur la fenêtre, sans indication. — « it turns out I just needed to drop the image onto the browser window »

### export : transparence perdue, parasitée ou impossible

Thème : export · 12 lignes · 7 outils · transposable « oui » : 75 %

Outils : Piskel, Aseprite, GIMP, Lospec Pixel Editor, Procreate Dreams, gif-for-cli, VHS. Familles : pixel-web, pixel-bureau, ascii-terminal, pixel-tablette.

- **R0703** (Piskel, 2025-08-23) : Des points jaunes ou gris apparaissent dans les zones transparentes des exports GIF/PNG, signalé notamment sous Brave et Firefox. — « My animation has completely been ruined by this extremely annoying issue. »
- **R1271** (Aseprite, 2015-09-03) : En GIF, la première couleur rencontrée prend l'index 0 et devient transparente, faisant disparaître le fond. — « the first color encountered becomes index 0 which is made transparent »
- **R0903** (Procreate Dreams, 2024-04-12) : L'export n'offre ni GIF ni vidéo transparente : un fond noir est ajouté malgré le réglage transparent. — « it keeps adding a black background even tho its set to transparent. »

### stylet, tablette et souris : prise en charge défaillante

Thème : raccourcis-entrees · 11 lignes · 7 outils · transposable « oui » : 0 %

Outils : Aseprite, Pixelorama, Pixel Studio, Pyxel Edit, Pixilart, Pixquare, Resprite. Familles : pixel-bureau, pixel-tablette.

- **R0039** (Aseprite, 2022-02-16) : Sous Linux, le stylet, la pression et la gomme ne sont reconnus que si le nom du périphérique contient « pen/stylus » ; sinon il faut éditer aseprite.ini à la main. — « Blender/Krita/Gimp recognize this correctly, might be worth looking at those source codes. »
- **R0477** (Pixelorama, 2024-11-18) : Avec une tablette UGEE sous OpenTabletDriver, poser le stylet fait défiler la toile à toute vitesse au lieu de dessiner. — « Canvas moves extremely fast everytime I press my pen on my drawing tablet »
- **R0842** (Resprite, 2025-09-01) : La sensibilité à la pression est cachée dans les réglages et la réglette de taille de pinceau fonctionne au hasard. — « It’s a gamble whether or not the brush size slider will eventually work. »

### actions destructrices déclenchées par mégarde

Thème : perte-de-donnees · 9 lignes · 7 outils · transposable « oui » : 100 %

Outils : Aseprite, Piskel, Lospec Pixel Editor, Pixilart, Moebius, ASCII Motion, Durdraw. Familles : pixel-bureau, pixel-web, pixel-tablette, ascii-bureau, ascii-web, ascii-terminal.

- **R0925** (Moebius, 2022-11-25) : Après une copie, déplacer le curseur hors de la sélection puis échanger les couleurs (Ctrl+Maj+X) coupe la dernière sélection : le dessin disparaît sans qu'on l'ait demandé. — « the original selection you just made is now cut »
- **R1084** (ASCII Motion, 2026-04-13) : Changer d'outil pendant l'édition avec l'outil « ASCII Box » sans cliquer sur Appliquer efface le travail en cours, sans aucun moyen de le récupérer. — « switches to another tool without hitting the apply button, the work is lost »
- **R0338** (Aseprite, 2025-01-25) : Le pot de peinture a le même curseur que le pinceau : remplissages accidentels de toute la toile plusieurs fois par jour, et curseur non modifiable. — « paint bucket has the same cursor as the brush. »

### conventions : raccourcis et habitudes des autres éditeurs

Thème : raccourcis-entrees · 8 lignes · 7 outils · transposable « oui » : 100 %

Outils : asciiflow, Aseprite, Cosmigo Pro Motion NG, PabloDraw, Ascii Draw (GNOME), MonoSketch, Icy Draw. Familles : ascii-bureau, ascii-web, pixel-bureau.

- **R1028** (Ascii Draw (GNOME), 2025-04-16) : Ctrl+W et Ctrl+Q (fermer le document, quitter) ne fonctionnaient pas, contrairement aux conventions GNOME ; le bouton Rétablir existait sans son raccourci Ctrl+Maj+Z. — « I expected standard keyboard shortcuts for closing the document (Ctrl+W) »
- **R0554** (Cosmigo Pro Motion NG, 2017-10-31) : Le logiciel s'écarte volontairement des conventions des autres éditeurs : l'expérience acquise ailleurs ne sert à rien et l'apprentissage coûte cher. (ancien) — « 特立独行的作者非要倔犟的挑战其他图形软件中约定成俗的通用设计 »
- **R0989** (PabloDraw, 2023-07-19) : La bêta 3.x supprime ou change des raccourcis utilisés depuis des décennies (Alt+I, Alt+Y absents, Alt+B passe à la brosse au lieu de la sélection de bloc). — « ANSI artists are a nostalgic bunch. Don't make us learn new shortcuts, please. »

### copier-coller texte infidèle ou impossible

Thème : fidelite-texte · 8 lignes · 7 outils · transposable « oui » : 88 %

Outils : asciiflow, PabloDraw, Ascii Draw (GNOME), YuzuDraw, MonoSketch, ascii.rest, Vidéo vers ASCII (démo web, HN). Familles : ascii-web, ascii-bureau.

- **R0988** (PabloDraw, 2023-11-14) : Copier entre deux instances de PabloDraw (Windows 11) ou vers un nouveau document ne transfère que les caractères, pas les couleurs, ce qui empêche par exemple de réutiliser des lettrages dessinés. — « only the characters are transfered - not the colors »
- **R1103** (asciiflow, 2025-12-17) : Sous macOS Tahoe, Safari et Firefox, le copier-coller par Cmd+C/V ne marche pas et « Copier » est grisé dans le menu Édition. — « copy/paste with cmd-c/v did not work (copy was also greyed out in the edit menu) »
- **R1201** (Vidéo vers ASCII (démo web, HN), 2024-08-29) : Pour certains, l'intérêt de l'art ASCII est de pouvoir le coller dans le Bloc-notes : un résultat seulement visuel déçoit. — « I thought the point of ASCII art was that it could be exported into Notepad. »

### formes : jeu de formes limité

Thème : outils-dessin · 8 lignes · 7 outils · transposable « oui » : 75 %

Outils : Aseprite, PixiEditor, Pixelmash, asciiflow, ASCII Art Paint, Moebius, Icy Draw. Familles : pixel-bureau, ascii-web, ascii-bureau.

- **R0507** (PixiEditor, 2025-12-08) : Après la sortie de la 2.0, un utilisateur juge le logiciel plus pauvre que Canva : ni règles, ni guides, ni outil polygone, ni maculage. — « Severely lacks basic features »
- **R1519** (Icy Draw, 2025-02-17) : Demande d'un outil polygone (trait et remplissage) inspiré de GrafX2, pour rester dans le flux de travail. — « The benefit is just remaining in the flow state. »
- **R1120** (asciiflow, 2022-02-13) : Peu de formes disponibles ; demande de cercles ou boîtes arrondies pour distinguer les types de composants. — « there are not many features, is there any way to support creating a circle?? »

### animation absente ou inexistante dans l'outil

Thème : animation-timeline · 7 lignes · 7 outils · transposable « oui » : 100 %

Outils : GIMP, Photopea, Glyph Drawing Club, ascii.rest, Chaîne ffmpeg + convertisseur, PabloDraw, REXPaint. Familles : ascii-web, ascii-bureau, pixel-bureau, pixel-web, transversal.

- **R1205** (Chaîne ffmpeg + convertisseur, 2026-06-30) : Faute d'outil, un utilisateur décrit une chaîne ffmpeg, convertisseur image vers ASCII et boucle shell pour transformer une petite vidéo en frames ASCII. — « From a small B/W video/GIF it is possible to create ASCII frames. »
- **R0788** (Photopea, 2026-06-15) : Les utilisateurs de Photopea pour le pixel art cherchent un outil plus adapté à l'animation et se rabattent sur Piskel. — « Honestly, something a bit more animation friendly. »
- **R1195** (ascii.rest, 2026-10-07) : Le dépôt ne fournit que des animations toutes faites : des lecteurs réclament un outil pour créer les leurs. — « It would be awesome to be able to create these. »

### image ou vidéo vers ASCII : conversion et import

Thème : import · 7 lignes · 7 outils · transposable « oui » : 100 %

Outils : Moebius, Textual Paint, Petmate, Playscii, ASCII Motion, Éditeurs ANSI (général), Durdraw. Familles : ascii-bureau, ascii-terminal, ascii-web, transversal.

- **R1044** (Petmate, 2021-04-12) : L'import PNG ne marche qu'avec une capture exacte d'écran C64 (320×200 ou 384×272, sans mise à l'échelle) ; une image ordinaire échoue même à la bonne taille, sans conversion approchée. — « it looks for a pixel perfect match and not just the closest it can find »
- **R1060** (Playscii, 2024) : La conversion image→caractères est très lente (l'auteur le reconnaît) et l'import d'un dossier d'images s'arrête au hasard sur « bad frame » après une mise à jour de Python. — « it's such an obviously slow process »
- **R1515** (Éditeurs ANSI (général), 2025-11-02) : Un débutant qui se dit sans talent pour dessiner veut convertir un JPG en ANSI et l'enregistrer en .ans ; les réponses renvoient à des outils hors éditeur. — « Convert jpg to ANSI and save in .ans file »

### outil de sélection : modes limités (ajouter, retirer, pinceau)

Thème : selection-transformation · 7 lignes · 7 outils · transposable « oui » : 100 %

Outils : Aseprite, Cosmigo Pro Motion NG, Piskel, Resprite, Procreate, Procreate Dreams, ASCII Motion. Familles : pixel-tablette, pixel-bureau, pixel-web, ascii-web.

- **R0742** (Piskel, 2026-07-18) : Les outils de sélection ne prennent qu'une zone à la fois : impossible d'ajouter plusieurs groupes de pixels à déplacer ensemble. — « the selection tools can only select one thing at a time »
- **R0901** (Procreate Dreams, 2024-01-22) : Pas d'outil lasso pour déplacer une partie du dessin d'une image à l'autre, indispensable pour animer. — « does it not have a lasso tool - which is a key requirement to animate »
- **R0847** (Resprite, 2025-06-02) : Il manque la sélection d'une case de grille par double-clic, utilisée dans Aseprite. — « I like to use the grid select »

### version mobile ou tablette inférieure ou cassée

Thème : plateforme-installation · 7 lignes · 7 outils · transposable « oui » : 29 %

Outils : LibreSprite (Android), GrafX2 (Android), Piskel, Lospec Pixel Editor, Pixilart, Resprite, Ascii Draw (GNOME). Familles : pixel-tablette, pixel-web, ascii-bureau.

- **R0711** (Piskel, 2024-08-17) : Sur iPad, Piskel affiche « Safari n'est pas pris en charge » même dans Chrome (tous les navigateurs iOS utilisent WebKit), et la fenêtre ne se ferme pas. — « I cant open piskel on my ipad. »
- **R0799** (Pixilart, 2021-10-30) : L'application mobile/tablette a moins d'outils, de tailles et de calques que le site ; les utilisateurs conseillent le site. — « Awful. Just use the website »
- **R0506** (LibreSprite (Android), 2026-09-20) : La version mobile de LibreSprite est jugée mauvaise ; sur Android on ne peut pas glisser une frame dans la timeline (#548). — « Also, its mobile version sucks »

### achat : clés, transferts, canaux de vente et partage

Thème : prix-licence · 13 lignes · 6 outils · transposable « oui » : 8 %

Outils : Aseprite, Pyxel Edit, Pixquare, Resprite, Pixel Studio, Monodraw. Familles : pixel-bureau, pixel-tablette, ascii-bureau.

- **R0577** (Pyxel Edit, 2026) : Achat direct impossible depuis les règles fiscales européennes (passage par Humble) ; nombreux fils de clés d'activation invalides. (ancien) — « Pyxel Edit is no longer available as a direct purchase. »
- **R0225** (Aseprite, 2026-06-12) : Après achat (Humble Bundle, site), des utilisateurs ne reçoivent pas leur clé Steam ou n'arrivent pas à télécharger la dernière version. — « Still haven't recieved Steam Key »
- **R0871** (Pixel Studio, 2026-08-30) : La version Steam a un Premium qui lève des limites mais ne peut pas être acheté via Steam, sans que la page du produit le dise.

### échelle de l'interface HiDPI

Thème : interface-ergonomie · 12 lignes · 6 outils · transposable « oui » : 100 %

Outils : Aseprite, Ascii Draw (GNOME), LibreSprite, PixiEditor, Cosmigo Pro Motion NG, PikoPixel. Familles : pixel-bureau, ascii-bureau.

- **R0005** (Aseprite, 2021-08-01) : Avec l'écran à 200 %, impossible de voir son sprite au vrai 1:1 : il est flouté ; à 100 % l'interface est trop petite, et le mélange des deux est incohérent. — « it blurs with screen scaling at 200% »
- **R1018** (Ascii Draw (GNOME), 2023-10-17) : À 125 % ou 150 % d'échelle GNOME, plus le trait est long plus son extrémité s'éloigne du curseur, ce qui rend le dessin précis difficile. — « Drawing with mouse is inaccurate at fractional UI scale »
- **R0565** (Cosmigo Pro Motion NG, 2023-01-16) : Sur un MacBook 16 pouces, l'échelle DPI rend l'interface si petite qu'elle est inutilisable. — « the UI was incredibly tiny »

### calques : bugs (renommage, verrou, visibilité, ordre)

Thème : calques · 11 lignes · 6 outils · transposable « oui » : 82 %

Outils : Aseprite, Pixquare, Pixelorama, LibreSprite, Resprite, Icy Draw. Familles : pixel-bureau, pixel-tablette, ascii-bureau.

- **R0982** (Icy Draw, 2025-07-02) : Quand un calque a un décalage, les règles et repères ne correspondent plus à la position du curseur, et certaines positions deviennent inatteignables. — « I seem to struggle with layers when having moved them around. »
- **R0825** (Pixquare, 2026-04-15) : La couleur d'étiquette d'un calque est perdue après fermeture et réouverture de l'application. — « it won't keep the colors after I close and reload the app »
- **R0080** (Aseprite, 2026-02-23) : Le z-index par cel est jugé une mauvaise solution et produit des ordres d'affichage inattendus dans les groupes. — « Z-index poor solution »

### timeline : sélectionner et glisser des images

Thème : animation-timeline · 11 lignes · 6 outils · transposable « oui » : 100 %

Outils : Krita, Piskel, Aseprite, Pixilart, Pixel Studio, LibreSprite. Familles : pixel-bureau, pixel-web, pixel-tablette.

- **R0376** (Aseprite, 2026-02-06) : Impossible de sélectionner proprement calques et frames : les modifications s'appliquent tantôt à une frame, tantôt à toutes, tantôt à un calque. — « то изменения проходят на одном кадре, то на всех »
- **R0712** (Piskel, 2017-12-05) : Sur iPad ou Surface, impossible de faire défiler la liste des images, d'en supprimer ou de les réordonner au doigt. — « it is impossible to scroll through the frames, delete frames »
- **R1368** (Krita, 2023-09-28) : Il est difficile de comprendre comment sélectionner et déplacer plusieurs images à la fois dans la timeline. — « Unclear how to select and move multiple frames at once »

### export d'animation : échec silencieux ou plantage

Thème : export · 10 lignes · 6 outils · transposable « oui » : 70 %

Outils : Pixelorama, Krita, PixelOver, Pixelmash, Terminalizer, Aseprite. Familles : pixel-bureau, ascii-terminal.

- **R0468** (Pixelorama, 2026-08-27) : L'export GIF échoue (version Flatpak sur Linux) ; le problème réapparaît sous plusieurs formes depuis 2022. — « Cannot export as gif »
- **R1184** (Terminalizer, 2020-04-21) : Le rendu du GIF échoue sur de nombreuses configurations Linux (OpenGL, Fontconfig, dbus) car il dépend d'Electron. — « Render is failing »
- **R1310** (Krita, 2021-12-01) : Krita plante juste à la fin du rendu GIF (palette créée, GIF jamais écrit) alors que MP4/WebM fonctionnent. — « just refuses to create the .GIF »

### interface datée, rigide ou lourde

Thème : interface-ergonomie · 9 lignes · 6 outils · transposable « oui » : 89 %

Outils : Aseprite, Cosmigo Pro Motion NG, GraphicsGale, GrafX2, Piskel, REXPaint. Familles : pixel-bureau, pixel-web, ascii-bureau.

- **R0567** (Cosmigo Pro Motion NG, 2025-03-10) : Un utilisateur conquis par les outils juge que seule l'expérience utilisateur le dessert (champs à régler par glissement, onglets détachables). — « Really the only thing letting it down is the user experience and user interface. »
- **R0253** (Aseprite, 2025-12-05) : Un artiste semi-pro trouve Aseprite si inflexible et limité de manière étrange que ce n'est jamais son premier outil, sauf pour l'animation. — « Aseprite is so inflexible and limited in strange ways »
- **R0593** (GraphicsGale, 2014-05-23) : Comparé à Pyxel Edit, GraphicsGale oblige à ouvrir cinq fenêtres pour une même tâche d'animation. (ancien) — « without the need to open 5 windows »

### formats d'image d'export manquants (SVG, ICO, BMP, JPEG XL)

Thème : export · 8 lignes · 6 outils · transposable « oui » : 50 %

Outils : Aseprite, Piskel, Procreate Dreams, asciiflow, agg, ASCII Motion. Familles : pixel-bureau, ascii-web, pixel-web, pixel-tablette, ascii-terminal.

- **R1174** (agg, 2023-07-11) : Demande d'animations SVG légères et nettes ; refusée pour garder l'outil centré sur le GIF. — « I'd like to keep it small and focused on GIF only though. »
- **R0167** (Aseprite, 2018-12-06) : Pas d'export .cur/.ani, .ico multi-tailles mal géré et export de slices en .ico à la taille du canevas. — « *.cur and/or *.ani »
- **R1124** (asciiflow, 2018-01-02) : Pas d'export PNG alors que le dessin est déjà rendu sur un canvas. — « PNG image export would be a tremendous boon to me »

### navigation dans le canevas : panoramique, molette, pavé tactile

Thème : raccourcis-entrees · 8 lignes · 6 outils · transposable « oui » : 88 %

Outils : Piskel, asciiflow, Aseprite, Monodraw, Durdraw, Icy Draw. Familles : pixel-web, ascii-web, ascii-bureau, pixel-bureau, ascii-terminal.

- **R0016** (Aseprite, 2022-02-11) : Avec certaines souris ou trackpads à défilement fluide, un cran de molette fait passer le zoom de 1 % à 100 % ; aucun réglage de sensibilité. — « Why is this a feature and not a bug? It's unusable, whether scrolling or zooming. »
- **R0698** (Piskel, 2026-06-07) : En haute résolution, impossible de faire glisser un coin ou un bord de l'image vers le centre de l'écran pour y travailler confortablement. — « I am not able to drag that part of the image to the center »
- **R1099** (asciiflow, 2025-10-17) : L'outil « main » pour déplacer la vue a été retiré ; il faut deviner clic molette ou Espace + glisser, mal adaptés aux pavés tactiles. — « The hand you could use to drag the screen around. »

### ressources : mémoire, processeur, batterie

Thème : stabilite-performance · 8 lignes · 6 outils · transposable « oui » : 62 %

Outils : Aseprite, Pixelorama, PixelOver, Piskel, Icy Draw, PabloDraw. Familles : pixel-bureau, ascii-bureau, pixel-web.

- **R0993** (PabloDraw, 2025-02-16) : Sous Linux, PabloDraw finit par geler la machine entière à cause d'une fuite mémoire (Cairo) présente depuis des années ; un rétrogradage de gtk-sharp ne suffit plus. — « After a while Pablodraw causes my machine to freeze because the memory leakage. »
- **R0968** (Icy Draw, 2025-01-17) : Dès l'ouverture d'un nouveau document, Icy Draw consomme beaucoup de processeur et l'interface devient très lente, même filtre CRT désactivé. — « the GUI is laggy as heck when this happens »
- **R0736** (Piskel, 2018-06-22) : L'aperçu animé tourne en permanence et vide la batterie du portable ; pas d'option pour le couper. — « the preview kills my battery »

### cellules / pixels non carrés

Thème : interface-ergonomie · 7 lignes · 6 outils · transposable « oui » : 100 %

Outils : Aseprite, Piskel, Photopea, asciiflow, MonoSketch, ASCII Motion. Familles : ascii-web, pixel-bureau, pixel-web.

- **R1096** (asciiflow, 2026-10-13) : Demande de cellules carrées (1:1) pour dessiner des plans de jeu précis à envoyer à des agents IA ; la cellule haute déforme les proportions. — « it would be nice to create layouts with 1:1 accuracy »
- **R1297** (Aseprite, 2017-05-25) : Pas de rapport d'aspect libre pour des pixels non carrés (Doom 320x200 étiré), donc aperçu et export ne correspondent pas à la cible. — « Custom Pixel Aspect Ratios »
- **R1135** (MonoSketch, 2026-09-30) : Les pointillés horizontaux et verticaux n'ont pas le même aspect car la cellule est plus haute que large ; demande de compenser. — « to compensate for the taller character height of vertical segments »

### formats de la scène (ANS, XBin, SAUCE) : conformité et limites

Thème : fichiers-formats-projet · 7 lignes · 6 outils · transposable « oui » : 71 %

Outils : Moebius, Moebius XBIN GJ! Edition, Moebius Beyond, PabloDraw, Durdraw, SAUCE (format de métadonnées). Familles : ascii-bureau, ascii-terminal, transversal.

- **R1004** (Durdraw, 2026-08-01) : La spécification publiée du format .dur décrivait la carte des couleurs avec x et y inversés par rapport au vrai format ; des auteurs de convertisseurs (DarkDraw, autres) ont perdu beaucoup de temps avant de comprendre. — « I have wasted so much time just to realize this bug »
- **R0939** (Moebius XBIN GJ! Edition, 2023-08-24) : Toutes les variantes de Moebius écrivent deux blocs SAUCE et en écrivent même quand on demande de ne pas le faire, ce qui trompe SPOON II et l'éditeur SAUCE de 16colo.rs qui ne modifient que le second. — « it will save two full copies of the SAUCE info »
- **R0931** (Moebius, 2020-06-17) : Tabulation, CR et LF posés comme glyphes dans un .ans s'affichent différemment selon PabloDraw (glyphe visible) et ansilove (contrôle interprété) : l'œuvre change d'un visualiseur à l'autre. — « it would be best for all to behave in the same way »

### largeur des caractères : CJK, emoji, combinants

Thème : typo-glyphes-caracteres · 7 lignes · 6 outils · transposable « oui » : 86 %

Outils : plusieurs, Textual Paint, ASCII Art Paint, agg, fetch (areofyl), asciiflow. Familles : ascii-terminal, ascii-web, transversal.

- **R1032** (Textual Paint, 2025-03-19) : Dans Kitty, Alacritty, tmux ou asciinema, les icônes emoji de l'interface sont mesurées sur une ou deux cellules selon le terminal, d'où des artefacts et une interface décalée. — « UI font corrupts display in tmux and asciinema »
- **R1144** (ASCII Art Paint, 2024-04-17) : Un caractère combinant (surligné ͞ ) s'affiche autrement dans l'éditeur que dans un champ texte, car il chevauche la cellule voisine. — « I found something strange happening with »
- **R1171** (agg, 2026-05-24) : Des emoji comptés sur une colonne au lieu de deux décalaient chaque ligne et déchiraient l'image d'un flux sans positionnement. — « This causes cumulative column drift »

### police du canevas : choix, repli, taille

Thème : typo-glyphes-caracteres · 7 lignes · 6 outils · transposable « oui » : 100 %

Outils : Ascii Draw (GNOME), Moebius XBIN GJ! Edition, agg, asciinema-player, Moebius, MonoSketch. Familles : ascii-bureau, ascii-web, ascii-terminal.

- **R0942** (Moebius XBIN GJ! Edition, 2023-07-29) : Les artistes oublient d'activer la police 9 px jusqu'à la moitié de l'ANSI ; ils veulent pouvoir en faire le réglage par défaut. — « We all always forget to turn on 9px until we ate halfway »
- **R1172** (agg, 2023-02-23) : Impossible de contrôler la police de secours : une autre police est choisie à la place de celle demandée. — « Is there a way to control the font fallback? »
- **R1508** (Moebius, 2025-07) : Dans les éditeurs ANSI classiques, on ne peut pas changer de police : c'est la raison d'être de MoebiusXBIN. — « You can't change the font! »

### perte de travail à la fermeture sans avertissement

Thème : perte-de-donnees · 6 lignes · 6 outils · transposable « oui » : 100 %

Outils : Aseprite, Piskel, Pixilart, Icy Draw, Ascii Draw (GNOME), YuzuDraw. Familles : ascii-bureau, pixel-bureau, pixel-web, pixel-tablette.

- **R0962** (Icy Draw, 2025-01-25) : Fermer la fenêtre quitte immédiatement sans vérifier si le travail est enregistré ; l'utilisateur demande une confirmation et une sauvegarde automatique restaurable au redémarrage. — « it closes directly without taking into account if the work is saved »
- **R0693** (Piskel, 2017-05-24) : Le message affiché en quittant la page avec du travail non enregistré est confus : l'utilisateur clique OK en pensant que cela enregistre ses changements. — « Users might click OK thinking that it will allow to save their changes. »
- **R1024** (Ascii Draw (GNOME), 2023-09-05) : À ses débuts, l'application ne pouvait pas rouvrir un dessin enregistré, puis fermait sans prévenir quand le dessin n'était pas sauvegardé. — « If you draw something and close the application without saving, it doesn't warn. »

### rendu ailleurs : police non monospace casse l'art (courriel, web, Discord, thèmes)

Thème : fidelite-texte · 6 lignes · 6 outils · transposable « oui » : 67 %

Outils : asciiflow, Terminal Text Effects, Courriel texte (rendu), Thèmes d'éditeur de code (rendu), Discord, plusieurs. Familles : ascii-web, transversal.

- **R1126** (asciiflow, 2024-03-09) : Un diagramme intégré à une page web s'affiche décalé : l'utilisateur n'arrive pas à faire rendre correctement la police à chasse fixe par les navigateurs. — « I still haven't figured out how to get browsers to render the monospace fonts correctly »
- **R1209** (Terminal Text Effects, 2024-05-29) : Porter ces animations sur une page web inquiète : sans police à chasse fixe, le CSS casserait l'alignement. — « Non fixed width font would fail all over the places with quirks of css. »
- **R1560** (Courriel texte (rendu), 2023-12-28) : Le courriel en texte brut s'affiche en police proportionnelle, ce qui casse l'ASCII art. — « plain-text email is rendered in proportional fonts which don't work for ASCII art »

### logiciel mono-plateforme (Mac ou Windows seulement)

Thème : plateforme-installation · 16 lignes · 5 outils · transposable « oui » : 88 %

Outils : Monodraw, REXPaint, Durdraw, Cosmigo Pro Motion NG, GraphicsGale. Familles : ascii-bureau, pixel-bureau, ascii-terminal.

- **R1428** (REXPaint, 2026-04) : REXPaint n'existe que sous Windows ; un utilisateur Mac cherche une autre solution, l'auteur renvoie vers Wine/CrossOver ou asciiflow. — « it doesn't support Mac natively »
- **R1424** (Monodraw, 2026-02-13) : Après être passé de Mac à Windows, l'utilisateur n'a plus Monodraw et le regrette plus que toute autre application. — « This is my most missed app since switching from Mac to Windows. »
- **R0564** (Cosmigo Pro Motion NG, 2018-04-11) : Pas de version Mac native : il faut Wine, CrossOver ou Parallels, avec plantages et raccourcis mal traduits. — « Would you please release the program on Mac as well? »

### export : choisir quoi exporter (plage, zone, calque, tag, lot)

Thème : export · 11 lignes · 5 outils · transposable « oui » : 100 %

Outils : Aseprite, Cosmigo Pro Motion NG, Krita, Pixaki 4, LibreSprite. Familles : pixel-bureau, pixel-tablette.

- **R0560** (Cosmigo Pro Motion NG, 2022-09-06) : Exporter chaque animation d'une timeline demande de resélectionner la plage et de nommer le fichier à chaque fois : des heures en fin de projet. — « At the end of a large project, exporting this way can take hours. »
- **R0160** (Aseprite, 2020-03-27) : Exporter chaque tag ou calque dans son propre fichier (GIF, PNG numérotés) n'est pas évident dans l'interface. — « Export each tag on a different .gif file »
- **R1316** (LibreSprite, 2023-11-13) : L'utilisateur ne trouve pas comment exporter chaque image en PNG séparé plutôt qu'en planche. — « export an animation's frames into seperate pngs instead of a sprite sheet »

### GIF : couleurs dégradées par la réduction à 256 couleurs

Thème : export · 11 lignes · 5 outils · transposable « oui » : 55 %

Outils : Aseprite, Pyxel Edit, Pixelorama, Krita, msf_gif. Familles : pixel-bureau, transversal.

- **R1256** (Aseprite, 2026-04-04) : Un effet de lueur dessiné en semi-transparence devient en escalier en GIF ; l'utilisateur voudrait exporter en vidéo sans recomposer des PNG à la main. — « the gradient/glow effect I drew is blocky »
- **R0580** (Pyxel Edit, 2015-02-22) : L'export GIF est limité à 256 couleurs ; l'utilisateur enregistre la lecture avec GifCam pour contourner. (ancien) — « I can't export my animation with more than 256 color with PyxelEdit »
- **R1264** (Krita, 2024-01-14) : Le GIF rendu par Krita (via FFmpeg) bave en couleurs alors que les PNG intermédiaires sont corrects. — « i render my animation as a gif and i get the same result »

### scripts, API et ligne de commande

Thème : extensibilite-scripts · 11 lignes · 5 outils · transposable « oui » : 82 %

Outils : Aseprite, Piskel, REXPaint, MonoSketch, Monodraw. Familles : pixel-bureau, ascii-bureau, pixel-web, ascii-web.

- **R1064** (REXPaint, 2023-04-23) : Un développeur Unity qui génère ses salles à partir de fichiers .xp ne pouvait pas, en ligne de commande, exporter en PNG, ouvrir un fichier précis ni créer une image nommée. — « I'm missing a few small commands that would help make things really smooth »
- **R0212** (Aseprite, 2025-11-10) : Les commandes appelées depuis un script réinitialisent la timeline, ne s'exécutent qu'une fois par transaction ou laissent supprimer tous les calques. — « App.command.* restarts the timeline and canvas in v1.3.15.4 (breaking script loops) »
- **R1137** (MonoSketch, 2026-02-18) : Les fichiers JSON se versionnent bien mais aucun outil en ligne de commande ne les rend en texte pour une chaîne de documentation. — « a CLI tool that can render the JSON files into plain text »

### licence : propriétaire, floue ou absente

Thème : prix-licence · 9 lignes · 5 outils · transposable « oui » : 11 %

Outils : Aseprite, Lospec Pixel Editor, ASCII Art Paint, lvllvl, AsciiSketch. Familles : pixel-bureau, ascii-web, pixel-web.

- **R0436** (Aseprite, 2023-12-14) : Depuis le passage de GPL à EULA en 2016 (justifié par l'écologie, puis peluches plastique), ne pas bâtir un flux pro sur Aseprite ; seules les fonctions GPL sont sûres. — « I don't recommend basing your workflow too tightly on Aseprite »
- **R0768** (Lospec Pixel Editor, 2022-10-02) : L'éditeur est perçu comme propriétaire : le README interdit la redistribution alors que le fichier de licence dit l'inverse. — « in readme its mentioned to not redistribute, while license file says otherwise »
- **R1145** (ASCII Art Paint, 2024-06-03) : Le dépôt se dit libre mais n'a pas de fichier de licence, ce qui bloque un fork pour ajouter la couleur. — « the codebase does not have a license file »

### animation : expérience d'ensemble pénible

Thème : animation-timeline · 8 lignes · 5 outils · transposable « oui » : 100 %

Outils : Aseprite, Krita, PixiEditor, Pixquare, Pixel Studio. Familles : pixel-bureau, pixel-tablette.

- **R0379** (Aseprite, 2021-10-13) : On peut faire planches et animations, mais pas les deux ensemble ; pas d'export d'une sélection en bande ; ratio de pixel en GIF mais pas en planche (ancien). — « You can apply pixel ratio when exporting GIF animations, but not when exporting sprite sheets »
- **R0609** (Krita, 2024-07-06) : Même sur 18 frames, l'animation est « une expérience horrible » : cache qui se bloque, dockers mal coordonnés ; l'auteur préfère réapprendre OpenToonz. — « still managed to be a horrible experience »
- **R0813** (Pixquare, 2026-08-26) : Interface riche mais confuse : difficile de retrouver une fonction, en particulier dans la timeline. — « it is quite hard to get into it and navigate to a certain feature »

### compilation depuis les sources laborieuse

Thème : maintenance-projet · 8 lignes · 5 outils · transposable « oui » : 0 %

Outils : Aseprite, PabloDraw, Playscii, ASCII Motion, MonoSketch. Familles : pixel-bureau, ascii-bureau, ascii-web.

- **R1055** (Playscii, 2025) : Lancer Playscii depuis les sources échoue avec Pillow 10 (Image.ANTIALIAS supprimé), avec pysdl2 introuvable ou sans contexte OpenGL valide sous Wayland, ChromeOS ou virgl ; chaque utilisateur doit bricoler le code. — « OpenGL.error.Error: Attempt to retrieve context when no valid context »
- **R1001** (PabloDraw, 2025-02-20) : Sur Fedora, PabloDraw compile mais plante au lancement (« Unrecognized image file format », chargeur d'icônes GTK manquant), même avec le SDK .NET 9 conseillé. — « I still get the same error when launching the program »
- **R0433** (Aseprite, 2026-07-25) : Perçu comme une stratégie : rendre la compilation pénible et sortir des mises à jour régulières pour forcer l'achat. — « make it a pain in the ass to compile »

### fonctions payantes : retirées, bridées ou absentes malgré l'achat

Thème : prix-licence · 8 lignes · 5 outils · transposable « oui » : 12 %

Outils : Pixel Studio, PixiEditor, Pixel Composer, Pixquare, ASCII Motion. Familles : pixel-bureau, pixel-tablette, ascii-web.

- **R0870** (Pixel Studio, 2026-09-01) : Des fonctions autrefois gratuites ou déjà achetées passent derrière la version Pro (import d'images de référence, export haute résolution, palettes par défaut). — « features keep getting removed for the "pro version" »
- **R0520** (PixiEditor, 2023-07-10) : En 2023, l'animation n'était accessible qu'en achetant un « pack de soutien » coûteux et la version Steam ne gérait pas les extensions. — « 想要使用动画制作功能还得买“支持礼包” »
- **R0657** (Pixel Composer, 2024-10-15) : Certains nœuds sont réservés aux soutiens Patreon et le développeur ne répond pas sur Discord. — « Patreon exclusive nodes. »

### lecture : rythme faux ou différent de l'édition et de l'export

Thème : animation-timeline · 8 lignes · 5 outils · transposable « oui » : 100 %

Outils : Aseprite, Krita, Pixelorama, GIMP, Pixaki 4. Familles : pixel-bureau, pixel-tablette.

- **R0099** (Aseprite, 2026-09-26) : L'aperçu, la lecture à la touche Entrée et l'export GIF n'appliquent pas les répétitions de tags de la même façon ; l'export peut même se figer. — « Aseprite hangs on `Export` as `gif` due to messed up tag-repeats »
- **R0634** (GIMP, 2017-01-23) : La lecture et la « désoptimisation » donnent un résultat faux quand les frames ne couvrent pas toute l'image. (ancien) — « Animation Playback and Unoptimize give incorrect result for not full-size frames »
- **R0621** (Krita, 2026-07-15) : En boucle, la dernière frame est retenue trop longtemps au redémarrage sauf si l'accélération est désactivée. — « Last frame delayed after loop restarts unless acceleration is disabled »

### prix jugé trop élevé face aux gratuits ou à Aseprite

Thème : prix-licence · 8 lignes · 5 outils · transposable « oui » : 50 %

Outils : Aseprite, Adobe Photoshop, Resprite, Pixaki 4, Monodraw. Familles : pixel-bureau, pixel-tablette, ascii-bureau.

- **R0430** (Aseprite, 2026-06-27) : Le prix régional a été fortement augmenté (Russie, Turquie : de 32 à 150 livres), poussant au piratage ou aux alternatives. — « Хулио цену взвинтили? »
- **R1533** (Monodraw, 2025-08-27) : Payer 10 $ alors qu'asciiflow est gratuit et libre : la comparaison est faite tout de suite. — « how does this compare to asciiflow.com which is free and open-source? »
- **R0844** (Resprite, 2025-01-14) : L'achat à vie coûte environ cinq fois le prix d'Aseprite sur PC, pour moins de fonctions. — « it’s 5x the price of Aseprite on PC »

### réglages ou état non conservés (session, fichier)

Thème : interface-ergonomie · 8 lignes · 5 outils · transposable « oui » : 100 %

Outils : Aseprite, Pixelorama, Krita, Moebius Beyond, Icy Draw. Familles : pixel-bureau, ascii-bureau.

- **R0983** (Icy Draw, 2025-01-16) : La grille, les repères et autres réglages d'affichage ne sont pas conservés : fermer puis rouvrir un document les fait disparaître ; à 200 % d'échelle sous KDE, la grille ne s'affiche pas du tout. — « It seems like the program should persist the view state »
- **R0243** (Aseprite, 2024-04-29) : La grille configurée à son goût disparaît à la création d'un nouveau fichier : il faut tout reconfigurer à chaque fois ; motif du remboursement. — « a minha configuração havia saído e eu tive que configurar novemente no novo arquivo »
- **R0954** (Moebius Beyond, 2025-07-21) : « Enregistrer sous » vers un nouveau fichier réinitialise les couleurs de premier plan et de fond choisies. — « The selected colors are reset to their default values »

### sauvegarde automatique et récupération absentes ou inopérantes

Thème : perte-de-donnees · 8 lignes · 5 outils · transposable « oui » : 100 %

Outils : Aseprite, Piskel, PixiEditor, Pixquare, PabloDraw. Familles : pixel-bureau, pixel-web, pixel-tablette, ascii-bureau.

- **R0986** (PabloDraw, 2026-08-25) : Sous Linux/Wayland, copier (Ctrl+C) fait planter PabloDraw ; en août 2026 un utilisateur y perd son projet et retourne à TheDraw dans une machine virtuelle faute de copie de secours. — « I can't chance losing hours of work »
- **R0691** (Piskel, 2025-03-11) : Une grande planche de sprites a été définitivement perdue parce que la sauvegarde de secours a échoué sans prévenir ; l'utilisateur voit ensuite « Saving is disabled ». — « got deleted permanently because the backup failed »
- **R0809** (Pixquare, 2026-06-11) : En éditant un fichier Aseprite, l'application ne sauvegarde pas automatiquement et l'enregistrement manuel ne marche pas : deux fois des heures perdues. — « The app supports it but it doesn’t save automatically »

### zoom du canevas : paliers, limites ou flou

Thème : interface-ergonomie · 8 lignes · 5 outils · transposable « oui » : 100 %

Outils : Aseprite, JS Paint, Moebius XBIN GJ! Edition, Moebius Beyond, Monodraw. Familles : pixel-bureau, ascii-bureau, pixel-web.

- **R0949** (Moebius Beyond, 2025-07-21) : Le zoom par facteur de 10 % de la fenêtre Electron déforme les polices bitmap : à certains taux une ligne de pixels du glyphe paraît plus courte que les autres. — « at some zoom ratios the fonts appear distorted »
- **R0934** (Moebius XBIN GJ! Edition, 2025-03-22) : Sur un canevas de 200 à 300 lignes ou colonnes, le dézoom ne va pas assez loin pour voir l'ensemble ; la version XBIN dézoome même moins que l'original. — « Hope to zoom More out the canvas in case the size is large »
- **R0248** (Aseprite, 2026-09-22) : Sur une grande toile, le zoom saute par paliers prédéfinis au lieu d'un défilement fin, et l'image devient floue en dézoomant. — « em vez disso existem presets do zoom »

### compte et service en ligne : connexion, stockage, dépendance

Thème : collaboration-partage · 7 lignes · 5 outils · transposable « oui » : 29 %

Outils : Piskel, JS Paint, Pixilart, dotpict, asciiflow. Familles : pixel-web, pixel-tablette, ascii-web.

- **R0885** (dotpict, 2021-08-27) : Les œuvres dépendent du compte et du service : un compte suspendu par la modération ou la fin du service fait tout perdre. — « 会社が潰れると全部なくなるので要注意。 »
- **R0720** (Piskel, 2024-02-13) : Impossible d'exporter d'un coup toutes ses créations stockées dans le navigateur pour changer d'appareil. — « export all of your available sprites as .piskel inside one big zip file »
- **R1113** (asciiflow, 2018-07-30) : L'enregistrement sur Google Drive a cessé de fonctionner car Google bloquait la connexion d'une appli non vérifiée. — « This app has not been verified yet by Google »

### tenir une image : durée par image ou exposition

Thème : animation-timeline · 7 lignes · 5 outils · transposable « oui » : 100 %

Outils : Aseprite, Pixelorama, GIMP, Piskel, Resprite. Familles : pixel-bureau, pixel-web, pixel-tablette.

- **R0488** (Pixelorama, 2020-06-24) : Les utilisateurs ont dû demander une durée propre à chaque frame et une organisation des boucles par tags, absentes au départ. (ancien) — « Can each frame have a custom delay? »
- **R1334** (Aseprite, 2022-04-07) : Ajouter une exposition à une image sans décaler les autres, standard des logiciels d'animation, manque ; c'est une raison d'éviter l'outil. — « extremely infuriating that Aseprite doesn’t have it »
- **R0731** (Piskel, 2017-04-30) : Pour tenir une image plus longtemps, il faut la dupliquer plusieurs fois, faute de délai réglable par image. — « I just duplicate one frame a bunch of times »

### ANSI : retour à la ligne et largeur de colonnes

Thème : fidelite-texte · 6 lignes · 5 outils · transposable « oui » : 100 %

Outils : PabloDraw, Moebius (fork christiansacks, 256 couleurs / truecolor), REXPaint, Moebius, Durdraw. Familles : ascii-bureau, ascii-terminal.

- **R1061** (REXPaint, 2023-12-26) : L'ANSI exporté comptait sur le retour automatique à 80 colonnes : collé dans un bloc ```ansi de Discord ou affiché dans Kitty, il était cassé ; l'utilisateur demandait un retour à la ligne explicite et des largeurs libres. — « The main issue is that 80 col soft wrapping doesn't work »
- **R0958** (Moebius (fork christiansacks, 256 couleurs / truecolor), 2026-06-17) : Pour qu'une œuvre 80×25 ne soit pas massacrée dans un terminal 132×37, il faut forcer un CRLF à la 79e colonne ; l'artiste repasse par TheDraw sous DOSBox pour le faire. — « I'm using a workaround of reloading my art back into TheDraw via dosbox »
- **R0996** (PabloDraw, 2025-08-18) : Une ligne de plus de 80 caractères se voit ajouter une ligne vide à la suite, et le mode vue n'affiche pas le dernier symbole. — « Program adds empty string after the string that longer than 80 symbols »

### lenteur d'ouverture, d'enregistrement ou de conversion

Thème : stabilite-performance · 6 lignes · 5 outils · transposable « oui » : 83 %

Outils : ASCII Art Paint, Aseprite, Textual Paint, asciinema-player, asciicast2gif. Familles : ascii-web, ascii-terminal, pixel-bureau.

- **R1461** (ASCII Art Paint, 2024-04-06) : ASCII Art Paint devient lent quand la palette de symboles est grande, ce qui gêne un usage pour un jeu roguelike. — « i was going to use this ascii art editor for my roguelike game »
- **R1181** (asciinema-player, 2018-01-13) : Le chargement était lent pour les enregistrements de grande taille ; le script du lecteur grossissait aussi. — « asciicast/load slow for casts with big dimensions »
- **R0198** (Aseprite, 2026-06-01) : Enregistrer sur un lecteur réseau est lent, et l'appli rame après des exports personnalisés. — « Save to network is slow »

### partage et collaboration (temps réel, galerie, communauté)

Thème : collaboration-partage · 6 lignes · 5 outils · transposable « oui » : 0 %

Outils : ASCII Motion, Aseprite, Pixilart, Moebius, REXPaint. Familles : ascii-bureau, ascii-web, pixel-bureau, pixel-web.

- **R1094** (ASCII Motion, 2026-05-06) : Dans les commentaires de la galerie communautaire, rien n'indiquait à qui une réponse s'adressait, et le créateur lui-même ratait des réponses. — « there is no clear indication that a response is directed at a specific user »
- **R0804** (Pixilart, 2023-07-11) : L'outil est vécu comme un réseau social avant d'être un éditeur, avec des problèmes de modération jugés inadaptés aux enfants. — « This app is 20% pixel art editor, 80% social media. »
- **R0928** (Moebius, 2022-07-18) : Le serveur collaboratif ne permet pas de changer de fichier sans redémarrer avec un autre argument --file. — « there is no way to change the file being worked on other than restarting »

### raccourcis volés par le système ou le navigateur

Thème : raccourcis-entrees · 6 lignes · 5 outils · transposable « oui » : 100 %

Outils : asciiflow, Piskel, Lospec Pixel Editor, Petmate9, REXPaint. Familles : pixel-web, ascii-bureau, ascii-web.

- **R1041** (Petmate9, 2026-08-17) : Sur Mac, Cmd+Maj+3 est la capture d'écran du système : le raccourci de Petmate9 est inutilisable et l'utilisateur demande des raccourcis remappables. — « On my Mac, CMD+SHIFT+3 is full-screen screenshot in the OS »
- **R0694** (Piskel, 2013-12-18) : Appuyer sur Suppr/Retour arrière pour effacer une sélection a fait revenir le navigateur à la page précédente et perdre une partie du travail. — « that ended up navigating back to my previous page! I lost a bit of work »
- **R1110** (asciiflow, 2026-06-06) : Taper ' ou / en mode texte ouvre la recherche rapide de Firefox ; déclaré corrigé en février 2026, toujours observé en juin 2026 sous Linux. — « Still seeing this issue. ' and / keys, firefox 151.0.2 »

### calques absents

Thème : calques · 5 lignes · 5 outils · transposable « oui » : 60 %

Outils : JS Paint, Moebius XBIN GJ! Edition, Moebius, MonoSketch, ASCII Motion. Familles : ascii-bureau, ascii-web, pixel-web.

- **R0936** (Moebius XBIN GJ! Edition, 2025-04-09) : Les artistes réclament des calques ; le mainteneur répond que la composition des calques vers l'ANSI aplati dépasse ce qu'il peut écrire et dit non. — « My gut reaction is "no" for layers in Moebius. »
- **R1451** (Moebius, 2020-05-12) : Moebius n'a pas de calques ; assembler les éléments fait perdre beaucoup de temps. — « I myself waste the most time on integrating things. »
- **R1454** (ASCII Motion, 2026-01-30) : Demande de calques dans ASCII Motion, avec des calques par image et la fusion de calques.

### curseur et empreinte du pinceau : précision et visibilité

Thème : interface-ergonomie · 5 lignes · 5 outils · transposable « oui » : 80 %

Outils : LibreSprite, Piskel, Pixquare, Durdraw, ASCII Drawing Board. Familles : pixel-bureau, pixel-web, pixel-tablette, ascii-terminal, ascii-web.

- **R0700** (Piskel, 2025-08-23) : Les nouveaux curseurs en forme d'icône d'outil empêchent de voir précisément où se trouve le point actif, et ils ne changent pas quand on change d'outil au clavier. — « the new cursor icons make it way harder to see where the cursor actually is »
- **R1011** (Durdraw, 2025-07-04) : Quitter le sélecteur de couleur sans valider rend le curseur invisible sur le canevas, alors que les coordonnées continuent de bouger. — « the cursor will not be visible on the canvas »
- **R1152** (ASCII Drawing Board, 2025-10-06) : En écrivant un mot à la souris, l'espacement fixe ne suit pas toujours le curseur, même avec le pinceau par défaut (Firefox Windows). — « the fixed width spacing does not consistently properly match the cursor movement »

### export aux formats de la scène (.ans, ansimation, BBS)

Thème : export · 5 lignes · 5 outils · transposable « oui » : 60 %

Outils : PabloDraw, Petmate, Terminal Text Effects, ASCII Motion, Éditeur textmode web (r/ANSIart, 2026-05). Familles : ascii-bureau, ascii-web, ascii-terminal.

- **R1048** (Petmate, 2023-01-19) : Les fichiers SEQ exportés pour BBS n'indiquent pas en tête le jeu de caractères (majuscules/minuscules), si bien que l'écran s'affiche dans le mauvais jeu. — « Add charset character to beginning of file for SEQ files »
- **R1002** (PabloDraw, 2024-10-11) : Un utilisateur qui affiche ses écrans en console avec des codes pipe (|00 à |15, |B0 à |B7) au lieu d'ANSI ne peut pas exporter dans ce format. — « Could there ever be a way, to save to a »
- **R1207** (Terminal Text Effects, 2024-05-29) : Un ancien artiste ANSI regrette de ne pas avoir eu d'animations exportables pour ses BBS. — « I wish this thing existed like 20 years ago and could make exportable animations »

### formats ouverts : projet lisible, échange (OCA), enregistrement en place

Thème : fichiers-formats-projet · 5 lignes · 5 outils · transposable « oui » : 60 %

Outils : Aseprite, GIMP, Piskel, Lospec Pixel Editor, asciiflow. Familles : pixel-bureau, pixel-web, ascii-web.

- **R0172** (Aseprite, 2014-08-20) : Le format binaire compressé n'est pas lisible par des outils externes ni adapté au contrôle de version ; la refonte en zip/XML est abandonnée. — « too many external tools depend on »
- **R1114** (asciiflow, 2015-06-17) : On voulait enregistrer les diagrammes dans des fichiers locaux versionnés avec le code ; seul le stockage du navigateur a été proposé. — « We'd like to have those diagrams versioned and alongside code in our GIT repos. »
- **R0719** (Piskel, 2017-08-17) : Un PNG importé ne peut pas être réenregistré dans son format d'origine : Ctrl+S produit toujours un .piskel, il faut repasser par l'export.

### longues animations : lenteur, plantage ou plafond d'images

Thème : animation-timeline · 5 lignes · 5 outils · transposable « oui » : 80 %

Outils : Pixel Studio, Marmoset Hexels 3, Piskel, Pixilart, Procreate. Familles : pixel-bureau, pixel-tablette, pixel-web.

- **R0889** (Procreate, 2024-08-21) : Animation Assist plafonne le nombre d'images (une image = un calque, et le nombre de calques baisse avec la taille de la toile). — « for the animation assist, you can only have 60 frames. »
- **R0677** (Marmoset Hexels 3, 2018-07-02) : Bon pour l'image fixe, mais en animation tout rame et plante sans message ; l'utilisateur est passé à Pro Motion. (ancien) — « Если делать анимацию то все лагает и постоянно вылетает без ошибок. »
- **R0696** (Piskel, 2024-06-07) : Piskel plante au-delà d'une centaine d'images alors que l'utilisateur fait couramment des animations de 100 à 200 images. — « my animations normally have more than 100 frames »

### palettes : formats d'import et d'export

Thème : couleur-palette · 5 lignes · 5 outils · transposable « oui » : 20 %

Outils : Pixelmash, Piskel, Lospec Pixel Editor, Pixaki 4, REXPaint. Familles : pixel-web, pixel-bureau, pixel-tablette, ascii-bureau.

- **R1065** (REXPaint, 2023-12-08) : REXPaint n'importait pas les palettes .gpl (GIMP, Krita, Inkscape) ; l'utilisateur voulait échanger ses palettes entre logiciels, et l'auteur jugeait le modèle de palette (192 couleurs) incompatible. — « to make it simpler to transfer palette files between applications »
- **R0766** (Lospec Pixel Editor, 2022-08-16) : L'import de palette par URL ne fonctionne plus et les palettes PNG ne se chargent correctement qu'à l'échelle 1x. — « palette not loaded »
- **R0861** (Pixaki 4, 2023-08-02) : L'aide annonce les formats .gpl, .aco et .pal mais Pixaki n'arrive à ouvrir aucun de ces fichiers. — « Pixaki is unable to open any of them. »

### plusieurs animations par fichier

Thème : animation-timeline · 5 lignes · 5 outils · transposable « oui » : 100 %

Outils : PixiEditor, Cosmigo Pro Motion NG, Krita, Piskel, Pixaki 4. Familles : pixel-bureau, pixel-web, pixel-tablette.

- **R0534** (PixiEditor, 2026-05-05) : Impossible de ranger plusieurs animations dans un fichier (équivalent des tags d'Aseprite) ni de boucler sur une plage de frames. — « Multiple animations in a single file »
- **R0559** (Cosmigo Pro Motion NG, 2024-03-30) : Pas de groupes nommés de frames (marche, course, saut) repliables et sélectionnables en un clic ; « prévu, sans date ». — « We would be able to group say frame 1 - 4 for walking »
- **R0620** (Krita, 2026-03-24) : Pas d'étiquettes ou tags de frames, ni de visibilité de groupes dans la timeline. — « FeatReq: Groups Visibility in the Timeline & Frame Label/Tag Support »

### pelure d'oignon : réglages

Thème : animation-timeline · 14 lignes · 4 outils · transposable « oui » : 93 %

Outils : Aseprite, Piskel, PixiEditor, Krita. Familles : pixel-bureau, pixel-web.

- **R0516** (PixiEditor, 2025-08-29) : L'onion skin ne colore pas différemment frames passées et futures et ne permet pas de régler séparément le nombre avant/après ; pas de verrou de calque. — « it also lacks colored onion skinning, where future frames are one color »
- **R0111** (Aseprite, 2026-03-02) : La pelure d'oignon ne propose ni couleur libre, ni silhouette/contour, ni choix précis du nombre de frames avant/après. — « Setting how many preframes and postframes for onion skin »
- **R1388** (Piskel, 2021-11-23) : Une mise à jour a ajouté des fantômes des images voisines impossibles à désactiver, sans note de version. — « there's not even a changelog for this »

### pinceaux : formes, tailles, motifs et gestion

Thème : outils-dessin · 10 lignes · 4 outils · transposable « oui » : 80 %

Outils : Aseprite, PixiEditor, Moebius Beyond, Icy Draw. Familles : pixel-bureau, ascii-bureau.

- **R0333** (Aseprite, 2026-04-06) : Pas de vrai système de pinceaux : un crayon et un aérographe « façon Paint XP », la brosse personnalisée n'est qu'un carré capturé. — « It is missing some features that would be helpful, like a proper brush system »
- **R0951** (Moebius Beyond, 2025-11-25) : Au-delà d'une taille de 1, la brosse est toujours un carré de N×N caractères ; pas de brosse ronde ni de formes définissables. — « it will be a square of NxN characters »
- **R0524** (PixiEditor, 2024-12-27) : Il n'y a pas de pinceau carré, pourtant élémentaire en pixel art. — « Нет квадратной кисти. »

### développement jugé stagnant face à la concurrence

Thème : maintenance-projet · 8 lignes · 4 outils · transposable « oui » : 25 %

Outils : Aseprite, LibreSprite, Pyxel Edit, GraphicsGale. Familles : pixel-bureau.

- **R0444** (Aseprite, 2025-05-04) : Passé à Pixelorama car le développement d'Aseprite a « un peu stagné » alors que Pixelorama a de l'élan et une communauté. — « the development for the latter got a bit stale over the years »
- **R0588** (GraphicsGale, 2026-07-12) : Il est présenté comme un vieux programme gardé par des fidèles, alors que l'éditeur publie encore des versions (2.11.03 en mai 2026). — « there's some older programs that have it's die hard fans like Graphics Gale »
- **R0490** (LibreSprite, 2026-06-10) : Des utilisateurs passent de LibreSprite à Aseprite parce qu'il manque les fonctions avancées dont ils se serviraient souvent. — « it lacks advanced features that i would see myself using a lot. »

### lecture : boucle, ping-pong et lecture unique

Thème : animation-timeline · 8 lignes · 4 outils · transposable « oui » : 100 %

Outils : Aseprite, LibreSprite, Pixel Composer, Procreate Dreams. Familles : pixel-bureau, pixel-tablette.

- **R0098** (Aseprite, 2026-07-10) : Lancer la lecture dans un tag à répétition finie imbriqué dans un tag infini fait sortir la tête de lecture du parent. — « The playhead will escape the infinite repeat tag. »
- **R0653** (Pixel Composer, 2024-06-23) : La fonction de boucle, censée éviter de répéter les clés, est inutilisable et l'annulation n'annule pas vraiment. — « is just in a unusable state »
- **R0498** (LibreSprite, 2024-05-07) : Choisir le mode de lecture « Play Once » dans la timeline fait planter le programme (macOS). — « Crashes when "Play Once" is selected in the timeline »

### mode pixel net : anticrénelage, opacité ou aimantation parasites

Thème : outils-dessin · 8 lignes · 4 outils · transposable « oui » : 12 %

Outils : Krita, Photopea, Pixelorama, Procreate. Familles : pixel-bureau, pixel-web, pixel-tablette.

- **R0482** (Pixelorama, 2025-10-15) : Après avoir posé une image de référence ou changé de calque, le pinceau semble passer du mode pixel à un trait lissé ; l'utilisateur ne comprend pas pourquoi. — « the type of brush changes from pixel to one similar to that of paint »
- **R0606** (Krita, 2020-09-04) : Le pinceau pixel s'aimante à la grille, les tailles impaires débordent d'un pixel et des pixels orphelins apparaissent en fin de ligne. (ancien) — « The pixel brush now snaps to the grid »
- **R0781** (Photopea, 2021-03-11) : L'anticrénelage ne peut pas être désactivé sur les formes, la plume ou les effets comme le contour, ce qui ruine les diagonales nettes. — « i cant get the diagonal lines to be straight »

### thèmes et mode sombre : absents, défaillants ou peu contrastés

Thème : interface-ergonomie · 8 lignes · 4 outils · transposable « oui » : 62 %

Outils : Aseprite, Ascii Draw (GNOME), Pixel Studio, PabloDraw. Familles : pixel-bureau, ascii-bureau.

- **R0009** (Aseprite, 2023-03-02) : Les icônes de la barre d'outils se fondent dans le thème sombre ; l'équipe a refusé de les éclaircir et renvoie vers un thème personnalisé. — « We took a look and decided to keep the icons as is. »
- **R1020** (Ascii Draw (GNOME), 2025-03-31) : En thème sombre (ou thème GTK à fond noir), le texte du canevas reste noir : on ne voit plus ce que l'on dessine. — « Use Dark Mode 2. Be sad :( »
- **R0999** (PabloDraw, 2024-07-03) : PabloDraw n'a pas de mode sombre et ne suit pas le thème du système. — « It would be nice to have a dark mode »

### version d'essai ou gratuite : limites bloquantes ou découvertes trop tard

Thème : prix-licence · 8 lignes · 4 outils · transposable « oui » : 0 %

Outils : Pixquare, Resprite, Aseprite, Pixaki 4. Familles : pixel-tablette, pixel-bureau.

- **R0807** (Pixquare, 2025-07-17) : L'accueil annonce « pas de pub, pas d'IA, pas d'abonnement », puis l'application bloque après deux créations : les utilisateurs se sentent trompés. — « it said no ads no subscriptions »
- **R0829** (Resprite, 2026-04-29) : La version d'essai limite à trois exports (puis un par jour selon un témoignage récent) : on peut dessiner mais pas récupérer son travail. — « you are limited to 3 exports »
- **R0187** (Aseprite, 2020-05-15) : L'essai gratuit ne permet pas d'enregistrer ; certains découvrent la limite après avoir travaillé. — « Saving on the trial version »

### audio : piste son absente ou défaillante

Thème : animation-timeline · 7 lignes · 4 outils · transposable « oui » : 0 %

Outils : Krita, Aseprite, Procreate, Procreate Dreams. Familles : pixel-bureau, pixel-tablette.

- **R0378** (Aseprite, 2026-05-27) : Souhait d'insérer de l'audio dans les animations (référence sonore / synchronisation). — « i wanna be able to insert audio for animations »
- **R0905** (Procreate Dreams, 2026-08-06) : Le son est décalé d'une demi-seconde par rapport aux images, depuis plus d'un an. — « puts your audio half a second behind your frames »
- **R1393** (Krita, 2026-01-22) : Le son ne se joue qu'une fois puis plus jamais pendant la lecture. — « audio will play once and then never again »

### import ANSI et formats scène : couleurs ou décodage faux

Thème : import · 7 lignes · 4 outils · transposable « oui » : 86 %

Outils : Durdraw, Moebius, PabloDraw, Petmate9. Familles : ascii-bureau, ascii-terminal.

- **R1040** (Petmate9, 2026-08-20) : En 0.9.20, importer un fichier .c contenant plusieurs écrans n'en importe qu'un seul, alors que la 0.8.3 les importait tous. — « Import .c does only one screen »
- **R1160** (Durdraw, 2024-05-26) : Certaines couleurs d'un ANSI 256 couleurs sont décalées, apparemment là où des caractères à double largeur ont été utilisés. — « the mis-indexed colors begin correlate to places where I experimented with double-width characters »
- **R0998** (PabloDraw, 2026-07-26) : Un fichier RIP contenant ░▒▓█▄▌▐▀ fait planter PabloDraw, car le lecteur décode le flux en UTF-8 au lieu de CP437. — « new BinaryReader(stream) defaults to UTF-8 »

### polices bitmap : prise en charge et rendu

Thème : typo-glyphes-caracteres · 7 lignes · 4 outils · transposable « oui » : 100 %

Outils : Aseprite, LibreSprite, PixiEditor, Pixaki 4. Familles : pixel-bureau, pixel-tablette.

- **R0538** (PixiEditor, 2026-08-07) : Une police bitmap est rendue « pixelisée mais complètement de travers » ; l'utilisateur ne trouve aucun éditeur Linux qui respecte les tailles bitmap natives d'une police. — « pixieditor renders the font all pixely, but completely in the wrong way »
- **R0199** (Aseprite, 2017-04-24) : L'outil texte n'accepte que des polices vectorielles, mal rendues en petite taille ; pas de .fon/.fnt/.bdf ni d'éditeur de police bitmap. — « vector fonts tend to render uglily and need fixing at small sizes. »
- **R0866** (Pixaki 4, 2021-04-22) : Demande de pouvoir écrire du texte en police bitmap, d'exporter en PAL8 et en WebP. — « ビットマップフォントでの文字入れをさせて下さい。 »

### transformation d'une sélection : options et comportement

Thème : selection-transformation · 7 lignes · 4 outils · transposable « oui » : 100 %

Outils : Aseprite, Piskel, Moebius Beyond, Ascii Draw (GNOME). Familles : pixel-bureau, ascii-bureau, pixel-web.

- **R0953** (Moebius Beyond, 2026-02-28) : On peut faire déborder une sélection à droite et en bas pour la rogner au collage, mais le haut et la gauche du canevas sont des bords durs. — « the top and left of the canvas are currently hard boundaries »
- **R1022** (Ascii Draw (GNOME), 2023-11-13) : Pour repositionner une partie du dessin, l'utilisateur doit copier le texte dans un autre éditeur, le modifier, puis le recopier. — « that currently requires copying the text to another editor »
- **R0071** (Aseprite, 2025-04-08) : Avec le rectangle de sélection, Échap pendant un glisser-déposer désélectionnait au lieu d'annuler le déplacement. — « Pressing Escape in the marquee tool deselects instead of canceling drag and drop »

### blocages : outil coincé, commandes concurrentes, saisie non validée

Thème : stabilite-performance · 6 lignes · 4 outils · transposable « oui » : 83 %

Outils : Aseprite, Marmoset Hexels 3, Piskel, Resprite. Familles : pixel-bureau, pixel-web, pixel-tablette.

- **R0841** (Resprite, 2025-09-04) : Avec le temps, le pot de peinture ou le déplacement cessent de marcher, des outils deviennent invisibles (y compris annuler/rétablir) et il faut réinstaller. — « after a while you have to reinstall it due to these bugs »
- **R0279** (Aseprite, 2025-10-15) : Une fois sur deux l'utilisateur reste coincé dans l'outil Déplacer, ce qui rend l'application inutilisable, même après redémarrage. — « there is a %50 chance to get stuck in move tool »
- **R0675** (Marmoset Hexels 3, 2020-08-30) : La protection empêche d'ouvrir deux instances, un seul document est ouvrable et le dernier dossier n'est pas mémorisé. — « DRM is more important than letting our users run two instances »

### export vidéo (MP4, WebM) absent

Thème : export · 6 lignes · 4 outils · transposable « oui » : 100 %

Outils : Aseprite, Piskel, agg, gif-for-cli. Familles : pixel-bureau, ascii-terminal, pixel-web.

- **R0729** (Piskel, 2025-11-19) : Pas d'export MP4 : les logiciels de montage bouclent le GIF, gênant pour des plans qui ne doivent pas boucler. — « editing softwares will recognize that the file is a GIF and try to loop it »
- **R1187** (gif-for-cli, 2018-06-14) : L'outil joue l'animation ASCII dans le terminal mais ne sait pas la ressortir en GIF ou MP4. — « Option to output to GIF/MP4? »
- **R1173** (agg, 2025-01-22) : Demande d'export MP4/WebM en plus du GIF ; refusée, l'utilisateur doit passer par ffmpeg. — « This is a non-goal. »

### formats d'autres éditeurs non importés ou mal importés

Thème : import · 6 lignes · 4 outils · transposable « oui » : 33 %

Outils : Aseprite, LibreSprite, Resprite, Procreate Dreams. Familles : pixel-bureau, pixel-tablette.

- **R0399** (Aseprite, 2024-01-07) : Après avoir importé ses sprites de Clip Studio, l'utilisateur n'a eu que des problèmes ; achat via clé Steam non remboursable. — « uploaded my clip sprites. and have had nothing but problems »
- **R0832** (Resprite, 2024-11-03) : Resprite n'importe pas les fichiers Aseprite (et a du mal avec GIF et PNG), ce qui casse le flux de travail avec le PC. — « It will not import aseprite files at all. »
- **R0908** (Procreate Dreams, 2025-01-27) : En important une animation Procreate, la première et la dernière image deviennent l'image de fond. — « the first and last frames will be the „background“ frame »

### historique d'annulation : persistance, liste et jalons

Thème : perte-de-donnees · 6 lignes · 4 outils · transposable « oui » : 100 %

Outils : Aseprite, Cosmigo Pro Motion NG, Moebius Beyond, YuzuDraw. Familles : pixel-bureau, ascii-bureau.

- **R1073** (YuzuDraw, 2026-03-13) : Quand on demande à un agent IA de modifier un fichier sur lequel on a travaillé, la mise à jour par la ligne de commande vide l'historique : impossible d'annuler les changements de l'agent. — « update a file that you made changes to, the history is cleared »
- **R0294** (Aseprite, 2025-12-12) : L'historique annuler/refaire est effacé à la fermeture : impossible de rejouer ou revenir sur une étape d'une session précédente. — « Aseprite deletes all undo-redo data when the program is closed »
- **R0948** (Moebius Beyond, 2025-11-13) : L'outil de recadrage crée en interne un nouveau document : l'historique annuler/rétablir et les couleurs choisies sont perdus. — « Using the crop tool causes you to lose undo/redo history »

### importer une planche ou plusieurs images (découpe)

Thème : import · 6 lignes · 4 outils · transposable « oui » : 83 %

Outils : Aseprite, PixiEditor, Piskel, Pixaki 4. Familles : pixel-bureau, pixel-web, pixel-tablette.

- **R0521** (PixiEditor, 2025-09-07) : Aucun outil ne découpe automatiquement une planche de sprites en grille : il faut sélectionner chaque frame à la main. — « Neden spirite sheep leri grid lemek için ototmatik bir araç yok ? »
- **R0169** (Aseprite, 2021-04-26) : Ouvrir plusieurs images ou fichiers dans une même timeline (calques ou frames au choix) est incohérent. — « Import Multiple Files Into One Document »
- **R0754** (Piskel, 2020-09-02) : Impossible d'importer plusieurs fichiers comme images d'animation d'un coup, ou de découper une planche en images.

### planche de sprites : disposition, doublons, sources

Thème : export · 6 lignes · 4 outils · transposable « oui » : 33 %

Outils : Aseprite, Pixelorama, Pixel FX Designer, Piskel. Familles : pixel-bureau, pixel-web.

- **R0678** (Pixel FX Designer, 2025-12-27) : Pas d'option pour exporter la planche de sprites sur une seule ligne, et la taille exportée est fausse. — « the option to export things into a single row in the sprite sheet »
- **R1328** (Piskel, 2015-08-10) : L'export PNG ne savait mettre toutes les images que côte à côte, sans nombre d'images par ligne. — « you can only export as PNG with all frames side by side »
- **R0470** (Pixelorama, 2026-04-22) : L'export de planche avec « un tag par ligne » est faux quand le projet utilise des masques d'écrêtage. — « Export with "tag by row" isn't correct when using clipping masks »

### publicités et sollicitations intrusives

Thème : prix-licence · 6 lignes · 4 outils · transposable « oui » : 17 %

Outils : Pixel Studio, Pixilart, Resprite, dotpict. Familles : pixel-tablette, pixel-bureau.

- **R0879** (Pixel Studio, 2024-06-09) : Publicités pendant le dessin (dont une pub à l'allure de logiciel malveillant) et des dizaines de notifications promotionnelles. — « Sent me 50 notifications about their 50% off deal. »
- **R0793** (Pixilart, 2025-08-12) : Une publicité s'affiche à chaque ouverture de toile, grandit jusqu'à couvrir la moitié de l'écran et décale les boutons. — « the ad space got bigger and bigger till they were half the screen »
- **R0846** (Resprite, 2026-05-26) : L'application réclame trop souvent une note et un avis. — « I am tired of being asked for a rating and review »

### raccourcis et boutons de souris non modifiables

Thème : raccourcis-entrees · 6 lignes · 4 outils · transposable « oui » : 83 %

Outils : Aseprite, Piskel, Pixaki 4, Icy Draw. Familles : pixel-bureau, pixel-web, pixel-tablette, ascii-bureau.

- **R0980** (Icy Draw, 2024-05-31) : Sous Windows, Ctrl+plus et Ctrl+moins zooment le canevas mais changent aussi la taille de toute l'interface, et ce second raccourci n'est pas modifiable. — « no option to change the hotkeys for changing the size of the program's interface »
- **R0031** (Aseprite, 2018-07-12) : La molette ne peut pas être assignée au passage frame précédente/suivante comme dans GraphicsGale ; un animateur dit ne pas pouvoir animer sans. — « I can't bring myself to animate in it. »
- **R0708** (Piskel, 2017-09-15) : Plusieurs raccourcis (rétablir, supprimer la sélection, valider la sélection, index de palette) ne sont pas personnalisables, et les boutons latéraux de souris ne peuvent pas être assignés.

### sélecteur de couleur : modes, unités et bugs

Thème : couleur-palette · 6 lignes · 4 outils · transposable « oui » : 33 %

Outils : Aseprite, Moebius Beyond, Durdraw, Petmate. Familles : pixel-bureau, ascii-bureau, ascii-terminal.

- **R1049** (Petmate, 2018-07-30) : Il faut déplacer la souris très loin pour choisir une couleur ; les utilisateurs demandent des raccourcis et une pipette de couleur sous le curseur. — « You have to move the mouse so far away to pick a color »
- **R0955** (Moebius Beyond, 2025-08-26) : Après une mise à jour d'Electron, double-cliquer une case de la palette n'ouvre plus le sélecteur de couleur de Windows mais celui de Chrome, puis plus rien. — « Double-clicking a swatch no longer opens the color picker »
- **R1012** (Durdraw, 2024-05-11) : Le sélecteur 16 couleurs (Alt+C) ne marche que si le canevas est plus petit que le terminal et que la palette est visible en bas à droite. — « does not function below a certain terminal size »

### timeline : défilement et navigation (molette, pavé tactile, clavier)

Thème : animation-timeline · 6 lignes · 4 outils · transposable « oui » : 100 %

Outils : Pixelorama, Krita, Aseprite, Resprite. Familles : pixel-bureau, pixel-tablette.

- **R0466** (Pixelorama, 2025-12-03) : Depuis la 1.1.7 la molette fait défiler la barre de frames de façon « absurdement lente », pénible sur les fichiers à nombreuses frames. — « it is terrible for files with a lot of frame »
- **R0627** (Krita, 2026-04-03) : Avec les raccourcis frame suivante/précédente, la barre de la timeline suit en retard ou de façon erratique. — « The animation timeline bar is delayed or works erratically »
- **R0109** (Aseprite, 2015-10-13) : Une timeline de plus de 100 frames ne défile pas à la souris ou au trackpad, seulement aux flèches. — « can not be scrolled with mouse or trackpad! »

### animation : plusieurs calques par image impossibles

Thème : animation-timeline · 5 lignes · 4 outils · transposable « oui » : 80 %

Outils : Adobe Photoshop, GrafX2, GIMP, Procreate. Familles : pixel-bureau, pixel-tablette.

- **R0635** (GIMP, 2021-10-19) : Comme les frames sont des calques, on ne peut pas utiliser des groupes de calques pour composer une frame à l'export. — « Consider using layer groups to select frames when exporting animations »
- **R0890** (Procreate, 2024-03-06) : Dans Animation Assist chaque calque est une image ; on ne peut pas avoir plusieurs calques par image. — « why does each layer have to be a single frame? »
- **R0642** (Adobe Photoshop, 2017-03-08) : En animation image par image, créer une frame ne crée ni calque ni groupe ; il faut basculer la visibilité des calques pour composer chaque frame.

### boîtes de dialogue : fermeture, Échap, Tab

Thème : raccourcis-entrees · 5 lignes · 4 outils · transposable « oui » : 100 %

Outils : ASCII Motion, PixiEditor, Durdraw, Monodraw. Familles : ascii-web, pixel-bureau, ascii-terminal, ascii-bureau.

- **R1010** (Durdraw, 2025-03-03) : Dans le sélecteur de couleur ouvert par Chercher/Remplacer, Échap applique le remplacement au lieu d'annuler. — « esc executes color find/replace »
- **R1476** (Monodraw, 2026-02-13) : Impossible de fermer les fenêtres d'édition de texte avec Échap. — « please please please implement discarding text edit popups using ESC »
- **R0533** (PixiEditor, 2025-08-07) : À la fermeture sans sauvegarde, la boîte de dialogue proposant d'enregistrer ne peut pas être fermée.

### calques à cadences ou longueurs différentes

Thème : animation-timeline · 5 lignes · 4 outils · transposable « oui » : 80 %

Outils : Aseprite, Cosmigo Pro Motion NG, Pyxel Edit, Adobe Photoshop. Familles : pixel-bureau.

- **R0558** (Cosmigo Pro Motion NG, 2018-07-27) : Tous les calques partagent la même suite de frames : impossible de décaler ou de minuter un calque indépendamment ; le développeur promet une timeline étendue depuis 2018 et dit en 2026 qu'elle reste à refaire. — « the layers are all linked together for animation »
- **R0579** (Pyxel Edit, 2025-03-11) : Deux animations de longueurs différentes sur des calques du même canevas ne peuvent pas boucler indépendamment ; il faut calculer le plus petit multiple commun ou exporter séparément. — « You can't solve this in pyxel edit. »
- **R0647** (Adobe Photoshop, 2026-09-17) : Une équipe anime dans Photoshop une queue qui a plus de frames que le corps et ne voit pas les points de pivot sans exporter : allers-retours sans fin. — « I can't see if the pivots are actually working »

### contraintes rétro : mode indexé, profondeur, sous-palettes

Thème : couleur-palette · 5 lignes · 4 outils · transposable « oui » : 20 %

Outils : Aseprite, PixiEditor, Krita, Moebius. Familles : pixel-bureau, ascii-bureau.

- **R0932** (Moebius, 2020-05-04) : Avec les polices C64, Moebius laissait choisir 16 fonds alors que le PETSCII n'autorise qu'un fond pour tout l'écran : l'œuvre était irréalisable sur la vraie machine. — « PETSCII only allows for one background color to be chosen per image »
- **R0360** (Aseprite, 2025-04-27) : On ne peut pas fixer la profondeur de couleur du projet (15 bits SNES, GBC...) contrairement à GraphicsGale ou Pro Motion NG. — « you can't edit the Colour Bit Depth of Projects(RGBA Channels) in Aseprite »
- **R0607** (Krita, 2026-07-11) : Sans mode indexé, il faut exporter puis ouvrir un autre programme (mtpaint) pour repérer les couleurs parasites. — « I currently need to use another program to do it. »

### couleurs modifiées sans action (arrondis, import, repli)

Thème : couleur-palette · 5 lignes · 4 outils · transposable « oui » : 100 %

Outils : Piskel, Moebius (fork christiansacks, 256 couleurs / truecolor), ASCII Motion, Icy Draw. Familles : pixel-web, ascii-bureau, ascii-web.

- **R0702** (Piskel, 2024-01-14) : Des pixels changent légèrement de couleur au fil du travail (doublons de teintes presque identiques), car le canvas du navigateur sert de source de vérité pour la composition. — « Pixels will seemingly randomly shift to a _slightly_ different colour »
- **R0957** (Moebius (fork christiansacks, 256 couleurs / truecolor), 2026-04-23) : Avec les couleurs étendues actives, l'ombrage, le remplacement, le clignotement puis la pipette (Alt+U) retombaient en silence sur la palette 16 couleurs. — « Use Attribute Under Cursor not picking up colors. »
- **R1087** (ASCII Motion, 2026-02-22) : Une couleur saisie en hexadécimal (#4B4646) est silencieusement modifiée (#4A4545) à cause d'un arrondi RGB vers HSV dans le sélecteur. — « When setting the color to `#4B4646`, the value is automatically changed to `#4A4545`. »

### durées : perdues, décalées ou ignorées

Thème : animation-timeline · 5 lignes · 4 outils · transposable « oui » : 100 %

Outils : Aseprite, Pixel FX Designer, agg, asciinema. Familles : pixel-bureau, ascii-terminal.

- **R1178** (asciinema, 2025-10-27) : Crainte qu'arrondir chaque délai à la milliseconde fasse dériver la durée totale ; fausse alerte (deltas calculés en nanosecondes). — « this is a very easy mistake to make when implementing the v3 format »
- **R1175** (agg, 2022-08-18) : La durée du GIF ne correspondait pas à celle de l'enregistrement car la limite des temps morts était ignorée. — « gif timecode length to asciicast time length seem different »
- **R1240** (Aseprite, 2013-02-26) : Supprimer une image déplaçait les cels mais laissait les durées en place, décalant tout le rythme. — « the duration of frames aren't (they aren't touched) »

### format propriétaire, fichiers enfermés

Thème : fichiers-formats-projet · 5 lignes · 4 outils · transposable « oui » : 100 %

Outils : Monodraw, Aseprite, PixelOver, Pixel Studio. Familles : pixel-bureau, ascii-bureau, pixel-tablette.

- **R1078** (Monodraw, 2019-07-27) : Un utilisateur ravi regrette seulement que Monodraw enregistre dans un format propriétaire pour certaines fonctions et voudrait enregistrer en .txt par défaut en gardant les objets. — « it uses a proprietary data format (for certain features) »
- **R0877** (Pixel Studio, 2026-06-18) : Sans prise en charge du format Aseprite, l'utilisateur se sent enfermé avec tous ses dessins. — « Its frustrating to be locked in with all my drawing. »
- **R0400** (Aseprite, 2024-01-17) : Les fichiers sont enregistrés dans un format propre et exclusif, perçu comme un enfermement. — « it saves files in its own exclusive format »

### jeu de caractères de sortie : ASCII pur, étendu, UTF-8

Thème : export · 5 lignes · 4 outils · transposable « oui » : 60 %

Outils : asciiflow, ASCII Drawing Board, MonoSketch, Monodraw. Familles : ascii-web, ascii-bureau.

- **R1128** (asciiflow, 2025-08-27) : L'export « Extended » produit des traits Unicode (U+2500) en UTF-8, pas de l'ASCII : inutilisable pour qui travaille en Latin-1 ou CP1252. — « got 0xE29480 which is definitely not ASCII »
- **R1151** (ASCII Drawing Board, 2025-10-05) : Le pinceau par défaut utilise des caractères décoratifs ; on préférerait l'ASCII imprimable (32-126), qui marche partout et correspond au nom. — « start with just printable ASCII characters in the brush (32--126) »
- **R1565** (Monodraw, 2025-08-27) : L'export « ASCII étendu » produit en fait des caractères de cadre UTF-8 : nom trompeur.

### jeux vidéo : format et intégration aux moteurs

Thème : fichiers-formats-projet · 5 lignes · 4 outils · transposable « oui » : 80 %

Outils : REXPaint, Aseprite, Aseprite (importeur Unity), GraphicsGale. Familles : pixel-bureau, ascii-bureau, transversal.

- **R0402** (Aseprite (importeur Unity), 2024-07-11) : L'importeur Unity marche bien jusqu'à l'ajout de frames dans une animation : tous les points pivots sont décalés, il faut tout réajuster ou réimporter. — « until you decide to add more frames on an animation »
- **R0401** (Aseprite, 2024-03-15) : Depuis 1.3.5, un léger changement dans l'enregistrement des .aseprite (indexé, palette < 256 sans alpha) a cassé l'import Unity. — « since Aseprite 1.3.5 there was a slight change on how .aseprite files are saved. »
- **R1447** (REXPaint, 2025-08-29) : Le format .xp n'est pas souple : les métadonnées de jeu s'y ajoutent par des bricolages. — « rex format is not very flexible »

### outils de dessin en mode texte : demi-blocs, ombrage, glyphes

Thème : outils-dessin · 5 lignes · 4 outils · transposable « oui » : 100 %

Outils : Icy Draw, Moebius, Textual Paint, glypheditor. Familles : ascii-bureau, ascii-terminal, ascii-web.

- **R0969** (Icy Draw, 2025-01-29) : En mode demi-blocs, recolorer une ligne tracée la déforme, le remplissage laisse des zones vides ou des demi-blocs noirs, et les traits horizontaux s'entrelacent ; tout fonctionne en blocs pleins. — « the fill tool for half-blocks leaves some areas unfilled »
- **R1033** (Textual Paint, 2023-08-02) : Le canevas utilise des demi-blocs, mais le crayon remplit une cellule entière ; l'auteur explique qu'il faudrait une position de souris au demi-caractère. — « Why is the pencil a full cursor position then? »
- **R0914** (Moebius, 2023-07-21) : L'outil d'ombrage en 4 niveaux (░▒▓█) ne marche que sur blocs pleins ; l'artiste ne peut pas ombrer à la résolution des demi-blocs. — « the shading functionality seems only to be available for full blocls »

### pas d'usage hors ligne ni d'application installable

Thème : plateforme-installation · 5 lignes · 4 outils · transposable « oui » : 80 %

Outils : Piskel, JS Paint, Pixaki 4, asciiflow. Familles : pixel-web, pixel-tablette, ascii-web.

- **R0717** (Piskel, 2025-06-06) : La version de bureau hors ligne ne démarre plus (Windows 11, macOS Sonoma, Linux sans libgconf), son lien macOS renvoie 404, elle n'est pas signée et le site propose une version en retard. — « when i run the app it just **doesent open** »
- **R1108** (asciiflow, 2026-02-14) : L'application de bureau Electron n'est plus maintenue ; des utilisateurs veulent une version installable et hors ligne. — « The existing Electron app (`electron/`) is unmaintained and out of date »
- **R0868** (Pixaki 4, 2021-04-14) : L'application ne fonctionne pas sans connexion réseau solide. — « App cannot function without a solid net connection. »

### synchronisation entre appareils absente ou défaillante

Thème : collaboration-partage · 5 lignes · 4 outils · transposable « oui » : 0 %

Outils : Pixel Studio, Aseprite, Pixquare, Pixaki 4. Familles : pixel-bureau, pixel-tablette.

- **R0860** (Pixaki 4, 2022-02-13) : Les réglages proposent OneDrive comme stockage, mais à la réouverture le stockage est déclaré non supporté et les heures de travail sont perdues. — « it locks you out saying the storage is unsupported »
- **R0551** (Pixel Studio, 2024-09-01) : La synchronisation entre appareils finit par causer des problèmes ; l'utilisateur conseille LibreSprite sur PC et Syncthing. — « syncing is a mess, give it time and it'll cause you problems. »
- **R0230** (Aseprite, 2016-02-05) : Pas de synchronisation Steam Cloud des fichiers ou réglages entre machines. — « Steam - Cloud Sync »

### versions : notes, numéros, avis de mise à jour

Thème : maintenance-projet · 5 lignes · 4 outils · transposable « oui » : 60 %

Outils : Aseprite, Pixel Composer, Piskel, PabloDraw. Familles : pixel-bureau, pixel-web, ascii-bureau.

- **R0750** (Piskel, 2026-04-06) : Les ressources sont mises en cache un an comme immuables sans empreinte dans leur nom : les navigateurs ne verront pas une nouvelle version. — « It it cached for 1y / immutable »
- **R1000** (PabloDraw, 2025-03-24) : La dernière version publiée porte le numéro 3.1.14-beta alors que la précédente était 3.3.13-beta ; les bêtas macOS n'avaient même plus de numéro de version. — « Is there a Reason why the recent version is `3.1.14-beta` »
- **R0229** (Aseprite, 2024-09-17) : Le message « nouvelle version disponible » s'affiche même sans version plus récente, et le bouton ne mène pas à la mise à jour. — « Show "New Aseprite vX available" only when there's a *newer* release »

### édition sur plusieurs images à la fois

Thème : animation-timeline · 5 lignes · 4 outils · transposable « oui » : 100 %

Outils : Aseprite, Pixelorama, Cosmigo Pro Motion NG, Piskel. Familles : pixel-bureau, pixel-web.

- **R0561** (Cosmigo Pro Motion NG, 2023-05-07) : Sur des animations de 60 à 200 frames, dupliquer un segment avec décalage, peindre sur plusieurs frames ou déplacer une sélection sur plusieurs frames est fastidieux. — « Im losing a lot of time to very repetitive actions »
- **R0480** (Pixelorama, 2026-05-01) : Quand on remplit plusieurs frames d'un coup au pot de peinture, l'onion skin n'affiche pas les frames visées, on remplit à l'aveugle. — « onion skin preview should preview the selected frames »
- **R0063** (Aseprite, 2019-02-04) : On ne peut pas dessiner, sélectionner ou effacer sur plusieurs cels à la fois ; modifier 10 calques sur 4 frames coûte 40 retouches. — « I do not want to spend 10 minutes editing 10 layers by 4 frames »

### état des boutons et icônes peu lisible

Thème : interface-ergonomie · 5 lignes · 4 outils · transposable « oui » : 60 %

Outils : Aseprite, Pixelorama, Piskel, asciiflow. Familles : pixel-bureau, pixel-web, ascii-web.

- **R0007** (Aseprite, 2020-08-15) : Dans la timeline, distinguer un calque verrouillé d'un calque déverrouillé demande de scruter l'icône du cadenas, contrairement à l'œil de visibilité. — « spotting locked / unlocked layers is always an extra effort »
- **R0740** (Piskel, 2025-05-26) : L'icône « fusionner le calque » ressemble à une icône de téléchargement ; deux utilisateurs ne l'ont pas reconnue. — « The merge layer button looks too much like a download graphic. »
- **R0479** (Pixelorama, 2025-12-23) : Rien n'indique qu'une image de référence est sélectionnée, d'où des modifications involontaires. — « There is no idication that reference image is selected. »

### export texte avec couleurs (séquences d'échappement)

Thème : export · 4 lignes · 4 outils · transposable « oui » : 100 %

Outils : Textual Paint, Vidéo vers ASCII (démo web, HN), Monodraw, Playscii. Familles : ascii-bureau, ascii-terminal, ascii-web.

- **R1034** (Textual Paint, 2023-09-19) : L'utilisateur voulait copier son dessin en Markdown avec ses couleurs ; Markdown ne gère pas la couleur hors HTML et la plupart des sites interdisent le CSS. — « I am very disappointed that markdown doesn't support color »
- **R1200** (Vidéo vers ASCII (démo web, HN), 2024-08-29) : Le convertisseur vidéo n'exporte qu'en image ; on veut le texte avec codes d'échappement couleur de chaque frame. — « is there anyway to export to text with escape codes? »
- **R1487** (Monodraw, 2025-08-27) : Demande d'un export texte qui garde les couleurs sous forme de séquences d'échappement. — « export to text with escape sequences for the colors »

### export vers moteurs, frameworks et code

Thème : export · 4 lignes · 4 outils · transposable « oui » : 25 %

Outils : Aseprite, Piskel, Monodraw, ASCII Motion. Familles : pixel-bureau, pixel-web, ascii-bureau, ascii-web.

- **R0728** (Piskel, 2026-06-23) : L'export en tableau C donne les couleurs en ordre AABBGGRR au lieu de RRGGBBAA et ne propose ni 16 bits ni choix d'ordre des octets. — « the HEX colors come out as 0xAABBGGRR »
- **R1528** (Monodraw, 2025-08-27) : Demande d'un mode « bitmap de caractères 8 bits » pour faire des niveaux de jeux rétro. — « Would you consider adding an '8-bit character bitmap' mode »
- **R0393** (Aseprite, 2026) : Les formats Godot SpriteFrames, Tiled .tsj et Sparrow XML ne sont pas proposés à l'export de planche.

### formes figées après tracé (pas d'objets modifiables)

Thème : outils-dessin · 4 lignes · 4 outils · transposable « oui » : 25 %

Outils : Aseprite, Ascii Draw (GNOME), Emacs artist-mode, asciiflow. Familles : pixel-bureau, ascii-bureau, ascii-terminal, ascii-web.

- **R1077** (Emacs artist-mode, 2025-03-15) : Un utilisateur refuse de modifier un diagramme texte avec un éditeur de texte (artist-mode d'Emacs) : il veut des primitives éditables, un format ouvert, un rendu texte de premier rang et une ligne de commande, et ne trouve aucun outil qui réunisse tout. — « I don't want to edit a text based diagram with a text editor »
- **R1023** (Ascii Draw (GNOME), 2024-05-21) : Une forme posée ne peut plus être modifiée : il n'existe pas d'objets, seulement des caractères ajoutés une fois pour toutes au canevas. — « not possible to change a shape/object after it has been created »
- **R0343** (Aseprite, date inconnue) : Les lignes et formes deviennent des pixels figés une fois tracées, le jeu de formes est minimal et les effets modifient définitivement l'image.

### gomme absente, introuvable ou décalée

Thème : outils-dessin · 4 lignes · 4 outils · transposable « oui » : 100 %

Outils : asciiflow, Durdraw, AsciiSketch, Éditeur textmode web de kaddar. Familles : ascii-web, ascii-terminal.

- **R1100** (asciiflow, 2026-07-19) : Sans gomme au pinceau, sélection + Suppr n'efface que des rectangles et emporte le contenu voisin quand on veut effacer une diagonale. — « Select+delete can only clear a rectangle »
- **R1163** (Durdraw, 2025-08-25) : La gomme efface la cellule à gauche du curseur, rendant la bordure droite impossible à effacer. — « erases the character one cell to the left, rendering border cells on the right unerasable »
- **R1539** (AsciiSketch, 2026-01-13) : Un utilisateur ne trouve pas comment effacer ce qu'il a tracé au crayon. — « How does one erase the drawings made with the pencil tool? »

### import ANSI sans SAUCE : largeur forcée ou fichier vide

Thème : import · 4 lignes · 4 outils · transposable « oui » : 100 %

Outils : Moebius XBIN GJ! Edition, Moebius Beyond, Moebius (fork christiansacks, 256 couleurs / truecolor), Icy Draw. Familles : ascii-bureau.

- **R0984** (Icy Draw, 2024-10-16) : Des ANSI larges faites pour Mystic BBS sans SAUCE s'ouvrent en 80 colonnes ; l'utilisateur voudrait choisir la taille du canevas et recharger le fichier pour le rendre éditable. — « Would it be possible choose an canvas size and reload the file »
- **R0959** (Moebius (fork christiansacks, 256 couleurs / truecolor), 2026-07-02) : Une fois l'ANS enregistré en 79 ou 132 colonnes, impossible de le rouvrir correctement pour le retoucher : il faudrait pouvoir indiquer la taille du canevas à l'ouverture. — « it's impossible to correctly re-load the ANS to make further adjustments »
- **R0946** (Moebius Beyond, 2026-09-17) : Un fichier enregistré sans SAUCE, ou un FILE_ID.DIZ, s'ouvre sur un canevas vide ; l'utilisatrice travaille justement surtout sans SAUCE. — « If I save a file without SAUCE and then open it, nothing shows. »

### jeux de caractères : rétro (PETSCII, CP437) et mélange sur un canevas

Thème : typo-glyphes-caracteres · 4 lignes · 4 outils · transposable « oui » : 75 %

Outils : PabloDraw, Textual Paint, ASCII Motion, Éditeurs ANSI (général). Familles : ascii-bureau, ascii-terminal, ascii-web, transversal.

- **R1513** (Éditeurs ANSI (général), 2026-05-10) : On cherche un éditeur ANSI/ASCII qui mélange plusieurs jeux de tuiles (polices) sur le même canevas. — « editor that lets you use different tilesets at the same time »
- **R1003** (PabloDraw, 2025-06-14) : L'utilisateur veut un mode doorway pour pouvoir utiliser tous les caractères 0 à 255, y compris ceux de contrôle. — « so that all characters 0 to 255 can be used »
- **R1037** (Textual Paint, 2025-07-18) : Des amateurs de Commodore demandent la prise en charge du PETSCII dans l'éditeur. — « a lot of commodore lovers would immediately adopt textual-paint »

### latence du trait ou du curseur

Thème : stabilite-performance · 4 lignes · 4 outils · transposable « oui » : 75 %

Outils : Aseprite, LibreSprite, Pixel Studio, Pixquare. Familles : pixel-bureau, pixel-tablette.

- **R0270** (Aseprite, 2024-12-19) : Depuis 1.3.8, un correctif tablette fait recalculer le curseur à chaque événement : avec une souris 4000-8000 Hz le curseur devient deux fois plus lent. — « Currently Aseprite can't handle mice with high polling rates (8000Hz or 4000Hz). »
- **R0818** (Pixquare, 2026-05-14) : Sur iPad ancien, les traits commencent par une ligne droite et la pression n'est pas détectée ; le développeur reconnaît un manque d'optimisation. — « This is mainly due to Pixquare not being optimized enough. »
- **R0497** (LibreSprite, 2021-11-20) : Le curseur paraît lourd et en retard sur la souris ; nouvelle toile qui rame au point d'empêcher de dessiner (#395). — « Cursor feeling heavy / delayed when I am moving it »

### pipette : limites (calque, glyphe, aperçu)

Thème : outils-dessin · 4 lignes · 4 outils · transposable « oui » : 100 %

Outils : Aseprite, PixiEditor, Moebius XBIN GJ! Edition, REXPaint. Familles : pixel-bureau, ascii-bureau.

- **R1068** (REXPaint, 2022-12-09) : Sur des sprites à plusieurs calques, la pipette prend la cellule du calque courant : difficile de reprendre la couleur visible ; la fonction (Ctrl+clic droit) existait mais n'était que dans la liste des commandes. — « fg/bk colors are not so easy to pick without seeing it »
- **R0935** (Moebius XBIN GJ! Edition, 2025-03-22) : Les artistes réutilisent sans cesse un caractère déjà posé mais doivent chaque fois aller le rechercher dans la liste des caractères, faute de pipette de glyphe sur le canevas. — « every time have to pick it up from char list »
- **R0059** (Aseprite, 2025-04-21) : La pipette ne peut pas viser le calque du dessus seulement, ni les couleurs de l'aperçu, ni derrière l'éditeur. — « Allow the eyedropper to select colors behind the editor »

### projet : code vieillissant, versions non publiées, dépôts multiples

Thème : maintenance-projet · 4 lignes · 4 outils · transposable « oui » : 0 %

Outils : GrafX2, Piskel, Moebius, Playscii. Familles : ascii-bureau, pixel-bureau, pixel-web.

- **R0929** (Moebius, 2024-03-09) : Les correctifs existent dans le code mais aucune version n'a été publiée depuis 2021 ; un utilisateur qui ne sait pas compiler reste bloqué sur l'ancienne. — « The latest release wasin 2021 »
- **R0749** (Piskel, 2026-04-04) : Les mainteneurs eux-mêmes jugent le code dépassé et lancent une modernisation (passage à Vite, etc.). — « It worked well 15 years ago, but it is now outdated and needs attention. »
- **R1216** (Playscii, 2021-09-21) : Deux dépôts de code concurrents (Heptapod et GitHub) sèment le doute sur la version officielle. — « still confused about the fact that there seem to be at least two repositories »

### outil texte insuffisant (retours à la ligne, crénage, saisie en place)

Thème : typo-glyphes-caracteres · 14 lignes · 3 outils · transposable « oui » : 100 %

Outils : Aseprite, Piskel, Ascii Draw (GNOME). Familles : pixel-bureau, pixel-web, ascii-bureau.

- **R0201** (Aseprite, 2025-12-09) : Le nouvel outil texte oblige à tracer une boîte à chaque saisie, puis désélectionner/resélectionner pour déplacer ou mettre à l'échelle. — « You have to drag a box every single time you wanna type something »
- **R0746** (Piskel, 2026-03-31) : Pas d'outil texte : demande d'un curseur de saisie sur la toile avec choix de police et de taille. — « I have a feature suggestion to add a text tool. »
- **R1029** (Ascii Draw (GNOME), 2024-09-17) : L'outil texte n'écrit qu'à l'horizontale ; l'utilisateur voudrait du texte vertical. — « It would be cool if one could write vertical text using the Text tool. »

### diagrammes : boîtes, connecteurs et objets

Thème : outils-dessin · 11 lignes · 3 outils · transposable « oui » : 27 %

Outils : asciiflow, MonoSketch, AsciiSketch. Familles : ascii-web.

- **R1109** (asciiflow, 2026-02-20) : Les boîtes et lignes imposent « | » et « - » ; on veut choisir un autre caractère (« # ») ou des traits Unicode de styles différents reliés entre eux. — « It would be great if we could use a different character, e.g. "#" »
- **R1140** (MonoSketch, 2023-06-20) : Il fallait cliquer une fois pour sélectionner puis une seconde pour déplacer un élément. — « I want to move it immediately without clicking a second time »
- **R1522** (AsciiSketch, 2026-01-14) : On veut relier des boîtes par des traits ou flèches, puis déplacer les boîtes en gardant les liens. — « I want to be able to connect boxes with lines/arrows, then drag the boxes »

### dossier d'enregistrement ou d'export imprévu ou non réglable

Thème : export · 11 lignes · 3 outils · transposable « oui » : 91 %

Outils : Aseprite, Lospec Pixel Editor, Playscii. Familles : pixel-bureau, pixel-web, ascii-bureau.

- **R1058** (Playscii, 2024) : Impossible de changer durablement le dossier d'enregistrement par défaut (Documents/Playscii) ; il ne retient le dernier dossier que pendant la session. — « is there a way to change the default Save folder location? »
- **R0174** (Aseprite, 2022-06-08) : Après avoir choisi une police, le dossier d'enregistrement par défaut devient celui des polices : on ne retrouve plus ses fichiers. — « I almost got a heart attack after not being able to find my aseprite files. »
- **R0761** (Lospec Pixel Editor, 2021-07-03) : À l'export, impossible de choisir le nom du fichier ou son emplacement : le navigateur télécharge avec un nom imposé. — « ability to create filename/destination when exporting »

### interface : traduction et glyphes non latins

Thème : interface-ergonomie · 9 lignes · 3 outils · transposable « oui » : 78 %

Outils : Aseprite, Cosmigo Pro Motion NG, Petmate. Familles : pixel-bureau, ascii-bureau.

- **R1051** (Petmate, 2022-01-26) : L'interface n'existe qu'en anglais ; un utilisateur hispanophone propose de traduire si la prise en charge des langues est ajoutée. — « Please, add translation/locales support, i can help to translate to spanish. »
- **R0259** (Aseprite, 2026-10-01) : Les annotations en chinois s'affichent « déchirées » avec la police par défaut ; il faut changer de police dans les réglages. — « 汉字注释默认撕裂，需要到设置切换其它字体 »
- **R0571** (Cosmigo Pro Motion NG, 2026-02-15) : Pas d'interface en chinois ; le développeur reconnaît avoir repoussé la traduction. — « I must admit that I pushed translation features back »

### mode indexé : palette ou mode modifiés d'office

Thème : couleur-palette · 8 lignes · 3 outils · transposable « oui » : 38 %

Outils : Aseprite, LibreSprite, GIMP. Familles : pixel-bureau.

- **R0353** (Aseprite, 2024-01-09) : En indexé, chaque nuance doit devenir une couleur de palette et on ne peut pas vider la palette sans abîmer le travail : palette encombrée. — « no ability to clear the pallete without removing work makes it extremely cluttered »
- **R0504** (LibreSprite, 2026-08-01) : En ajoutant une ombre, la couleur vire au vert sans que l'utilisateur comprenne (probable effet du mode indexé ou de la palette). — « when i try to add a shadow it just turns green »
- **R0638** (GIMP, 2024-11-05) : Dans une image indexée, on ne peut pas coller d'éléments RVB sans changer de mode. — « you can't then paste full colour (RGB) images or layers until you change it. »

### export d'animation : durées réglées non respectées

Thème : export · 7 lignes · 3 outils · transposable « oui » : 86 %

Outils : Aseprite, GIMP, Cosmigo Pro Motion NG. Familles : pixel-bureau.

- **R0631** (GIMP, 2019-09-03) : Le filtre Animation > Optimiser réécrit les noms de calques et remplace les durées personnalisées par (100ms). (ancien) — « Animation > Optimize filters should not alter layer names »
- **R0562** (Cosmigo Pro Motion NG, 2023-04-05) : Avec plusieurs calques, les durées de frames enregistrées dans le GIF ne correspondent plus à celles réglées. — « If there are more than one layer, the frame speed is different. »
- **R0152** (Aseprite, 2022-06-22) : Exporter un GIF agrandi rend une frame plus rapide que les autres alors que toutes ont la même durée. — « one frame being faster than the others despite all frames having the same duration »

### navigateur : compatibilité, lenteur, blocages

Thème : plateforme-installation · 7 lignes · 3 outils · transposable « oui » : 29 %

Outils : Piskel, ascii.rest, Pixilart. Familles : pixel-web, ascii-web.

- **R0789** (Pixilart, 2026-08-06) : Le site renvoie une page Cloudflare (erreur 403, « unsafe eval ») qui empêche d'accéder à l'éditeur, parfois juste après avoir fini un dessin. — « Cloudflare keeps saying unsafe eval and i can't get into my drawing website »
- **R1196** (ascii.rest, 2026-10-09) : Le site de démonstration ne se chargeait pas pour certains (Edge, mobile) ; il a dû être déplacé chez un autre hébergeur. — « The webpage is not loading »
- **R0713** (Piskel, 2016-10-17) : Sous Safari, tout l'écran rame et le panneau de droite (export, import) devient inaccessible. — « The entire screen lags. »

### pelure d'oignon : disparaît, masquée ou mal affichée

Thème : animation-timeline · 7 lignes · 3 outils · transposable « oui » : 86 %

Outils : Aseprite, Procreate, Krita. Familles : pixel-bureau, pixel-tablette.

- **R0114** (Aseprite, 2019-08-06) : La pelure d'oignon cesse de s'afficher sans raison apparente (mode boucle de tag, calque vide), l'utilisateur ne sait pas pourquoi. — « Onionskin no longer showing previous frames »
- **R0618** (Krita, 2025-10-23) : L'onion skin disparaît après une transformation du contenu d'une cellule ; il est aussi mal composité (bug confirmé depuis 2019). — « Onion skin disappears after using the transform tool on the content of an animation cell. »
- **R0898** (Procreate, 2023-11-26) : Une mise à jour a rendu impossibles la pelure d'oignon, la lecture et la boucle dans Animation Assist. — « onion skins, playing and looping animations is now impossible »

### calques : opérations de base manquantes ou cachées

Thème : calques · 6 lignes · 3 outils · transposable « oui » : 100 %

Outils : Aseprite, Piskel, Pixquare. Familles : pixel-bureau, pixel-web, pixel-tablette.

- **R0738** (Piskel, 2025-05-06) : Pas de duplication de calque, pas de calque créé à partir d'une sélection, pas de copier-coller de calques. — « being able to duplicate layers would speed work by a lot »
- **R0086** (Aseprite, 2024-08-11) : Pas de filtre de calques par nom, ni d'inversion d'ordre d'une sélection, ni de jeux de calques. — « Filter (show/hide) layers by name (dynamic timeline) »
- **R0814** (Pixquare, 2025-09-21) : Impossible de trouver comment supprimer un calque ; les actions de base sont trop cachées. — « this is the only one where I can’t figure out how to delete layers »

### notions non expliquées dans l'outil (fond, cadence, grille, jargon)

Thème : decouverte-apprentissage · 6 lignes · 3 outils · transposable « oui » : 67 %

Outils : Aseprite, Adobe Photoshop, Moebius. Familles : pixel-bureau, ascii-bureau.

- **R0916** (Moebius, 2020-05-07) : Les nouveaux venus butent toujours sur les mêmes questions (pourquoi le dessin clignote, ce que sont les couleurs iCE, la police 9 px, l'enregistrement SAUCE) et l'éditeur ne l'explique nulle part. — « Why does my drawing blink like that? »
- **R0019** (Aseprite, 2020-06-16) : Les débutants ne comprennent pas pourquoi leur fond reste blanc à l'export ou pourquoi la gomme peint en noir : le calque « Background » opaque est un piège. — « How can I make a background transparent? »
- **R0646** (Adobe Photoshop, 2024-11-09) : Photoshop demande un paramétrage préalable (crayon, rééchantillonnage au plus proche) avant de faire du pixel art. — « though it takes some fiddling around to set it properly for pixel art »

### pas de version tablette, mobile, Chromebook ou ARM

Thème : plateforme-installation · 6 lignes · 3 outils · transposable « oui » : 17 %

Outils : Aseprite, Durdraw, plusieurs. Familles : pixel-bureau, ascii-terminal, ascii-web.

- **R0043** (Aseprite, 2016-09-16) : Pas de support tactile sous Linux ni de version tablette/Android ; l'équipe a d'autres priorités. — « [feature] port to android »
- **R1557** (plusieurs, 2026-03-09) : Un amateur qui dessine pour un jeu DOS sur iPad a dû créer sa propre application web : rien ne convenait.
- **R1502** (Durdraw, 2024-01-01) : Demande d'une version Android de Durdraw. — « Any plans for Android support? »

### plantage à l'ouverture ou à l'enregistrement

Thème : stabilite-performance · 6 lignes · 3 outils · transposable « oui » : 50 %

Outils : Aseprite, GraphicsGale, Moebius. Familles : pixel-bureau, ascii-bureau.

- **R0590** (GraphicsGale, 2025-05-30) : Ouvrir un deuxième fichier gèle systématiquement le programme jusqu'au redémarrage du PC ; l'utilisatrice veut migrer ses .gal ailleurs. — « the second file I open always causes the program to stop responding. »
- **R0193** (Aseprite, 2024-04-10) : Sous Windows, le dialogue natif d'ouverture/enregistrement plantait l'appli (IME tiers buggés). — « This is the most common crash at the moment on Windows »
- **R1483** (Moebius, 2020-05-02) : Fichier > Ouvrir fait planter Moebius. — « crashes the app »

### remplacer une couleur

Thème : couleur-palette · 6 lignes · 3 outils · transposable « oui » : 100 %

Outils : Aseprite, LibreSprite, Pyxel Edit. Familles : pixel-bureau.

- **R0130** (Aseprite, 2018-05-31) : En RVB, choisir une couleur dans la palette fait perdre la sélection de frames/calques, ce qui empêche de recolorer une animation. — « select colors in the palette to edit without losing the selection »
- **R0584** (Pyxel Edit, 2019-08-13) : Pas de fonction « remplacer la couleur » pour essayer des teintes à la volée. (ancien) — « we don't have a Replace Color feature to test colors on the fly »
- **R0503** (LibreSprite, 2024-03-24) : La fonction de remplacement de couleurs ne fonctionne pas. — « Replacing colors does not work »

### rendu GIF de texte : police ignorée ou glyphes manquants

Thème : export · 6 lignes · 3 outils · transposable « oui » : 83 %

Outils : agg, ASCII Motion, MonoSketch. Familles : ascii-terminal, ascii-web.

- **R1169** (agg, 2026-03-02) : Les caractères braille étaient remplacés par des points d'interrogation dans le GIF, quelle que soit la police choisie. — « agg replaces these with a question mark symbol. »
- **R1397** (ASCII Motion, 2026-10-05) : Aucun export ne respecte la famille de police choisie dans l'éditeur. — « non of the exports honour the selected font-family »
- **R1559** (MonoSketch, 2023-03-27) : L'export avec Fira Code (Google Fonts) n'a pas les caractères de dessin de cadres.

### stockage du navigateur volatil ou trompeur

Thème : perte-de-donnees · 6 lignes · 3 outils · transposable « oui » : 100 %

Outils : Piskel, JS Paint, Pixilart. Familles : pixel-web.

- **R0687** (Piskel, 2024-08-29) : La sauvegarde dans le navigateur reste bloquée sur un indicateur de chargement, empêche même l'enregistrement en fichier, et toutes les sauvegardes locales ont disparu à la réouverture. — « When you reopen Piskel, all online saves are completely gone. »
- **R0773** (JS Paint, 2018-01-21) : L'utilisateur n'est pas prévenu que les images sont gardées dans le stockage local, qui peut être vidé avec les données du navigateur. — « Let people know the app saves images to local storage »
- **R0791** (Pixilart, 2020-11-03) : Sur le site en navigation privée, le travail risque d'être effacé. — « on a private tab you better hope that your hard work does not get erased »

### caractères Unicode étendus : mosaïques, octants, braille, emoji

Thème : typo-glyphes-caracteres · 5 lignes · 3 outils · transposable « oui » : 60 %

Outils : Monodraw, asciiflow, Moebius. Familles : ascii-bureau, ascii-web.

- **R1504** (Monodraw, 2025-08-29) : Demande de prise en charge Unicode avec précision « octant » sous le caractère et le braille. — « What is the Unicode support? »
- **R1104** (asciiflow, 2025-12-18) : Impossible d'insérer des emoji : l'utilisateur doit les ajouter ensuite dans son éditeur de code. — « have to add emojis in my IDE after I draw the diagram »
- **R1456** (Moebius, 2023-07-21) : Demande de caractères de blocs plus fins que la cellule (mosaïques sous-caractère).

### export ANSI : couleurs fausses dans le terminal

Thème : export · 5 lignes · 3 outils · transposable « oui » : 100 %

Outils : Moebius, PabloDraw, Moebius (fork christiansacks, 256 couleurs / truecolor). Familles : ascii-bureau.

- **R0923** (Moebius, 2024-03-15) : Un écran de menu BBS exporté en UTF-8 puis affiché avec cat dans le Terminal macOS mélange fond noir et fond blanc du terminal ; l'utilisateur bricole avec sed sans tout corriger. — « How could I get a coherent result? »
- **R0956** (Moebius (fork christiansacks, 256 couleurs / truecolor), 2026-04-23) : Une image quantifiée en 256 couleurs s'ouvre et s'enregistre parfaitement, mais son export utf8ans laisse les couleurs de fond baver dans des zones où elles ne devraient pas être. — « incorrectly allowing background colors to bleed into areas »
- **R0992** (PabloDraw, 2024-08-08) : Les ANSI truecolor de PabloDraw n'utilisent pas les séquences standard ESC[38;2;r;g;bm / 48;2 : un fichier affiché dans un terminal donne des couleurs incompréhensibles. — « Ansi for truecolor isn't standard. »

### images clés : édition, navigation et modèle imposé

Thème : animation-timeline · 5 lignes · 3 outils · transposable « oui » : 100 %

Outils : Pixaki 4, ASCII Motion, Procreate Dreams. Familles : pixel-tablette, ascii-web.

- **R1398** (ASCII Motion, 2026-10-06) : Aller à l'image clé suivante ne sélectionne pas la clé, il faut la recliquer pour éditer valeur ou courbe. — « it would (imo) be nice if the keyframe was selected »
- **R0909** (Procreate Dreams, 2025-06-13) : Pas de copier-coller d'images clés et autres fonctions de base, même après plus d'un an. — « Es fehlen so viele basic features wie keyframes copypasten »
- **R0856** (Pixaki 4, 2022-05-20) : Le passage de l'animation à un système d'images clés a été vécu comme une régression. — « Why did you change the animation into this key frame mess »

### interface mal adaptée à l'écran ou à l'appareil

Thème : interface-ergonomie · 5 lignes · 3 outils · transposable « oui » : 80 %

Outils : Aseprite, Pixel Studio, Pixilart. Familles : pixel-bureau, pixel-tablette.

- **R0240** (Aseprite, 2026-08-21) : Un fan d'Aseprite le trouve encombrant sur les grands écrans modernes et imagine un éditeur pixel avec une UI professionnelle type Photoshop/GIMP. — « I love Aseprite but find it clunky on modern big-ass screens. »
- **R0544** (Pixel Studio, 2025-07-24) : Le logiciel, pensé pour mobile, traite l'ordinateur comme un téléphone : gestion de fichiers et raccourcis maladroits à la souris. — « I hate that this software treats my computer like its a phone. »
- **R0798** (Pixilart, 2025-07-29) : Sur iPad, l'application reste en mode portrait : l'expérience est pire que celle du site dans le navigateur. — « On tablet this is a worse experience than the browser »

### sans clavier ni clic droit : boutons et équivalents absents

Thème : raccourcis-entrees · 5 lignes · 3 outils · transposable « oui » : 80 %

Outils : Aseprite, Pixelorama, Moebius XBIN GJ! Edition. Familles : pixel-bureau, ascii-bureau.

- **R0933** (Moebius XBIN GJ! Edition, 2025-03-22) : Une équipe d'artistes qui dessine au stylet ne peut pas utiliser les raccourcis basés sur le clic droit (prendre la couleur de fond sur le canevas) ; elle demande des équivalents Ctrl+clic gauche et des raccourcis personnalisables. — « we use the virtual pen not the mouse only can support left click hotkeys »
- **R0265** (Aseprite, 2026-01-04) : Pas pensé pour les tablettes-écrans : obligé d'utiliser des raccourcis clavier pour annuler/refaire et pas de pipette sur le clic droit du stylet. — « it doesn't seem built with display tablets in mind necessarily »
- **R0478** (Pixelorama, 2024-12-16) : Aucune touche ne permet d'échanger l'outil du clic gauche et celui du clic droit, gênant au stylet où le clic droit manque de précision. — « There is no way to swap right and left tool with a key press. »

### canevas : taille figée, infinie, préréglée ou vierge

Thème : interface-ergonomie · 4 lignes · 3 outils · transposable « oui » : 75 %

Outils : Aseprite, PixelOver, Petmate. Familles : pixel-bureau, ascii-bureau.

- **R1046** (Petmate, 2023-01-19) : Pour un long écran d'intro BBS, le canevas est limité à 40×25 ; quand l'œuvre déborde, il faut créer un canevas plus grand et tout recopier. — « only going 40x25 is a limitation »
- **R0147** (Aseprite, 2021-11-22) : Pas de canevas infini pour maquettes et documents de conception qui grandissent. — « Infinite canvas »
- **R0665** (PixelOver, 2024-11-27) : Pas de calque vierge pour dessiner : il faut importer une image faite ailleurs. — « there is no blank canvas layer, you can only import images »

### claviers non anglais et saisie IME

Thème : raccourcis-entrees · 4 lignes · 3 outils · transposable « oui » : 100 %

Outils : Aseprite, Piskel, Moebius. Familles : pixel-bureau, pixel-web, ascii-bureau.

- **R0913** (Moebius, 2019-08-13) : Les raccourcis Ctrl+< et Ctrl+> ne fonctionnaient pas sur clavier nordique où < et > partagent une touche ; l'aide affichait des symboles différents des touches réellement liées (virgule et point). — « don't work on keyboards with a nordic layout »
- **R0266** (Aseprite, 2026-02-06) : En disposition russe/ukrainienne, la touche « У » (gomme) déclenche « C » (Canvas Size) ; même en l'ajoutant dans les raccourcis, le programme la remplace. — « программа подменяет мою "У" на "С" »
- **R0707** (Piskel, 2016-12-29) : Un raccourci ne fonctionne pas quand la langue de saisie n'est pas l'anglais (clavier cyrillique). — « doesn't work if the input language is different than EN »

### demandes et questions sans réponse

Thème : maintenance-projet · 4 lignes · 3 outils · transposable « oui » : 50 %

Outils : Aseprite, Pyxel Edit, Pixelmash. Familles : pixel-bureau.

- **R0445** (Aseprite, 2016-02-26) : Des demandes basiques restent ouvertes depuis des années (clipping mask 6 ans en 2016, export par calque, découpe de planche promise en 2017). — « 成吨的基础功能至今没有实现 »
- **R0575** (Pyxel Edit, 2022) : Le forum officiel est une archive en lecture seule depuis 2022 : plus d'endroit pour poser une question. — « This is a read-only archive of the Pyxel Edit community forum (2013–2022). »
- **R0670** (Pixelmash, 2023-11-02) : Les questions de la communauté restent sans réponse pendant des mois. — « The support on the community page is almost none. »

### diagrammes : conversion et aller-retour avec le texte

Thème : import · 4 lignes · 3 outils · transposable « oui » : 0 %

Outils : asciiflow, Ascii Draw (GNOME), plusieurs. Familles : ascii-web, ascii-bureau, transversal.

- **R1030** (Ascii Draw (GNOME), 2024-12-30) : Un utilisateur voudrait importer un diagramme Mermaid ou PlantUML et le convertir en dessin ASCII, comme Excalidraw le fait. — « It would be cool to convert Mermaid diagrams to ascii-draw. »
- **R1127** (asciiflow, 2025-08-27) : Dessiner boîtes et lignes à la souris est pénible ; on veut décrire la structure (« boîte de 30 x 4 ») et la faire générer. — « I hate drawing lines and boxes using mouse »
- **R1523** (plusieurs, 2026-02-13) : On veut des outils de diagramme ASCII qui fassent l'aller-retour avec du texte pur de façon fiable. — « I'd love some version of these tools that could reliably round-trip pure text. »

### documentation fausse ou périmée

Thème : documentation-aide · 4 lignes · 3 outils · transposable « oui » : 25 %

Outils : REXPaint, Durdraw, Aseprite. Familles : ascii-bureau, ascii-terminal, pixel-bureau.

- **R1062** (REXPaint, 2023-01-23) : Un artiste ANSI qui suit le manuel pour activer l'export .ANS fait planter l'éditeur : le fichier de configuration fourni datait de plus de sept ans et le manuel renvoyait à la mauvaise annexe ; il voudrait un simple bouton d'export. — « Export .ANS button instead of a secret key combo would be so nice. »
- **R1015** (Durdraw, 2024-12-27) : Le fichier de configuration montre des réglages de jeux de caractères pointant vers des fichiers absents de la distribution ; l'utilisateur croit à une fonction qui n'existe pas encore. — « What are these files? I see they're not in the distribution »
- **R1343** (Aseprite, 2022-08-22) : La documentation montre des images copiées liées à l'original, mais la copie ne les lie pas. — « Is this a bug or an outdated part of documentation? »

### effets et animations ASCII générés : qualité décevante

Thème : animation-timeline · 4 lignes · 3 outils · transposable « oui » : 0 %

Outils : Terminal Text Effects, ascii.rest, Asciline. Familles : ascii-web, ascii-terminal.

- **R1197** (Asciline, 2026-06-15) : Le moteur de vidéo ASCII rend toujours les mêmes caractères et ne change que la couleur : techniquement ASCII, mais sans intérêt visuel. — « it's always the same chars that are rendered, and only colouring tags change »
- **R1194** (ascii.rest, 2026-10-07) : Des lecteurs jugent que les animations, générées avec une IA, semblent ratées et demandent peu d'effort. — « Not ASCII and a lot of art looks off and has broken animations. »
- **R1210** (Terminal Text Effects, 2024-05-28) : Les effets lents lassent vite ; on veut des variantes courtes, et ils pèsent sur les connexions lentes. — « the slower ones would probably become tedious real quick after the initial novelty wears off »

### export d'animation longue ou grande impossible (limites, poids)

Thème : export · 4 lignes · 3 outils · transposable « oui » : 100 %

Outils : Pixel Studio, Piskel, Tattoy (démos animées). Familles : pixel-bureau, pixel-web, pixel-tablette, transversal.

- **R1206** (Tattoy (démos animées), 2025-06-14) : L'auteur n'arrive pas à réduire le poids des GIF ou WebP animés de ses démos ; il passe à la vidéo, qui s'ouvre en plein écran sur iOS. — « but I can seem to get they're filesizes down »
- **R0724** (Piskel, 2023-11-13) : L'export d'un GIF 330x500 de 18 images avec transparence échoue avec un message de performance (« trop de pixels »). — « it says i have too many colors and even when i erase most colors »
- **R0549** (Pixel Studio, 2026-08-26) : Une « limite d'encodage » empêche d'exporter une animation à nombreuses frames sans réduire la taille. — « there's the "encoding limit" for when you animate too many frames »

### focus perdu : raccourcis ou frappe inopérants

Thème : raccourcis-entrees · 4 lignes · 3 outils · transposable « oui » : 100 %

Outils : Icy Draw, Piskel, Pixelorama. Familles : ascii-bureau, pixel-web, pixel-bureau.

- **R0965** (Icy Draw, 2026-09-30) : Cliquer une couleur ou changer le jeu de caractères des touches F dans la barre d'outils retire le focus du canevas : pour continuer à taper, il faut recliquer dans la zone de dessin. — « in case of an ansi editor, where you "draw" using your keyboard, it's disruptive »
- **R1384** (Pixelorama, 2020-02-27) : Après avoir modifié les réglages de pelure, le champ garde le focus et Ctrl+Z ne marche plus. — « I was unable to use the ctrl-z or ctrl-y shortcut in the main window »
- **R0706** (Piskel, 2015-11-30) : Après avoir cliqué sur un bouton du panneau des calques sous Firefox, les raccourcis clavier ne répondent plus (perte du focus).

### grille et damier : options manquantes

Thème : interface-ergonomie · 4 lignes · 3 outils · transposable « oui » : 100 %

Outils : Aseprite, Pixaki 4, asciiflow. Familles : pixel-bureau, pixel-tablette, ascii-web.

- **R0865** (Pixaki 4, 2023-03-16) : Pas de grille personnalisable (2x2 pour 8/16 bits) ni d'affichage de la taille de la sélection en pixels. — « Can’t find view grid anywhere. »
- **R0150** (Aseprite, 2019-10-09) : Le damier de transparence ne se personnalise pas facilement (couleur, taille, décalage). — « Custom transparency background »
- **R1123** (asciiflow, 2018-01-02) : Impossible de masquer la grille pour voir le diagramme sur fond blanc tel qu'il sera vu. — « I do wish I could toggle the background and view the diagram on blank white »

### IA : entraînement sur les œuvres, télémétrie, IA intégrée

Thème : autre · 4 lignes · 3 outils · transposable « oui » : 25 %

Outils : Pixel Studio, Aseprite, PixiEditor. Familles : pixel-bureau, pixel-tablette.

- **R0539** (Pixel Studio, 2026-03-08) : Les œuvres publiées sur la galerie intégrée servent à entraîner une IA sauf refus explicite ; des utilisateurs perdent confiance et changent d'outil. — « they decided to use peoples art to train AI »
- **R0532** (PixiEditor, 2025-08-10) : L'envoi de statistiques anonymes est activé par défaut ; les utilisateurs le veulent désactivé par défaut. — « Make analytics opt-in, not opt-out »
- **R0453** (Aseprite, 2026-03-05) : Un utilisateur demande pourquoi il n'y a pas d'IA intégrée. — « Почему нету встроенного ии? »

### mesures à l'écran : coordonnées, dimensions, largeur cible

Thème : interface-ergonomie · 4 lignes · 3 outils · transposable « oui » : 100 %

Outils : asciiflow, Aseprite, Lospec Pixel Editor. Familles : ascii-web, pixel-bureau, pixel-web.

- **R1115** (asciiflow, 2015-10-11) : Pas de moyen de limiter ou d'afficher une largeur cible (80 colonnes) pour des diagrammes destinés aux commentaires de code. — « limit the drawing area to a particular region (especially a specific width like 80 characters) »
- **R0055** (Aseprite, 2019-09-16) : Pas de règle de mesure ni d'affichage des coordonnées/dimensions de la sélection. — « Measuring ruler available? »
- **R0771** (Lospec Pixel Editor, 2022-10-04) : Pas d'affichage des coordonnées X/Y du curseur sur la toile, comme dans MS Paint.

### outil jugé inadapté au pixel art ou à l'usage pro

Thème : maintenance-projet · 4 lignes · 3 outils · transposable « oui » : 0 %

Outils : Aseprite, Krita, Adobe Photoshop. Familles : pixel-bureau.

- **R0342** (Aseprite, 2026-08-15) : Ne convient pas au « HD index painting » ni à une expérience type CSP/SAI/Procreate : les fonctions de base d'un logiciel de dessin manquent. — « 就連一般繪圖軟件的基本底層功能也不完整 »
- **R0603** (Krita, 2020-09-04) : L'équipe dit clairement que le pixel art n'est pas dans sa vision : une amélioration qui casse le pixel art est acceptable. (ancien) — « Note that pixel art definitely is not in our vision statement. »
- **R0645** (Adobe Photoshop, 2024-12-28) : Des abonnés jugent qu'Adobe a abandonné l'animation 2D et que la timeline a régressé.

### palette de caractères : noms, sélection, accès rapide

Thème : typo-glyphes-caracteres · 4 lignes · 3 outils · transposable « oui » : 100 %

Outils : Ascii Draw (GNOME), ASCII Art Paint, ASCII Drawing Board. Familles : ascii-bureau, ascii-web.

- **R1026** (Ascii Draw (GNOME), 2024-05-09) : La palette « ASCII » mêlait l'ASCII strict et les caractères étendus (et contenait DEL) ; un concepteur d'interfaces texte voulait savoir lesquels restent sûrs. — « it totally makes sense to split it into ASCII and the extension »
- **R1143** (ASCII Art Paint, 2023-03-06) : Le caractère antislash présent dans la palette ne peut pas être sélectionné. — « I cannot click the backlash even if i have `\` in the palette. »
- **R1153** (ASCII Drawing Board, 2025-10-06) : Demande d'un menu de jeux de caractères « populaires » prêts à l'emploi. — « drop-down menu to select a few “popular“ brush sets. »

### plantage sur une action précise (jeu de caractères, dialogue, bloc)

Thème : stabilite-performance · 4 lignes · 3 outils · transposable « oui » : 50 %

Outils : PabloDraw, Moebius XBIN GJ! Edition, Durdraw. Familles : ascii-bureau, ascii-terminal.

- **R0938** (Moebius XBIN GJ! Edition, 2025-02-27) : Valider ou annuler au clavier (Entrée, Échap) les dialogues « Select Attribute », « Canvas Size » ou « Edit Sauce Info » ferme brutalement le programme, alors qu'à la souris tout va bien. — « causes the program to close immediately afterward »
- **R0987** (PabloDraw, 2025-07-02) : L'astuce de recoloration (changer une couleur de palette, copier un bloc, annuler la palette, coller) fait désormais planter la version 3.3.14 sous Linux. — « There's a color-switching trick I like to use in PabloDraw that no longer works »
- **R1008** (Durdraw, 2024-06-28) : Choisir le jeu « Box-drawing characters » fait planter Durdraw et laisse le terminal inutilisable ; il faut fermer l'onglet, au risque de perdre le travail. — « Had to kill the process by closing the terminal tab. »

### symétrie et miroir de dessin

Thème : outils-dessin · 4 lignes · 3 outils · transposable « oui » : 75 %

Outils : Aseprite, Moebius, Icy Draw. Familles : pixel-bureau, ascii-bureau.

- **R0979** (Icy Draw, 2025-02-11) : Le cercle ne peut pas s'étirer depuis son centre (Ctrl en glissant), et le mode miroir n'affiche pas l'axe de symétrie ; la sélection de caractères déborde des petits écrans. — « The mirror mode should include a guide line to indicate the axis of symmetry »
- **R0910** (Moebius, 2025-01-02) : Aucun mode miroir : pour un logo ou un motif symétrique, l'artiste doit dupliquer et retourner les éléments à la main, ce qui est long et source d'imprécisions. — « creating symmetrical designs in Moebius requires manual duplication and transformation of elements »
- **R0325** (Aseprite, 2025-12-21) : La sélection suit l'axe de symétrie : retoucher au lasso un côté détruit l'autre ; souhait d'une sélection indépendante de la symétrie. — « 选区也会根据对称轴来 »

### timeline : insérer ou coller des images au bon endroit

Thème : animation-timeline · 4 lignes · 3 outils · transposable « oui » : 100 %

Outils : Aseprite, Pyxel Edit, Krita. Familles : pixel-bureau.

- **R0373** (Aseprite, 2022-06-01) : Coller une partie d'animation insère avant la frame sélectionnée, jamais après : il faut ensuite déplacer la dernière frame (ancien). — « Copying and pasting part of an animation pastes BEFORE the currently selected frame. »
- **R0610** (Krita, 2025-05-24) : On ne peut pas insérer une frame où l'on veut et la logique des frames vides (créer, remplir, borner la durée) est jugée absurde. — « cant insters new frames where you want them »
- **R0578** (Pyxel Edit, 2016-09-28) : Sur une longue animation multi-calques, insérer une frame oblige à copier chaque frame de chaque calque à la main. (ancien) — « when you get to a certain point the animation system is somewhat cumbersome »

### touches F indispensables (claviers compacts, terminaux)

Thème : raccourcis-entrees · 4 lignes · 3 outils · transposable « oui » : 75 %

Outils : Moebius, Icy Draw, Durdraw. Familles : ascii-bureau, ascii-terminal.

- **R0912** (Moebius, 2023-01-04) : Sur MacBook à Touch Bar et claviers réduits, l'absence de touches F rend le dessin de blocs pénible ; un contributeur a dû écrire un patch pour utiliser la rangée de chiffres, jamais publié en version. — « Keyboards without F-keys makes no happy ANSI times »
- **R0976** (Icy Draw, 2025-04-09) : Un ombreur rapide habitué à F1-F3 dans Moebius ne peut pas lier une touche à chaque emplacement du jeu de caractères ; l'outil d'ombrage automatique lui paraît imprécis. — « The shading ability while nice, feels a little sloppy at times »
- **R1006** (Durdraw, 2024-01-01) : Dans Kitty sous Arch Linux, aucune touche F1-F12 ne fonctionne et la souris dessine sans que le bouton soit enfoncé ; Durdraw a dû ajouter Échap+chiffre en secours. — « None of the F1-F12 keys work »

### export ANSI : choisir 16 / 256 / truecolor avec repli

Thème : export · 3 lignes · 3 outils · transposable « oui » : 100 %

Outils : PabloDraw, ASCII Motion, plusieurs. Familles : ascii-bureau, ascii-web, transversal.

- **R0991** (PabloDraw, 2023-07-19) : La 3.3.13-bêta enregistre une ANSI à palette par défaut en codes couleur 24 bits au lieu de 4 bits, ce qui triple environ la taille du fichier. — « which about triples the size of the ANSI file »
- **R1493** (plusieurs, 2025-07-18) : Beaucoup de systèmes n'affichent pas les 16 millions de couleurs par défaut : l'export truecolor doit savoir se replier en 256 ou 16 couleurs. — « most modern OS's still don't support 16m colors out of the box »
- **R1486** (ASCII Motion, 2026-06-18) : Besoin d'un export ANSI console à l'ancienne, en xterm-256 et en truecolor. — « I really need pure old style console ANSI + xterm256 + truecolor export. »

### formes : tracé de cercle ou d'ellipse défectueux

Thème : outils-dessin · 3 lignes · 3 outils · transposable « oui » : 33 %

Outils : Krita, REXPaint, AsciiSketch. Familles : pixel-bureau, ascii-bureau, ascii-web.

- **R1070** (REXPaint, 2025-04-16) : Les derniers fils du forum REXPaint lisibles demandent un autre mode de tracé d'ovale, signalent un retournement vertical mal placé, des étiquettes de couleur différentes de celles de Cataclysm DDA et un pliage de dossier qui ne masque que les images. — « request: alternate oval drawing mode »
- **R1543** (AsciiSketch, 2026-01-14) : Les cercles mélangent les barres obliques inversées (défaut attribué au code généré par IA). — « backslashes in your circles mixed up »
- **R0605** (Krita, 2026-08-15) : Le cercle pixel parfait pose problème depuis 2017 sans correction ; l'utilisateur est passé à Pixelorama. — « they still didn't fix it because its not a real problem for them »

### GIF : vitesse de lecture différente selon le lecteur

Thème : export · 3 lignes · 3 outils · transposable « oui » : 67 %

Outils : Aseprite, VHS, Flutter. Familles : pixel-bureau, ascii-terminal, transversal.

- **R1226** (Aseprite, 2017-01-15) : Les GIF ont des vitesses incohérentes selon le navigateur ou l'appareil, et les logiciels de montage détectent mal les images rapides ; d'où la demande d'export vidéo. — « Gifs have inconsistent frame speeds depending on the browser/device »
- **R1248** (VHS, 2022-10-29) : Le GIF produit par la démo officielle semble joué deux fois plus vite que l'exemple du README. — « seems to be at 2x speed compared to the example in the README »
- **R1249** (Flutter, 2019-03-10) : Le moteur Flutter lit les GIF plus vite que prévu, faute d'appliquer la même correction que les navigateurs. — « Gifs play faster than expected »

### offre manquante : pas d'éditeur ANSI moderne et complet

Thème : autre · 3 lignes · 3 outils · transposable « oui » : 100 %

Outils : Éditeurs pixel art (dont Aseprite), Alternative à REXPaint (non identifiée), plusieurs. Familles : transversal.

- **R0454** (Éditeurs pixel art (dont Aseprite), 2022-02-25) : Les éditeurs pixel ont chacun un excellent outil absent ailleurs : l'utilisateur doit jongler entre plusieurs applications (ancien). — « each has one great tool or feature that you can’t find elsewhere. »
- **R1429** (Alternative à REXPaint (non identifiée), 2026-04-18) : L'outil proposé pour remplacer REXPaint sur Mac n'a ni calques, ni CP437, ni ANSI. — « no layers, no cp437, no ansi »
- **R1494** (plusieurs, 2025-07-18) : Il n'existe pas de bon éditeur ANSI moderne. — « Also no really good modern ANSI editors out there. »

### palette générée depuis une image imprécise

Thème : couleur-palette · 3 lignes · 3 outils · transposable « oui » : 67 %

Outils : Aseprite, Pixelorama, Pixquare. Familles : pixel-bureau, pixel-tablette.

- **R0812** (Pixquare, 2026-07-10) : La palette générée à partir d'une image l'est dans un ordre aléatoire, et le réordonner a coûté deux jours avant de passer à Aseprite. — « in what looks like a completely random order »
- **R0481** (Pixelorama, 2026-09-08) : Générer une palette depuis une image produit des milliers de nuances quasi identiques ; impossible de prélever proprement les couleurs d'une référence. — « A single picture of the sky will give a thousand shades of blue »
- **R0357** (Aseprite, 2026-02-01) : « Nouvelle palette depuis le sprite » ajoute parfois des couleurs absentes de l'image. — « иногда добавляет лишние цвета »

### recadrer : outil absent ou imprécis

Thème : selection-transformation · 3 lignes · 3 outils · transposable « oui » : 100 %

Outils : REXPaint, ASCII Art Tool, ASCII Motion. Familles : ascii-bureau, ascii-web.

- **R1063** (REXPaint, 2023-05-24) : Pour recadrer un dessin réalisé loin des bords, il n'existe pas d'outil : il faut copier vers une nouvelle image ou décaler tous les calques puis redimensionner. — « There is no explicit crop tool »
- **R1071** (ASCII Art Tool, 2026-09-22) : Pour recadrer précisément, on ne peut pas ajuster la taille de la sélection : déplacer un bord de la sélection redimensionne l'image elle-même. — « if you move selected box lines, it changes the size of image »
- **R1521** (ASCII Motion, date inconnue) : Demande de recadrage du canevas sur la sélection.

### timeline et calques dans le même panneau

Thème : animation-timeline · 3 lignes · 3 outils · transposable « oui » : 100 %

Outils : Pixelorama, Pixquare, Procreate Dreams. Familles : pixel-tablette, pixel-bureau.

- **R0467** (Pixelorama, 2026-09-11) : Calques et timeline partagent un seul panneau : masquer la timeline pour gagner de la place sur la toile fait aussi disparaître les calques. — « I'll have to sacrifice Layers »
- **R0823** (Pixquare, 2024-06-14) : Calques et timeline sont combinés dans un même panneau ; souhait de les séparer ou de masquer la timeline pour une image fixe. — « separate layer/timeline sections instead of combined »
- **R0906** (Procreate Dreams, 2025-12-12) : La version 2.0 a retiré la possibilité de voir et manipuler la timeline tout en dessinant. — « they got rid of the ability to draw while still being able to see »

### transparence des calques (fond, espaces, demi-blocs)

Thème : calques · 3 lignes · 3 outils · transposable « oui » : 100 %

Outils : Aseprite, Icy Draw, Moebius. Familles : ascii-bureau, pixel-bureau.

- **R0970** (Icy Draw, 2025-02-17) : En demi-blocs sur calques, le fond des demi-blocs n'est pas recomposé : une ellipse rouge dessinée sur fond noir garde des diagonales noires quand on masque le calque du dessous. — « does not re-composite the half block backgrounds when layers are stacked »
- **R0316** (Aseprite, 2021-03-30) : Remplacer le blanc par du transparent échoue : le calque de fond ne gère pas la transparence et le remplissage donne du noir (ancien). — « apparently the background layer can't do transparency »
- **R1452** (Moebius, 2020-05-11) : Pour des calques, le demandeur veut que les espaces soient la partie transparente. — « just spaces being the transparent part »

### panneaux : disposition fixe, docking, multi-écran

Thème : interface-ergonomie · 9 lignes · 2 outils · transposable « oui » : 89 %

Outils : Aseprite, asciiflow. Familles : pixel-bureau, ascii-web.

- **R0242** (Aseprite, 2025-06-19) : La barre d'outils est fixée à droite : on prend la couleur à gauche puis on traverse l'écran pour l'outil ; pénible pour gauchers et personnes avec troubles de l'attention. — « THERE IS NO WAY TO CHANGE THE LAYOUT OF THE TOOLBAR. »
- **R1101** (asciiflow, 2026-07-16) : La barre d'outils horizontale devient trop longue ; suggestion de la placer verticalement comme dans les éditeurs graphiques. — « horizontal top bar becomes too long »
- **R0001** (Aseprite, 2014-11-04) : Pendant 11 ans, impossible de déplacer ou redimensionner la barre d'outils, la palette ou la timeline ; gênant notamment pour les gauchers qui veulent les outils à droite. — « how important being able to move tools on the left side of the app »

### durée : unités, précision et valeur par défaut

Thème : animation-timeline · 8 lignes · 2 outils · transposable « oui » : 100 %

Outils : Aseprite, Adobe Photoshop. Familles : pixel-bureau.

- **R0103** (Aseprite, 2018-06-28) : La durée en millisecondes entières ne représente pas 1/60 s ; l'aperçu de 60 i/s est faux et il faut corriger après export. — « The millisecond duration provided by Aseprite is currently too large to represent this value. »
- **R0643** (Adobe Photoshop, 2017-03-08) : Une nouvelle animation image par image démarre avec une durée de frame de 5 secondes.
- **R1230** (Aseprite, 2015-05-05) : Les durées ne se règlent qu'en millisecondes alors que l'animation et les moteurs de jeu raisonnent en images par seconde. — « The common animation unit is fps and engines games too. »

### interpolation (tweening) et images clés absentes

Thème : animation-timeline · 8 lignes · 2 outils · transposable « oui » : 75 %

Outils : Aseprite, ASCII Motion. Familles : pixel-bureau, ascii-web.

- **R0366** (Aseprite, 2026-09-09) : Manques listés par un utilisateur assidu : modes de fusion/opacité des groupes, motion tweening, images clés d'opacité, transformations non destructives. — « Opacity keyframing (setting keyframes for opacity to go from a to b »
- **R1496** (ASCII Motion, date inconnue) : Demande d'interpolation entre images clés.
- **R0365** (Aseprite, 2026-03-08) : Aseprite convient si l'on aime peindre chaque frame pixel par pixel, sans les flux modernes (os 2D, rendu 3D, graphes de shaders). — « Aseprite is a good editor if you like to paint pixel by pixel every frame »

### transformation : périmètre (calques, images, canevas)

Thème : selection-transformation · 7 lignes · 2 outils · transposable « oui » : 100 %

Outils : Aseprite, Pixelmash. Familles : pixel-bureau.

- **R0319** (Aseprite, 2026-01-04) : En transformant plusieurs calques à la fois, un seul bouge visuellement ; les autres ne se mettent à jour qu'à la désélection (Entrée). — « only one layer visibly moves while they're selected »
- **R0672** (Pixelmash, 2018-12-06) : Ctrl+C sur une sélection copie tout le calque au lieu des pixels sélectionnés. (ancien) — « This program copies the ENTIRE LAYER!!! »
- **R0320** (Aseprite, 2026-05-28) : Impossible de déplacer ou copier une sélection qui s'étend sur plusieurs calques. — « can't even move or copy a multi layer selection »

### intégration au système de fichiers (MIME, vignettes, Ouvrir avec)

Thème : plateforme-installation · 6 lignes · 2 outils · transposable « oui » : 67 %

Outils : Aseprite, Piskel. Familles : pixel-bureau, pixel-web.

- **R0176** (Aseprite, 2014-09-01) : Sous Linux, double-cliquer un fichier ouvre une nouvelle instance au lieu d'un onglet ; l'équipe y voit une basse priorité. — « this minor aseprite issue hurts my workflow »
- **R0718** (Piskel, 2025-05-24) : Double-cliquer sur un fichier .piskel ne l'ouvre pas ; il faut lancer l'application puis passer par Importer. — « When I double-click or right-click Open .piskel files, nothing happens. »
- **R0217** (Aseprite, 2026-08-07) : La version Steam Linux n'installe ni type MIME, ni icône, ni vignettes ; les .aseprite ne sont pas reconnus. — « Linux Steam build has no mimetype/icon/thumbnailer »

### réutiliser une image : cels liés, instances, scènes

Thème : animation-timeline · 6 lignes · 2 outils · transposable « oui » : 100 %

Outils : Aseprite, Piskel. Familles : pixel-bureau, pixel-web.

- **R0090** (Aseprite, 2021-10-26) : Un cel lié partage tout ; on voudrait réutiliser l'image en gardant une position propre par frame (à la manière d'images clés). — « be able to offset the position of linked cels in an individual manner »
- **R1347** (Piskel, 2019-06-10) : Pour une animation aller-retour, impossible de rendre les images du retour liées à celles de l'aller. — « have references so that if I change 1 the other equivalent is changed »
- **R1345** (Aseprite, 2019-10-02) : Des cels liés partagent aussi leur position : impossible de garder le même dessin avec un petit décalage par image. — « Looking at 50 frames with the same head bobbing about a few pixels. »

### Steam : client obligatoire, licence, statut « en jeu »

Thème : plateforme-installation · 6 lignes · 2 outils · transposable « oui » : 33 %

Outils : Aseprite, Resprite. Familles : pixel-bureau, pixel-tablette.

- **R0412** (Aseprite, 2026-08-08) : Utiliser l'outil sur une machine pendant qu'on joue sur une autre déclenche le conflit de licence Steam ; il ne faut pas acheter d'outils sur Steam. — « ゲームしながら別のマシンで使おうとするとライセンスに引っかかる »
- **R0849** (Resprite, 2025-08-16) : La version de bureau n'existe que sur Steam ; souhait d'une version hors Steam. — « I wish they had a non-steam version »
- **R0222** (Aseprite, 2024-02-15) : Steam affiche Aseprite comme jeu en cours, ce qui gêne OBS et Unity. — « Steam not detecting when Aseprite is open via the Unity Game Engine »

### vues de contrôle : auxiliaire, miroir, rotation

Thème : interface-ergonomie · 6 lignes · 2 outils · transposable « oui » : 50 %

Outils : Aseprite, Resprite. Familles : pixel-bureau, pixel-tablette.

- **R0330** (Aseprite, 2025-09-21) : On ne peut pas faire pivoter la vue librement ; seules des rotations de 90/180° du sprite via les menus, avec en plus des couleurs déformées au dézoom. — « крутить рисунок никак иначе кроме 90 и 180 градусов »
- **R0843** (Resprite, 2023-11-05) : Pas de rotation de la toile à deux doigts. — « Could you please allow me to rotate the campus itself with two fingers? »
- **R0247** (Aseprite, 2026-10-15) : Il y a un aperçu mais pas de vue auxiliaire pour poser une image de référence et y prélever des couleurs, ce qui rallonge le travail de couleur. — « 有预览视图居然没有辅助视图 »

### export vidéo : dépendance à un FFmpeg externe

Thème : export · 5 lignes · 2 outils · transposable « oui » : 40 %

Outils : Krita, Pixelorama. Familles : pixel-bureau.

- **R0471** (Pixelorama, 2026-06-15) : Exporter en MP4 exige de télécharger FFmpeg à part et de renseigner son chemin dans les préférences ; sur Steam Linux l'export FFmpeg ne marche pas (#1409). — « used by pixelorama to export video related formats »
- **R0615** (Krita, 2026) : Le FFmpeg intégré depuis la 5.2 ne couvre que WebM, Matroska et OGG ; le GIF passe encore par l'installation manuelle de FFmpeg et le paramétrage de son chemin.
- **R1311** (Krita, 2026-02-10) : Le FFmpeg fourni avec Krita échoue sur les vidéos haute résolution et les chemins en caractères CJK. — « FFmpeg bundled in Krita fails to export high resolution videos and doesn't support CJK path »

### extensions : fragiles, introuvables ou palliant des manques

Thème : extensibilite-scripts · 5 lignes · 2 outils · transposable « oui » : 80 %

Outils : Aseprite, Aseprite (extension tierce). Familles : pixel-bureau, transversal.

- **R0213** (Aseprite, 2025-09-09) : Les extensions disparaissent du menu sans chemin valide, les liens symboliques sont ignorés et l'installation n'est pas exposée à l'API. — « Aseprite does ignore/not recognize symlinks in the extension folder. »
- **R0451** (Aseprite (extension tierce), 2026-03-24) : Une extension appelant curl échoue sous Linux/Steam : syntaxe Windows, fichiers temporaires relatifs non inscriptibles, LD_LIBRARY_PATH écrasé par Steam. — « Steam overrides LD\_LIBRARY\_PATH with its own older libraries »
- **R0450** (Aseprite, 2024-02-11) : Les extensions semblent combler les manques mais augmentent la difficulté d'apprentissage ; Pixel Studio jugé plus complet. — « 看似是弥补了缺点，实际上增加了上手难度 »

### fenêtre et interface : bugs propres au système

Thème : stabilite-performance · 5 lignes · 2 outils · transposable « oui » : 0 %

Outils : Aseprite, PixiEditor. Familles : pixel-bureau.

- **R0284** (Aseprite, 2023-04-19) : Avec un fond noir, l'écran se met à scintiller et le scintillement persiste après fermeture d'Aseprite jusqu'au redémarrage du PC. — « after the screen flickering starts, i close Aseprite and the flickering continues »
- **R0528** (PixiEditor, 2025-08-04) : Sous Windows, le contenu de la fenêtre glisse et les zones cliquables sont décalées par rapport aux boutons. — « The window is glitchy and GUI elements are off-set »
- **R0018** (Aseprite, 2025-06-18) : Le maximiser/redimensionner de la fenêtre n'est pas fiable sous Linux et ne garde pas l'image centrée. — « Maximizing is not reliable »

### formats animés hors GIF : APNG, WebP, AVIF

Thème : export · 5 lignes · 2 outils · transposable « oui » : 100 %

Outils : Aseprite, VHS. Familles : pixel-bureau, ascii-terminal.

- **R1306** (VHS, 2022-10-27) : Le GIF est bien plus lourd que le WebP équivalent (171 Ko contre 13 Ko) et l'outil ne propose pas de WebP. — « the same as WebP was just 13 KB »
- **R1303** (Aseprite, 2021-01-24) : La boîte d'export indique que le WebP ne gère pas l'alpha, alors que le format le permet depuis 2012. — « Acording to the Aseprite save dialog webp does not support alpha channel transparency. »
- **R1307** (VHS, 2025-12-08) : Le GIF a une compression horrible ; l'utilisateur veut AVIF comme sortie animée moderne. — « I think GIF has been a mistake. »

### groupes de calques : absents, opacité, déplacement

Thème : calques · 5 lignes · 2 outils · transposable « oui » : 100 %

Outils : Aseprite, Pyxel Edit. Familles : pixel-bureau.

- **R0303** (Aseprite, 2025-12-21) : Un groupe de calques ne peut pas recevoir d'opacité globale ; un autre utilisateur réclame modes de fusion et opacité pour les groupes. — « 图层组不能整体调透明度 »
- **R0585** (Pyxel Edit, 2014-08-03) : Pas de groupes ou dossiers de calques. (ancien) — « Layer grouping »
- **R0087** (Aseprite, 2019-08-03) : Les groupes imbriqués se lisent mal dans la timeline (pas d'indentation de couleur). — « Request: Indent Colors for Nested Colored Layers »

### lecture et aperçu : contrôles (pause, section, options)

Thème : animation-timeline · 5 lignes · 2 outils · transposable « oui » : 100 %

Outils : Piskel, Aseprite. Familles : pixel-web, pixel-bureau.

- **R1355** (Aseprite, 2017-09-01) : Les options de lecture (Play All Frames…) sont dans un menu contextuel caché du bouton Play, introuvable même pour un habitué. — « I spent about twenty minutes the other day re-finding the context menu »
- **R1357** (Piskel, 2016-05-31) : Impossible de prévisualiser seulement une portion de l'animation ; il faut tout regarder. — « You will not have to watch the entire animation »
- **R1358** (Piskel, 2014-12-15) : L'aperçu animé tourne en permanence et ne pouvait pas être mis en pause. — « It makes it hard to concentrate. »

### lenteur progressive au fil de la session

Thème : stabilite-performance · 5 lignes · 2 outils · transposable « oui » : 80 %

Outils : Aseprite, Icy Draw. Familles : pixel-bureau, ascii-bureau.

- **R0967** (Icy Draw, 2025-03-19) : Après environ une heure d'utilisation, l'interface et le canevas cessent de se rafraîchir (Ctrl+S marche encore), et il faut forcer la fermeture ; rien dans le journal. — « After about one hour of regular use, Icy Draw will stop updating visually »
- **R0283** (Aseprite, 2023-01-30) : Sur Mac en 1.3, l'application ralentit au fil de la session jusqu'à devenir quasi inutilisable après ~2 h ; la 1.2 allait bien mais la 1.3 est indispensable pour les tuiles. — « After ~2 hours open, it's close to unusable. »
- **R0189** (Aseprite, 2024-11-20) : Après deux ou trois heures, le canevas et le curseur deviennent de plus en plus lents jusqu'à rendre le travail impossible (macOS). — « canvas movements and cursor actions become progressively slower »

### terminal : environnement, défilement et état à la sortie

Thème : plateforme-installation · 5 lignes · 2 outils · transposable « oui » : 0 %

Outils : Durdraw, fetch (areofyl). Familles : ascii-terminal.

- **R1007** (Durdraw, 2026-09-22) : Sous macOS 26 (Homebrew), Durdraw plante au démarrage si $TERM n'est pas xterm-256color dans iTerm2, ou si LANG est en ISO-8859-1, même avec l'option --cp437. — « Error at startup with LANG set to en_US.ISO-8859-1 »
- **R1212** (fetch (areofyl), 2026-08-17) : L'animation du logo 3D ne s'affiche pas sans droits administrateur. — « animation doesn't show without sudo »
- **R1433** (Durdraw, 2023-02-28) : Sous macOS, Terminal.app gère mal l'ANSI étendu utilisé par Durdraw.

### timeline : vignettes et vue d'ensemble

Thème : animation-timeline · 5 lignes · 2 outils · transposable « oui » : 100 %

Outils : Aseprite, Resprite. Familles : pixel-bureau, pixel-tablette.

- **R0370** (Aseprite, 2023-02-10) : Pyxel Edit permet de voir toutes les frames alignées ; cette vue d'ensemble manque gravement à Aseprite pour l'animation lourde. — « ability to see all your frames lined up (an overview) is something Aseprite seriously lacks »
- **R0838** (Resprite, 2023-11-28) : Pas de vignettes pour les images/cels et pas d'inversion de l'ordre des images sélectionnées. — « Please add: thumbnails for frames / cels. »
- **R1351** (Aseprite, 2026-01-25) : Avec beaucoup de calques et d'images, la timeline devient difficile à parcourir et prend trop de place. — « scrolling through the timeline gets a bit difficult »

### aimantation, alignement et centrage

Thème : selection-transformation · 4 lignes · 2 outils · transposable « oui » : 75 %

Outils : Aseprite, PixiEditor. Familles : pixel-bureau.

- **R0073** (Aseprite, 2022-03-15) : L'aimantation à la grille laisse une case non peinte, décale d'une case avec Maj, ou s'active alors qu'elle est désactivée. — « it leaves 1 square unpainted »
- **R0515** (PixiEditor, 2026-04-03) : L'aimantation (snapping) gêne en permanence. — « You will hate snapping. »
- **R0327** (Aseprite, 2022-06-19) : Aucun outil pour centrer le sprite dans la toile ni pour aligner des objets (pas de règles ni de guides). — « missing many simple functions such as centralizing your sprite »

### caractères parasites ou réinterprétés dans le texte

Thème : fidelite-texte · 4 lignes · 2 outils · transposable « oui » : 50 %

Outils : asciiflow, MonoSketch. Familles : ascii-web.

- **R1111** (asciiflow, 2021-03-26) : Après avoir copié et déplacé des formes, des caractères parasites invisibles restent sur la grille et abîment l'export, alors que l'écran semble correct. — « My diagram looks great on screen but when I try to export it gets mangled »
- **R1129** (MonoSketch, 2026-03-11) : Les retours à la ligne d'une zone de texte disparaissent au hasard en quittant la zone ou en collant un texte multiligne (Firefox). — « Line breaks within text boxes are being unexpectedly removed or "smushed" together »
- **R1117** (asciiflow, 2016-01-06) : Une lettre « v » tapée dans une boîte était réinterprétée comme pointe de flèche et devenait « ^ » à la réouverture. — « the v get transformed into ^ »

### fusionner des calques : sélection, groupes, types

Thème : calques · 4 lignes · 2 outils · transposable « oui » : 75 %

Outils : Aseprite, Krita (extension ANSI tierce). Familles : pixel-bureau.

- **R0310** (Aseprite, 2024-03-04) : Impossible de fusionner les calques sélectionnés : il faut « fusionner vers le bas » un par un ou masquer les autres et « fusionner visibles ». — « You have no way to merge selected layers »
- **R1495** (Krita (extension ANSI tierce), 2026-06-10) : Dans une extension Krita, impossible de fusionner des calques ANSI avec des calques de peinture.
- **R0311** (Aseprite, 2026-02-26) : Il manque des petites fonctions de confort comme fusionner un groupe de calques ou verrouiller les pixels transparents d'un calque. — « being able to merge a group of layers or being able to lock transparent pixels »

### GIF : délais courts ralentis par les lecteurs

Thème : export · 4 lignes · 2 outils · transposable « oui » : 100 %

Outils : Aseprite, Krita. Familles : pixel-bureau.

- **R1219** (Aseprite, 2017-06-06) : Après export GIF, les images réglées sous 20 ms s'affichent beaucoup plus longtemps (100-200 ms) qu'en prévisualisation dans l'éditeur. — « the frames with <20ms looked much longer for some reason »
- **R0616** (Krita, 2019) : À plus de 50 fps, le GIF ne peut pas représenter les délais (pas de 10 ms) : la lecture devient irrégulière sans aucun avertissement. (ancien) — « When rendering gif in fps > 50, the export dialog should show a warning »
- **R1220** (Aseprite, 2017-08-31) : Une animation à 15 ms par image paraît se traîner et floue dans la visionneuse photo de Windows, et pire une fois postée sur les réseaux. — « it moves like a snail and is quite fuzzy »

### GIF : images précédentes non effacées (disposition)

Thème : export · 4 lignes · 2 outils · transposable « oui » : 100 %

Outils : Aseprite, PixiEditor. Familles : pixel-bureau.

- **R1274** (Aseprite, 2025-06-12) : Avec un fond semi-transparent, le GIF conserve l'image précédente au lieu de l'effacer (traînées). — « GIF animation keeps the previous frame when the background is semi-transparent »
- **R0536** (PixiEditor, 2026-07-07) : Certains GIF exportés clignotent, des zones devenant entièrement transparentes. — « Rendered gifs flicker »
- **R1275** (Aseprite, 2025-04-23) : Un sprite RGB avec pixels translucides produit un GIF dont les images ne sont pas correctement effacées. — « the gif generated on export does not properly dispose of frames »

### image de référence : déplacer, redimensionner, manipuler

Thème : calques · 4 lignes · 2 outils · transposable « oui » : 100 %

Outils : Aseprite, Moebius. Familles : pixel-bureau, ascii-bureau.

- **R0081** (Aseprite, 2016-11-07) : Le calque de référence ne pivote pas, ne garde pas ses couleurs RVB dans un sprite indexé, ne se redimensionne pas facilement et n'est pas lié à un fichier externe. — « Would be /really/ nice to be able to rotate the reference image, too! »
- **R0922** (Moebius, 2025-09-14) : L'image de référence reste collée en haut du canevas, impossible à déplacer, ce qui la rend presque inutile sur les grands canevas collaboratifs. — « Currently, they're stuck at the top of the canvas »
- **R0317** (Aseprite, 2019-05-18) : On ne peut pas toucher aux calques de référence ; coller une image comme référence la déforme si elle est plus petite que la toile (ancien). — « You can't so much as touch reference layers which is extremely inconvenient »

### indexé : conversion RVB vers indexé fausse

Thème : couleur-palette · 4 lignes · 2 outils · transposable « oui » : 0 %

Outils : Aseprite, GraphicsGale. Familles : pixel-bureau.

- **R0119** (Aseprite, 2018-11-04) : Convertir en indexé choisit parfois une mauvaise entrée même quand la couleur exacte existe, et peut avaler les gris très sombres en transparent. — « the colors chosen aren’t always the correct ones even if they exist in the palette »
- **R0592** (GraphicsGale, 2021-12-17) : Convertir en 256 couleurs avec tramage corrompt la palette. (ancien) — « causes the palette to become corrupted »
- **R1259** (Aseprite, 2024-03-10) : La méthode Octree par défaut privilégie les entrées du bas de palette et donne des couleurs complètement fausses au passage en indexé. — « This causes some colors ending up completely wrong whenever switching from RGB to Indexed »

### lecture en terminal : dernière image, délais, sortie

Thème : animation-timeline · 4 lignes · 2 outils · transposable « oui » : 75 %

Outils : Durdraw, asciicast2gif. Familles : ascii-terminal.

- **R1157** (Durdraw, 2024-05-24) : Les animations .dur ne se lisent que dans Durdraw, qui exige au moins 80 colonnes, ce qui empêche d'agrandir la police pour les filmer. — « .dur animations must be viewed in Durdraw, which cannot be viewed in a terminal narrower »
- **R1182** (asciicast2gif, 2020-11-05) : Demande d'une pause sur la dernière frame du GIF avant de boucler. — « Option to add a delay to the last frame »
- **R1556** (Durdraw, 2024-05-15) : Pour jouer une animation à la connexion, on veut tenir la dernière image et un effacement optionnel. — « I use durdraw -p to play a file when I log into my machine »

### panneaux disparus, fermés seuls ou à remettre par défaut

Thème : interface-ergonomie · 4 lignes · 2 outils · transposable « oui » : 100 %

Outils : Aseprite, Pixquare. Familles : pixel-bureau, pixel-tablette.

- **R0011** (Aseprite, 2017-10-24) : La fenêtre de choix de couleur disparaît dès que la souris en sort par mégarde, même en plein réglage d'un curseur ou d'une valeur hexa. — « I consistently move my mouse off of the color selection panel on accident »
- **R0822** (Pixquare, 2025-11-11) : Le panneau ouvert en dernier ne passe pas devant les autres : il faut fermer un menu pour en voir un autre. — « Sometimes it’s annoying to have to close X menu because it’s always behind Y. »
- **R0012** (Aseprite, 2020-12-08) : Un raccourci pressé par erreur masque la timeline/les calques et le débutant ne sait pas comment les faire revenir. — « I accidentally pressed something on my keyboard and the layer bar disappeared. »

### pelure d'oignon : boucle fin / début

Thème : animation-timeline · 4 lignes · 2 outils · transposable « oui » : 100 %

Outils : Aseprite, Krita. Familles : pixel-bureau.

- **R0619** (Krita, 2025-10-20) : L'onion skin ne boucle pas : sur la dernière frame on ne voit pas la première, utile pour raccorder une boucle. — « Request: Onion skin loop »
- **R1379** (Aseprite, 2017-01-06) : Les marqueurs de plage de pelure dans la timeline débordent du tag au lieu de boucler visuellement. — « the onionskin markers on the timeline graph don't display this correctly! »
- **R1378** (Aseprite, 2023-03-08) : L'option « boucler dans les images du tag » de la pelure a cessé de fonctionner en 1.3. — « The onion skin option "Loop through tag frames" has stopped working recently. »

### réordonner les calques : glisser imprécis, clavier

Thème : calques · 4 lignes · 2 outils · transposable « oui » : 100 %

Outils : Aseprite, Piskel. Familles : pixel-bureau, pixel-web.

- **R0304** (Aseprite, 2025-12-21) : On ne peut pas déplacer un calque en le saisissant : il faut viser son bord ; Maj sélectionne un seul calque au lieu d'une plage. — « 为什么按住shift不是范围选择而是单选 »
- **R0739** (Piskel, 2020-07-09) : Un nouveau calque ou une nouvelle image s'insère toujours au-dessus de la sélection, ce qui oblige à réordonner à chaque fois.
- **R0305** (Aseprite, 2025-02-25) : La zone cliquable pour déplacer calques ou couleurs de palette est minuscule ; glisser sur l'élément fait une multisélection. — « The clickable area to move palette colors or layers is extremely tiny for no reason. »

### timeline : nommer, verrouiller ou inverser des images

Thème : animation-timeline · 4 lignes · 2 outils · transposable « oui » : 100 %

Outils : Aseprite, ASCII Motion. Familles : pixel-bureau, ascii-web.

- **R1085** (ASCII Motion, 2026-04-13) : La boîte de dialogue « Renommer » d'un bloc de frames dans la timeline se ferme et annule l'édition dès qu'on clique dedans, y compris dans le champ texte. — « Clicking anywhere in it, including in the text input field or buttons, closes the dialog »
- **R0377** (Aseprite, 2022-10-09) : Il manque l'inversion de l'ordre des frames et la copie des frames sélectionnées directement sur un nouveau calque (ancien). — « не хватает инверсии кадров и копирования выделенных кадров сразу на новый слой »
- **R0108** (Aseprite, 2026-02-02) : On ne peut pas nommer une frame ou un cel, ni attacher des notes ou couleurs aux numéros de frame. — « Request: frame name & cel name »

### ANSI et animations texte : lecture hors éditeur (Discord, navigateur)

Thème : fidelite-texte · 3 lignes · 2 outils · transposable « oui » : 100 %

Outils : ascii.rest, Asciline. Familles : ascii-web.

- **R1198** (Asciline, 2026-06-15) : Les navigateurs ne lisent pas les .ans dans un canvas sans Ansilove.js ou xterm.js ; il manque un format vidéo natif issu de l'ANSI. — « web browsers don't natively support .ans inside <canvas> without Ansilove.js or Xterm.js hacks »
- **R1191** (ascii.rest, 2026-10-07) : Dans environ la moitié des animations, les lignes s'affichent dans le désordre chez ce lecteur. — « the rows are shuffled here for about a half of those animations »
- **R1192** (ascii.rest, 2026-10-07) : Spinners et barres de progression tremblent dès que leur largeur change. — « Your spinners page is vibrating extremely angrily »

### dessiner sur le mauvais calque (calque courant peu visible)

Thème : calques · 3 lignes · 2 outils · transposable « oui » : 100 %

Outils : Aseprite, PixiEditor. Familles : pixel-bureau.

- **R0513** (PixiEditor, 2026-06-14) : Coller crée toujours un nouveau calque et le logiciel change de calque tout seul ; l'utilisateur doit vérifier sans cesse où il dessine. — « everything constantly breaks by automatically CHANGING BETWEEN LAYERS! »
- **R0307** (Aseprite, 2026-05-19) : Rien ne signale clairement qu'on dessine sur le mauvais calque, surtout en animation. — « it doesn't give you an easier-to-notice indicator that you're on a wrong layer. »
- **R0308** (Aseprite, 2026-10-16) : Les sélections et calques font très facilement dessiner au mauvais endroit. — « 最恶心的框选和极易画错的图层 »

### export difficile à trouver

Thème : export · 3 lignes · 2 outils · transposable « oui » : 100 %

Outils : MonoSketch, Aseprite. Familles : ascii-web, pixel-bureau.

- **R1130** (MonoSketch, 2026-05-06) : Le raccourci Cmd+Maj+C est déjà pris par le navigateur et aucun bouton visible ne permet de copier le texte : l'utilisateur ne peut pas sortir son dessin. — « I can't get the the drawn diagram out of the tool for use elsewhere »
- **R0394** (Aseprite, 2024-06-28) : L'utilisateur n'arrive tout simplement pas à exporter ses fichiers. — « I can't export files. Broken software. »
- **R1537** (MonoSketch, 2026-02-14) : L'export est difficile à trouver ; un utilisateur ne voit pas comment copier son dessin. — « feedback around export visibility »

### filet de sécurité : versions, corbeille, cloud

Thème : perte-de-donnees · 3 lignes · 2 outils · transposable « oui » : 67 %

Outils : Aseprite, Procreate. Familles : pixel-bureau, pixel-tablette.

- **R0293** (Aseprite, 2024-02-02) : Aucune option de sauvegarde de secours/versionnée : si l'on supprime ou fusionne par erreur puis enregistre, tout est perdu. — « 存档功能没有给额外的存档备份选项 »
- **R0897** (Procreate, 2024-06-19) : Pas de dossier « supprimés récemment » pour récupérer une œuvre effacée par erreur. — « Was mir ganz extrem fehlt, ist ein „zuletzt gelöscht“ Ordner! »
- **R0297** (Aseprite, 2026-02-13) : Pas de sauvegarde cloud Steam (ni pour les fichiers ni pour les réglages). — « No steam cloudsaves. »

### GIF : bouclage et image de fin doublée

Thème : export · 3 lignes · 2 outils · transposable « oui » : 100 %

Outils : Aseprite, agg. Familles : pixel-bureau, ascii-terminal.

- **R1244** (Aseprite, 2026-07-08) : Exporter en GIF une boucle qui n'est pas la dernière de la timeline ajoute une image de maintien en double, créant un à-coup. — « leads to an unintended duplicate hold frame »
- **R1166** (agg, 2023-04-03) : Les GIF générés ne bouclaient plus quelle que soit l'option ; il fallait repasser par ImageMagick. — « I needed to use ImageMagick (`mogrify -loop 0 <gif>`) to add looping »
- **R0153** (Aseprite, 2026-07-08) : Une boucle qui n'est pas la dernière de la timeline exporte en GIF avec une frame tenue en trop. — « will encounter a painfully obvious duplicate frame at the end of the animation loop »

### opération de calque qui détruit le contenu d'un autre

Thème : calques · 3 lignes · 2 outils · transposable « oui » : 100 %

Outils : Aseprite, Pixilart. Familles : pixel-bureau, pixel-tablette.

- **R0079** (Aseprite, 2026-02-01) : Fusionner, coller ou masquer un calque supprime parfois le contenu d'un autre calque (calque inférieur, calque caché). — « Merging layers deletes lower layer »
- **R0796** (Pixilart, 2024-11-14) : Supprimer ou fusionner un calque sur une image modifie toutes les images de l'animation et mélange leur contenu. — « deleting a layer from one frame acts as if it’s global »
- **R0306** (Aseprite, 2026-05-14) : Déplacer les calques écrase parfois un calque, sélectionne le mauvais, ou refuse de passer au-dessus d'un autre. — « Often than not moving the layers around doesn't really do what you think it does. »

### polices TheDraw (TDF)

Thème : typo-glyphes-caracteres · 3 lignes · 2 outils · transposable « oui » : 33 %

Outils : Moebius, Icy Draw. Familles : ascii-bureau.

- **R0917** (Moebius, 2023-11-06) : Pour poser du texte en police TheDraw, l'artiste doit exporter son fichier vers TheDraw (DOS), y ajouter les lettres, puis revenir : il voudrait tout faire au même endroit. — « I end up having to import my files into TheDraw just to put the fonts »
- **R0966** (Icy Draw, 2026-09-30) : La liste des polices TDF est encombrée par chaque variante de couleur d'une même police (Acidscape1C, 1G, 1P…) ; l'utilisateur veut les regrouper en une entrée dépliable. — « It would be cool if I could group fonts in the tdf-font-selection dialog. »
- **R1511** (Moebius, 2019) : Demande des polices TheDraw, refusée par un membre du projet. — « they serve no purpose »

### Wayland non pris en charge

Thème : plateforme-installation · 3 lignes · 2 outils · transposable « oui » : 0 %

Outils : Aseprite, LibreSprite. Familles : pixel-bureau.

- **R0494** (LibreSprite, 2024-03-27) : Sous Linux Wayland, LibreSprite (SDL) pose problème ; un utilisateur est passé à Pixelorama pour cette raison. — « sdl fails to initialize on wayland »
- **R0216** (Aseprite, 2022-07-30) : Pas de support Wayland natif : plantage sans XWayland, déchirement et mise à l'échelle fractionnaire floue. — « Ubuntu 26.04 LTS coming out in 2 months will be Wayland ONLY »
- **R0419** (Aseprite, 2026-05-23) : Le glisser-déposer entre applications X (Aseprite) et Wayland ne fonctionne pas sous Linux Mint. — « drag and drop between X applications (e.g. Aseprite or DaVinci) and Wayland applications doesn't work »

### clic droit : couleur de fond ou gomme

Thème : outils-dessin · 2 lignes · 2 outils · transposable « oui » : 100 %

Outils : Icy Draw, PabloDraw. Familles : ascii-bureau.

- **R0978** (Icy Draw, 2025-01-17) : Dans Icy Draw, le clic droit ne dessine pas avec la couleur de fond, contrairement à Moebius et à la plupart des logiciels de pixel art, ce qui fait perdre du temps. — « This is how it works in moebius and in most pixel art paint programs. »
- **R0990** (PabloDraw, 2023-07-19) : En mode dessin, on ne peut gommer qu'en maintenant Maj ; l'utilisateur veut le clic droit. — « allow use of right mouse button to erase drawing mode »

### couleur de fond du caractère : sans effet ou non inversable

Thème : couleur-palette · 2 lignes · 2 outils · transposable « oui » : 50 %

Outils : Playscii, Monodraw. Familles : ascii-bureau.

- **R1213** (Playscii, 2023-06-08) : Changer la couleur de fond n'avait aucun effet, elle restait noire. — « when I tried to make the background color another color, it didn't change »
- **R1482** (Monodraw, 2022-12-10) : Impossible d'inverser la couleur de la police et celle du fond.

### dessin et animation raccordés sur les bords (mode tuile)

Thème : animation-timeline · 2 lignes · 2 outils · transposable « oui » : 0 %

Outils : Pixel Composer, Piskel. Familles : pixel-bureau, pixel-web.

- **R0654** (Pixel Composer, 2024-12-16) : Les nœuds (particules notamment) ne passent pas d'un bord à l'autre de la toile : impossible de faire une animation qui se raccorde sur les côtés. — « if I am supposed to work on animations that connect to the sides »
- **R0753** (Piskel, 2024-10-07) : En dessinant une tuile, le trait s'arrête net au bord ; pas de mode qui reporte le dessin de l'autre côté.

### dessiner au clavier sans souris

Thème : raccourcis-entrees · 2 lignes · 2 outils · transposable « oui » : 50 %

Outils : Aseprite, asciiflow. Familles : pixel-bureau, ascii-web.

- **R0030** (Aseprite, 2014-08-20) : Impossible de déplacer le curseur de dessin aux flèches et de poser des pixels au clavier, utile pour les motifs réguliers (et sur Steam Deck). — « move the brush (and other tools) with keyboard arrow keys »
- **R1125** (asciiflow, 2025-04-03) : Pas de raccourcis clavier façon vim pour dessiner sans quitter le clavier. — « I just wish they had vim keybindings. »

### dessiner pendant la lecture

Thème : animation-timeline · 2 lignes · 2 outils · transposable « oui » : 100 %

Outils : Aseprite, Durdraw. Familles : pixel-bureau, ascii-terminal.

- **R1155** (Durdraw, 2024-06-09) : Les modifications faites pendant la lecture d'une animation s'appliquent à toutes les frames de la plage, sans que ce soit documenté ; l'ajout de ligne y échouait. — « edits made while an animation is playing are applied to all frames »
- **R0061** (Aseprite, 2016-11-07) : On ne peut pas dessiner pendant que l'animation tourne (fonction vue dans GameMaker Studio 2) pour tracer des effets ou des guides. — « I think it may be useful to create effects/explosion or animation guides. »

### droite à gauche : texte et dessin inversés

Thème : accessibilite · 2 lignes · 2 outils · transposable « oui » : 100 %

Outils : Aseprite, Ascii Draw (GNOME). Familles : pixel-bureau, ascii-bureau.

- **R1017** (Ascii Draw (GNOME), 2023-08-21) : Avec un système anglais/arabe (droite à gauche), le dessin à la souris apparaissait du côté opposé au curseur ; après correctif, les flèches < > restaient inversées. — « it is drawing on the opposite side »
- **R0207** (Aseprite, 2025-01-17) : Le nouvel outil texte a cassé l'arabe : lettres non liées et ordre gauche-droite. — « typing in Arabic no longer works. It's displayed unconnected and from LTR. »

### durée totale et compteurs non affichés

Thème : animation-timeline · 2 lignes · 2 outils · transposable « oui » : 100 %

Outils : Aseprite, Procreate Dreams. Familles : pixel-bureau, pixel-tablette.

- **R0900** (Procreate Dreams, 2024-01-05) : Impossible de connaître la durée d'exposition d'un dessin sans compter les images, et la pelure d'oignon compte toutes les images au lieu des seuls dessins. — « impossible de connaître le temps d’exposition d’un dessin sans compter soi même »
- **R0107** (Aseprite, 2025-11-10) : On ne voit pas la durée totale de l'animation en comptant les répétitions de tags, ni le nombre de frames sélectionnées. — « How to see full animation duration, including loop time »

### démo et comparaison attendues à la présentation

Thème : documentation-aide · 2 lignes · 2 outils · transposable « oui » : 100 %

Outils : Éditeur textmode web (r/textmode, 2026-05), ascdraw. Familles : ascii-web, ascii-terminal.

- **R1538** (Éditeur textmode web (r/textmode, 2026-05), 2026-05-25) : À la présentation d'un nouvel éditeur, on demande d'abord où il en est par rapport à REXPaint. — « What is the current feature parity with REXPaint? »
- **R1542** (ascdraw, 2026-07-23) : On attend un GIF de démonstration dans le README. — « If you can record some gif and embed it in the README.md, it'd be better »

### export de l'animation en données (durées, images en texte)

Thème : export · 2 lignes · 2 outils · transposable « oui » : 100 %

Outils : asciimation (octobanana), Aseprite. Familles : ascii-terminal, pixel-bureau.

- **R1204** (asciimation (octobanana), 2021-01-15) : Un animateur range ses frames en fichiers texte séparés et voudrait que l'outil les lise ou les exporte ainsi pour les rejouer en JavaScript. — « I collect these into standalone text files though. »
- **R1331** (Aseprite, 2017-01-07) : Pour réutiliser un GIF ailleurs, il faut relever à la main la durée de chacune des 50+ images. — « it becomes a bit of a nightmare to go through them 1 by 1 »

### opacité : semi-transparence absente ou incohérente

Thème : couleur-palette · 2 lignes · 2 outils · transposable « oui » : 50 %

Outils : Aseprite, Piskel. Familles : pixel-bureau, pixel-web.

- **R0362** (Aseprite, 2024-01-09) : L'opacité semble cassée : elle donne soit la couleur la plus sombre soit la plus claire ; il faut créer une couleur de palette par nuance. — « opacity is completely broken »
- **R0744** (Piskel, 2017-02-06) : On ne peut dessiner qu'en pixels opaques ou totalement transparents, pas en semi-transparence.

### polices : import et sélecteur qui plantent

Thème : fidelite-texte · 2 lignes · 2 outils · transposable « oui » : 100 %

Outils : Aseprite, Glyph Drawing Club. Familles : pixel-bureau, ascii-web.

- **R0208** (Aseprite, 2025-10-25) : Ouvrir la sélection de police avec une très grande police installée ou une taille invalide fait planter l'appli. — « Crash after pressing text tool's font selection field with new huge font installed »
- **R1150** (Glyph Drawing Club, 2019-01-28) : Glisser-déposer une police sous Chrome/Windows provoque une erreur JavaScript. — « Chrome & Windows when trying to drag and drop a font gives Uncaught TypeError »

### pot de peinture : contours diagonaux et fuites

Thème : outils-dessin · 2 lignes · 2 outils · transposable « oui » : 50 %

Outils : Photopea, Icy Draw. Familles : pixel-web, ascii-bureau.

- **R0971** (Icy Draw, 2025-02-17) : Sur un calque avec transparence, le pot de peinture remplit tout le calque au lieu de la forme fermée dont les bords se touchent en diagonale. — « it fills the entirety of the layer, not just the part with the enclosed shape »
- **R0787** (Photopea, 2019-05-31) : Le pot de peinture ne considère pas comme fermé un contour fait de pixels qui ne se touchent qu'en diagonale.

### sélection : taille fixe ou taille affichée fausse

Thème : selection-transformation · 2 lignes · 2 outils · transposable « oui » : 100 %

Outils : Aseprite, Piskel. Familles : pixel-bureau, pixel-web.

- **R0074** (Aseprite, 2022-04-11) : Impossible de fixer la taille d'une sélection à des dimensions précises. — « Set selection to fixed size »
- **R0752** (Piskel, 2024-04-15) : L'indicateur de largeur/hauteur de la sélection rectangulaire ne correspond pas aux dimensions réelles.

### timeline : nouvel élément placé sur la mauvaise image

Thème : animation-timeline · 2 lignes · 2 outils · transposable « oui » : 100 %

Outils : PixiEditor, ASCII Motion. Familles : pixel-bureau, ascii-web.

- **R0537** (PixiEditor, 2026-03-15) : Ajouter une frame pendant qu'une forme n'est pas validée place la forme dans la mauvaise frame. — « Adding and duplicating frames while creating new shapes is confusing »
- **R1554** (ASCII Motion, 2026-10-06) : Un nouveau calque doit commencer à la première image.

### gestion des couleurs : rendu différent ailleurs (profils ICC)

Thème : couleur-palette · 9 lignes · 1 outil · transposable « oui » : 89 %

Outils : Aseprite. Familles : pixel-bureau.

- **R1412** (Aseprite, 2025-07-23) : Le profil sRGB n'est plus proposé comme espace de travail sur macOS 15.5 ; les couleurs ne ressemblent plus à avant. — « I noticed that colors in Aseprite look different than they used to »
- **R1411** (Aseprite, 2024-07-24) : Le PNG exporté montre d'autres couleurs dans d'autres visionneuses après un changement de profil d'écran macOS. — « An artist noticed color differences in a png image created using "Export As". »
- **R1413** (Aseprite, 2025-08-06) : Une image Display P3 s'affiche différemment dans Aseprite 1.3.14 que dans les autres logiciels et la 1.2.40. — « Color differences may be noticeable in the editor compared to other image software »

### palette : ajouter, modifier, réduire, couleurs récentes

Thème : couleur-palette · 8 lignes · 1 outil · transposable « oui » : 62 %

Outils : Aseprite. Familles : pixel-bureau.

- **R0350** (Aseprite, 2026-10-01) : Pour créer une couleur il faut glisser dans une zone vide de la palette, ce que personne ne devine ; impossible de dupliquer une couleur sans en écraser une. — « 新建颜色需要拖拽空白区域，谁能猜到 »
- **R0351** (Aseprite, 2025-03-15) : Animation astucieuse mais flux pénible : édition et calques basiques manquants, gestion de palette incompréhensible. — « the palette management is incomprehensible »
- **R0356** (Aseprite, 2026-02-06) : L'utilisateur ne trouve pas de palette des couleurs récemment utilisées, ni de guide qui l'explique. — « Где палитра ранее использованных цветов? »

### tuiles et tilemaps : organisation et bugs

Thème : outils-dessin · 8 lignes · 1 outil · transposable « oui » : 50 %

Outils : Aseprite. Familles : pixel-bureau.

- **R0348** (Aseprite, 2025-08-28) : Organiser les tuiles dans la palette de tuiles est difficile car elle suit une grille rigide ; l'utilisateur refait une image organisée à part. — « it follows a rigid grid and you can't really have a perfect organization »
- **R0346** (Aseprite, 2025-05-16) : Créer des tilesets ou monter des niveaux en sprites 2D est « exagérément compliqué » ; Pyxel Edit (9 $) recommandé à la place. — « tileset oluşturmak veya 2D Sprite olarak level tasarlamak ziyadesiyle zorlaştırılmış »
- **R0349** (Aseprite, 2025-12-03) : Venant de Pyxel Edit, l'utilisateur regrette une palette plus malléable et des fonctions de tuiles moins obscures. — « using the tiling functions weren't quite so obfuscated »

### tags : chevauchement, déplacement et lisibilité

Thème : animation-timeline · 7 lignes · 1 outil · transposable « oui » : 100 %

Outils : Aseprite. Familles : pixel-bureau.

- **R0093** (Aseprite, 2015-12-30) : Les tags qui se chevauchent se masquent et deviennent inaccessibles ; on ne peut pas replier une boucle dans les longues animations. — « the tags can overlap, making the occluded one inaccessible »
- **R0095** (Aseprite, 2018-11-19) : Un tag posé comme simple repère (ex. temps musical) fait boucler la navigation frame suivante ; pas de type « aucun ». — « Tag Animation type: None »
- **R0097** (Aseprite, 2019-07-28) : Coller une frame en bout de tag oblige à des contorsions ; les tags n'étaient pas redimensionnables à la souris. — « Tags are still one of the things cause the most confusion for me. »

### concurrent préféré pour l'interface ou l'ensemble

Thème : autre · 6 lignes · 1 outil · transposable « oui » : 100 %

Outils : Aseprite. Familles : pixel-bureau.

- **R0455** (Aseprite, 2025-11-18) : L'utilisateur n'a jamais accroché à Aseprite, interface pataude ; Pixelorama est « bien meilleur » (tout en reconnaissant les plugins communautaires). — « Pixelorama is Waaay better than this. »
- **R0459** (Aseprite, 2024-11-12) : Malgré l'achat, l'utilisateur revient à GIMP qu'il connaît (aussi : Paint.net, Photoshop, MS Paint cités dans de nombreux avis). — « 結局使い慣れたGIMP使ってます »
- **R0457** (Aseprite, 2025-11-27) : Utilisateur de Pro Motion NG le juge « bien meilleur » qu'Aseprite pour pixel art et tuiles ; plus complet mais plus complexe. — « pro motion ng(alot better than Aseprite) »

### masques d'écrêtage et calques masques absents

Thème : calques · 6 lignes · 1 outil · transposable « oui » : 100 %

Outils : Aseprite. Familles : pixel-bureau.

- **R0075** (Aseprite, 2014-08-24) : Pas de calque masque ni d'écrêtage (clipping) : ombrer sans déborder oblige à sélectionner ou peindre au pixel près, et à retoucher tout le groupe. — « it's very frustrating having to use either the selection tool or just paint precisely »
- **R0300** (Aseprite, 2026-09-17) : Utilisateur Procreate + Aseprite : les clipping masks manquent comme alternative non destructive au verrou alpha ou à la sélection manuelle. — « seriously miss clipping masks when in Aseprite »
- **R0301** (Aseprite, 2025-08-30) : Bon pour l'animation, mauvais pour peindre : il manque les fonctions essentielles des logiciels d'art comme les calques masques. — « don't expect any of the essential features you use in other digital art software »

### palette : organiser, grouper, nommer, trier

Thème : couleur-palette · 6 lignes · 1 outil · transposable « oui » : 100 %

Outils : Aseprite. Familles : pixel-bureau.

- **R0359** (Aseprite, 2026-03-08) : Aucune méthode de tri de palette ne donne l'ordre voulu (par teinte/valeur cohérente), ce qui agace. — « it’s really annoying in aseprite when they’re not. »
- **R0123** (Aseprite, 2017-09-20) : On ne peut pas grouper les couleurs d'une palette (par matériau, personnage) avec étiquettes. — « Allow to group colors in a palette »
- **R0124** (Aseprite, 2025-10-19) : Pas de nom par couleur de palette (ex. références de fils à broder). — « right click any given colour in the colour palette to give it a name »

### durée par image : édition groupée et mise à l'échelle

Thème : animation-timeline · 5 lignes · 1 outil · transposable « oui » : 100 %

Outils : Aseprite. Familles : pixel-bureau.

- **R1238** (Aseprite, 2018-11-14) : On ne peut que fixer une même durée à toutes les images sélectionnées ; impossible d'accélérer un passage en gardant les écarts relatifs ou de viser une durée totale. — « currently you can only change all selected frames to one speed »
- **R1239** (Aseprite, 2020-03-25) : Avec des durées variables, il n'existe pas de multiplicateur de vitesse à l'export ; il faut modifier puis rétablir toutes les durées. — « just being able to scale the speed during export could be neat »
- **R1235** (Aseprite, 2019-01-01) : En sélectionnant plusieurs images puis Propriétés, la nouvelle durée ne s'applique qu'à l'image cliquée en premier. — « it only changes the duration of the frame that I first clicked »

### GIF : palette non conservée ou réévaluée par image

Thème : export · 5 lignes · 1 outil · transposable « oui » : 80 %

Outils : Aseprite. Familles : pixel-bureau.

- **R1262** (Aseprite, 2018-05-19) : Le GIF n'est ni lu ni écrit avec une palette locale par image : seule la palette globale ou celle de la première image est prise. — « it only loads a global palette or the palette of the first frame »
- **R1252** (Aseprite, 2020-06-13) : Avec des durées variables l'export est limité au GIF, dont la palette réévaluée par image fait scintiller les couleurs. — « this causes visible color flickering across frames, as the palette is reevaluated »
- **R1253** (Aseprite, 2023-04-14) : Une émote animée lue correctement dans l'éditeur voit sa tête scintiller une fois exportée en GIF. — « When I export it, the head flickers a lot. »

### pilotage par agent IA (MCP) : état divergent ou aveugle

Thème : extensibilite-scripts · 5 lignes · 1 outil · transposable « oui » : 0 %

Outils : ASCII Motion. Familles : ascii-web.

- **R1089** (ASCII Motion, 2026-08-04) : Plusieurs outils MCP (import d'image, import de texte, remplissage, cadence, durée de frame, chargement) modifiaient seulement une copie côté serveur ; l'utilisateur ne voyait rien changer. — « the tool-call transcript looks fully consistent while the user sees something else entirely »
- **R1091** (ASCII Motion, 2026-08-04) : Un agent IA qui pilote l'éditeur travaille « à l'aveugle » : il ne reçoit que des caractères, pas un rendu coloré, et l'humain doit sans cesse retourner dans l'onglet du navigateur. — « When an AI agent drives the editor over MCP, it works essentially blind »
- **R1088** (ASCII Motion, 2026-08-04) : Via le serveur MCP, un collage envoyé juste après un changement de frame renvoie « succès » mais les caractères n'atterrissent sur aucune frame (frames 1 et 3 vides). — « The paste returns success with a correct charsPasted count, but the cells never appear »

### planche de sprites : JSON limité ou faux

Thème : export · 5 lignes · 1 outil · transposable « oui » : 80 %

Outils : Aseprite. Familles : pixel-bureau.

- **R0386** (Aseprite, 2025-07-24) : Le JSON exporté avec les planches est limité, sans options de structure, et ne relie pas calques et tags d'animation ; inchangé depuis 2013. — « the json feature for sprites, is severly limited »
- **R1323** (Aseprite, 2017-11-08) : Le JSON de planche contenait le chemin absolu du PNG, révélant la machine et cassant le déplacement des fichiers. — « Using absolute paths could reveal sensitive information about the machine »
- **R0164** (Aseprite, 2023-10-14) : Les données utilisateur du sprite et les propriétés des frames/tags ne sont pas incluses dans le JSON exporté. — « Include user data for sprite in exported .json files. »

### semi-transparence et opacité perdues à l'export (GIF, PNG)

Thème : export · 5 lignes · 1 outil · transposable « oui » : 80 %

Outils : Aseprite. Familles : pixel-bureau.

- **R1273** (Aseprite, 2020-08-11) : Sous une opacité de 130, les pixels ne sont plus enregistrés comme visibles : le seuil alpha binaire du GIF est appliqué sans prévenir. — « opacity less than 130 will result in no transparency saved »
- **R0158** (Aseprite, 2018-08-20) : En indexé, l'export PNG ignore l'opacité des calques et les pixels semi-transparents deviennent opaques, sans avertissement. — « This makes PNG export kinda useless if you ever use non-opaque layers. »
- **R1277** (Aseprite, 2020-12-16) : En PNG indexé, les pixels semi-transparents sont enregistrés opaques sans aucun avertissement. — « saves semi-transparent pixels as though their opacities are 255 »

### effets, contours et calques de réglage non destructifs

Thème : calques · 4 lignes · 1 outil · transposable « oui » : 25 %

Outils : Aseprite. Familles : pixel-bureau.

- **R0344** (Aseprite, 2026-03-08) : Pas de calques non destructifs, de calques de correction couleur, de pinceaux haute résolution réduits ensuite, ni de pipeline 3D vers pixel (fil sur LibreSprite visant aussi Aseprite).
- **R0062** (Aseprite, 2021-10-22) : Le contour automatique n'existe qu'en filtre destructif ; on veut un contour en propriété de calque qui suit les retouches. — « being able to see the outlines as you draw »
- **R0302** (Aseprite, 2025-05-05) : L'utilisateur répète chaque année depuis 2021 qu'il n'y a pas d'effets de calque. — « (2025) 我需要图层效果. »

### importer des calques (image, PSD, multicalque)

Thème : import · 4 lignes · 1 outil · transposable « oui » : 50 %

Outils : Aseprite. Familles : pixel-bureau.

- **R0395** (Aseprite, 2025-02-18) : Impossible d'importer une œuvre en calques faite ailleurs : il faut exporter chaque calque en PNG et ouvrir un projet par calque (30 calques = 4 h). — « You CANNOT import a layered artwork not made in aseprite into it, at all. »
- **R0082** (Aseprite, 2014-08-20) : Pas de moyen direct d'importer une image ou un autre fichier comme nouveau calque : copier-coller calque par calque. — « it takes a lot of time to copy paste each layer of a new image »
- **R0396** (Aseprite, 2024-05-30) : Un éditeur concurrent met en avant l'import PSD, qu'Aseprite ne ferait pas (à sa connaissance). — « Lightcube imports PSD which last I checked Aseprite doesn't do(?) »

### outils avancés absents (clone, Bézier, éclaircir, effets)

Thème : outils-dessin · 4 lignes · 1 outil · transposable « oui » : 25 %

Outils : Aseprite. Familles : pixel-bureau.

- **R0053** (Aseprite, 2026-03-22) : Pas de mode de pinceau « Éclaircir » ou « Assombrir » pour peindre sous un trait noir sur le même calque. — « I’d like to paint under those black edges »
- **R0335** (Aseprite, 2025-02-25) : Pas d'outils avancés : tampon de clonage, courbes de Bézier, pinceaux avancés. — « No advanced tools: clone brushes, bezier curves, advanced brushes »
- **R0340** (Aseprite, 2024-11-17) : Aseprite n'est pas le bon outil pour des effets rétro (filtre GBA...), il en manque presque tous. — « Aseprite is not the best option for retro pixel effects »

### police d'interface pixel illisible

Thème : interface-ergonomie · 4 lignes · 1 outil · transposable « oui » : 100 %

Outils : Aseprite. Familles : pixel-bureau.

- **R0235** (Aseprite, 2025-06-19) : Toute l'interface est en police pixel : lente à lire, et passer à une autre police garde un filtre pixel ou casse la mise en page si on l'agrandit. — « every text in the UI is in a quirky pixel Ffont »
- **R0236** (Aseprite, 2025-11-20) : La police pixelisée partout dans l'interface est la plus grosse plainte de cet utilisateur, qui la trouve difficile à lire. — « My biggest complaint about Aseprite is that they use a pixelated font for everything. »
- **R0234** (Aseprite, 2026-05-08) : Après des centaines de tilesets, l'utilisateur juge que l'esthétique pixel de l'interface passe avant la facilité d'accès. — « Pixelated Aesthetic of the engine is more important then actual ease of access »

### export : direction ping-pong ou inverse ignorée

Thème : export · 3 lignes · 1 outil · transposable « oui » : 100 %

Outils : Aseprite. Familles : pixel-bureau.

- **R1324** (Aseprite, 2020-05-25) : L'export de planche en ligne de commande ignore les directions ping-pong et reverse des tags. — « is this a bug or is there a configuration option to the cli I've overlooked »
- **R1305** (Aseprite, 2021-07-10) : L'export WebP ignore la direction ping-pong et ne joue qu'en avant. — « the ping-pong option doesn't work, the output is only animated forward »
- **R0165** (Aseprite, 2017-03-17) : Impossible d'exporter un tag en sens inverse dans une planche. — « Export Reverse Animation in sprite sheets »

### GIF : durées arrondies au centième (pas de 10 ms)

Thème : export · 3 lignes · 1 outil · transposable « oui » : 100 %

Outils : Aseprite. Familles : pixel-bureau.

- **R1224** (Aseprite, 2024-07-16) : Avec des durées de 64 ms, le GIF est inutilisable car il n'accepte que des multiples de 10 ms ; l'utilisateur ne sait pas quoi exporter pour un montage vidéo. — « .gif only does multiples of 10 milliseconds. I don't know what to do. »
- **R1223** (Aseprite, 2018-03-24) : Une durée de 67 ms est enregistrée telle quelle en .aseprite mais tronquée à 60 ms à l'export GIF, ce qui dérègle un rythme précis. — « exporting to GIF floors it to 60 »
- **R0151** (Aseprite, 2018-03-24) : L'export GIF tronque les durées au centième (67 ms devient 60) sans prévenir. — « exporting to GIF floors it to 60 »

### outils isométriques et perspective

Thème : outils-dessin · 3 lignes · 1 outil · transposable « oui » : 0 %

Outils : Aseprite. Familles : pixel-bureau.

- **R0337** (Aseprite, 2024-05-30) : Un développeur d'éditeur concurrent met en avant l'ellipse isométrique, pénible à tracer à la main dans Aseprite. — « the shape tool includes isometric ellipse which is pain in the butt to draw »
- **R0057** (Aseprite, 2015-07-09) : Aucun outil ni grille isométrique ; un acheteur a découvert après coup qu'Aseprite ne gère pas l'iso. — « I purchased Aesprite for Isometric art (not realising that it had no support). »
- **R0056** (Aseprite, 2017-06-05) : Pas de guides de perspective (points de fuite) pour dessiner. — « Perspective drawing helper »

### rendu GIF de texte : géométrie des cellules (jours, largeurs)

Thème : export · 3 lignes · 1 outil · transposable « oui » : 100 %

Outils : agg. Familles : ascii-terminal.

- **R1168** (agg, 2026-07-19) : Depuis le rendu synthétique des blocs, ■ est dessiné en pleine cellule et paraît bien plus gros que ◧ ▦ rendus par la police. — « ■ U+25A0 is rendered as synthetic full-cell geometry instead of a font glyph »
- **R1167** (agg, 2026-04-01) : Dans le GIF, les blocs pleins (█) n'occupaient que 99 % de la cellule, laissant des lignes de jour dans l'art en blocs. — « Caracters that should take 100% of the cell width are only taking 99% »
- **R1404** (agg, 2025-08-04) : Certains points de code changent la largeur des lignes dans le GIF (largeur Unicode mal estimée). — « sometimes the lines change their size »

### tramage : motifs et outil dédié

Thème : outils-dessin · 3 lignes · 1 outil · transposable « oui » : 33 %

Outils : Aseprite. Familles : pixel-bureau.

- **R0051** (Aseprite, 2018-07-16) : Ajouter un motif de remplissage/tramage exige de fabriquer une extension .zip ; et l'ordre des matrices dans la liste ne se règle pas. — « Actually there is possible to add new patterns, but not so user-friendly »
- **R0050** (Aseprite, 2019-03-23) : Il faut fabriquer un pinceau par motif de tramage ; on voudrait un outil où la densité choisit la trame. — « instead of having to make a brush pattern for each dither pattern »
- **R0339** (Aseprite, 2026-07-01) : Trop peu de styles de tramage (dithering) comparé à Pro Motion NG. — « it has too few dithering styles choices »

### cycle de couleurs (animation de palette)

Thème : animation-timeline · 2 lignes · 1 outil · transposable « oui » : 50 %

Outils : Aseprite. Familles : pixel-bureau.

- **R0116** (Aseprite, 2016-04-15) : Pas d'animation de palette (color cycling) ; et charger une suite de PNG indexés crée des changements de palette cassés par l'édition des frames. — « We need the UI for this ASAP. »
- **R0361** (Aseprite, 2025-12-11) : Pas de cycle de palette (color cycling) par animation. — « there's no palette cycling system on a per-animation basis »

### enregistrements de terminal : conversion en texte ou en GIF

Thème : collaboration-partage · 2 lignes · 1 outil · transposable « oui » : 50 %

Outils : asciinema. Familles : ascii-terminal.

- **R1177** (asciinema, 2026-04-06) : La conversion d'un enregistrement en texte ne garde que ce qui suit le dernier effacement d'écran ; l'historique antérieur est perdu. — « the output of the convert command is truncated »
- **R1409** (asciinema, 2015-03-27) : Un enregistrement de terminal ne peut pas s'intégrer dans un README GitHub ; il faut un GIF. — « This would allow people to embed their asciicasts in README files as animated GIFs. »

### lignes à ratio parfait et nettoyage des escaliers

Thème : outils-dessin · 2 lignes · 1 outil · transposable « oui » : 0 %

Outils : Aseprite. Familles : pixel-bureau.

- **R0044** (Aseprite, 2017-12-30) : L'outil ligne n'aimante qu'à quelques angles ; on voudrait qu'il colle aux « lignes parfaites » (même nombre de pixels par marche, ex. 3:1). — « needs to be able to snap to the closest perfect line it can match »
- **R0054** (Aseprite, 2021-10-13) : Pas de fonction pour retirer après coup les « jaggies » d'un trait existant (le pixel-perfect ne marche qu'en traçant). — « a function that did the same thing to already existing lines. »

### squelette et maillage désynchronisés

Thème : animation-timeline · 2 lignes · 1 outil · transposable « oui » : 50 %

Outils : PixelOver. Familles : pixel-bureau.

- **R0661** (PixelOver, 2023-07-30) : Quand on déplace la tête de lecture, des nœuds de maillage se perdent ou se mélangent (déformation de personnage). — « When the time axis moves, mesh nodes will be lost »
- **R0666** (PixelOver, 2026-07-30) : En rouvrant un projet issu de Blender, les parties ne suivent plus le squelette. — « You can't promise the files will stay the same as last time you close it »

### ANSI optimisé (sauts de curseur) mal lu par Discord

Thème : export · 1 ligne · 1 outil · transposable « oui » : 100 %

Outils : REXPaint. Familles : transversal.

- **R1079** (REXPaint, 2024-01-10) : Les exports .ans optimisés (sauts de curseur sur les espaces vides) s'affichent mal dans les blocs ```ansi de Discord, dont l'implémentation est jugée très incomplète ; il faut activer une option spéciale sans déplacement de curseur. — « Discord's implementation of ANSI is pretty terrible and incomplete »

### aperçu CRT

Thème : interface-ergonomie · 1 ligne · 1 outil · transposable « oui » : 100 %

Outils : Aseprite. Familles : pixel-bureau.

- **R0149** (Aseprite, 2021-06-24) : Pas d'aperçu simulant un écran CRT. — « CRT mode preview window »

### aperçu non mis à jour en temps réel

Thème : interface-ergonomie · 1 ligne · 1 outil · transposable « oui » : 100 %

Outils : Moebius. Familles : ascii-bureau.

- **R0920** (Moebius, 2024-07-03) : Le panneau d'aperçu ne montre le bloc déplacé qu'une fois posé, pas en temps réel pendant le déplacement. — « show block movements in real time rather than waiting for when the block is placed »

### correcteur orthographique du navigateur sur le canevas

Thème : interface-ergonomie · 1 ligne · 1 outil · transposable « oui » : 100 %

Outils : MonoSketch. Familles : ascii-web.

- **R1134** (MonoSketch, 2026-02-13) : Le correcteur orthographique du navigateur souligne en rouge chaque étiquette (GND, uF) des schémas. — « I am looking at red wavy underlines under every "GND", "uF" etc »

### dessin libre dans un éditeur de texte

Thème : outils-dessin · 1 ligne · 1 outil · transposable « oui » : 0 %

Outils : Vim (dessin ASCII). Familles : ascii-terminal.

- **R1076** (Vim (dessin ASCII), 2026-07-23) : Pour dessiner librement dans Vim, il faut activer virtualedit ou remplir d'avance le fichier d'espaces, et un utilisateur a même un script et un vimrc spécial pour que le glisser souris passe en bloc visuel. — « I actually set up a script to fill a temp file with a page worth »

### export : chemins non ASCII qui font échouer

Thème : export · 1 ligne · 1 outil · transposable « oui » : 100 %

Outils : Krita. Familles : pixel-bureau.

- **R0623** (Krita, 2025-07-11) : Des noms de fichier ou chemins en chinois, ou une locale CJK sous Windows, font échouer l'export d'animation. — « Chinese file names and file paths cause errors when exporting animations. »

### export de boucle : nombre minimal d'images imposé

Thème : export · 1 ligne · 1 outil · transposable « oui » : 100 %

Outils : Pixel FX Designer. Familles : pixel-bureau.

- **R0679** (Pixel FX Designer, 2020-11-30) : Exporter une boucle impose 60 frames minimum : une étincelle de 8 frames donne des planches énormes. (ancien) — « you can only export a looping animation if there are 60 frames »

### GIF : pixels parasites dans les coins

Thème : export · 1 ligne · 1 outil · transposable « oui » : 100 %

Outils : agg. Familles : ascii-terminal.

- **R1176** (agg, 2025-03-20) : Le GIF portait un pixel blanc dans les coins supérieurs. — « The output `.gif` has a white pixel in the upper left and upper right corners. »

### lecteur : contrôles qui masquent le contenu

Thème : interface-ergonomie · 1 ligne · 1 outil · transposable « oui » : 100 %

Outils : asciinema-player. Familles : ascii-web.

- **R1179** (asciinema-player, 2018-04-30) : La barre de contrôle du lecteur cachait la dernière ligne du terminal, souvent la plus importante. — « Control bar obscures last line »

### liste de manques d'une artiste PETSCII

Thème : outils-dessin · 1 ligne · 1 outil · transposable « oui » : 100 %

Outils : Petmate. Familles : ascii-bureau.

- **R1047** (Petmate, 2022-04-24) : Une utilisatrice qui préfère Petmate liste ce qui lui manque : calques, brosse de couleur seule, brosse transparente, lasso, image de fond comme gabarit, chercher/remplacer couleurs et caractères, palette de caractères réorganisable. — « search and replace for colours (search everything blue and make it red…) »

### mouvement réduit non signalé

Thème : accessibilite · 1 ligne · 1 outil · transposable « oui » : 100 %

Outils : Bibliothèques d'animation ASCII web (fil HN). Familles : transversal.

- **R1080** (Bibliothèques d'animation ASCII web (fil HN), 2026-10-07) : Avec le réglage système « réduire les animations », les démos ASCII animées restent figées sans l'indiquer : l'utilisateur croit que c'est cassé. — « I wish at least the demo page made that more obvious »

### outils qui altèrent les caractères Unicode

Thème : typo-glyphes-caracteres · 1 ligne · 1 outil · transposable « oui » : 100 %

Outils : Icy Draw. Familles : ascii-bureau.

- **R0975** (Icy Draw, 2025-12-08) : Une ANSI Unicode 256 couleurs se charge bien et l'outil texte insère les bons caractères, mais crayon et pinceau les transforment en caractères erronés ou en « ? ». — « they unfortunately do not get converted, resulting in mismatched characters or "?" »

### pelure d'oignon : image de référence fixe

Thème : animation-timeline · 1 ligne · 1 outil · transposable « oui » : 100 %

Outils : Aseprite. Familles : pixel-bureau.

- **R0112** (Aseprite, 2018-06-27) : Impossible de garder une frame de référence fixe (model sheet) en pelure d'oignon en plus de la plage courante. — « Onion skin with one extra fixed frame »

### pinceau qui casse en changeant de taille

Thème : outils-dessin · 1 ligne · 1 outil · transposable « oui » : 100 %

Outils : PabloDraw. Familles : ascii-bureau.

- **R0995** (PabloDraw, 2023-12-22) : Un nouvel utilisateur trouve que la brosse casse facilement : en changeant taille ou type, elle ne prend plus que la couleur de fond, la vue ne se met plus à jour et finit par clignoter. — « Was excited to try out the brush, but it appears to break fairly easily. »

### rendu en police 9 px faux

Thème : fidelite-texte · 1 ligne · 1 outil · transposable « oui » : 100 %

Outils : Icy Draw. Familles : ascii-bureau.

- **R0973** (Icy Draw, 2025-01-25) : Une ANSI chargée depuis le navigateur 16colo.rs intégré s'affiche avec un tramage faux en police 9 px sous macOS, alors que le même fichier enregistré en .icy et rouvert est correct. — « There is something wrong with the way the dither patterns are rendered. »

### retournement des caractères de cadre (CP437)

Thème : selection-transformation · 1 ligne · 1 outil · transposable « oui » : 100 %

Outils : Moebius Beyond. Familles : ascii-bureau.

- **R0952** (Moebius Beyond, 2025-06-24) : Le retournement horizontal ne transforme pas ╕ (184) en ╒ (213) alors que toutes les autres paires de traits CP437 sont échangées : le cadre retourné est faux. — « using X-flipping on one of those glyphs does not change it into the other »

### réglages fantômes entre outils

Thème : outils-dessin · 1 ligne · 1 outil · transposable « oui » : 100 %

Outils : ASCII Motion. Familles : ascii-web.

- **R1086** (ASCII Motion, 2026-04-13) : Les réglages d'épaisseur et d'effilement de l'outil Bézier restent actifs sur les outils rectangle et ellipse, alors que leurs contrôles y sont invisibles : impossible de les retirer. — « the user cannot remove or change the taper values when working with the shape tools »

### slices et hitbox par image

Thème : animation-timeline · 1 ligne · 1 outil · transposable « oui » : 0 %

Outils : Aseprite. Familles : pixel-bureau.

- **R0118** (Aseprite, 2026-09-08) : Depuis 1.3.17/1.3.18, une nouvelle slice est globale : on ne peut plus la placer différemment selon la frame (hitbox). — « Slices now seem global by default, cannot be repositioned from frame to frame »

### sélecteur de glyphes : accès lent

Thème : interface-ergonomie · 1 ligne · 1 outil · transposable « oui » : 100 %

Outils : Playscii. Familles : ascii-bureau.

- **R1059** (Playscii, 2023) : Revenir au sélecteur pour trouver le bon glyphe fait l'effet d'un ralentisseur ; l'utilisateur veut faire défiler les glyphes avec modificateur+molette, déplacer la vue sélecteur ouvert et un zoom centré sur l'œuvre. — « Going back to the picker to find the exact right tile takes a moment »

### taille de police minimale du canevas

Thème : typo-glyphes-caracteres · 1 ligne · 1 outil · transposable « oui » : 100 %

Outils : ASCII Motion. Familles : ascii-web.

- **R1531** (ASCII Motion, 2026-02-19) : La taille de police du canevas ne descend pas sous 8 px.

### taille de sortie en lignes et colonnes

Thème : export · 1 ligne · 1 outil · transposable « oui » : 100 %

Outils : VHS. Familles : ascii-terminal.

- **R1408** (VHS, 2025-01-30) : La taille de sortie se règle en pixels, alors que l'utilisateur pense en lignes et colonnes de caractères. — « Allow size control by line count (height) and character count (width) »

### temps passé sur un dessin

Thème : autre · 1 ligne · 1 outil · transposable « oui » : 100 %

Outils : Pyxel Edit. Familles : pixel-bureau.

- **R0586** (Pyxel Edit, 2025-12-18) : Aucun moyen de savoir combien d'heures on a passé sur un dessin. — « sadly no way to track time spent on there. »

### time-lapse exporté incomplet

Thème : export · 1 ligne · 1 outil · transposable « oui » : 0 %

Outils : Pixquare. Familles : pixel-tablette.

- **R0819** (Pixquare, 2026-06-21) : Les images de référence n'apparaissent pas dans les time-lapses exportés. — « reference photos don't show up when you export time lapses »

### tracés vectoriels convertis en texte

Thème : outils-dessin · 1 ligne · 1 outil · transposable « oui » : 0 %

Outils : ASCII Motion. Familles : ascii-web.

- **R1095** (ASCII Motion, 2025-11-14) : Demande de dessiner des formes vectorielles qui deviennent de l'art texte, à la manière des ANSI très détaillés de la scène. — « draw vector shapes that become text mode ascii art »

## Points rares ou uniques

Grappes d'une seule ligne, précises et transposables à Asciitect (« oui »). Un point isolé n'est pas un point faible : c'est souvent un cas limite qu'un concurrent a raté.

- **ANSI optimisé (sauts de curseur) mal lu par Discord** — R1079 (REXPaint, export) : Les exports .ans optimisés (sauts de curseur sur les espaces vides) s'affichent mal dans les blocs ```ansi de Discord, dont l'implémentation est jugée très incomplète ; il faut activer une option spéciale sans déplacement de curseur.
- **aperçu CRT** — R0149 (Aseprite, interface-ergonomie) : Pas d'aperçu simulant un écran CRT.
- **aperçu non mis à jour en temps réel** — R0920 (Moebius, interface-ergonomie) : Le panneau d'aperçu ne montre le bloc déplacé qu'une fois posé, pas en temps réel pendant le déplacement.
- **correcteur orthographique du navigateur sur le canevas** — R1134 (MonoSketch, interface-ergonomie) : Le correcteur orthographique du navigateur souligne en rouge chaque étiquette (GND, uF) des schémas.
- **export : chemins non ASCII qui font échouer** — R0623 (Krita, export) : Des noms de fichier ou chemins en chinois, ou une locale CJK sous Windows, font échouer l'export d'animation.
- **export de boucle : nombre minimal d'images imposé** — R0679 (Pixel FX Designer, export) : Exporter une boucle impose 60 frames minimum : une étincelle de 8 frames donne des planches énormes. (ancien)
- **GIF : pixels parasites dans les coins** — R1176 (agg, export) : Le GIF portait un pixel blanc dans les coins supérieurs.
- **lecteur : contrôles qui masquent le contenu** — R1179 (asciinema-player, interface-ergonomie) : La barre de contrôle du lecteur cachait la dernière ligne du terminal, souvent la plus importante.
- **liste de manques d'une artiste PETSCII** — R1047 (Petmate, outils-dessin) : Une utilisatrice qui préfère Petmate liste ce qui lui manque : calques, brosse de couleur seule, brosse transparente, lasso, image de fond comme gabarit, chercher/remplacer couleurs et caractères, palette de caractères réorganisable.
- **mouvement réduit non signalé** — R1080 (Bibliothèques d'animation ASCII web (fil HN), accessibilite) : Avec le réglage système « réduire les animations », les démos ASCII animées restent figées sans l'indiquer : l'utilisateur croit que c'est cassé.
- **outils qui altèrent les caractères Unicode** — R0975 (Icy Draw, typo-glyphes-caracteres) : Une ANSI Unicode 256 couleurs se charge bien et l'outil texte insère les bons caractères, mais crayon et pinceau les transforment en caractères erronés ou en « ? ».
- **pelure d'oignon : image de référence fixe** — R0112 (Aseprite, animation-timeline) : Impossible de garder une frame de référence fixe (model sheet) en pelure d'oignon en plus de la plage courante.
- **pinceau qui casse en changeant de taille** — R0995 (PabloDraw, outils-dessin) : Un nouvel utilisateur trouve que la brosse casse facilement : en changeant taille ou type, elle ne prend plus que la couleur de fond, la vue ne se met plus à jour et finit par clignoter.
- **rendu en police 9 px faux** — R0973 (Icy Draw, fidelite-texte) : Une ANSI chargée depuis le navigateur 16colo.rs intégré s'affiche avec un tramage faux en police 9 px sous macOS, alors que le même fichier enregistré en .icy et rouvert est correct.
- **retournement des caractères de cadre (CP437)** — R0952 (Moebius Beyond, selection-transformation) : Le retournement horizontal ne transforme pas ╕ (184) en ╒ (213) alors que toutes les autres paires de traits CP437 sont échangées : le cadre retourné est faux.
- **réglages fantômes entre outils** — R1086 (ASCII Motion, outils-dessin) : Les réglages d'épaisseur et d'effilement de l'outil Bézier restent actifs sur les outils rectangle et ellipse, alors que leurs contrôles y sont invisibles : impossible de les retirer.
- **sélecteur de glyphes : accès lent** — R1059 (Playscii, interface-ergonomie) : Revenir au sélecteur pour trouver le bon glyphe fait l'effet d'un ralentisseur ; l'utilisateur veut faire défiler les glyphes avec modificateur+molette, déplacer la vue sélecteur ouvert et un zoom centré sur l'œuvre.
- **taille de police minimale du canevas** — R1531 (ASCII Motion, typo-glyphes-caracteres) : La taille de police du canevas ne descend pas sous 8 px.
- **taille de sortie en lignes et colonnes** — R1408 (VHS, export) : La taille de sortie se règle en pixels, alors que l'utilisateur pense en lignes et colonnes de caractères.
- **temps passé sur un dessin** — R0586 (Pyxel Edit, autre) : Aucun moyen de savoir combien d'heures on a passé sur un dessin.

Grappes d'une ligne non retenues ici (transposable « partiel » ou « non ») : dessin libre dans un éditeur de texte (R1076), slices et hitbox par image (R0118), time-lapse exporté incomplet (R0819), tracés vectoriels convertis en texte (R1095).

## Annexe A : doublons retirés

Règle : même URL de source **et** même reproche. Le même reproche venu d'une autre source est gardé (c'est une preuve de fréquence). Chaque doublon a été vérifié à la lecture ; son texte, sa citation et sa note sont recopiés dans la note de la ligne gardée.

| Retiré | Gardé | Origine retirée | Origine gardée | Source |
|---|---|---|---|---|
| R1348 | R0031 | animation_export | aseprite_officiel | https://github.com/aseprite/aseprite/issues/1789 |
| R1352 | R0086 | animation_export | aseprite_officiel | https://github.com/aseprite/aseprite/issues/4591 |
| R1332 | R0092 | animation_export | aseprite_officiel | https://github.com/aseprite/aseprite/issues/1342 |
| R1339 | R0093 | animation_export | aseprite_officiel | https://github.com/aseprite/aseprite/issues/920 |
| R1340 | R0094 | animation_export | aseprite_officiel | https://github.com/aseprite/aseprite/issues/1679 |
| R1341 | R0095 | animation_export | aseprite_officiel | https://github.com/aseprite/aseprite/issues/1934 |
| R1337 | R0096 | animation_export | aseprite_officiel | https://github.com/aseprite/aseprite/issues/4353 |
| R1342 | R0101 | animation_export | aseprite_officiel | https://github.com/aseprite/aseprite/issues/2423 |
| R1227 | R0103 | animation_export | aseprite_officiel | https://github.com/aseprite/aseprite/issues/1773 |
| R1236 | R0104 | animation_export | aseprite_officiel | https://github.com/aseprite/aseprite/issues/3111 |
| R1229 | R0105 | animation_export | aseprite_officiel | https://github.com/aseprite/aseprite/issues/496 |
| R1373 | R0110 | animation_export | aseprite_officiel | https://github.com/aseprite/aseprite/issues/2353 |
| R1392 | R0115 | animation_export | aseprite_officiel | https://github.com/aseprite/aseprite/issues/70 |
| R1243 | R0152 | animation_export | aseprite_officiel | https://github.com/aseprite/aseprite/issues/3387 |
| R1327 | R0165 | animation_export | aseprite_officiel | https://github.com/aseprite/aseprite/issues/1436 |
| R1247 | R0465 | animation_export | pixel_bureau_autres | https://github.com/Orama-Interactive/Pixelorama/issues/1001 |
| R1349 | R0466 | animation_export | pixel_bureau_autres | https://github.com/Orama-Interactive/Pixelorama/issues/1392 |
| R1354 | R0467 | animation_export | pixel_bureau_autres | https://github.com/Orama-Interactive/Pixelorama/issues/1610 |
| R1321 | R0468 | animation_export | pixel_bureau_autres | https://github.com/Orama-Interactive/Pixelorama/issues/1595 |
| R1329 | R0469 | animation_export | pixel_bureau_autres | https://github.com/Orama-Interactive/Pixelorama/issues/1503 |
| R1364 | R0472 | animation_export | pixel_bureau_autres | https://github.com/Orama-Interactive/Pixelorama/issues/883 |
| R1385 | R0480 | animation_export | pixel_bureau_autres | https://github.com/Orama-Interactive/Pixelorama/issues/1499 |
| R1233 | R0488 | animation_export | pixel_bureau_autres | https://github.com/Orama-Interactive/Pixelorama/issues/267 |
| R1391 | R0618 | animation_export | pixel_bureau_autres | https://bugs.kde.org/show_bug.cgi?id=510957 |
| R1390 | R0619 | animation_export | pixel_bureau_autres | https://bugs.kde.org/show_bug.cgi?id=510845 |
| R1313 | R0622 | animation_export | pixel_bureau_autres | https://bugs.kde.org/show_bug.cgi?id=474679 |
| R1312 | R0623 | animation_export | pixel_bureau_autres | https://bugs.kde.org/show_bug.cgi?id=506896 |
| R1314 | R0624 | animation_export | pixel_bureau_autres | https://bugs.kde.org/show_bug.cgi?id=499283 |
| R1315 | R0625 | animation_export | pixel_bureau_autres | https://bugs.kde.org/show_bug.cgi?id=389198 |
| R1322 | R0696 | animation_export | pixel_web_tablette | https://github.com/piskelapp/piskel/issues/1131 |
| R1268 | R0723 | animation_export | pixel_web_tablette | https://github.com/piskelapp/piskel/issues/875 |
| R1267 | R0724 | animation_export | pixel_web_tablette | https://github.com/piskelapp/piskel/issues/1114 |
| R1295 | R0725 | animation_export | pixel_web_tablette | https://github.com/piskelapp/piskel/issues/1135 |
| R1299 | R0729 | animation_export | pixel_web_tablette | https://github.com/piskelapp/piskel/issues/1222 |
| R1234 | R0731 | animation_export | pixel_web_tablette | https://github.com/piskelapp/piskel/issues/670 |
| R1386 | R0735 | animation_export | pixel_web_tablette | https://github.com/piskelapp/piskel/issues/619 |
| R1359 | R0736 | animation_export | pixel_web_tablette | https://github.com/piskelapp/piskel/issues/832 |
| R1188 | R1080 | ascii_web_animation | ascii_bureau | https://news.ycombinator.com/item?id=49995481 |
| R1399 | R1085 | animation_export | ascii_web_animation | https://github.com/CameronFoxly/Ascii-Motion/issues/111 |
| R1363 | R1155 | animation_export | ascii_web_animation | https://github.com/durdraw/durdraw/issues/64 |
| R1250 | R1156 | animation_export | ascii_web_animation | https://github.com/durdraw/durdraw/issues/96 |
| R1405 | R1166 | animation_export | ascii_web_animation | https://github.com/asciinema/agg/issues/36 |
| R1400 | R1167 | animation_export | ascii_web_animation | https://github.com/asciinema/agg/issues/108 |
| R1401 | R1169 | animation_export | ascii_web_animation | https://github.com/asciinema/agg/issues/105 |
| R1500 | R1396 | audit-2026-10-10 | animation_export | https://github.com/CameronFoxly/Ascii-Motion/issues/96 |
| R1555 | R1397 | audit-2026-10-10 | animation_export | https://github.com/CameronFoxly/Ascii-Motion/issues/163 |
| R1498 | R1398 | audit-2026-10-10 | animation_export | https://github.com/CameronFoxly/Ascii-Motion/issues/167 |

Paire examinée mais gardée : R1420 et R1421 (même fil HN 45037904, mais l'une demande Windows, l'autre Linux).

## Annexe B : contrôle des valeurs

Chaque ligne a été relue : JSON valide, 15 champs présents, valeurs des listes fermées (famille, thème, type de source, statut, fréquence, provenance, transposable) toutes dans la liste. Aucune valeur hors liste n'a dû être corrigée. Corrections et signalements :

- Date vide (inconnue dans la source), laissée vide : 15 lignes (R0250, R0343, R0601, R0630, R1467, R1468, R1484, R1485, R1496, R1520, R1521, R1550, R1552, R1553, R1563).
- Date à l'année seule, gardée (mois inconnu, pas inventé) : 22 lignes (R0392, R0393, R0575, R0577, R0597, R0615, R0616, R1055, R1056, R1057, R1058, R1059, R1060, R1439, R1444, R1470, R1471, R1481, R1507, R1511, R1512, R1524).
- Graphie de l'outil unifiée (Ascii-Motion → ASCII Motion ; agg (asciinema gif generator) → agg) : 14 lignes (R1166, R1167, R1168, R1169, R1170, R1171, R1172, R1173, R1174, R1175, R1176, R1396, R1397, R1398).

