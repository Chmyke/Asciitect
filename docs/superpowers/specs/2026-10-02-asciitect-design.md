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
| Plateforme | Bureau (Windows, et Linux depuis le 2026-10-17) et essai web, depuis un seul code Rust |
| Interface | egui / eframe |
| Police | Glyphes en pixels allumés ou éteints ; une TTF importée est convertie |
| Jeu de glyphes | Planche libre : on part de l'ASCII, on ajoute et on invente |
| Bibliothèque | Des polices fournies dès l'installation, plus celles de l'utilisateur |
| Modèle | Gratuit et libre (licence MIT, décision du 2026-10-11), distribué sur le site vitrine ; essai sur un second site, celui de l'application en ligne (2026-10-17) |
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
- **Calques et animation** : calques, frames avec durée, timeline, pelure d'oignon, lecture
  en boucle.
- **Exports** : PNG, GIF, texte brut (les caractères seuls, sans couleurs ni dessins de
  glyphes).

### Hors première version

Formats de la scène (.ans, .xp), vidéo, HTML, conversion d'image en ASCII, glyphes animés,
glyphes multicolores, scripts, mode tuilé, opacité et modes de fusion des calques.

Retirés le 2026-10-10 par Mickaël : l'**éditeur de tags d'animation** et la **planche de
sprites**. Ce sont des besoins de jeu vidéo, pas ceux du public visé, et ils alourdissent
l'outil. Le modèle et le format de fichier continuent de porter les tags (section 4) : un
fichier qui en contient les garde, sans que l'interface les montre.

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
- Format 2 (lot 7 a, morceau 2) : seulement pour un dessin en cases carrées, une ligne
  `cells square` juste après celle du canevas ; un dessin natif reste au format 1. La lecture du
  format 2 exige la ligne `cells` et accepte aussi `cells native`.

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
| 3. Calques et animation | Calques, frames, timeline, pelure d'oignon, lecture | Une animation à plusieurs calques se lit en boucle dans le logiciel |
| 4. Exports | GIF optimisé sans perte avec aperçu animé et poids final, texte brut | Le GIF relu restitue les pixels de l'animation à l'échelle choisie ; l'aperçu et le poids correspondent au fichier enregistré ; le fichier texte relu redonne les caractères de l'image courante |
| 5. Publication | Version web, installateur, les deux sites (vitrine et application en ligne), édition des raccourcis, version Linux | Le logiciel se télécharge depuis le site vitrine et s'essaie sur le site de l'application en ligne |
| 4 bis. Confort d'usage | Zoom sous ×1, préférences mémorisées, blocs, cadres et accents dans la police intégrée | Un grand dessin tient dans la fenêtre ; les réglages reviennent au lancement suivant ; un mur se dessine avec `█` |

**Détail du lot 1.** Il se fait en deux plans : 1a, tout ce qui ne dépend pas de l'interface
(`docs/superpowers/plans/2026-10-02-lot1a-socle-sans-interface.md`), puis 1b, l'application.
- Une police intégrée, dans le format natif, dont la licence autorise la redistribution et
  la modification ; la licence est vérifiée avant de l'embarquer.
- L'interface montre un calque et une frame ; le modèle en porte déjà plusieurs.
- `asciitect_cli` sait rendre un fichier en PNG et valider un fichier.
- La compilation web est vérifiée dès ce lot, pour que rien dans le socle ne suppose un
  disque ou un système particulier. La mise en ligne attend le lot 5.

### Détail du lot 4 — export GIF

Décision du 2026-10-10 : **A1, export exact uniquement**. La réduction volontaire des
couleurs (A2) n'est pas retenue. L'art utilise généralement peu de couleurs, choisies à la
main ; cela ne limite pas la palette libre du document et ne dispense pas de vérifier
les couleurs réellement utilisées par l'animation exportée.

**Fidélité et optimisation.**

- Conserver les pixels et la transparence du rendu à l'échelle entière choisie, sans
  lissage, tramage, quantification des couleurs ni suppression d'images distinctes.
- Optimiser automatiquement les tables de couleurs (entrées utilisées, couleurs
  identiques) et l'encodage des images complètes ou des zones de différences. Ces choix
  restent internes ; aucun curseur « qualité » ni sélecteur d'algorithme.
- Des images consécutives identiques peuvent être regroupées si leur durée cumulée et
  le résultat de la lecture sont préservés. Le nombre de blocs GIF n'est donc pas tenu
  d'être égal au nombre de frames du document.
- Gérer les effacements et la composition des images, y compris le passage d'un pixel
  opaque à transparent et le retour de la dernière image à la première en boucle.
  L'optimisation ne doit pas laisser de traces des images précédentes.
- Le gain dépend du dessin et de son animation ; ne pas promettre un pourcentage de
  réduction ni assimiler la réduction du nombre de pixels à celle du poids compressé.

**Limites du format.** Une table GIF comporte au plus 256 entrées, dont une réservée
lorsque la transparence est utilisée. Les palettes locales peuvent conserver des couleurs
différentes selon les images : le nombre de couleurs du document ou de toute l'animation
ne suffit pas, seul, à conclure que l'export est impossible. Si l'encodeur retenu ne peut
pas représenter exactement les couleurs et la transparence nécessaires, expliquer la
limite et refuser l'export ; ne jamais réduire les couleurs silencieusement.

Conserver les durées du document plutôt que proposer un réglage de cadence. Le GIF code
les délais par pas de 10 ms : lorsqu'une adaptation est nécessaire, l'annoncer et faire
jouer l'aperçu avec les durées effectivement encodées. Ne pas présenter la fidélité des
pixels comme une garantie de fidélité temporelle ; ne pas modifier les durées du document.

**Dialogue d'export.** Prolonger le dialogue existant, en conservant l'interface en anglais :

- Choix du format, échelle entière existante (minimum ×1) et dimensions en pixels.
- Pour le GIF, choix de lecture en boucle ou unique ; ce réglage ne sert pas à alléger
  le fichier et ne duplique pas les images pour représenter les répétitions.
- Aperçu animé sur damier, obtenu par décodage et composition du GIF préparé, avec accès
  à un affichage 1:1 pour examiner les pixels. Le comparatif original/optimisé est inutile
  et n'est pas proposé puisque l'optimisation préserve les pixels.
- Poids final mesuré sur les octets encodés, indication de fidélité des pixels et, si
  nécessaire, information sur l'adaptation des durées.
- Après un changement de réglage, préparer un nouveau résultat sans bloquer durablement
  l'interface. Tant qu'il n'est pas prêt, ne pas présenter l'ancien poids comme actuel ni
  permettre d'enregistrer un résultat périmé. Une erreur de préparation est explicite.
- Enregistrer les mêmes octets que ceux utilisés pour l'aperçu et le calcul du poids,
  sans réencodage divergent au clic sur Export.

**Contraintes et validation du futur lot.** Encodage/décodage dans `asciitect_io`, rendu
déterministe dans `asciitect_render`, présentation dans `asciitect_app`. Préserver la
compilation `wasm32-unknown-unknown` ; aucune nouvelle dépendance sans accord préalable
de Mickaël, ni recours obligatoire à un exécutable externe réservé au bureau.

Rattacher à `verify.ps1` les vérifications du contrat : GIF décodé et composé comparé au
rendu de référence à l'échelle choisie, transparence et effacements, raccord de boucle,
images identiques et durées cumulées, palettes locales et limites de couleurs, durées
adaptées signalées, poids égal au nombre d'octets enregistrés, invalidation de l'aperçu
après modification des réglages. Comparer la séquence visible dans le temps plutôt que
le seul nombre de blocs GIF. L'export texte brut reste dans le périmètre du lot 4 (détail
ci-dessous) ; la planche de sprites en est retirée (section 3).

Référence du format : [spécification GIF89a](https://www.w3.org/Graphics/GIF/spec-gif89a.txt).

### Détail du lot 4 — export texte

Décision du 2026-10-10 : **A1, un petit export**. Il sert à coller un dessin là où seul du
texte passe : un message, un README, un terminal.

**Ce qu'un fichier texte ne peut pas porter.** Un `.txt` contient des codes de caractères,
pas leur dessin : celui qui l'ouvre le voit dans sa propre police. Les couleurs, les
retouches de glyphes et les glyphes inventés ne s'y trouvent donc pas. L'export l'assume
et le dit ; « exporter ce qu'on voit » reste le rôle du PNG et du GIF.

**Ce qui est écrit.**

- L'image courante, calques visibles fusionnés selon la règle de superposition du rendu.
- Une ligne par rangée de la grille, de haut en bas.
- Une case sans glyphe donne une espace ; un glyphe qui a un caractère donne ce caractère ;
  un glyphe sans caractère donne `?`. Un caractère de contrôle (saut de ligne, tabulation)
  compte comme une absence de caractère : il casserait la grille.
- Cette règle est celle de la copie d'une sélection en texte. Une seule fonction la porte,
  utilisée par la copie et par l'export : les deux ne peuvent pas diverger.
- Les espaces de fin de ligne et les lignes vides de fin sont retirés. Les espaces et les
  lignes vides du début restent : ils portent la position du dessin.
- UTF-8 sans BOM, fins de ligne LF, un saut de ligne final. Un dessin vide donne un fichier
  vide.

**Dialogue d'export.** Un troisième format, **TXT**, à côté de PNG et GIF, en anglais
(« Text » nomme déjà l'outil de saisie) :

- L'échelle et les dimensions en pixels ne s'affichent pas pour ce format.
- Aperçu du texte exact qui sera écrit, en police à chasse fixe, défilable dans les deux
  sens. Seules les lignes visibles sont dessinées, pour qu'une grille de 1024 × 1024 reste
  fluide.
- Un avis permanent dit ce qui n'est pas exporté : couleurs et dessins de glyphes.
- Quand des cases utilisent un glyphe sans caractère, un second avis en donne le nombre et
  rappelle qu'elles sont écrites `?`. Sans case concernée, cet avis n'apparaît pas.
- Poids du fichier en octets, mesuré sur le texte préparé.
- Le texte est préparé une fois, à l'ouverture du dialogue ; Export enregistre ces mêmes
  octets, sans nouvelle conversion.
- Une image vide est signalée : le fichier serait vide.

**Enregistrement.** Fichier `.txt`, nommé par défaut d'après le projet. L'écriture passe
par un fichier temporaire puis un remplacement, et refuse d'écraser un projet (extension
`.asciitect` ou chemin du projet ouvert).

**Correction rattachée (audit du 2026-10-10).** L'export PNG écrivait directement dans le
fichier et ne refusait que le projet ouvert. PNG, GIF et texte passent désormais par la
même écriture protégée. L'action et son infobulle s'appellent « Export… », et non plus
« Export PNG ».

**Version web.** Comme pour le GIF : la conversion compile pour `wasm32-unknown-unknown`,
l'enregistrement d'un fichier reste réservé au bureau jusqu'au lot 5 et le dialogue le dit.

**Non retenu, pour ne pas le redemander.** Couleurs pour terminal (séquences ANSI), toutes
les frames dans un seul fichier, bouton de copie dans le dialogue (Tout sélectionner puis
Copier le fait déjà), choix du caractère de remplacement, commande dans `asciitect_cli`.
L'export de la police en fichier TTF, qui permettrait au texte de garder sa typographie
ailleurs, est une idée notée : c'est un chantier à cadrer à part.

**Contraintes et validation.** Conversion dans `asciitect_io`, règle du caractère dans
`asciitect_core`, présentation dans `asciitect_app`. Aucune nouvelle dépendance, aucun
changement du format de projet. Rattacher à `verify.ps1` :

- les trois cas de la règle, la superposition des calques, un calque masqué ignoré, le
  choix de l'image courante parmi plusieurs frames ;
- le retrait des espaces et des lignes de fin, la conservation de ceux du début, le dessin
  vide, un caractère hors ASCII, l'absence de retour chariot et de BOM ;
- le nombre de cases sans caractère ;
- la copie de sélection et l'export donnent le même texte pour les mêmes cases ;
- par l'interface : le format TXT affiche l'aperçu et les avis, l'avis chiffré n'apparaît
  que s'il y a lieu, le fichier enregistré contient exactement le texte de l'aperçu ;
- pour les trois formats : refus d'écraser un projet, et un fichier déjà présent reste
  intact quand l'export est refusé.

### Détail du lot 4 bis — confort d'usage

Décisions du 2026-10-10, par questions à choix (A1 à chaque fois). Trois fonctions
indépendantes, livrées avant le lot 5 : l'usage quotidien les réclame, et les préférences
mémorisées sont le préalable des raccourcis modifiables du lot 5.

**Zoom sous ×1.** Les crans de zoom sont ¼, ½, 1, 2, 3 … 32 : entiers au-dessus de 1 comme
aujourd'hui, moitiés en dessous. La molette, les boutons, les raccourcis et Ajuster parcourent
cette échelle ; une valeur hors échelle est ramenée au cran le plus proche. Ajuster choisit le
plus grand cran qui montre tout le dessin avec la place des poignées, et ¼ au minimum même si
le dessin déborde encore. Sous ×1 l'image est lissée : un trait d'un pixel reste visible,
atténué. À ×1 et au-dessus le rendu reste net, pixel pour pixel. La barre affiche « ½× » et
« ¼× ». Sélection, poignées, grille et cellule sous la souris fonctionnent aux crans réduits
sans traitement particulier. Non retenu : fraction libre, réglage du lissage.

**Préférences mémorisées.** Un fichier texte `preferences.txt` dans le dossier d'Asciitect de
l'utilisateur (celui qui contient `recovery`), première ligne `asciitect-preferences 1`, puis
une ligne `clé valeur` par réglage. Retenus : taille, position et état maximisé de la
fenêtre (décision du 2026-10-10 après relecture : la position est notée dans le fichier mais
**pas restaurée** au lancement, Windows place la fenêtre ; une position mémorisée sur un écran
débranché la rouvrirait hors de tout écran, sans remède visible) ; grille ; fond transparent ; pelure d'oignon ; boucle de lecture ; onglet actif du
panneau droit ; hauteur de la timeline ; dernier dossier des dialogues de fichiers, un seul
pour tous ; format, échelle et boucle du dialogue d'export. Jamais rien du document, ni la
police, ni le zoom. Lu une fois au lancement ; écrit par l'écriture atomique existante une
seconde après le dernier changement, et aussitôt quand la fenêtre se ferme. Un fichier absent,
abîmé, d'une version plus récente, une clé inconnue ou une valeur hors bornes donnent la
valeur par défaut de ce qui n'est pas lisible, sans message ; supprimer le fichier remet tout à
zéro. Une taille de fenêtre sous le minimum est ramenée au minimum. Les tests et la version
web n'écrivent rien (le lot 5 rangera le même texte dans la mémoire du navigateur). Non
retenu : fichiers récents, bouton de réinitialisation, mécanisme de persistance d'eframe (deux
dépendances), JSON, mémoriser la dernière police pour les nouveaux documents.

**Police intégrée.** `default.asciifont` passe de 95 à 351 glyphes : ASCII imprimable
(U+0020–U+007E), latin-1 (U+00A0–U+00FF, lettres accentuées), traits de cadre
(U+2500–U+257F) et blocs (U+2580–U+259F), tous tirés de font8x8 (domaine public, même
crédit), identifiants égaux aux points de code, régénérés par `examples/gen_default_font.rs`.
« Font8x8 Tall 8×16 » en dérive comme avant. Un nouveau document les a ; un document existant
garde sa police et les obtient en réappliquant la police intégrée (Fonts → Apply font), les
caractères déjà posés étant conservés. La saisie au clavier d'un caractère présent dans la
police le pose directement. Non retenu : grec, hiragana et autres familles de font8x8 ;
extension de l'import TTF.

**Contraintes et validation.** Aucune nouvelle dépendance ; aucun changement des formats
`.asciitect` et `.asciifont` (seul le contenu de la police intégrée change). Compilation
`wasm32-unknown-unknown` préservée : le fichier de préférences n'existe que sur le bureau.
Rattacher à `verify.ps1` :

- zoom : l'échelle des crans dans les deux sens et ses bornes, le rappel au cran le plus
  proche, Ajuster à ½ et à ¼ et son plancher, le libellé de la barre, les poignées visibles
  à Ajuster pour tout dessin qui tient à ¼, les options de texture (net en agrandissement,
  lissé en réduction) ;
- préférences : aller-retour texte ↔ valeurs, fichier absent, abîmé, de version future, clé
  inconnue, valeur hors bornes, fins de ligne Windows et BOM, taille sous le minimum ;
  application au lancement (grille, pelure, onglet, hauteur de timeline, export) et écriture
  dans le fichier une seconde après un changement ; dossier retenu après un choix de fichier ;
- police : nombre et plages de glyphes, identifiants, allure des blocs, trames, traits et
  accents, dérivée 8×16, un ancien projet s'ouvre, réappliquer conserve les lettres.

### Détail du lot 5 — découpage

Décisions du 2026-10-11 (questions à choix), complétées le 2026-10-17 (deux sites au lieu
d'une page, version Linux). Le lot 5 réunit cinq chantiers indépendants ; chacun a sa spec
détaillée, son plan et son verdict.

| Morceau | Contenu | Terminé quand |
|---|---|---|
| 5 a. Installateur | Un fichier à double-cliquer qui installe Asciitect sur Windows ; les dessins s'ouvrent d'un double-clic | L'installateur fabriqué par commande s'installe, ouvre un dessin et se désinstalle sans laisser de trace, sans intervention humaine |
| 5 b. Essai dans le navigateur | Point d'entrée web, fichiers par téléchargement, préférences dans la mémoire du navigateur | Le dossier web fabriqué par commande démarre dans Edge, y dessine, enregistre, rouvre et exporte des fichiers identiques à ceux du bureau, sans intervention humaine |
| 5 c. Les deux sites | Le site vitrine (on découvre, on voit le logiciel en action, on télécharge ; il fait la publicité de l'application en ligne) et le site de l'application en ligne (on essaie dans le navigateur ; un bandeau rappelle les versions Windows et Linux). Spec : `2026-10-17-sites-design.md` | Les deux sites se fabriquent et se vérifient par commande, chacun mène à l'autre, la vitrine montre le tournage rejoué (maquette validée le 2026-10-17) |
| 5 d. Raccourcis modifiables | Un écran pour changer les touches | À cadrer |
| 5 e. Version Linux | Une version à télécharger pour Linux, annoncée par les deux sites dès le lancement | À cadrer |

- **Ordre.** L'installateur d'abord : choix de Mickaël, la recommandation était de commencer
  par le navigateur, le plus incertain. Les raccourcis modifiables en dernier : son choix, ils
  restent dans la première version. Entre les deux, le navigateur précède les sites, dont les
  boutons « Essayer » et « Télécharger » dépendent des morceaux b et a. Linux vient après les
  sites (choix du 2026-10-17) ; la première version publique l'attend, puisque les sites
  l'annoncent.
- **Deux sites, pas une page** (2026-10-17). Le site vitrine et le site de l'application en
  ligne sont deux choses différentes, au design distinct ; « la page du site » ne s'emploie
  plus. Détail dans `2026-10-17-sites-design.md`.
- **Recette à l'œil du lot 4 bis.** Réponse de Mickaël : rien de bloquant. Ses remarques
  d'essai ne sont pas arrivées par écrit.

### Détail du lot 5 a — installateur

Décisions du 2026-10-11 : **les dessins `.asciitect` s'ouvrent d'un double-clic** (pas les
polices `.asciifont` : ouvrir une police seule n'a pas de sens évident) ; **Asciitect est
gratuit et libre, sous licence MIT**, comme Sortypix ; cadrage validé tel quel. Le précédent
est `Sortypix\packaging\` (Inno Setup 6) : sa recette est recopiée et adaptée, sans dépendance
entre les deux projets.

**Ce que voit l'utilisateur.**

- Un fichier `Asciitect-Setup-<version>.exe`. Deux écrans, en anglais comme le logiciel, sans
  droits d'administrateur : l'installation va dans le dossier de l'utilisateur
  (`%LOCALAPPDATA%\Programs\Asciitect`). Windows 64 bits seulement pour cet installateur ;
  Linux a son propre morceau, 5 e (décision du 2026-10-17).
- Un raccourci dans le menu Démarrer et un sur le bureau, posés d'office. Une case finale
  propose de lancer Asciitect.
- Les fichiers `.asciitect` portent l'icône d'Asciitect et s'ouvrent d'un double-clic.
- Installer une version plus récente remplace l'ancienne. Si Asciitect est ouvert,
  l'installateur demande de le fermer ; il ne force jamais la fermeture.
- La désinstallation retire le programme, les raccourcis et l'association des fichiers. Elle
  ne touche ni aux dessins, ni aux préférences, ni aux sauvegardes de secours
  (`%APPDATA%\Asciitect`).
- Windows présente le programme sous le nom « Asciitect », éditeur « Mickael Mancini », avec
  la version du dépôt (gestionnaire des tâches, propriétés du fichier, menu « Ouvrir avec »).
  Relevé du 2026-10-11 : le programme se présente aujourd'hui comme « asciitect_app », sans
  éditeur.
- **Limite assumée :** l'installateur n'est pas signé. Windows affiche un avertissement
  « éditeur inconnu » à son lancement ; la page du site l'expliquera et publiera l'empreinte
  SHA-256, comme celle de Sortypix. Une signature s'ajoute plus tard sans rien refaire.

**Ouverture d'un fichier au lancement.** C'est le seul changement de comportement du logiciel.

- `asciitect.exe <chemin>` ouvre ce projet. Le premier argument est un chemin, rendu absolu ;
  les suivants sont ignorés. Il n'y a pas d'options de ligne de commande.
- L'ouverture passe par la fonction de Fichier → Ouvrir : mêmes contrôles, mêmes messages,
  les deux ne peuvent pas diverger.
- Un fichier illisible (absent, abîmé, d'une version plus récente) laisse un dessin vide et
  affiche l'erreur habituelle.
- Des sauvegardes de secours en attente sont proposées comme aujourd'hui, par-dessus le dessin
  ouvert ; en récupérer une le remplace. Quand le fichier est illisible **et** que des
  sauvegardes attendent, aucun des deux messages n'est perdu : la récupération d'abord,
  l'erreur ensuite.
- Le dossier du dessin ouvert devient le dernier dossier des dialogues, comme après un choix
  dans Fichier → Ouvrir : l'export suivant s'ouvre à côté du dessin.
- Chaque double-clic lance une fenêtre de plus. Chacune a déjà sa sauvegarde de secours, que
  les autres fenêtres ne proposent pas, et son titre au nom du dessin. **Limite assumée :**
  les préférences sont lues au lancement et réécrites en entier par chaque fenêtre ; la
  dernière qui écrit l'emporte, sans abîmer le fichier (écriture par fichier temporaire).
- La version web n'a pas d'arguments : rien ne change pour elle.

**Association.** Inscrite pour l'utilisateur seul, donc sans droits d'administrateur :
l'extension `.asciitect`, un type « Asciitect drawing », l'icône du programme, la commande
`"<programme>" "%1"`. Rien d'autre n'est réclamé (`.asciifont`, `.txt`, `.png`, `.gif`). La
désinstallation l'efface.

**Licence et crédits.**

- `LICENSE` à la racine : MIT, « Copyright (c) 2026 Mickael Mancini ». Les crates déclarent
  cette licence. Ajouter ce fichier ne publie rien : rendre le dépôt public est un geste
  séparé, décidé à la mise en ligne.
- `packaging/THIRD-PARTY-NOTICES.txt`, en anglais, fabriqué par `scripts/notices.ps1` : les
  ressources fournies (police font8x8, domaine public ; palette Resurrect 64 de Kerrie Lake),
  puis chaque dépendance embarquée dans le programme Windows, avec sa licence et ses textes.
  Une dépendance sans licence, ou sous licence à réciprocité (GPL), arrête la commande.
- Les polices de l'interface viennent d'egui et sont dans le programme. Leurs licences (SIL
  OFL, Ubuntu Font Licence, celles de Hack et de la police d'icônes) sont rangées dans un
  sous-dossier de leur crate, pas à sa racine : la commande cherche dans toute la crate, et
  un contrôle échoue si une licence déclarée n'a pas son texte. Relevé du 2026-10-11 : le
  fichier publié de Sortypix nomme ces licences sans en reproduire le texte ; ne pas recopier
  ce défaut.
- Abel, police des tests d'import, n'est pas livrée : elle n'y figure pas.
- L'installateur pose `LICENSE` et `THIRD-PARTY-NOTICES.txt` à côté du programme.

**Fabrication.**

- `packaging/asciitect.iss` et `packaging/build-installer.ps1`. La version vient d'un seul
  endroit, le `Cargo.toml` du workspace, transmise au compilateur d'installateur.
- L'identifiant d'application d'Inno Setup est fixé une fois pour toutes : c'est lui qui fait
  qu'une version remplace la précédente.
- La commande refuse un arbre git modifié, et refuse un programme qui n'est pas celui que la
  vérification vient d'approuver (empreinte notée par `verify.ps1`).
- Sortie dans `packaging/out/`, ignoré par git : l'installateur et `SHA256.txt`. La copie
  vers le site appartient au morceau 5 c.
- Inno Setup 6 doit être installé ; son absence arrête la commande avec un message clair.

**Hors de ce morceau** (validé avec le cadrage) : signature payante, macOS et Linux (Linux : morceau 5 e), mise à
jour automatique (le logiciel n'a aucun accès réseau), association des polices.

**Écarté en écrivant, à réviser si besoin.** Une fenêtre unique qui recevrait les fichiers
suivants ; une case à cocher pour le raccourci du bureau (choix de Mickaël : posé d'office) ;
des traductions de l'installateur ; une archive sans installation ; la livraison de
`asciitect_cli`, outil de développement.

**Contraintes et validation.** Aucune nouvelle dépendance, aucun changement du format de
projet, compilation `wasm32-unknown-unknown` préservée. `verify.ps1` reste la seule commande
qui fait autorité.

À chaque `verify.ps1` :

- arguments de lancement : aucun, un chemin, un chemin relatif rendu absolu, des arguments en
  trop ;
- par l'interface : lancé avec un projet valide, le dessin est affiché, le titre porte son
  nom, rien n'est marqué modifié ; lancé avec un fichier illisible, dessin vide et erreur ;
  avec des sauvegardes en attente, la proposition s'affiche et la refuser laisse le dessin
  ouvert ; illisible et sauvegardes, les deux messages dans l'ordre ; le dossier des dialogues
  est celui du dessin ;
- `THIRD-PARTY-NOTICES.txt` est à jour (régénéré puis comparé) et contient le texte de chaque
  licence déclarée.

Avec `verify.ps1 -Installer`, avant une sortie, sur une machine qui a un vrai bureau :

- le programme final est construit, son empreinte notée, l'installateur fabriqué ;
- le test refuse de tourner si Asciitect est déjà installé ou si l'association existe : il ne
  doit pas abîmer une vraie installation ;
- installation silencieuse dans un dossier dont le nom contient une espace et un accent ; le
  programme posé a l'empreinte du programme vérifié ; ses propriétés disent « Asciitect »,
  l'éditeur et la version ;
- la commande d'association est exactement `"<programme>" "%1"` ; les deux raccourcis
  existent ;
- le programme installé est lancé sur un projet d'essai suivi par git (`packaging/`), copié
  dans un dossier à espace et accent ; le titre de sa fenêtre porte le nom du projet ; la
  fenêtre est fermée ;
- ce lancement n'utilise pas les vraies données de l'utilisateur (dossier de données
  redirigé) : `%APPDATA%\Asciitect` est identique avant et après le test ;
- désinstallation silencieuse : plus de programme, plus d'association, plus de raccourcis.

### Détail du lot 5 b — essai dans le navigateur

Décisions du 2026-10-11 (questions à choix) : **un avertissement avant de quitter l'onglet,
seulement si le dessin n'est pas enregistré**, et rien d'autre (pas de copie de secours en
ligne) ; **polices : import TTF et polices par fichier, sans la liste « Your fonts »** ; **le
téléphone n'est pas une cible : rien n'est prévu pour lui**, ni message ni détection ; **un
petit module web maison** pour les fichiers, plutôt qu'une bibliothèque de dialogues ; **le nom
du fichier est demandé à chaque enregistrement, déjà rempli**.

Une sonde jetable a précédé cette spec (`docs/maquettes/sonde-web/`, `NOTES.md`). Observé : le
logiciel entier s'affiche dans Edge en moins d'une seconde ; le fichier à télécharger pèse
5,6 Mio, 1,6 Mio une fois compressé par le serveur ; Edge sans fenêtre se pilote par son port
de débogage depuis un script Node sans aucune dépendance (clics, touches, fichier téléchargé
puis relu, fichier fourni à l'ouverture, avertissement de fermeture, mémoire du navigateur).
Non essayé : Firefox, Safari, macOS.

**Ce que voit l'utilisateur.**

- Une page qui occupe tout l'onglet : fond sombre, « Loading Asciitect… », puis le logiciel.
  C'est le logiciel entier, depuis le même code que le bureau, en anglais.
- Le titre de l'onglet est celui de la fenêtre du bureau : le nom du dessin, une étoile s'il
  est modifié, « — Asciitect ».
- Les quatre boutons de fichier (nouveau, ouvrir, enregistrer, exporter) sont là. Les messages
  « File export is available in the desktop app. » disparaissent.
- Après le chargement de ses trois fichiers, la page ne contacte plus personne : ni mesure
  d'audience, ni police distante, ni cookie.

**Ce que le navigateur n'a pas**, et qui reste un avantage du bureau : la copie de secours et
sa récupération, la liste « Your fonts » et ses boutons, le dernier dossier des dialogues, la
taille de fenêtre mémorisée, l'ouverture par double-clic, les raccourcis Ctrl+N et Ctrl+Maj+S.

**Ouvrir.**

- Ctrl+O ou le bouton : si le dessin est modifié, la confirmation habituelle d'abord ; puis le
  sélecteur de fichier du navigateur, limité aux `.asciitect`.
- Le fichier choisi passe par les contrôles de Fichier → Ouvrir du bureau : mêmes messages,
  l'erreur nomme le fichier, un fichier illisible ne change rien au dessin en cours.
- Le dessin prend le nom du fichier et n'est pas marqué modifié. Annuler le sélecteur ne fait
  rien.
- Un fichier trop gros est refusé avant d'être lu : 64 Mio pour un projet ou un
  `.asciifont` (la limite des polices du bureau ; le bureau, lui, n'en a pas pour un
  projet), 16 Mio pour une police TTF/OTF à importer, comme sur le bureau (précisé le
  2026-10-14 : appliquer 64 Mio à une TTF faisait lire le fichier en entier puis le refuser
  avec un autre message). La sorte de police se lit à l'extension du nom, connue avant la
  lecture (2026-10-17).

**Enregistrer.**

- Ctrl+S ou le bouton ouvre une petite fenêtre « Save drawing » : un champ avec le nom actuel,
  sans extension, déjà sélectionné. Entrée lance le téléchargement de `<nom>.asciitect` ;
  Échap annule et le dessin reste modifié.
- Un nom vide, ou contenant un caractère interdit dans un nom de fichier Windows
  (`\ / : * ? " < > |`), ne se valide pas : le bouton est grisé et la raison est écrite.
- Dès que le téléchargement est lancé, le dessin porte ce nom et n'est plus marqué modifié.
  **Limite assumée :** une page ne sait pas si le navigateur a vraiment écrit le fichier ; si
  la personne annule dans son navigateur, Asciitect croit le dessin enregistré.
- **Limite assumée :** chaque enregistrement dépose un nouveau fichier ; le navigateur numérote
  les suivants (« dessin (1).asciitect »).
- « Enregistrer puis continuer », depuis la confirmation d'un dessin modifié, passe par la
  même fenêtre ; l'annuler abandonne l'action en attente, comme annuler le dialogue de Windows.
- « Enregistrer sous » n'existe pas dans le navigateur : la fenêtre de nom le remplace.

**Exporter.** Le dialogue d'export est celui du bureau. PNG, GIF et texte partent en
téléchargement sous le nom du dessin (`<nom>.png`, `.gif`, `.txt`), sans demander de nom.

**Polices.** Le panneau « Fonts… » garde la bibliothèque fournie, « Open font… » et
« Export .asciifont… », qui télécharge `<nom>.asciifont`. « Open font… » passe par le
sélecteur du navigateur et par les contrôles du bureau.

**Un seul bouton pour ouvrir une police** (décision de Mickaël, 2026-10-17, sur le bureau
comme en ligne). « Open font… » remplace « Open .asciifont… » et « Import TTF / OTF… ». Le
sélecteur montre ensemble `.asciifont`, `.ttf` et `.otf`, rappelés en gris à côté du bouton.
L'extension du fichier, en majuscules ou minuscules, décide : `.ttf` et `.otf` sont convertis
avec les réglages et l'aperçu de l'import, tout autre fichier est lu comme une `.asciifont`.
Le bouton est grisé pendant qu'une police est lue ou convertie : une police à la fois.

**Avant de quitter.** Fermer l'onglet, le recharger ou partir ailleurs avec un dessin modifié
(ou une sélection flottante : la condition du bureau) fait apparaître la confirmation standard
du navigateur, dont le texte n'est pas le nôtre. Dessin enregistré : aucune question.

**Préférences.** Le texte du fichier de préférences du bureau, sans changement de format, est
rangé dans la mémoire du navigateur sous une seule clé, une seconde après le dernier
changement, et relu au démarrage. Sont retenus : grille, fond transparent, pelure d'oignon,
boucle de lecture, onglet et hauteur de la timeline, format, échelle et boucle d'export. Ne le
sont pas : la fenêtre et le dernier dossier. Une mémoire refusée (navigation privée) ou
illisible donne les réglages par défaut, sans message. **Limite assumée :** un réglage changé
moins d'une seconde avant de fermer l'onglet est perdu.

**Raccourcis et presse-papiers.**

- Le navigateur garde Ctrl+N (il ouvre une fenêtre) et Edge garde Ctrl+Maj+S : une page ne
  peut pas les reprendre. Dans le navigateur, « Nouveau » passe par son bouton ; son infobulle
  et l'aide (F1) n'annoncent pas de raccourci. Le morceau 5 d devra connaître cette liste.
- Les autres raccourcis de la table sont repris au navigateur : F1 ouvre l'aide d'Asciitect
  et non celle d'Edge, Ctrl+E ouvre l'export. Deux exceptions restent au navigateur : copier,
  couper et coller, qui atteignent le presse-papiers par lui ; et les simples caractères (les
  lettres d'outils), sans quoi un champ de texte ne recevrait plus la saisie (seconde sonde).
- Sur Mac, les infobulles et l'aide disent « Cmd » au lieu de « Ctrl » (report du lot 1 b, qui
  devient visible avec le navigateur).
- Le copier-coller fonctionne à l'intérieur d'Asciitect comme sur le bureau, et en texte avec
  les autres logiciels.

**Quand ça ne démarre pas, quand ça casse.**

- Le navigateur doit offrir WebGL 2. Sinon la page affiche « This browser cannot run
  Asciitect. The desktop app can. », sans tenter d'affichage dégradé : sur l'ancien WebGL, le
  canevas reste noir (lissage sous ×1 du lot 4 bis), et un second rendu ne pourrait être essayé
  sur aucune machine disponible. Même message quand JavaScript est coupé.
- Une panne du logiciel remplace l'image figée par un panneau : « Asciitect stopped. Unsaved
  changes are lost. » et un bouton « Reload ».
- Le lien vers le téléchargement du site vitrine s'ajoute à ces deux messages au morceau 5 c,
  avec le bandeau du site de l'application en ligne (`2026-10-17-sites-design.md`).

**Calculs longs.** Le navigateur n'offre pas de travail en arrière-plan à une page simple.
L'export GIF et l'import TTF deviennent des calculs pas à pas (une image de l'animation, un
paquet de glyphes) : un seul calcul, deux façons de le faire avancer. Les fichiers produits
sont identiques, à l'octet près, à ceux d'aujourd'hui. Le fil de la copie de secours ne change
pas.

- **Dans le navigateur**, l'interface fait avancer le calcul entre deux affichages, par
  quantités de travail bornées et comptées (pas d'horloge).
- **Sur le bureau, le calcul reste en coulisses**, dans un fil de travail, comme aujourd'hui.
  Décision de Mickaël du 2026-10-13, au vu des mesures : découpé dans la boucle d'affichage,
  le bureau saccadait pendant les gros exports (image d'interface la plus longue de 95 à
  587 ms, contre 1 ms avec le fil), pour un temps total inchangé. Le premier texte de cette
  spec disait l'inverse.
- La façon de faire du navigateur est compilée partout : les tests d'interface du bureau la
  rejouent, avec la quantité de travail par affichage qu'ils choisissent.
- **L'avancement s'affiche** pendant la préparation d'un GIF, sur le bureau comme en ligne :
  « Preparing GIF… 7 / 12 » (pas faits sur pas au total) au lieu d'un texte figé. Décision du
  2026-10-13.
- Changer un réglage du GIF ou fermer le dialogue abandonne le calcul au pas suivant. Sur le
  bureau, dans un même dialogue ouvert, le calcul du nouveau réglage ne part que lorsque le fil
  abandonné a fini son pas : il n'y a jamais plus d'une préparation GIF vivante. Fermer le
  dialogue n'attend pas le fil (comme avant la branche) : le rouvrir aussitôt peut recouvrir, le
  temps d'un pas, le fil qu'on abandonne. Pour
  l'import TTF, le comportement d'aujourd'hui est gardé : l'import en cours se termine (un
  quart de seconde au plus), l'aperçu est marqué périmé, et le nouvel import part quand la
  personne clique « Update preview » ; sinon l'aperçu ne bougerait plus pendant qu'on fait
  glisser un curseur.
- **Mesuré le 2026-10-13** (une seule machine, rapide ; `docs/maquettes/sonde-web/3/`) : un
  pas de GIF dure 34 ms dans le navigateur pour un dessin ordinaire (80 × 25 cases à
  l'échelle 4), 134 ms pour 160 × 50 cases, et dépasse 200 ms à partir d'environ 110 × 110
  cases à l'échelle 4 (jusqu'à 842 ms pour le plus gros GIF accepté). **Accepté par Mickaël** :
  la page saccade alors quelques secondes, l'avancement montre qu'elle travaille. Tous les
  pas de l'import TTF restent sous 2 ms.
- Tant que l'enregistrement n'existe pas en ligne, le dialogue GIF du navigateur prépare son
  aperçu, garde le bouton d'export grisé et la phrase « File export is available in the
  desktop app. ».

**Architecture.**

- Lire un projet depuis son texte, écrire son texte, produire les octets d'un PNG deviennent
  des fonctions sans disque, communes aux deux mondes. Le bureau garde autour d'elles ses
  dialogues, ses chemins et son écriture par fichier temporaire : son comportement et ses
  tests ne changent pas.
- Les enchaînements du navigateur (fenêtre de nom, téléchargement, fichier qui arrive plus
  tard, drapeau « à confirmer avant de quitter », préférences) sont du code ordinaire, compilé
  partout, écrit contre une petite interface « ce que le navigateur sait faire ». Les tests
  d'interface habituels les rejouent sur le bureau avec un faux navigateur.
- Seule une couche mince appelle réellement le navigateur : sélecteur de fichier,
  téléchargement, mémoire, avertissement de fermeture, titre de l'onglet, reprise des touches.
  Elle n'existe que pour la cible web et n'est couverte que par le banc d'essai décrit plus
  bas ; aucune règle n'y vit.
- La logique d'attente avant écriture des préférences quitte `App` pour un type sans disque,
  servi par le fichier du bureau comme par la mémoire du navigateur (report du lot 4 bis, avec
  le cycle `layout` ↔ `preferences` et les valeurs d'export en double).

**Fabrication.**

- `packaging/web/index.html` (suivi par git) et `packaging/build-web.ps1`, qui produit
  `packaging/out/web/` : `index.html`, `asciitect.js`, `asciitect_bg.wasm`, `LICENSE`,
  `THIRD-PARTY-NOTICES.txt`. Le dossier ne contient que des chemins relatifs : il se pose tel
  quel dans n'importe quel sous-dossier d'un site.
- Les crédits couvrent aussi ce que la version web embarque : `scripts/notices.ps1` traite les
  deux cibles, sous les mêmes contrôles.
- **Aucun chemin du dossier utilisateur dans ce qui est publié.** Relevé du 2026-10-11
  (seconde sonde) : `C:\Users\micka\…` apparaît 374 fois dans `asciitect.exe` et 237 fois dans
  le fichier web. Les deux fabrications (web et installateur) l'effacent, et échouent si le
  chemin du profil se trouve encore dans le fichier produit.
- Le fichier web de plus de 8 Mio arrête la commande : c'est le signe d'une compilation de
  mise au point (29 Mio) partie à la place de la bonne.
- Outils : `wasm-bindgen` en ligne de commande, à la version exacte du `Cargo.lock` ; Node 22
  ou plus récent et Edge pour le banc. Un outil absent ou de mauvaise version arrête la
  commande avec la marche à suivre.
- Dépendances : le premier plan en déclare quatre, `wasm-bindgen`, `wasm-bindgen-futures`,
  `web-sys` et `log` (le journal dans la console du navigateur), pour la cible web seulement.
  `js-sys` est disponible (déjà dans `Cargo.lock`) pour les plans suivants, s'ils en ont
  besoin. Toutes sont déjà dans `Cargo.lock` : aucun paquet nouveau. Le programme Windows
  n'en reçoit aucune.

**Hors de ce morceau.** La mise en ligne, l'adresse de l'essai, les deux sites et le bouton
« Essayer » de la vitrine (morceau 5 c) ; le téléphone ; la copie de secours et « Your fonts » en ligne.

**Écarté en écrivant, à réviser si besoin.** Le vrai « Enregistrer » qui réécrit le même
fichier (Chrome et Edge seulement : un second chemin à entretenir) ; déposer un fichier sur la
page pour l'ouvrir ; l'usage hors connexion ; un rendu dégradé pour l'ancien WebGL ; demander
aussi le nom des exports ; un raccourci de remplacement pour « Nouveau » ; un outil de
réduction du fichier web (gain non mesuré) ; un banc pour Firefox et Safari (il demanderait un
pilote à installer).

**Ajouté en écrivant, non discuté au cadrage** : les crédits de la version web ; la limite de
64 Mio ; « Cmd » sur Mac ; le garde-fou de 8 Mio ; `asciitect-cli` complété pour servir de
référence au banc (voir plus bas).

**Risques connus.**

- Un pas du GIF est une image entière : à grande échelle, la page saccade pendant l'export
  en ligne. Mesuré et accepté le 2026-10-13 (voir « Calculs longs »). Non mesuré : une
  machine lente, Firefox, Safari.
- Le sélecteur de fichier s'ouvre une image après le clic. Edge l'accepte (observé) ; Safari
  est plus strict et n'a pas été essayé.
- Comment le banc désigne un bouton sans coordonnées fragiles, et comment il prive Edge de
  WebGL 2 pour l'essai du message : à sonder en écrivant le plan.

**Contraintes et validation.** Aucun changement du format de projet ni du format des
préférences. Sous Windows, le bureau ne change que par le calcul pas à pas. `verify.ps1`, sans option, reste
la seule commande qui fait autorité : l'étape « compilation pour le web » y devient la
fabrication du dossier web suivie du banc.

À chaque `verify.ps1`, sur le bureau, par les tests d'interface et un faux navigateur :

- ouvrir : le projet choisi est affiché, le titre porte son nom, rien n'est modifié ; un
  fichier illisible laisse le dessin et donne l'erreur à son nom ; un dessin modifié demande
  confirmation d'abord ; un fichier trop gros est refusé ;
- enregistrer : la fenêtre s'ouvre avec le nom actuel ; Entrée produit un seul téléchargement,
  au bon nom, dont le contenu est le texte du projet ; le titre suit, le dessin n'est plus
  modifié ; nom vide ou interdit non validable ; Échap n'enregistre rien ; « enregistrer puis
  continuer » enchaîne l'action en attente, et s'arrête si la fenêtre est annulée ;
- exporter : PNG, GIF et texte partent au nom du dessin, avec les octets des fonctions
  d'export ;
- polices : ouvrir une `.asciifont`, importer une TTF avec ses réglages, exporter ; pas de
  « Your fonts » ;
- avant de quitter : le drapeau suit l'état modifié et la sélection flottante ;
- préférences : écrites une seconde après le changement, relues au démarrage, sans fenêtre ni
  dossier ; une mémoire refusée ou illisible donne les réglages par défaut ;
- raccourcis : pas de Ctrl+N ni de Ctrl+Maj+S annoncés dans le navigateur ; « Cmd » sur Mac ;
- calcul pas à pas : le GIF et la police importée sont identiques quel que soit le nombre de
  pas ; un changement de réglage arrête le calcul en cours.

À chaque `verify.ps1`, dans Edge sans fenêtre, sur le dossier fabriqué :

- la page démarre avant un délai fixé, sans erreur ni avertissement dans la console
  (avertissements graphiques compris), et le titre de l'onglet est le bon ;
- un trait tracé sur le canevas met l'étoile au titre, et quitter la page déclenche alors la
  confirmation du navigateur ;
- Ctrl+S puis Entrée : un fichier est téléchargé, `asciitect-cli check` l'accepte, et quitter
  la page ne demande plus rien ;
- un projet d'essai suivi par git, ouvert puis enregistré, redonne le même fichier à l'octet
  près ; son export PNG, son export GIF, son export texte et la police importée d'une TTF
  d'essai sont identiques à ce que `asciitect-cli` produit sur le bureau pour les mêmes
  réglages (la commande gagne ce qui lui manque pour cela). Pour la police, « identique »
  veut dire mêmes caractères et mêmes pixels : « Apply font » fond la police importée dans
  celle du dessin et renumérote les glyphes, les identifiants du fichier diffèrent donc de
  ceux d'un import seul (constaté le 2026-10-14) ;
- une préférence changée est retrouvée après rechargement de la page ;
- F1 ouvre l'aide d'Asciitect sans ouvrir d'onglet ; Ctrl+E ouvre l'export ;
- sans WebGL 2, le message s'affiche à la place du logiciel.

Prouvé une fois, à la manière du lot 5 a (un commit qui casse, un commit qui l'annule) : une
panne au démarrage fait échouer le banc et affiche le panneau ; un avertissement de fermeture
retiré fait échouer le banc.

À regarder à l'œil par Mickaël : l'essai à la main dans Edge ou Chrome, et dans Firefox s'il
l'a ; un copier-coller avec un autre logiciel ; la sensation d'un gros export GIF ; le texte
de la confirmation du navigateur.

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
