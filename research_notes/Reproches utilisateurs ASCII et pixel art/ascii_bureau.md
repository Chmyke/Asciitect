# Reproches des utilisateurs : éditeurs ASCII / ANSI / PETSCII installés (bureau et terminal)

État au 17 octobre 2026. Complète l'audit du 10 octobre 2026
(`research_notes/Audit concurrentiel éditeurs ASCII/retours_utilisateurs.md` et la partie Q7 de
`editeurs_bureau.md`). Rien de ce qui y est déjà cité (même URL) n'est repris, sauf pour renforcer
un reproche connu par une source nouvelle.

Base structurée : `base/ascii_bureau.jsonl`, **173 lignes**, une plainte distincte par ligne
(validée : chaque ligne se charge en JSON, tous les champs présents, UTF-8 sans BOM).

## 1. Couverture et méthode

| Source | Ce qui a été lu | Rendement |
|---|---|---|
| GitHub (API, `gh`, lecture seule) | Tous les tickets, triés par réactions et par commentaires, de 15 dépôts : Moebius, MoebiusXBIN, GJ! Edition, **Moebius Beyond**, **fork christiansacks (256 couleurs/truecolor, avril 2026)**, PabloDraw, Icy Draw, Durdraw, Ascii Draw, Petmate, Petmate9, Textual Paint, YuzuDraw, ascdraw, Perkins | 144 lignes |
| Forum Grid Sage (REXPaint) | Fermé aux invités depuis mars 2026 ; lu via Wayback (instantanés 2024 à 2026 de la section « Everything REXPaint », 11 fils complets, titres des fils 2024-2025) | 10 lignes |
| itch.io | Bloqué en direct (Cloudflare 403, et vérification anti-robot dans le navigateur intégré : abandonné, pas de contournement). Lu via Wayback : commentaires de Playscii (78 commentaires, instantanés 2026-08 et 2026-09) et devlog REXPaint 1.70 | 10 lignes |
| Steam | API publique : un seul éditeur ASCII de bureau trouvé, **ASCII Art Tool** (sorti le 2026-09-18, 4,99 €, 10 évaluations positives), et son forum (1 fil) | 2 lignes |
| Hacker News (Algolia) | Recherche par outil (REXPaint, Playscii, PabloDraw, Petmate, JavE, artist-mode, DrawIt, Textual Paint…) et fils non minés (Textual Paint 2023, JavE 2023, « Text art tools » 2026-07, « Making ASCII Art in Vim » 2026-07, Lazydraw 2026-09, fils d'octobre 2026) | 6 lignes |
| App Store (flux RSS iTunes, 11 pays) | Avis Monodraw : presque tous élogieux | 1 ligne |
| Mastodon | Fils publics des mots-dièse rexpaint, playscii, durdraw, icydraw, moebius, petscii, textmode, ansiart, asciiart (3 instances, 344 messages) | 0 ligne : uniquement des annonces et des œuvres, aucune plainte |
| Reddit | Un essai (old.reddit) : redirection/refus, abandonné comme prévu | 0 |
| Lospec, 16colo.rs | Pas d'espace de discussion exploitable sur les éditeurs (16colo.rs n'a pas de commentaires ; Lospec porte sur le pixel art) | 0 |

Postérieur au 10 octobre 2026 : presque rien de nouveau dans les traqueurs (Icy Draw #164 déclaré
corrigé en 0.9.0 le 10 octobre ; Durdraw 0.31 en préparation le 16 octobre, sans plainte). Les
lignes datées de 2026 sont 36.

Provenance : 153 lignes « brut » (texte lu directement), 20 « archive » (Wayback). Aucune ligne ne
vient d'un outil de résumé. Les dates des commentaires itch sont relatives à l'instantané
(« 97 days ago » → mois approximatif).

## 2. Ce qui fait mal, par thème (volume = nombre de lignes dans la base)

### Plateforme et installation (17) — le premier mur, partout
Chaque outil ou presque échoue au lancement quelque part, et presque toujours **à cause du rendu
GPU ou des paquets** :
- Plantages GPU au démarrage : Moebius sous Ubuntu 24.04 et Linux Mint (compositeur Electron, il
  faut `--no-sandbox`), Petmate9 (même erreur), Icy Draw sur Mint et Void (Vulkan/wgpu, il faut
  forcer OpenGL), Playscii (pas de contexte OpenGL sous Wayland, ChromeOS, virgl).
- Paquets Linux cassés ou absents : `.deb` de Moebius et Petmate dépendant d'une bibliothèque retirée
  de Debian, Snap d'Ascii Draw sans ses dépendances, paquets Moebius Beyond publiés en AArch64 sans
  le dire, zip autour des AppImage d'Icy Draw, Playscii absent de tout gestionnaire.
- macOS : Playscii « DO NOT USE THIS ON MAC » (commentaire itch 2026), Petmate non notarisé par
  refus de payer Apple, Durdraw qui plante selon `$TERM` ou `LANG` sous macOS 26.
- Windows : SmartScreen sur l'exécutable non signé de Moebius ; Playscii « Failed to execute
  script ». Ironie relevée deux fois : Playscii comme REXPaint finissent sous **Wine**.

### Raccourcis et entrées (16) — plus fréquent que prévu
- **Touches F obligatoires** : impossible d'utiliser Moebius sur clavier sans rangée F ni pavé
  numérique (2023 et 2025) ; touches F mortes dans Kitty pour Durdraw ; ombreurs Icy Draw qui
  veulent une touche par emplacement du jeu.
- **Remappage demandé** dans 5 outils (Moebius, GJ! Edition, Durdraw, Petmate9, Icy Draw) ; conflits
  avec le système (Cmd+Maj+3 sur Mac, Ctrl+Maj+E volé par IBus sous Wine/GNOME).
- Raccourcis en double ou qui tapent un caractère en même temps (MoebiusXBIN 2.2.0, Moebius,
  Icy Draw, Moebius Beyond) ; Échap qui valide au lieu d'annuler (Durdraw, deux tickets).
- **Perte de focus** du canevas après un clic dans la barre d'outils, fatale pour un éditeur où l'on
  « dessine au clavier » (Icy Draw, septembre 2026).
- Les artistes de la scène refusent qu'on change les raccourcis historiques (« ANSI artists are a
  nostalgic bunch », PabloDraw).

### Outils de dessin (17)
- Les **demi-blocs** sont la logique la plus fragile : trois tickets Icy Draw en un mois
  (recolorer, remplir, tracer), ombrage limité aux blocs pleins dans Moebius, crayon de Textual Paint
  en cellule pleine faute de position souris au demi-caractère.
- **Symétrie** : une demande explicite existe (Moebius #241, janvier 2025, axes vertical, horizontal,
  radial) ; Icy Draw a un mode miroir mais sans axe visible. L'audit du 10 octobre disait n'en
  avoir trouvé aucune.
- Brosse uniquement carrée, pas de pipette de glyphe sur le canevas (refusée dans GJ! Edition),
  clic droit attendu = couleur de fond (convention pixel art), remplissage qui fuit en diagonale.

### Fichiers, import, export (14 + 14 + 12)
- **Aller-retour qui ne revient pas** : Petmate n'importe pas ce qu'il exporte ; Moebius Beyond
  perd l'attribut 0 et la hauteur de police ; Icy Draw relit un .icy 120×120 en 80×120 ; Durdraw a
  eu un format pickle illisible et une spécification publiée fausse (x/y inversés) qui a fait perdre
  du temps aux auteurs de convertisseurs ; Petmate9 n'ajoute pas l'extension et ne retrouve plus ses
  propres fichiers.
- **SAUCE et largeur** : fichiers sans SAUCE qui s'ouvrent vides (deux forks, 2023 et 2026), SAUCE
  écrit en double, largeur imposée à 80 colonnes à la relecture alors que les artistes enregistrent
  en 79 ou 132 pour les BBS ; il faut un **retour à la ligne explicite** pour Discord, Kitty et les
  BBS (REXPaint, fork christiansacks : un artiste repasse par TheDraw sous DOSBox).
- **Export terminal** : fonds qui bavent ou alternent noir/blanc à l'export UTF-8 (Moebius, fork
  truecolor), séquences truecolor non standard dans PabloDraw, palette par défaut écrite en 24 bits
  (fichier triplé). L'ANSI de Discord est jugé « pretty terrible and incomplete » par l'auteur de
  REXPaint.
- **Import d'images converties** : les sorties de chafa plantent Textual Paint et « look terrible »
  dans Moebius ; Petmate exige une capture PNG au pixel près ; la conversion d'image de Playscii est
  lente.

### Perte de données (9) et stabilité (11)
- **Pas de confirmation à la fermeture ni d'autosauvegarde** : Icy Draw, Ascii Draw, YuzuDraw.
- Plantage au copier sous Linux dans PabloDraw, ouvert depuis mars 2025, avec projet perdu en août
  2026 : l'utilisateur retourne à TheDraw en machine virtuelle.
- Opérations qui contournent l'historique : recadrage (Moebius Beyond), changement de palette qui
  vide les calques (Icy Draw), mise à jour par un agent IA qui efface l'historique (YuzuDraw).
- Échecs silencieux à l'enregistrement (XBIN de largeur impaire).

### Copier-coller vers d'autres fenêtres ou applications (réparti dans sélection/export)
Très fréquent : PabloDraw ne transfère pas la couleur entre instances (2023, doublon 2024), le fork
christiansacks ne copie plus du tout entre fenêtres sous macOS 27 (2 octobre 2026), Icy Draw a eu un
copier-coller cassé sous Linux puis une sélection amputée d'une ligne et d'une colonne, YuzuDraw copie
sans le fond, Ascii Draw ne sait pas coller.

### Couleur et palette (8)
16 cases maximum (MoebiusXBIN, demande d'artistes), outils qui retombent en 16 couleurs dans le fork
256 couleurs, palettes GIMP non lues par REXPaint (fil le plus vu : 16 628 vues), contrainte matérielle
PETSCII non imposée (un seul fond par écran), pas de couleurs ANSI dans le nouvel ASCII Art Tool de Steam.

### Documentation et découverte (6)
Pas de manuel ni d'infobulles (Moebius, débutants Durdraw), jargon de la scène jamais expliqué (iCE,
9 px, SAUCE), configuration ANSI de REXPaint périmée depuis sept ans, fonctions oubliées par l'auteur
lui-même (pipette multicalque), option documentée mais pas implémentée (Durdraw).

### Animation (aucune ligne)
Aucune plainte d'animation nouvelle dans les éditeurs de bureau : la fork christiansacks vient
d'ajouter l'ANSImation collaborative (juin 2026), Durdraw prépare des « brosses d'animation » façon
Deluxe Paint (0.31, 16 octobre 2026), Icy Draw anime par script Lua. La demande d'animation se
manifeste par ces ajouts, pas par des tickets.

## 3. Plaintes rares mais précises (à ne pas perdre)

- **Droite à gauche** : sur un système anglais/arabe, Ascii Draw dessinait du côté opposé à la
  souris, puis inversait `<` et `>` (2023). À retenir pour Asciitect, qui sera traduit : le canevas
  doit rester gauche-à-droite même si l'interface est RTL.
- **Claviers non QWERTY** : raccourcis Ctrl+< / Ctrl+> impossibles sur clavier nordique (Moebius,
  2019) ; l'aide affichait des symboles différents des touches réellement liées.
- **Stylet / tablette** : une équipe d'artistes au stylet ne peut pas utiliser les raccourcis au
  clic droit ; elle a quitté Icy Draw pour mauvaise optimisation tablette.
- **Écrans haute densité et échelles fractionnaires** : caractères illisibles sans zoom (Ascii Draw,
  août 2026), trait qui s'éloigne du curseur à 125 %/150 %, grille invisible à 200 % (Icy Draw).
- **Thème sombre** : texte du canevas noir sur fond noir (Ascii Draw, deux tickets).
- **Mouvement réduit** : les animations ASCII se figent sans le dire quand le système demande moins
  d'animations (HN, octobre 2026).
- **Très grands canevas** : dézoom insuffisant à 752×376 ou 300 lignes, proportions mal jugées.
- **Largeur des emoji** : une même icône vaut une ou deux cellules selon le terminal (Textual Paint).
- **Casse des extensions** : `.ANS` invisible sous Linux (PabloDraw), polices `.f16` introuvables
  (MoebiusXBIN).
- **CP437 lu en UTF-8** : un fichier RIP contenant ░▒▓█ fait planter PabloDraw.
- **Répertoire de travail** : REXPaint lancé depuis la recherche Windows ne voit plus ses images.
- **Traduction** : offres spontanées de traduction (espagnol pour Petmate et Icy Draw, russe pour
  Ascii Draw) ; aucun de ces outils n'est vraiment multilingue.

## 4. Volume et fréquence

- Fréquence attribuée sur l'ensemble des sources (audit du 10/10 compris) : 21 lignes
  « très-fréquent », 93 « récurrent », 59 « unique ».
- Les thèmes les plus transversaux (au moins 4 outils chacun) : plantage au lancement lié au GPU ou
  aux paquets ; touches F et absence de remappage ; copier-coller sans couleur ou entre fenêtres ;
  largeur 80 colonnes / SAUCE ; fermeture sans confirmation ; aller-retour de format qui perd de
  l'information.
- Poids : les réactions GitHub restent faibles (0 à 3 en général ; le ticket le plus réactionné de
  Textual Paint, PETSCII, en a 3). Le forum REXPaint donne des vues (6 000 à 16 600 par fil).
  Steam : 10 évaluations pour ASCII Art Tool, dont 9 sont des dessins sans texte.
- Statuts : 70 corrigés, 70 ouverts, 17 contournés, 6 refusés par l'auteur (calques dans GJ! Edition,
  pipette de glyphe, PNG approché dans Petmate, Markdown en couleur, répertoire de travail REXPaint,
  notarisation Petmate).

## 5. Ce que cela dit pour Asciitect

Transposable : 130 lignes « oui », 37 « partiel », 6 « non ». Les leçons les plus nettes, chacune
contrôlable automatiquement :
1. **Démarrage robuste** : repli logiciel si le GPU échoue ; binaire signé ; paquets dont
   l'architecture est indiquée.
2. **Raccourcis** : remappables, jamais liés aux seules touches F, avec préréglages « TheDraw /
   PabloDraw / Moebius » ; test de non-doublon de la table ; Échap annule toujours.
3. **Aller-retour de format** : tests « enregistrer puis relire = identique » pour chaque format,
   y compris attribut 0, police, largeur impaire, fichiers sans SAUCE.
4. **Export texte** : retour à la ligne explicite, largeur libre, codes couleur minimaux et
   standard, réinitialisation du fond à chaque ligne ; prévenir quand la cible (Discord, Markdown)
   perdra quelque chose.
5. **Historique** : toute opération (recadrage, palette, modification externe) passe par l'annulation ;
   confirmation à la fermeture et autosauvegarde.
6. **Presse-papiers riche** : couleur et fond conservés entre fenêtres, texte brut pour les autres
   applications.
7. **Demi-blocs** : la position souris au pixel permet ce que les outils terminal ne peuvent pas ;
   c'est aussi là que les éditeurs cassent le plus : à tester en priorité.
8. **Accessibilité** : canevas gauche-à-droite sous interface RTL, zoom et échelles fractionnaires,
   contraste en thème sombre, stylet sans clic droit, réglage « mouvement réduit » respecté et signalé.

## 6. Lacunes

- itch.io : seuls Playscii et le devlog REXPaint 1.70 sont archivés ; pas d'archive des pages
  REXPaint, ASCII Art Paint. Aucun contournement de la vérification anti-robot n'a été tenté.
- Forum REXPaint : contenu des fils 2024-2025 non archivé (titres seulement) ; rien après mars 2026.
- Reddit (r/roguelikedev, r/ANSIart) : inaccessible.
- Mastodon : aucune plainte trouvée ; la recherche plein texte exige un compte.
- Monodraw, ASCII Art Studio (Torchsoft), JavE : pas de traqueur ; peu ou pas de plaintes nouvelles.
- Aucune plainte trouvée sur la largeur CJK dans les éditeurs de bureau (seulement asciiflow, web,
  déjà cité), ni sur des palettes adaptées au daltonisme.
- Beaucoup de tickets YuzuDraw et Moebius Beyond sont écrits par le mainteneur lui-même : marqués
  dans la colonne `note`.
