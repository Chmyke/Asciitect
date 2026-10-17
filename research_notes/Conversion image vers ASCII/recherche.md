# Conversion d'image en ASCII et calque d'image de référence — recherche (2026-10-17)

Recherche web et lecture du dépôt, sans rien modifier dans le code. Elle prépare le brainstorm sur deux
fonctions : (1) le **calque d'image de référence**, une image placée sous le dessin pour décalquer ;
(2) la **conversion automatique image → cellules**, avec plusieurs algorithmes, des réglages en
direct, une graine et un remplacement rapide (« ici il a mis un A rouge, je veux un V rouge ou un A
orange »).

Deux décisions de Mickaël du 2026-10-17 sont prises en compte. **(a)** La conversion entre dans la
première version publique (gros lot, cadré à part) : la ligne 56 de la spec qui la met hors v1 est
dépassée. **(b)** Un réglage par dessin, le **pas de cellule** : « natif » (la case de la police,
par exemple 8×16, haute) ou « carré » (glyphe centré, non étiré, marge ajoutée sur le petit côté :
8×16 affiché en 16×16, la marge prend la couleur de fond). Les parties 8.6, 9 et 10 en tirent les
conséquences.

**Légende.**
- **[vérifié]** : lu dans une source pendant cette recherche (URL en partie 11).
- **[dépôt]** : lu dans le code ou les notes d'Asciitect.
- **[inférence]** : mon raisonnement ; à discuter.
- **[estimation]** : ordre de grandeur calculé, pas mesuré. Je n'ai lancé aucune compilation.

Les notes existantes (`../Audit concurrentiel éditeurs ASCII/`, `../Reproches utilisateurs ASCII et
pixel art/`) ne sont pas recopiées : j'y renvoie quand elles suffisent.

---

## 1. Résumé en 15 lignes

1. Deux familles d'art texte : **tonal** (densité d'encre ≈ luminosité) et **structurel** (contours
   suivis par `/ | \ _`). Aucun algorithme ne fait bien les deux [vérifié : Xu 2010, Kuehn 2021].
2. L'avantage décisif d'Asciitect : les glyphes sont **des masques 1 bit connus au pixel près**. On
   peut donc comparer directement l'image aux vrais glyphes, à la résolution de la police, au lieu de
   deviner leur densité comme les convertisseurs pour terminal [dépôt + inférence].
3. Avec deux couleurs libres par case et une erreur quadratique (L2), **les meilleures couleurs de
   trait et de fond d'un glyphe ont une formule fermée** : moyenne des pixels sous le masque, moyenne
   des autres. Tester les 256 glyphes revient à 256 sommes masquées par case [inférence mathématique,
   et c'est ce que fait chafa en mode « average », vérifié].
4. Contrainte « palette du document » : sous L2, la meilleure entrée est **exactement** celle la plus
   proche de chaque moyenne. Pas besoin de tester les paires de couleurs [inférence mathématique].
5. Il faut calculer en **lumière linéaire**, puis comparer dans un espace perceptif (**OKLab** :
   simple, et meilleur que CIELAB sur les teintes) [vérifié : Ottosson, Surma].
6. chafa (la référence pour terminal) : bitmap 8×8 par case, couple de couleurs contrastées, au plus
   8 candidats, puis erreur exacte ; recherche exhaustive à partir de `--work 8` [vérifié, code source].
7. Le « 6D » d'Alex Harri (2026) : 6 cercles d'échantillonnage par case, recherche du plus proche
   voisin, plus deux renforcements de contraste. ASCII Motion l'a déjà repris tel quel [vérifié].
8. Les méthodes d'optimisation (recuit simulé) et apprises (arbre de décision, réseaux) prennent des
   minutes ou exigent un entraînement **par police**. Elles ne vont pas avec une police qu'on retouche
   en direct [vérifié : 4 à 15 min chez Xu, 1 h d'entraînement chez Markuš].
9. Pour 120×60 cases, 256 glyphes, police 8×16 : la rampe de densité prend < 2 ms. La forme exacte en
   couleur prend ~0,1 à 0,3 s en natif. Avec un tri des candidats par popcount, on descend à ~10 à
   30 ms [estimation].
10. Le direct tient par une **chaîne d'étapes mises en cache**. Chaque curseur ne recalcule que
    l'étage qu'il touche. Garder les **8 meilleurs candidats par case** rend les remplacements et
    les exclusions instantanés [inférence].
11. Remplacement rapide : **pipette de classe** dans l'aperçu (clic sur un A rouge → les cases de la
    même classe s'allument → choix parmi les glyphes classés par coût), plus une **rampe éditable**
    et des **glyphes interdits / favoris** [inférence, inspirée d'ASCII Motion et chafa].
12. Après validation, les cases sont ordinaires. Le « remplir partout » avec masques de canaux
    (lot 7a prévu) fait déjà le « A rouge → V rouge » sur le dessin [dépôt + inférence].
13. Calque de référence : Aseprite (non modifiable, plus fin que le canevas), Krita (opacité,
    désaturation, rotation, incorporé ou lié), Moebius et Petmate9 (calque guide convertible).
    Demande récurrente des utilisateurs [vérifié].
14. Pas carré : la case découpée dans l'image est carrée, mais le glyphe n'en couvre que la moitié
    centrale (pour 8×16). La forme compte moitié moins, le fond porte le ton, et le texte exporté
    paraîtra étiré dans un terminal [inférence].
15. Recommandation : quatre modes, **Forme** (par défaut), **Densité**, **Contours** et **Blocs**
    (un préréglage de Forme), plus plus tard un « Affiner » itératif en tâche de fond (partie 9).

---

## 2. Panorama des algorithmes

### 2.1 Tableau de jugement

« Adapté 1 bit » : peut-il exploiter nos vrais masques de glyphes, y compris les glyphes inventés ?

| Famille | Qualité visuelle | Fidélité aux formes | Coût temps réel (120×60, 256 glyphes) | Simplicité | Adapté 1 bit | Verdict |
|---|---|---|---|---|---|---|
| Rampe de densité (moyenne → glyphe trié par encre) | moyenne, floue sur les bords | faible | ★★★ < 2 ms | ★★★ | ★★★ (popcount exact) | Indispensable, mode « Densité » |
| Rampe + tramage au niveau case (Bayer / Floyd–Steinberg) | bonne sur les dégradés | faible | ★★★ | ★★★ | ★★★ | Option du mode Densité |
| Sous-cases 2×2 + table (aalib) | bonne pour l'époque | moyenne | ★★★ | ★★ | ★★ (table à reconstruire par police) | Supplantée par le 6D ou la forme exacte |
| Vecteur de forme 6D (Harri) + plus proche voisin | bonne, bords nets | bonne | ★★★ ~5 ms | ★★ | ★★ (vecteurs calculables sur nos masques, mais 6 nombres résument mal 8×16) | Variante rapide possible ; inférieure à la forme exacte chez nous |
| Forme exacte, L2/MSE, deux couleurs en formule fermée | très bonne | très bonne | ★★ 0,1-0,3 s ; ★★★ avec présélection | ★★ | ★★★ (c'est le modèle de rendu lui-même) | **Mode par défaut « Forme »** |
| SSIM par case | bonne pour les traits, perd le ton | très bonne | ★★ si fenêtre unique (même coût que L2) ; ★ avec fenêtres gaussiennes | ★★ | ★★★ | Option de pondération, pas un mode à part |
| Contours (DoG/Sobel → masque de bords → appariement tolérant) | très bonne sur dessins et logos, bruitée sur photos | excellente sur les traits | ★★ ~20-50 ms | ★★ | ★★★ | Mode « Contours » |
| Orientation seule (Sobel → 4 directions → `| - / \`) | style « shader », pauvre | moyenne | ★★★ | ★★★ | ★ (suppose des glyphes de trait précis) | Cas particulier de Contours, à ne pas exposer seul |
| AISS structurel + déformation (Xu 2010) | excellente sur du dessin au trait | excellente | ✗ 4 à 15 min par image | ✗ | ★★ | Hors de portée en direct |
| Recuit simulé / itératif (Kuehn 2021) | excellente sur le ton | bonne | ✗ ~0,6-0,9 s par position | ★ | ★★★ | Possible plus tard en « Affiner » de fond, sur la grille déjà calculée |
| Arbre de décision appris (Markuš 2015) | ≈ SSIM | ≈ SSIM | ★★★ à l'usage | ✗ (1 h d'entraînement par jeu de glyphes) | ✗ (police modifiable) | Écarté |
| Réseaux (DeepAA 2017, CNN) | variable | structurel | ★ (GPU, modèle) | ✗ | ✗ | Écarté |

### 2.2 Ce que disent les sources, famille par famille

**Rampes de densité.**
- [vérifié] Rampe « standard » à 70 niveaux et rampe courte ` .:-=+*#%@` (Paul Bourke). Bourke note
  que la densité apparente change d'une police à l'autre. Il conseille d'échantillonner deux fois
  moins en vertical, ou exactement selon le rapport de la police.
- [vérifié] jp2a : rampe par défaut ` ...',;:clodxkO0KXNWM` et poids de luminance 0,2989 / 0,5866 /
  0,1145. Sa mise à l'échelle est « très basique » : elle saute des pixels sur chaque ligne.
- [vérifié] ASCII Motion calcule la luminance Rec. 709 (0,2126 / 0,7152 / 0,0722), mais sur des
  valeurs sRGB encodées. Ce n'est donc pas une vraie luminance [inférence sur le code lu].
- [inférence] Chez nous, la densité d'un glyphe est **exacte** : `p = popcount / (w×h)`. Une case
  vue de loin vaut, en lumière linéaire, `fond + p × (trait − fond)`. On classe les glyphes par `p` ;
  on vise des niveaux réguliers en clarté perçue (L d'OKLab, ≈ racine cubique de la luminance), pas
  en `p` brut. Sinon la moitié de la rampe se tasse dans les clairs.
- [inférence] Égalités de densité (`b`/`d`/`p`/`q` ont le même popcount) : pour une zone unie, on
  départage par la régularité de la répartition (faible variance de couverture des sous-cases).

**Statistiques par sous-cases et tables (aalib).**
- [vérifié, `aarender.c`] aalib lit **2×2 pixels par caractère**. Il réduit chaque valeur à 4 bits
  et compose un index de 16 bits dans une table précalculée (caractère + attribut). Si les quatre
  valeurs restent à 13 près de leur moyenne, il prend une table de remplissage. Le tramage
  (Floyd–Steinberg ou distribution d'erreur) agit avant la recherche. aalib tient donc déjà compte
  de la forme, au grain 2×2 ; un commentateur l'a d'ailleurs objecté à l'article de Harri
  [vérifié : relais de la discussion].

**Vecteurs de forme (Harri).**
- [vérifié] « ASCII characters are not pixels » d'Alex Harri, publié le 17 janvier 2026 selon la
  page (le brief disait 2024). Six cercles par case, décalés en hauteur ; recouvrement de chaque
  cercle par le glyphe, normalisé par le maximum sur tous les caractères. On échantillonne les mêmes
  six cercles dans l'image, puis on cherche le plus proche voisin (distance au carré, k-d tree).
  Cache par clé quantifiée à 5 bits par composante. Renforcement de contraste « global » (exposant
  sur le vecteur normalisé) et « directionnel » (cercles extérieurs qui débordent sur les voisines,
  contre l'effet d'escalier). Couleur volontairement hors sujet. Un collègue lui a suggéré une grille
  2×3, meilleure pour `T`.
- [vérifié, code] ASCII Motion (`shapeBasedConverter.ts`) reprend tout : six cercles, k-d tree,
  deux exposants de 1 à 4, qualité d'échantillonnage 4×6 / 8×12 / 12×18 pixels par case, jeux
  « basic-ascii », « blocs », « braille ».
- [inférence] Six nombres résument mal un masque 8×16 ; c'est un raccourci pour des polices
  vectorielles qu'on ne connaît pas au pixel. Nous avons le masque : la comparaison exacte n'est pas
  plus chère à 256 glyphes (partie 8). Le 6D reste utile comme **présélection**, ou pour des grilles
  de cases de 32×32 ou plus.

**Forme exacte (MSE/L1, SSIM).**
- [vérifié] chafa fait de la forme exacte sur une case de travail de 64 pixels (8×8). Pour chaque
  candidat, il calcule les couleurs (moyenne ou médiane des pixels sous le masque et hors masque),
  puis somme la différence de couleur sur les 64 pixels (AVX2/SSE4.1 si présents). Le plus petit
  total gagne (`eval_symbol_error`). Il essaie aussi un glyphe double largeur à cheval sur deux
  cases, et le garde s'il fait mieux que les deux simples.
- [vérifié] Playscii : l'image est d'abord ramenée à la palette, puis chaque bloc est comparé à
  **toutes** les combinaisons glyphe × trait × fond. Le coût est une somme dans une table de
  distances entre couleurs de la palette, en Lab. Les paires candidates sont les couleurs présentes
  dans le bloc. La doc prévient que c'est « quite computationally intensive » : le calcul est
  long, mais on peut l'interrompre.
- [vérifié] Markuš 2015 compare SSIM et luminance tramée ; SSIM l'emporte nettement à l'œil
  (sondage auprès de 50 personnes). Exposants l = 10, c = 0,1, s = 0,1 : la luminance domine, la
  structure départage.
- [vérifié] Kuehn & Mould 2021 : SSIM « fonctionne comme un détecteur de bords », peu fidèle au ton.
  Leur meilleur résultat est un **MSE asymétrique** (AMSE), qui punit plus l'encre en trop que
  l'encre manquante, éventuellement mêlé à SSIM pour les petites tailles. MSE seul rend mieux le ton
  que l'erreur absolue (L1), et plus nettement.
- [inférence] On garde L2 comme socle (formules fermées, partie 4), avec deux curseurs : asymétrie
  « encre en trop » (AMSE) et poids de structure (terme SSIM à fenêtre unique, même coût).

**Contours et orientation.**
- [vérifié] Brian MacIntosh (2018) : gris → flou gaussien → Sobel → seuil → dilatation/érosion →
  flou du masque → chaque caractère superposé à chaque case, en essayant de petits décalages. Les
  photos donnent une sortie bruitée, à nettoyer à la main.
- [vérifié, code] ASCII Motion « line art » reprend ce schéma. Réglages : flou 0-5, seuil 0-1,
  dilatation et érosion 0-10, « flou SDF » 0-20 (tolérance au décalage), poids de pénalité 0-20.
  Défauts : dilatation 2, flou SDF 6, pénalité 9,5. Une table de poids favorise `\ / _ -` (2,0) et
  `|` (1,8) et défavorise les majuscules.
- [vérifié] jp2a : `--edge-threshold` (~0,5 conseillé) ombre les bords avec des glyphes
  directionnels ; `--edges-only` ne garde que les traits.
- [vérifié, code] Shader ASCII d'Acerola (AcerolaFX) : différence de gaussiennes (sigma 2,0,
  facteur 1,6), Sobel, 4 directions, **vote par tuile 8×8**. La direction majoritaire gagne si elle
  a au moins 8 voix ; sinon remplissage par luminance sur 10 niveaux.
- [inférence] Sur nos glyphes 1 bit, le mode Contours est une forme exacte appliquée au **masque de
  bords flouté** au lieu de l'image. On l'implémente avec le même moteur, sans code à part.

**Optimisation globale.**
- [vérifié] Xu, Zhang, Wong (SIGGRAPH 2010) : métrique AISS, des histogrammes log-polaires
  (5 bins radiaux × 12 angulaires, image filtrée 7×7, N = (Tw/2)×(Th/2) points). L'entrée est un
  **dessin vectorisé** : une photo doit passer par des contours puis une vectorisation. Déformation
  contrainte par recuit simulé. **4 à 15 minutes** par image sur un PC de 2010 ; les artistes
  mettaient 2 à 5 h. Plus nette que les artistes en ressemblance, un peu moins en clarté. Aucune
  cohérence d'une image à l'autre pour l'animation. Méthode brevetée (US 8,457,348) [vérifié :
  fiche du brevet].
- [vérifié] Kuehn & Mould 2021 : recuit avec réchauffage, température 1e-2, pas 1e-4. Recherche du
  meilleur recadrage parmi **64 petits décalages** de l'image, avec un seul passage glouton chacun.
  ~0,6 à 0,9 s par position de caractère ; environ 1 h par image.
- [vérifié] Markuš 2015 recense O'Grady & Rickard 2008 (factorisation en matrices non négatives,
  lent) et Takeuchi et al. 2013 (filtre gaussien modélisant l'œil, temps réel sur GPU).
- [inférence] L'idée à prendre : **l'alignement automatique**. Décaler l'image de 0 à w−1 pixels en
  x et 0 à h−1 en y, puis garder le décalage au coût total minimal. C'est bon marché avec un moteur
  rapide (au plus w×h passages, ou une grille grossière) et ça améliore nettement les traits.

**Appris.**
- [vérifié] Markuš 2015 : arbre de décision de profondeur 16, entraîné ~1 h sur 4 cœurs, 500 ko,
  « au moins un ordre de grandeur » plus rapide. Il faut un arbre **par jeu de glyphes**. DeepAA
  (Akiyama, NeurIPS 2017, atelier) : CNN entraîné sur de l'art structurel. Coumar & Kingston 2025 :
  les classifieurs classiques font aussi bien que les CNN.
- [inférence] Exclu : la police d'Asciitect change à tout moment (Typographe, import TTF), et un
  réseau ajouterait une lourde dépendance de production.

---

## 3. Mesurer un bloc de pixels : moyenne, médiane, min, max…

Le « bloc » est la portion de l'image sous une case, à la résolution du pas (8×16 en natif, 16×16 en
carré pour une police 8×16). La mesure sert deux fois : **à classer la case** (ton, pour Densité) et
**à choisir les couleurs** (trait et fond, pour tous les modes).

| Mesure | Ce qu'elle garde | Ce qu'elle perd | Quand elle gagne | Source |
|---|---|---|---|---|
| Moyenne (en lumière linéaire) | le ton exact, c'est ce que l'œil intègre de loin | les traits fins : un trait noir de 1 px dans une case de 8 de large pèse 1/8 et disparaît | photos, dégradés, images bruitées | [vérifié] chafa : la moyenne « may suit noisy images » |
| Médiane | des bords nets, et elle ignore le sel-et-poivre | les minorités : un trait fin disparaît aussi ; sensible au bruit haute fréquence | dessin à aplats, line art épais, logos | [vérifié] chafa 1.4 : médiane plus nette, un peu plus sujette au bruit. Le man actuel donne `average` par défaut |
| Min (le plus sombre) | les traits **sombres** fins sur fond clair (érosion morphologique) | assombrit toute l'image ; amplifie le bruit sombre | croquis au crayon, plans, texte scanné | [inférence] |
| Max (le plus clair) | les traits **clairs** fins sur fond sombre | symétrique de min | néons, ciel étoilé, fils de lumière | [inférence] |
| Percentile p (curseur de 0 à 100) | relie min, médiane et max par un seul réglage | — | un curseur « préserver les traits fins » sans trois modes | [inférence] |
| Variance / écart type | le degré de « texture » d'une case | ce n'est pas une couleur | choisir entre un glyphe de remplissage (case unie) et un glyphe de forme (case contrastée) | [vérifié] aalib : table de remplissage si les 4 valeurs sont à 13 près de leur moyenne ; chafa : symboles `--fill` |
| Mode / couleur dominante | des couleurs **exactes**, sans mélange boueux | les dégradés (effet d'affiche) | pixel art, captures d'écran, logos à aplats | [vérifié] Playscii : couleurs présentes dans le bloc après réduction à la palette |
| Paire contrastée (deux pixels extrêmes sur le canal le plus étendu) | un contraste maximal, très rapide | les valeurs extrêmes, donc fragile au bruit | présélection des candidats (chafa, mode rapide) | [vérifié] `chafa_work_cell_get_contrasting_color_pair` (le commentaire dit « median cut », le code prend les extrêmes) |
| 2-moyennes (k = 2) en OKLab, 2 ou 3 itérations | la meilleure paire de couleurs indépendante du glyphe | ~3× le coût d'une moyenne | binariser une case pour la présélection par popcount | [inférence] |
| Échantillon central (plus proche voisin) | rien de plus | crénelage, scintillement | jamais, sauf aperçu ultra-rapide | [vérifié] jp2a saute des pixels ; ASCII Motion lit 1 pixel par case après réduction |

**Points de méthode.**
- [vérifié, Surma] Moyenner en sRGB encodé fausse le ton. Exemple : un damier noir et blanc moyenné
  en sRGB donne 128, alors que la lumière réelle (50 %) vaut ~188 en sRGB. Il faut **décoder en
  linéaire, moyenner, puis convertir en OKLab pour comparer**.
- [inférence] En mode Forme, la question « moyenne ou médiane ? » ne concerne plus le choix du glyphe
  (la comparaison se fait pixel à pixel), seulement **les couleurs** une fois le glyphe choisi : la
  moyenne est optimale pour L2, la médiane pour L1. Il suffit donc d'un seul choix, « Couleurs :
  moyenne / médiane / dominante ».
- [inférence] Pour les traits fins, le meilleur levier n'est pas la mesure mais le **mode Forme** :
  un trait de 1 px qui tombe sur une colonne allumée de `|` coûte presque zéro. Min, max et
  percentile servent surtout au mode Densité.

---

## 4. Couleur

### 4.1 Deux couleurs par case : la formule qui rend tout possible

- [inférence mathématique] Soit une case de N pixels `x_i` (vecteurs OKLab) et un glyphe de masque
  `m`, avec `n` pixels allumés. Avec des couleurs libres et un coût L2, le meilleur trait est
  `μ_trait = S_m / n` et le meilleur fond `μ_fond = (S − S_m)/(N − n)`, où `S_m` est la somme des
  pixels sous le masque. Le coût vaut
  `Σ|x_i|² − |S_m|²/n − |S − S_m|²/(N − n)`.
  **Une seule somme masquée par glyphe suffit.**
- [inférence mathématique] Avec une palette imposée, puisque `Σ|x_i − c|² = Σ|x_i − μ|² + n|μ − c|²`,
  la meilleure entrée est **exactement** l'entrée la plus proche de `μ`, séparément pour le trait et
  pour le fond. Le coût exact reste en formule fermée. Pas de recherche sur les P² paires
  (Playscii la fait, faute de cette propriété).
- [vérifié] chafa mode « average » : il calcule précisément ces deux moyennes par symbole.
- [inférence] La formule ne tient plus avec CIEDE2000 ou la médiane (L1). On garde alors L2/OKLab
  pour choisir le glyphe, et la médiane seulement pour la couleur finale.
- **Inversion.** [inférence] Un glyphe et son complément (`▀`/`▄`) donnent le même rendu, couleurs
  échangées. Le moteur n'a donc besoin que d'un des deux. Il propose l'échange seulement si le fond
  n'est pas transparent (une case à fond transparent ne peut pas « inverser »). chafa marque l'un
  des deux d'un tag « inverted » [vérifié].
- **Trait seul** (fond transparent imposé, pour poser la conversion sur un calque existant) : le
  fond est connu (couleur du dessous, ou couleur d'arrière-plan du document), seul le trait est
  libre. Même formule avec un fond fixé. chafa a l'équivalent `--fg-only` [vérifié].

### 4.2 Choisir ou générer la palette

| Méthode | Qualité | Vitesse | Simplicité | Remarque |
|---|---|---|---|---|
| Palette du document telle quelle | dépend de la palette | ★★★ | ★★★ | Playscii : « palette courante » [vérifié] |
| Median cut (Heckbert 1982) | ★★ | ★★★ | ★★★ | classique [connu, non relu] |
| Octree (Gervautz & Purgathofer 1988) | ★★ | ★★★ | ★★ | [connu, non relu] |
| Wu (1991) | ★★★ | ★★★ | ★★ | présent dans le crate `quantette` [vérifié] |
| k-means en OKLab | ★★★ (le meilleur) | ★★ | ★★ | `quantette` : k-means plus fidèle, Wu plus rapide ; MIT/Apache [vérifié] |
| libimagequant (`imagequant`) | ★★★ | ★★★ | ★★★ | **GPL v3 ou licence payante** (à partir de 950 $/an) : incompatible avec la licence MIT du projet [vérifié] |

- [vérifié] Playscii propose « palette courante » ou « générer à partir de l'image » ; ASCII Motion
  propose 8, 16, 32 ou 64 couleurs extraites, ou les couleurs d'origine.
- [dépôt] Chez nous, la palette n'a pas de limite et toute couleur libre s'y ajoute. Une conversion
  « couleurs libres » d'une photo 120×60 créerait **jusqu'à 14 400 entrées** (deux par case). Le
  sélecteur de couleurs n'est pas fait pour ça. C'est la question ouverte n° 2.
- [inférence] Un k-means sur ~10⁵ pixels sous-échantillonnés, 16 couleurs, 10 itérations, fait
  ~1,6×10⁷ distances : ~10 à 20 ms natif. Possible en direct si on le cache (l'étage ne bouge que si
  l'image ou le nombre de couleurs change).

### 4.3 Espaces de couleur

- [vérifié] OKLab (Ottosson, 2020) : linéaire → matrice 3×3 → racine cubique → matrice 3×3.
  Conçu pour prédire clarté, chroma et teinte ; CIELAB prédit mal les teintes, surtout les bleus.
- [vérifié] chafa propose `rgb` (rapide) ou `din99d` (plus juste) ; Playscii utilise Lab.
- [inférence] OKLab partout dans le moteur : la distance euclidienne y est assez perceptive pour
  choisir des glyphes, et c'est elle qui rend les formules fermées valides. CIEDE2000 coûterait cher
  et casserait ces formules.

### 4.4 Tramage des couleurs

- [vérifié] chafa : `--dither none|ordered|diffusion|noise`, **grain** 1, 2, 4 ou 8 px (défaut 4×4
  en mode symboles), intensité réglable. libcaca/img2txt : none, ordered 2/4/8, random, fstein (par
  défaut). aalib : Floyd–Steinberg et distribution d'erreur. ASCII Motion : couleurs « closest »,
  bruit, Bayer 2×2/4×4 ou « by-index », avec une intensité de 0 à 1.
- [vérifié, Surma] Bayer : structuré, répétitif. Bruit bleu : régulier sans motif, mais long à
  générer (~1 min pour 64×64 dans son implémentation : on embarque donc une table). Floyd–Steinberg :
  pas de motif mais des zones « peu organiques », et séquentiel. Atkinson ne diffuse que 6/8 de
  l'erreur, d'où un contraste perçu plus fort. Tramer en linéaire, sinon les dégradés s'éclaircissent
  trop vite. Le tramage ordonné reste stable d'une image à l'autre (cité : Obra Dinn).
- [vérifié, étude libcaca] Le Bayer produit des hachures croisées sur certaines images ; void-and-
  cluster est presque le meilleur des tramages ordonnés.
- [inférence] **Deux niveaux de tramage à ne pas confondre** :
  - *dans la case* : le glyphe **est** déjà un motif 1 bit à deux couleurs. Le mode Forme « trame »
    naturellement, sans réglage ;
  - *entre les cases* : on diffuse aux voisines l'écart entre la moyenne voulue et la moyenne rendue.
    C'est utile en Densité et avec une petite palette.
  Pour l'animation (GIF ou vidéo importés), le tramage ordonné ou bruit bleu est stable ; Floyd–
  Steinberg scintille d'une image à l'autre.

---

## 5. Outils existants et ce qu'on en retient

| Outil | Méthode | Réglages exposés | Retours | À retenir |
|---|---|---|---|---|
| **chafa** (CLI, C) | forme exacte sur 8×8, ≤ 8 candidats, exhaustif à `-w 8` et plus ; glyphes doubles ; remplissage | `--symbols` (classes `block border space solid stipple braille ascii quad half sextant wedge diagonal…`, combinables par `+` et `-`), `--fill`, `-w 1-9` (défaut 5), `--dither` + grain + intensité, `--color-space rgb/din99d`, `--color-extractor average/median`, `--preprocess`, `-t` seuil de transparence, `--fg-only`, `--font-ratio` (défaut 1/2), `--glyph-file` (TTF), `-c` profondeur de couleur | les nouveaux venus sur r/ANSIart y sont envoyés [dépôt : notes] | grammaire de classes de glyphes ; présélection par bitmap ; curseur « effort » ; prétraitement auto pour les petites palettes [vérifié] |
| **libcaca / img2txt** | tramage couleur sur caractères | largeur, hauteur, taille de police pour l'aspect, luminosité, contraste, gamma, 6 tramages, 11 formats [vérifié] | — | gamma et contraste en entrée ; le rapport d'aspect déduit de la police |
| **aalib** | 2×2 sous-pixels + table 16 bits, remplissage pour les cases unies | tramage, inverse, luminosité, contraste, gamma, attributs dim/bold, police [vérifié] | ancêtre fondateur | décider « remplissage ou forme » selon la variance [vérifié] |
| **jp2a** | rampe ; bords directionnels | `--chars`, poids R/G/B, `--edge-threshold`, `--edges-only`, `--background light/dark`, `--invert`, `--fill`, profondeur de couleur [vérifié] | mise à l'échelle pauvre (doc) | choisir fond clair ou sombre ; mode « bords seuls » |
| **ascii-image-converter** (Go) | rampe ; braille avec seuil et tramage | `--map` (rampe perso, du sombre au clair), `--complex`, `--braille`, `--dither`, `--threshold`, `--color`, `--color-bg`, `--negative`, export PNG avec police TTF [vérifié] | — | une rampe perso, c'est le remplacement le plus simple |
| **Playscii** (Python, MIT) | exhaustif glyphe × paires de couleurs du bloc, coût en Lab tabulé | taille du document, palette courante ou générée [vérifié] | conversion « long », interruptible avec Échap (doc) ; la conversion est sa fonction préférée selon la presse [dépôt : notes] | exhaustif possible avec une palette réduite ; résultat = art éditable |
| **REXPaint** | `-png2xp` : découpe une capture en cases, ne reconnaît pas les glyphes (`?`, ou `-uniqueGlyphs`) [vérifié] | ligne de commande seulement | — | réimporter une capture d'écran : cas d'usage « mêmes glyphes, retrouver les cases » (notre propriété d'aller-retour, partie 8.5) |
| **Petmate9** | calque guide convertible ; moteurs Petsciiator, IMG2PETSCII, Pet9scii [vérifié] | — | — | **calque de référence → conversion** en un geste ; plusieurs moteurs au choix |
| **ASCII Motion** (web, MIT) | 3 styles : palette de caractères (1 échantillon par case), « auto » 6D Harri, « line art » Sobel | luminosité, contraste, hautes et basses lumières, tons moyens, flou, netteté, saturation ; rampe réordonnable par glisser + inverser ; palettes de trait et de fond séparées avec tramage ; couleur rendue transparente avec tolérance ; recadrage 9 positions + décalage ; extraction d'images vidéo ; import en calque neuf, par-dessus ou à la suite [vérifié, code] | import vidéo plafonné à 300 images [dépôt : notes] | **le concurrent le plus proche** ; il ne propose pas de pipette de classe, de graine ni de forme exacte sur les vrais glyphes |
| **Moebius / MoebiusXBIN** | image superposée pour décalquer, opacité (édition GJ) | — | redimensionnement de l'image de référence demandé (#162, ouvert depuis 2020) [dépôt : notes] | référence = échelle, position, opacité |
| **Monodraw** (Mac) | image importée comme guide de décalque [vérifié, presse 2015] | — | « I love the image overlay » (HN 2025) [dépôt : notes] | la superposition suffit à plaire |
| **Durdraw** | aucune conversion trouvée ; question posée sur HN (2024) [dépôt : notes] | — | demande | — |
| **PabloDraw** | rien trouvé sur l'image | — | — | [lacune] |
| **Thaum Painter** | conversion seulement prévue [dépôt : fiche] | — | — | idée « shape-fade » : même table de glyphes voisins que notre remplacement (partie 7) |
| **tooooools.app** (web) | rampe | flou, grain, gamma, points noir et blanc, colonnes et lignes, jeu de caractères [dépôt : notes] | — | le « niveaux » (point noir, point blanc) est attendu |
| **Acerola (shader)** | DoG + Sobel, vote par tuile | seuils [vérifié, code] | style très partagé sur YouTube [inférence] | vote par case pour les bords |
| asciiart.club et autres générateurs en ligne | non vérifié (page introuvable) | — | — | [lacune] |

**Ce que disent les utilisateurs** [dépôt : `retours_utilisateurs.md`, sauf mention].
- On le demande souvent : convertir un JPG en ANSI quand on « ne sait pas dessiner » (r/ANSIart,
  2025), la question posée à Durdraw (HN 2024), la superposition de Monodraw aimée (HN 2025).
- Le revers : une partie de la communauté voit la conversion comme une triche. Un éditeur web
  (Show HN 2025, 121 points) l'écarte volontairement, pour rester « manuel ». [inférence] La
  conversion doit donc se présenter comme un **point de départ qu'on retouche**, et pas le cœur du
  produit.
- [vérifié] Les photos donnent un résultat bruité qu'il faut nettoyer (MacIntosh). Les artistes
  déforment et simplifient le sujet (Xu : ils « modifient ou même suppriment » des parties). Un
  outil ne le fait pas, d'où l'intérêt des retouches rapides.

---

## 6. Calque d'image de référence chez les concurrents

| Outil | Création | Réglages | Sauvegarde | Limites relevées |
|---|---|---|---|---|
| **Aseprite** | Layer › New › New Reference Layer from File ; coller comme calque de référence [vérifié] | résolution plus fine que le canevas ; redimensionnement par le coin du cel [vérifié, #1321] | dans le fichier .aseprite | non dessinable ; #1321 (2016, 👍 18) demande du RVB sur un sprite indexé, des poignées de transformation (#3380), une rotation et un **fichier lié** au lieu d'incorporé [vérifié] |
| **Krita** | outil Images de référence | opacité, **désaturation**, déplacer, redimensionner, rotation, garder les proportions ; cacher tout via View [vérifié] | **incorporé** au .kra ou **lié** (relu sur disque à chaque ouverture) [vérifié] | pas de miroir ni de recadrage dans la page lue |
| **Moebius(XBIN)/GJ** | image superposée | opacité (GJ) | — | redimensionnement demandé (#162) [dépôt] |
| **Petmate9** | calque « guide » | **convertible en PETSCII** [vérifié] | — | — |
| **Monodraw** | image importée comme guide [vérifié] | — | images incorporées ; perdues à l'export texte [vérifié, fileinfo] | — |
| **REXPaint** | pas de calque dédié ; pipette depuis le calque visible le plus haut, « utile pour les calques de référence » [vérifié] | — | — | — |
| **Playscii** | rien trouvé [vérifié : la doc d'art n'en parle pas] | — | — | — |

**Ce qu'on en retient pour Asciitect** [inférence].
1. **Un calque à part, sous tous les calques de cases**, jamais exporté (PNG, GIF, TXT) ; un œil pour
   le cacher et une opacité de 0 à 100 %. Comme chez Aseprite, il garde la résolution de l'image :
   on décalque des détails plus fins qu'une case.
2. **Transformations simples** : déplacer, redimensionner (proportions gardées par défaut), **caler
   sur les cases** en option, désaturer, miroir. La rotation est demandée, mais peut attendre.
3. **Pipette sur la référence** (prendre la couleur sous le pointeur, avec Alt par exemple) : le
   geste REXPaint, et un vrai gain pour décalquer en couleur.
4. **Le pont vers la conversion** (Petmate9) : « Convertir la référence » ouvre la conversion avec
   l'image déjà cadrée. On la cadre une seule fois, pour décalquer comme pour convertir.
5. **Une référence par frame** (rotoscopie d'un GIF ou de quelques images) : c'est l'usage nommé par
   Aseprite (« for rotoscoping »). À trancher (question 4).
6. **Incorporer ou lier** (Krita) : le format de projet est un texte lisible. Incorporer une image
   y met un gros bloc encodé et alourdit les sauvegardes de secours ; lier casse quand on déplace le
   fichier. C'est un **format persistant** : question 3.

---

## 7. Remplacement rapide : modèles d'interface

Le besoin : « pour cette nuance il a mis un A rouge, je préfère un V rouge, ou un A orange », en
quelques secondes, sans relancer tout le calcul.

**Ce qui existe** [vérifié] :
- ASCII Motion : rampe réordonnable par glisser, bouton « inverser », retrait d'un caractère.
- chafa : des classes de glyphes qu'on ajoute ou retire (`ascii-diagonal+[#@]`).
- ascii-image-converter : `--map`, une rampe perso.
- ASCII Motion « line art » : des poids par caractère codés en dur.
- REXPaint : échange de palette par position, Maj+clic sur une couleur qui remplace partout.

Aucun outil lu n'a de remplacement « depuis le résultat » ni de graine.

**Clé de voûte technique** [inférence] : pendant le calcul, chaque case garde ses **K = 8 meilleurs
candidats** (glyphe, trait, fond, coût) et sa **classe** (tranche de ton × couleur choisie). Tous les
modèles ci-dessous s'appuient dessus et ne relancent pas le moteur.

| Modèle | Geste | Temps | Pertinence | Simplicité | Risque |
|---|---|---|---|---|---|
| **M1. Pipette de classe** ★★★ | Dans l'aperçu, clic sur un A rouge : les cases de la même classe clignotent. Une bulle propose les 8 glyphes les mieux classés **pour ces cases** et 3 couleurs voisines dans la palette. Un clic remplace toute la classe ; Maj+clic seulement cette case ; Ctrl+clic la sélection. Chaque choix devient une **règle** listée, effaçable et annulable. | 2 clics | ★★★ (exactement la demande) | ★★ | il faut bien définir la « classe » (question 7) |
| **M2. Rampe éditable** ★★★ | Bande de N tranches de ton, du sombre au clair, chacune avec son glyphe (et sa couleur si on la fixe). Clic sur une tranche → planche de glyphes ; glisser pour réordonner ; cadenas pour garder une tranche quand on lance les dés. | 2-3 clics | ★★★ en Densité, ★ en Forme | ★★★ | ne parle pas au mode Forme |
| **M3. Interdits et favoris** ★★★ | Dans la planche de glyphes, en mode conversion, chaque glyphe passe par « autorisé → interdit → favori » (bonus de coût réglable). Raccourcis par classe (lettres, ponctuation, blocs, cadres, inventés). | 1 clic | ★★★ | ★★★ | aucun |
| **M4. Table de substitution après coup** ★★ | Liste de règles « glyphe A → V », « couleur 5 → 7 », restreintes ou non à une couleur ou un glyphe. Équivalente au « remplir partout + masques de canaux » prévu au lot 7a, mais avant validation. | 3-4 clics | ★★ | ★★ | doublon avec le lot 7a si on ne mutualise pas |
| **M5. Dés et variantes** ★★ | Champ de graine + 🎲. « Variantes » montre une grille 3×3 de vignettes (graines voisines ou réglages tirés dans des plages) ; clic pour adopter. Un cadenas par curseur l'exclut du tirage. | 1-2 clics | ★★ (exploration) | ★★ | 9 calculs, donc pour l'aperçu réduit seulement |
| **M6. Curseurs de penchant** ★ | « Plus de lettres ↔ plus de blocs », « plus de traits ↔ plus d'aplats » : des poids par classe de glyphes. | 1 geste | ★★ | ★★★ | effet peu lisible au début |

**Recommandation** [inférence] : M1 + M3 dès le premier lot de conversion, M2 pour le mode
Densité, M5 pour la graine ; M4 se confond avec le « remplir partout » du lot 7a, qui s'applique
aux cases après validation. Le « V rouge au lieu du A rouge » se fait donc à deux moments :
- **avant validation** : la pipette de classe (M1), qui garde la règle et la réapplique si l'on
  bouge un curseur ;
- **après validation** : le remplissage « partout » avec masque « glyphe seul » (lot 7a).

**Ce que fait la graine** [inférence] (le projet tient au déterminisme : un calcul pas à pas est
sans horloge, dit `job.rs` [dépôt]). La graine alimente un générateur pseudo-aléatoire simple codé
dans le projet (pas de dépendance), pour trois usages :
- le bruit du tramage « bruit » ;
- un **jitter de variété** : parmi des candidats à moins de x % du meilleur coût, en tirer un au
  sort, contre la monotonie de cases voisines identiques que note Markuš [vérifié] ;
- le tirage des réglages par les dés.

Même image + mêmes réglages + même graine = mêmes cases, sur le bureau comme sur le web.

---

## 8. Performance et architecture de calcul recommandée

### 8.1 Ordres de grandeur

Hypothèses : grille de **120×60 = 7 200 cases**, police **8×16 = 128 px par case** (921 600 px
d'image au pas natif), **256 glyphes**. Pour la couleur : 3 composantes OKLab. « Natif » = un cœur,
avec un SIMD simple. Le web compte ~2× plus lent avec le SIMD wasm, ~4-8× sans.
**[estimation]** pour tout le tableau.

| Calcul | Opérations | Natif (1 cœur) | Web |
|---|---|---|---|
| Moyenne par case + rampe | ~1 M lectures + 7 200 recherches en table | < 2 ms | < 5 ms |
| Forme exacte, gris, couleurs libres (somme masquée) | 7 200 × 256 × 128 ≈ 2,4×10⁸ MAC | 50-250 ms | 0,2-1 s |
| Forme exacte, couleur OKLab | ×3 ≈ 7×10⁸ MAC | 0,15-0,7 s | 0,5-3 s |
| Présélection : binariser (2-moyennes) + XOR/popcount sur 128 bits | 7 200 × 256 × 2 popcount ≈ 3,7 M | ~2-5 ms | ~5-10 ms |
| … puis forme exacte sur 8 candidats | 7 200 × 8 × 128 × 3 ≈ 2,2×10⁷ | ~10-20 ms | ~30-60 ms |
| Descripteurs réduits 4×8 (32 valeurs par glyphe), gris | 7 200 × 256 × 32 ≈ 5,9×10⁷ | ~15-30 ms | ~50-100 ms |
| Vecteur 6D de Harri en force brute | 7 200 × 256 × 6 ≈ 1,1×10⁷ | ~5 ms | ~10-20 ms |
| SSIM à fenêtre unique par case (formule fermée, partie 8.2) | même coût que la forme exacte | idem | idem |
| SSIM à fenêtres gaussiennes glissantes | ×10 et plus | > 1 s | non |
| k-means de palette, 16 couleurs, 10 itérations, 10⁵ px | 1,6×10⁷ distances | 10-20 ms | 30-60 ms |
| Alignement automatique (16 décalages, moteur présélectionné) | 16 × le moteur | ~0,2-0,3 s | ~0,5-1 s |
| Recuit à la Kuehn | ~0,6-0,9 s par position [vérifié, sur leur machine] | heures | non |

Repères dans le dépôt :
- [dépôt] Le budget d'un pas dans le navigateur est `FRAME_BUDGET = 650 000` unités (~8 ms) ; un
  million d'unités prend 10 à 13 ms dans le navigateur, 7 à 10 ms sur le bureau (`work.rs`).
- [dépôt] Un pas de GIF de 34 à 842 ms a été **accepté** par Mickaël avec un avancement affiché
  (spec, mesures du 2026-10-13).
- [inférence] Un recalcul de 30 à 60 ms dans le navigateur est donc acceptable s'il se découpe en
  pas.

### 8.2 Ce qu'il faut précalculer par glyphe (cache invalidé glyphe par glyphe)

Le Typographe retouche un glyphe en direct, donc le cache se recalcule **pour ce seul glyphe** :
quelques microsecondes [inférence]. Aujourd'hui un glyphe est un `Vec<bool>` de `cell_w × cell_h`
(64×64 au plus) ; une police compte au plus 65 536 glyphes [dépôt, `font.rs`].

- Masque en **mots de 64 bits** (128 bits pour 8×16, 256 bits pour 16×16 au pas carré) : pour le
  XOR/popcount.
- `popcount` → densité `p` ; rang dans la rampe.
- Masque en **flottants 0/1**, aligné pour le SIMD : pour les sommes masquées.
- Descripteur réduit (couverture par sous-case 2×3, 4×4 ou 4×8 ; ou les 6 cercles de Harri).
- Histogramme d'orientation des bords du glyphe (mode Contours) ; masque flouté ou champ de
  distance (tolérance au décalage).
- Complément : l'identifiant du glyphe inverse s'il existe.
- **Table des k glyphes les plus proches** (distance de Hamming) : elle sert à la bulle de la
  pipette (« formes voisines ») et sert aussi à l'idée « shape-fade » de Thaum (point 7b du
  `CLAUDE.md`). C'est la même structure [inférence].
- **Toutes ces données dépendent du pas** (natif ou carré, partie 8.6) : la clé du cache est (police,
  version du glyphe, pas).

**SSIM à fenêtre unique en formule fermée** [inférence mathématique]. La case rendue s'écrit
`y = fond + (trait − fond) × m`. Alors
`cov(x, y) = (trait − fond) × (S_m/N − μ_x × n/N)` et `var(y) = (trait − fond)² × p(1 − p)`.
SSIM se déduit donc de la même somme masquée `S_m` que L2, et le terme de structure ne coûte presque
rien de plus.

### 8.3 La chaîne d'étapes et ce que chaque curseur recalcule

| Étage | Contenu | Recalculé quand… | Mis en cache |
|---|---|---|---|
| E0 Décodage | image → RVB linéaire f32 + alpha | une seule fois par image | oui |
| E1 Cadrage et rééchantillonnage | position, échelle, recadrage, **pas** → image à `colonnes × pas_l` × `lignes × pas_h` pixels | taille de grille, cadrage, pas, police (taille de case) | oui |
| E2 Prétraitement | niveaux, contraste, gamma, saturation, netteté, flou, détourage | un curseur de prétraitement | oui |
| E3 Statistiques de case | moyenne, médiane, percentiles, variance, descripteurs, bords | E2, mode | oui |
| E4 Classement | **top-K candidats par case** (glyphe, μ trait, μ fond, coût) | E3, glyphes autorisés ou favoris, algorithme, poids | oui |
| E5 Couleur | rabattre sur la palette, tramer entre cases, régler la palette générée | E4, palette, nombre de couleurs, tramage | oui |
| E6 Règles | pipette de classe, substitutions, cadenas, jitter par graine | une règle, la graine | non (bon marché) |
| E7 Aperçu et validation | calque fantôme ; validation = **une seule opération annulable** qui écrit les cases | — | — |

- [inférence] **Exclure un glyphe** ne relance pas E4 : on prend le candidat suivant dans le top-K.
  Seules les cases dont tous les candidats sont exclus se recalculent.
- [inférence] **Changer le gamma** relance E2 → E5, mais pas E0 ni E1.
- [inférence] **Retoucher un glyphe dans le Typographe** pendant que la conversion est ouverte :
  E4 ne se recalcule que pour ce glyphe (son coût change partout, mais c'est 7 200 sommes).
- [vérifié] Harri met en cache par clé quantifiée (5 bits par composante). [inférence] Chez nous,
  utile seulement pour la vidéo, où des cases semblables reviennent d'une image à l'autre.

### 8.4 Où mettre le code, et comment le faire tourner

- [inférence] Un **crate pur et sans entrée-sortie** (`asciitect_convert` par exemple, qui ne dépend
  que de `core`). Il reçoit une image RVBA déjà décodée, une police, une palette et des réglages, et
  rend des cases. Le décodage (PNG déjà présent via `png` ; JPEG, WebP et GIF demanderaient une
  **nouvelle dépendance de production**, par exemple `image` ou `zune-jpeg`) va dans `asciitect_io`.
  **C'est une décision d'architecture et de dépendance : à demander.**
- [dépôt + inférence] La conversion doit être un `Job` (pas à pas, sans horloge, coût en unités).
  Elle tourne comme l'export GIF : un fil de travail sur le bureau, découpée dans l'affichage sur le
  web. Découper par **bandes de lignes** de la grille : chaque pas = N lignes × 256 glyphes.
- [inférence] Le parallélisme sur le bureau (plusieurs bandes à la fois) demanderait `rayon` (une
  dépendance) ou des fils écrits à la main. On ne l'envisage que si les mesures le réclament : la
  présélection suffit sans doute.
- [inférence] Un **aperçu à deux vitesses** : pendant qu'on fait glisser un curseur, calcul sur une
  grille ou un jeu de candidats réduits ; au relâchement, calcul complet. C'est le même schéma que
  le « Update preview » de l'import TTF [dépôt], mais automatique.

### 8.5 Vérifier sans intervention humaine (rattaché à `verify.ps1`)

[inférence] Le moteur se prête à des contrôles automatiques forts :
1. **Aller-retour** : rendre un dessin aléatoire avec la police (PNG au pixel près, déjà testé par
   `render`), le convertir en mode Forme avec couleurs libres et sans prétraitement. **Le rendu du
   résultat doit être identique au pixel près** à celui du départ (on compare les rendus, car deux
   glyphes identiques ou complémentaires donnent la même image). Le test vaut pour n'importe quelle
   police, les glyphes inventés compris, au pas natif comme au pas carré.
2. **Monotonie de la rampe** : un dégradé horizontal donne des densités `p` croissantes.
3. **Trait fin** : une ligne de 1 px est gardée par `min` et effacée par `moyenne` (le comportement
   attendu, documenté).
4. **Déterminisme** : mêmes entrées + même graine = mêmes cases ; la même chose en web et sur le
   bureau via la règle « la façon du navigateur est compilée partout » [dépôt].
5. **Formules fermées** : coût en formule fermée = coût par force brute (test de propriété).
6. **Incrémental** : exclure un glyphe puis le réautoriser rend exactement le résultat d'origine.
7. **Budget** : aucun pas ne dépasse son coût annoncé en unités.

### 8.6 Pas de cellule natif ou carré : conséquences sur la conversion

Décision du 2026-10-17 : chaque dessin a un pas natif (case de la police, par exemple 8×16) ou carré
(glyphe centré non étiré, marge sur le petit côté, remplie par le fond : 8×16 → 16×16). Tout ce
qui suit est **[inférence]**, puisque la fonction n'existe pas encore.

**Découpage de l'image.**
- On rééchantillonne l'image en `colonnes × pas_l` × `lignes × pas_h` **pixels du pas**, et non de
  la police. En carré, pour 8×16, chaque case reçoit un bloc de **16×16** px.
- Rapport d'aspect : pour garder les proportions de l'image (largeur `W`, hauteur `H`) avec
  `colonnes` fixé, `lignes = arrondi(colonnes × (H/W) × (pas_l/pas_h))`.
  - Natif 8×16 : `lignes ≈ colonnes × H/W × 0,5`. Une image carrée sur 120 colonnes donne
    **60 lignes**.
  - Carré : `lignes ≈ colonnes × H/W`. La même image donne **120 lignes**, soit deux fois plus de
    cases pour la même largeur.
  - Il n'y a **pas de rapport de police à deviner** (contrairement à `--font-ratio` de chafa ou
    `--font-width/height` d'img2txt [vérifié]) : il se lit dans le dessin.
- Proposer « garder les proportions » (par défaut) et, quand la taille de grille du dessin est déjà
  fixée, « remplir / ajuster / recadrer » (comme les 9 positions de recadrage d'ASCII Motion
  [vérifié]).

**Modèle de rendu comparé.**
- En carré, la case rendue est `fond` partout, plus `trait` sur le masque **décalé au centre**. Les
  marges sont du fond pur. Le moteur compare le bloc 16×16 de l'image au **masque complété de zéros**
  (16×16), et non au masque 8×16 seul. Toutes les données de 8.2 se calculent sur ce masque complété.
- Marge impaire (police 7×16 → 16×16 : 9 px de marge) : la conversion doit appliquer **exactement la
  même règle d'arrondi** que le rendu (par exemple 4 à gauche et 5 à droite). L'aller-retour (8.5,
  point 1) le vérifie automatiquement.
- Police plus large que haute (rare) : marge en haut et en bas, même logique.

**Effets sur le résultat.**
- **La forme compte moitié moins.** Un glyphe 8×16 couvre au plus 50 % d'une case carrée 16×16.
  La densité `p` va de 0 à 0,5 au lieu de 0 à 1. Avec un fond imposé (monochrome, fond transparent,
  trait seul), la plage de tons que peut produire le glyphe est **divisée par deux** : il faudra
  étirer le contraste ou accepter une image plus pâle.
- **Le fond porte le ton.** Avec couleurs libres, la formule fermée donnera au fond la couleur
  moyenne des marges et du reste. En carré, la conversion rend surtout une **mosaïque de fonds**
  avec un motif au centre ; en natif, une vraie image en glyphes.
- **Les traits ne touchent pas les bords latéraux.** Une verticale qui tombe entre deux cases n'a
  aucun glyphe pour la porter (la marge est du fond) ; une horizontale continue devient pointillée
  (`─` s'arrête au bord du masque). Le mode Contours en souffre plus que les autres. L'alignement
  automatique (2.2) aide à placer les traits au centre des cases.
- **Le texte exporté.** En carré, l'export TXT copie les mêmes caractères, mais un terminal ou un
  éditeur affiche des cases hautes : le dessin y paraîtra **étiré ×2 en hauteur**. L'export PNG et
  le GIF, eux, suivent le pas. Pour une conversion destinée au texte, le pas natif est le bon choix.
  Il faut le dire dans le dialogue, ou le signaler à l'export TXT (question 9).
- **Changer de pas après conversion.** Les cases restent les mêmes, mais l'image se déforme (×2 en
  hauteur, de natif à carré). La conversion n'est valable que pour le pas où elle a été faite ; il
  faut proposer de la refaire si elle reste « vivante » (question 1).
- **Calque de référence.** Il se cale sur la grille **du pas** : quand on bascule de pas, la
  référence doit garder sa taille en pixels d'écran, ou s'étirer avec les cases. Je recommande de
  la garder ancrée en pixels du dessin rendu, pour que décalquer reste juste dans les deux pas.

---

## 9. Recommandation

### 9.1 Les modes à proposer (quatre, plus un plus tard)

| Mode | Pour quoi | Moteur | Défaut ? |
|---|---|---|---|
| **Forme** | photos, illustrations, tout usage | forme exacte L2 en OKLab, couleurs en formule fermée, présélection popcount, top-8 gardé ; poids de structure (SSIM à fenêtre unique) et asymétrie d'encre (AMSE) en option | **oui** |
| **Densité** | le look « ASCII classique », monochrome, texte à copier | moyenne linéaire → clarté OKLab → rampe éditable (M2) ; tramage entre cases (ordonné par défaut) ; statistique au choix (moyenne, médiane, percentile) | non |
| **Contours** | dessins, logos, BD, line art | DoG ou Sobel → masque de bords → flou de tolérance → moteur Forme sur ce masque, avec poids par glyphe ; remplissage optionnel des aplats par Densité | non |
| **Blocs** | « pixel art en texte », look ANSI | moteur Forme restreint aux glyphes `█ ▀ ▄ ▌ ▐`, quadrants, sextants (si la police en a). Les semi-blocs viennent **gratuitement** : ce sont des masques comme les autres | préréglage de Forme, pas un moteur |
| *Affiner* (plus tard) | qualité maximale, image fixe | passes itératives ou recuit sur la grille déjà calculée, coût AMSE + SSIM, en tâche de fond avec avancement | après la première version |

### 9.2 Réglages exposés (onglets courts, le reste replié)

1. **Cadrage** : taille de grille (colonnes ; lignes déduites selon le **pas**, partie 8.6),
   proportions gardées, position et zoom (à la souris sur l'aperçu), alignement automatique (case
   à cocher), cible (nouveau calque par défaut, ou calque actif), image courante ou toutes les
   frames.
2. **Image** : points noir et blanc (niveaux auto à 0,5 % par défaut), contraste, gamma,
   saturation, netteté, flou, inverser. Transparence : seuil alpha (défaut 50 %), couleur rendue
   transparente avec tolérance, fond détecté au bord (option).
3. **Glyphes** : la planche de la police du document avec autorisé / interdit / favori (M3) et des
   filtres par classe ; curseur « variété » (jitter par graine) ; « effort » (nombre de candidats
   présélectionnés, de 1 à tous, défaut 8, idée chafa).
4. **Couleurs** : source (palette du document / générer N couleurs en k-means OKLab / libres) ; fond
   permis ou trait seul ; extraction (moyenne, médiane, dominante) ; tramage entre cases (aucun,
   Bayer 4×4, bruit bleu, Floyd–Steinberg, Atkinson) et intensité.
5. **Mode** : Forme, Densité, Contours, Blocs, avec leurs 2-3 réglages propres (Contours : seuil,
   épaisseur, tolérance ; Densité : rampe M2 et statistique).
6. **Graine** : champ + 🎲 + « Variantes » (M5).
7. **Aperçu** : avant/après au curseur, superposé à la référence ; pipette de classe (M1) ; liste
   des règles.

### 9.3 Défauts proposés [inférence, à valider]

| Réglage | Défaut | Raison |
|---|---|---|
| Mode | Forme | tire parti de nos masques ; meilleur partout sauf le texte à copier |
| Pas | celui du dessin (le dialogue le rappelle ; propose natif si on vise le texte) | 8.6 |
| Couleurs | **générer 16 couleurs** ajoutées à la palette | évite l'explosion de palette (4.2) ; question 2 |
| Espace | OKLab | 4.3 |
| Extraction des couleurs | moyenne | optimale pour L2 ; la médiane en option |
| Tramage entre cases | aucun en Forme, Bayer 4×4 en Densité | le glyphe trame déjà ; stable en animation |
| Niveaux | auto à 0,5 % | utilise toute la rampe |
| Effort | 8 candidats | ~10-30 ms natif (8.1) |
| Seuil alpha | 50 % → case vide | comme `a < 128` chez ASCII Motion [vérifié] |
| Glyphes | tous ceux de la police, sauf espace en Forme (l'espace = fond uni, géré à part) | — |
| Graine | fixe à l'ouverture, nouvelle au 🎲 | déterminisme |
| Cible | nouveau calque nommé d'après l'image | non destructif, annulable |

### 9.4 Calque de référence : recommandation

Un calque spécial sous les calques de cases :
- opacité, œil, déplacer, redimensionner (proportions gardées), désaturer, miroir ;
- jamais exporté ; pipette dessus ;
- « Convertir la référence… » qui ouvre la conversion déjà cadrée.

Une seule image par dessin dans un premier temps. La référence par frame et le choix incorporé ou
lié restent à trancher (questions 3 et 4). [inférence]

---

## 10. Questions ouvertes pour le brainstorm

Par ordre d'importance.

1. **Conversion figée ou vivante ?** La validation écrit des cases ordinaires (simple, rien dans le
   format). Ou bien un « calque de conversion » garde l'image, les réglages et les règles, et
   reste re-réglable jusqu'à ce qu'on l'aplatisse (puissant, mais c'est un **format persistant**,
   et il faut gérer le changement de pas, partie 8.6).
2. **D'où viennent les couleurs ?** Imposer la palette du document, en générer N (défaut proposé :
   16), ou laisser libre au risque de milliers d'entrées. Le sélecteur actuel n'est pas fait pour
   une palette de 14 000 couleurs.
3. **La référence est-elle enregistrée dans le projet ?** Incorporée (fichier texte alourdi,
   sauvegardes de secours plus lourdes), liée (casse si on déplace l'image), ou pas enregistrée du
   tout (à remettre à chaque ouverture) ? Format persistant.
4. **Animation** : une référence par frame (rotoscopie) et la conversion d'un GIF ou d'une suite
   d'images en frames ? Elles exigent un tramage stable et posent la cohérence d'une image à
   l'autre (limite admise par Xu 2010).
5. **But visé par défaut** : « fidèle à la photo » (l'export PNG ressemble à l'image : Forme ou
   Blocs, couleurs libres) ou « look ASCII » (lettres lisibles, rampe, peu de couleurs) ? Cela fixe
   le mode et les glyphes par défaut.
6. **Formats d'image acceptés** : PNG seul (déjà lu par le projet) ou aussi JPEG, WebP, GIF ? Il
   faudrait une **dépendance de production** (`image` ou équivalent), sur le bureau et en wasm.
7. **Portée d'un remplacement par pipette** : « cette classe » = même tranche de ton et même couleur ?
   Ou toutes les cases où le moteur avait choisi ce glyphe et cette couleur ? Ou seulement la zone
   sélectionnée ?
8. **Que tire la graine ?** Seulement le jitter et le bruit (résultat proche), ou aussi les réglages
   (exploration large avec cadenas par curseur) ?
9. **Pas carré et export texte** : prévenir à l'export TXT qu'un dessin au pas carré paraîtra étiré
   dans un terminal ? Proposer le pas natif dans la conversion quand on vise le texte ? Autoriser
   la conversion au pas carré avec trait seul, où la plage de tons est divisée par deux ?
10. **Web** : un recalcul complet de 50 ms à 1 s dans le navigateur, découpé avec avancement, vous
    convient-il (comme pour le GIF), ou faut-il un aperçu réduit en direct et le calcul complet au
    relâchement ?
11. **Place dans l'interface** : un dialogue modal avec aperçu (comme l'export GIF), ou un panneau
    latéral à côté du canevas (on voit le dessin et on retouche en même temps) ?
12. **« Affiner » itératif** (minutes, qualité maximale) : dans le gros lot de la première version,
    ou après ?

---

## 11. Sources

**Articles et papiers**
- Alex Harri, « ASCII characters are not pixels: a deep dive into ASCII rendering » (2026-01-17) — https://alexharri.com/blog/ascii-rendering
- Xu, Zhang, Wong, « Structure-based ASCII Art », ACM TOG 29(4), SIGGRAPH 2010 — https://www.cg.tuwien.ac.at/courses/CA/material/papers/AsciiArt.pdf ; brevet US 8,457,348 — https://patents.google.com/patent/US8457348 ; reproduction UFRGS — https://www.inf.ufrgs.br/~rrmatos/files/fpi.pdf
- Markuš, Fratarcangeli, Pandžić, Ahlberg, « Fast Rendering of Image Mosaics and ASCII Art », CGF 2015 — https://publications.lib.chalmers.se/records/fulltext/215545/local_215545.pdf ; https://diglib.eg.org/items/acbab953-7d61-40e2-8efe-32bff062abc0
- Kuehn, Mould, « Algorithmic Typewriter Art: Can 1000 Words Paint a Picture? », GI 2021 — https://graphicsinterface.org/wp-content/uploads/gi2021-13.pdf
- Akiyama, « ASCII Art Synthesis with Convolutional Networks », NeurIPS 2017 (atelier) — https://neurips.cc/virtual/2017/10515 ; DeepAA — https://github.com/PAX-12A/DeepAA
- Coumar, Kingston, « Evaluating Machine Learning Approaches for ASCII Art Generation » (2025) — https://arxiv.org/pdf/2503.14375
- Brian MacIntosh, ASCII line art (2018, révisé en 2022) — https://www.brianmacintosh.com/blog/comments.php?post=91
- Paul Bourke, Character representation of grey scale images — https://paulbourke.net/dataformats/asciiart/
- Björn Ottosson, « A perceptual color space for image processing » (OKLab, 2020) — https://bottosson.github.io/posts/oklab/
- Surma, « Ditherpunk » (2021) — https://surma.dev/things/ditherpunk/
- Sam Hocevar, étude libcaca, chapitre 2 (halftoning) — https://gitea.zoy.org/cacalabs/web/src/branch/master/www/study/part2.html?lang=en-US

**Outils (docs et code lus)**
- chafa, man — https://hpjansson.org/chafa/man/ ; code — https://github.com/hpjansson/chafa/blob/master/chafa/internal/chafa-symbol-renderer.c , https://github.com/hpjansson/chafa/blob/master/chafa/internal/chafa-work-cell.c , https://github.com/hpjansson/chafa/blob/master/chafa/chafa-symbol-map.c ; billet 1.4.0 — https://hpjansson.org/blag/2020/04/01/chafa-1-4-0-now-with-sixels/
- img2txt (libcaca) — https://manpages.debian.org/testing/caca-utils/img2txt.1.en.html
- aalib, options — https://aa-project.sourceforge.net/tune/summary.html ; rendu — https://sources.debian.org/src/aalib/1.4p5-38/src/aarender.c/
- jp2a — https://manpages.debian.org/testing/jp2a/jp2a.1.en.html
- ascii-image-converter — https://github.com/TheZoraiz/ascii-image-converter
- Playscii, doc — https://jplebreton.com/playscii/howto_art.html ; code — https://heptapod.host/jp-lebreton/playscii/-/raw/branch/default/image_convert.py
- REXPaint, manuel — https://www.gridsagegames.com/rexpaint/manual.txt
- ASCII Motion, code — https://github.com/CameronFoxly/Ascii-Motion (`src/utils/asciiConverter.ts`, `shapeBasedConverter.ts`, `lineArtConverter.ts`, `src/stores/importStore.ts`, `src/components/features/CharacterMappingSection.tsx`) ; doc — https://docs.ascii-motion.com
- AcerolaFX, shader ASCII — https://github.com/GarrettGunnell/AcerolaFX/blob/main/Shaders/AcerolaFX_ASCII.fx
- Petmate9 0.9.20 — https://theoasisbbs.com/petmate9-petscii-editor-0-9-20-released-for-windows-macos-and-linux/ ; méthode C64OS — https://www.c64os.com/post/petsciiartrenderer
- Aseprite, calque de référence — https://www.aseprite.org/docs/reference-layer/ ; ticket #1321 — https://github.com/aseprite/aseprite/issues/1321
- Krita, outil Images de référence — https://docs.krita.org/en/reference_manual/tools/reference_images_tool.html
- Monodraw (presse 2015) — https://www.macitynet.it/monodraw-leditor-di-testo-che-fa-tornare-di-moda-lascii-art/ ; https://fileinfo.com/extension/monopic
- Discussion de l'article de Harri (relais) — https://www.gigazine.net/gsc_news/en/20260119-ascii-rendering
- quantette (Rust, MIT/Apache) — https://docs.rs/quantette ; imagequant (GPL ou commercial) — https://docs.rs/crate/imagequant/latest , https://pngquant.org/licensing.html

**Dépôt Asciitect**
- `docs/superpowers/specs/2026-10-02-asciitect-design.md` (périmètre l. 54-57, calculs longs l. 636-670)
- `crates/asciitect_core/src/font.rs`, `grid.rs` ; `crates/asciitect_io/src/job.rs` ; `crates/asciitect_app/src/work.rs`
- `research_notes/Audit concurrentiel éditeurs ASCII/` (`editeurs_bureau.md` Q4-Q5, `retours_utilisateurs.md` « Image import », `outils_web_et_recents.md`, `thaum_painter.md`)
- `research_notes/Reproches utilisateurs ASCII et pixel art/aseprite_officiel.md` (#1321)

**Lacunes** : asciiart.club (page introuvable) ; PabloDraw et Durdraw (aucun import d'image
trouvé) ; la construction des tables d'aalib (`aa_mktable` non lu) ; les moteurs internes de
Petmate9 ; aucune mesure réelle de temps (pas de compilation dans cette recherche).
