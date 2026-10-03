# Asciitect — design

Date : 2026-10-02 · Statut : validée le 2026-10-02 · Nom de travail : Asciitect

## 1. Intention

Un éditeur d'art ASCII pour le grand public, très inspiré d'Aseprite : on dessine des images
et des animations en caractères, on choisit sa police, on la retouche glyphe par glyphe, et
chaque retouche se voit aussitôt dans le dessin et l'animation.

Asciitect est distinct de SKETCH, l'outil sur mesure d'Alphactory, qui reste tel quel.

**Ce qui le démarque.** Retoucher une police en direct existe déjà (Icy Draw). Aucun outil
ne réunit en revanche les quatre : une timeline à la Aseprite, l'édition de glyphes en
direct, la couleur libre et l'export GIF, dans une interface accessible. La police est ici
un objet de création au même titre que le dessin.

**Réussite de la première version publique.** Une personne installe le logiciel (ou l'essaie
dans son navigateur), dessine un sprite animé sur plusieurs calques, retouche un glyphe en
voyant l'animation changer, et exporte un GIF.

## 2. Décisions validées

| Sujet | Décision |
|---|---|
| Plateforme | Bureau et essai web, depuis un seul code Rust |
| Interface | egui / eframe |
| Police | Glyphes en pixels allumés ou éteints ; une TTF importée est convertie |
| Jeu de glyphes | Planche libre : on part de l'ASCII, on ajoute et on invente |
| Bibliothèque | Des polices fournies dès l'installation, plus celles de l'utilisateur |
| Modèle | Gratuit, distribué sur le site vitrine |
| Première version publique | La promesse entière, construite en lots internes |
| Langue de l'interface | Anglais seulement |
| Format de projet | Texte lisible, un seul fichier, police incluse |
| Identité visuelle | Famille Sortypix : palette sombre, accent bleu, icônes au trait |
| Disposition | Peinture à gauche, police à droite, timeline en bas |
| Couleurs | Par référence à la palette : modifier une entrée recolore le dessin |
| Superposition des calques | Par cellule : le glyphe du dessus remplace celui du dessous |

## 3. Périmètre

### Dans la première version publique

- **Dessin** : crayon, gomme, ligne, rectangle, remplissage, pipette, sélection avec
  déplacement et copier/coller, saisie de texte au clavier, annuler/rétablir, zoom.
- **Couleurs** : couleurs libres, palette par document, couleur de trait et de fond.
- **Police** : bibliothèque intégrée, import TTF, planche de glyphes extensible, éditeur de
  glyphes en direct, enregistrement d'une police pour la réutiliser.
- **Calques et animation** : calques, frames avec durée, timeline, pelure d'oignon, tags
  d'animation, lecture en boucle.
- **Exports** : PNG, GIF, planche de sprites, texte brut quand les glyphes correspondent à
  de vrais caractères.

### Hors première version

Formats de la scène (.ans, .xp), vidéo, HTML, conversion d'image en ASCII, glyphes animés,
glyphes multicolores, scripts, mode tuilé, opacité et modes de fusion des calques.

## 4. Le document

- Une grille de cellules. Une cellule porte un glyphe, une couleur de trait et une couleur
  de fond ; le fond peut être transparent ; une cellule peut être vide.
- Une police par document, à taille de cellule fixe (largeur × hauteur en pixels).
- Un glyphe est un masque de pixels teinté par la couleur de trait. Il a un identifiant
  stable et, quand il en a un, le caractère qu'il représente.
- **Couleurs par référence.** Une cellule désigne une entrée de la palette du document. La
  palette n'a pas de taille limite : choisir une couleur libre l'y ajoute. Modifier une
  entrée recolore donc tout le dessin, comme retoucher un glyphe le redessine.
- **Aplatissement par cellule.** Pour chaque case, en descendant depuis le calque le plus
  haut : on garde le premier glyphe rencontré, et on s'arrête au premier fond non
  transparent, qui cache tout ce qui est dessous. L'image aplatie reste ainsi une grille de
  cellules : c'est ce qui garde l'export en texte possible.
- Calques (nom, visible, verrouillé), frames (durée en millisecondes), une grille de
  cellules par couple calque × frame, tags (nom, première et dernière frame).

Le modèle porte calques et frames dès le lot 1, même si l'interface ne les montre qu'au
lot 3 : c'est ce qui évite une refonte.

## 5. Architecture

Un workspace Rust de cinq crates, chacune avec un seul rôle.

| Crate | Rôle | Dépend de |
|---|---|---|
| `asciitect_core` | Document, opérations d'édition, annuler/rétablir | Rien |
| `asciitect_render` | Transformer une frame en image, de façon déterministe | `core` |
| `asciitect_io` | Fichiers de projet et de police, import TTF, exports | `core`, `render` |
| `asciitect_app` | Interface egui, bureau et web | Les trois ci-dessus |
| `asciitect_cli` | Les mêmes fonctions sans interface | Les trois premières |

**Trajet d'une action.**
1. Un geste devient une opération nommée (poser un glyphe, allumer un pixel de glyphe,
   changer une entrée de palette).
2. `core` l'applique, renvoie l'opération inverse et la zone touchée.
3. `render` redessine cette zone, l'interface l'affiche.

Retoucher un glyphe ou une couleur suit le même trajet : les cellules qui s'y réfèrent sont
redessinées. L'effet en direct vient de la structure, sans mécanisme à part.

**Règles de frontière.**
- Aucune règle métier dans `app` : elle traduit des gestes en opérations et affiche.
- `core` ne lit ni n'écrit de fichier et ne connaît pas egui.
- Le rendu se fait sur le processeur, par copie de masques à une échelle entière. Une même
  entrée donne toujours la même image, au pixel près.
- Un trait de crayon complet forme une seule étape d'annulation.

## 6. Format de fichier

- Extension `.asciitect`, texte UTF-8, fins de ligne LF, un fichier par projet.
- Première ligne : `asciitect <version>`. Un fichier d'une version plus ancienne est relu et
  converti ; une version inconnue donne un message clair sans rien écraser.
- Blocs dans l'ordre : taille du canevas, taille de cellule, palette (couleurs en
  hexadécimal), police (chaque glyphe dessiné en lignes de `.` et `#`, avec son identifiant
  et son caractère éventuel), calques, frames, puis les grilles de cellules.
- Une cellule s'écrit `glyphe:trait:fond` en références courtes, `.` pour une cellule vide.
- Une police seule s'enregistre dans un fichier `.asciifont`, qui reprend le bloc police.
- Écrire puis relire un document redonne exactement le même document.

La grammaire exacte est fixée dans le plan du lot 1.

## 7. Interface

Précisé par `2026-10-03-ergonomie-design.md` (disposition, couleurs, taille du dessin,
icône de l'application).

- **Disposition** : barre d'icônes en haut (fichier, annuler, nom du document, zoom,
  export, raccourcis) ; outils et palette à gauche ; canevas au centre ; planche de glyphes
  et éditeur de glyphes à droite, toujours visibles ; timeline en bas ; barre d'état.
- **Identité** : la palette de Sortypix (`#0d1117`, `#161b22`, `#1c232c`, `#283039`,
  texte `#e6edf3`, texte discret `#8b98a5`, accent `#58a6ff`). Vert et rouge réservés au
  sens. Thème sombre uniquement. Le module de thème est recopié de Sortypix, sans dépendance
  entre les deux projets.
- **Icônes** : monochromes, dessinées par code au trait de 1,5 px, sans police d'icônes ni
  fichier externe. L'accent apparaît au survol et à la sélection.
- **Principes hérités** : des icônes plutôt que des mots, une infobulle « action ·
  raccourci » par bouton, raccourcis définis dans une seule table, aucun message en cas de
  succès, aucun accès réseau.

## 8. Ne jamais perdre un travail

- Sauvegarde de récupération automatique, proposée au lancement suivant après un arrêt
  brutal.
- Un enregistrement écrit d'abord un fichier temporaire, puis remplace l'ancien.
- Un fichier illisible ou une TTF invalide donne un message clair et ne modifie rien.

## 9. Vérification

Une seule commande fait autorité, `verify.ps1`, lancée à la fin de chaque lot. Elle enchaîne :

1. Formatage et lint sans avertissement.
2. Tests de `core` : chaque opération, et « appliquer puis annuler redonne le document ».
3. Tests de `io` : aller-retour des fichiers, GIF relus et comparés à leurs frames.
4. Tests de `render` : images de référence comparées au pixel près.
5. Tests d'interface par l'outil de test d'egui, pour les enchaînements de gestes.
6. Compilation de `app` pour le web.

Un contrôle qui n'est pas rattaché à cette commande n'existe pas. Seule l'apparence reste à
juger à l'œil.

Point à confirmer au début du lot 1 : que l'outil de test d'egui couvre bien les
enchaînements de gestes sur le canevas. S'il ne le fait pas, ces enchaînements sont testés
au niveau des opérations, sous l'interface.

## 10. Découpage en lots

Chaque lot a sa spec détaillée, son plan et son verdict de vérification.

| Lot | Contenu | Terminé quand |
|---|---|---|
| 1. Socle et dessin | Les cinq crates, le modèle complet, le format, le rendu, la commande de vérification, le canevas et les outils de dessin, la palette, la planche de glyphes en lecture, l'export PNG, la récupération | On dessine une image fixe en couleurs avec une police intégrée, on l'enregistre, on la rouvre, on l'exporte en PNG |
| 2. Police | Import TTF, bibliothèque intégrée, planche extensible, éditeur de glyphes en direct, fichiers `.asciifont` | Retoucher un pixel de glyphe change le dessin aussitôt ; une police se réutilise d'un projet à l'autre |
| 3. Calques et animation | Calques, frames, timeline, pelure d'oignon, tags, lecture | Une animation à plusieurs calques se lit en boucle dans le logiciel |
| 4. Exports | GIF, planche de sprites, texte brut | Le GIF exporté, relu, redonne les frames du document |
| 5. Publication | Version web, installateur, page du site, édition des raccourcis | Le logiciel se télécharge et s'essaie depuis le site |

**Détail du lot 1.** Il se fait en deux plans : 1a, tout ce qui ne dépend pas de l'interface
(`docs/superpowers/plans/2026-10-02-lot1a-socle-sans-interface.md`), puis 1b, l'application.
- Une police intégrée, dans le format natif, dont la licence autorise la redistribution et
  la modification ; la licence est vérifiée avant de l'embarquer.
- L'interface montre un calque et une frame ; le modèle en porte déjà plusieurs.
- `asciitect_cli` sait rendre un fichier en PNG et valider un fichier.
- La compilation web est vérifiée dès ce lot, pour que rien dans le socle ne suppose un
  disque ou un système particulier. La mise en ligne attend le lot 5.

## 11. Contraintes

- **Licences des polices.** Toute police fournie est redistribuable et modifiable ; sa
  licence est vérifiée une par une et ses crédits sont affichés dans le logiciel.
- **Version web.** Ouverture et enregistrement par téléchargement de fichier ; pas d'accès
  aux polices installées sur la machine.
- **Documentation en français, code et commentaires en anglais.**

## 12. Concurrents de référence

Relevé du 2026-10-02, à revérifier avant publication.

| Outil | Ce qu'il a | Ce qui lui manque |
|---|---|---|
| Icy Draw | Éditeur de police bitmap en direct, calques, GIF | Timeline dessinée (animation par script Lua) |
| ASCII Motion | Timeline, pelure d'oignon, calques | Polices personnalisées, GIF (non testé) |
| REXPaint | Calques, couleur libre, polices personnalisées | Animation, autre système que Windows |
| Playscii | Frames, pelure d'oignon, GIF | Maintenance, éditeur de glyphes |
