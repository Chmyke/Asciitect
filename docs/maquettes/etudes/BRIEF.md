# Brief des études de galerie (2026-11-08)

Mickaël veut des **esquisses animées** de ~50 sujets pour la galerie « Made in Asciitect », pour
choisir ensuite lesquels finir. Qualité visée : une esquisse reconnaissable au premier coup
d'œil et qui bouge bien, pas une pièce finie. Mieux vaut un sujet lisible et vivant que
détaillé et confus.

## Cadre technique (tout est déjà en place)

- Dossier de travail : `packaging/site/art/etudes/` du worktree
  `C:\Users\micka\Desktop\Asciitect\.claude\worktrees\galerie-etudes`. Un fichier par sujet,
  `<slug>.mjs`, qui exporte :
  - `meta = { title, category, rights, note }` ; `category` : `painting`, `place`, `meme` ou
    `character` ; `rights` : `'free'` ou `'protected'` ; `note` : une phrase en français sur ce
    qui bouge.
  - `draw(font)` qui rend `{ cols: 64, rows: 36, font, palette?, layers: [{ name }], frames }`,
    chaque image `{ ms, cels: [Canvas, …] }` (une toile par calque).
- Fabriquer et voir : `node make-etudes.mjs <slug> [<slug> …]` (depuis ce dossier). Il écrit dans
  `docs/maquettes/etudes/` : `<slug>.asciitect`, `<slug>.gif` (échelle 1), `<slug>.png` (première
  image, échelle 2), et compte les glyphes distincts. **Regarde toujours le PNG** (outil Read)
  et corrige ce qui ne se lit pas ; pour vérifier le mouvement, rends une autre image :
  `C:/Users/micka/Desktop/Asciitect/target/release/asciitect-cli.exe render <fichier> <out.png> --frame N --scale 2`.
  Recadre si besoin avec Python/PIL avant de lire, pour ne pas charger d'images énormes.
- Outils (lire leurs en-têtes, ne pas les modifier) :
  - `../project-text.mjs` : `Canvas(cols, rows, bg)`, `.set(x, y, ch, fg, bg?)`, `.get`, `.clone()`.
  - `../glyph-kit.mjs` : `BG` (#090c10, le fond uni de la vitrine), `loop(count, f => frame)`
    (**obligatoire** : il calcule l'image après la dernière et lève une erreur si ce n'est pas
    la première, donc toute couture de boucle est refusée), `stamp`, `art` (sprites en
    `String.raw`), `edge`, `rule`, `trace` (courbe en `¯ - _ / \ |`), `mirror`, `mix`, `pick`, `rng`.
  - `../glyph-paint.mjs` et `build(piece, font)` / `frameOf` de `../classics.mjs` : la peinture
    par fonction de pixel (fond coloré par zone, chaque case prend le glyphe qui suit les traits),
    utilisée pour les tableaux célèbres de la galerie (lire `greatWave`, `starryNight`,
    `wanderer` dans `classics.mjs` comme exemples). Lent (~1 s par image) : 8 à 16 images.
    `looped(t, u => bruit(u))` rend bouclable un bruit qui dérive ; une sinusoïde doit faire un
    nombre entier de tours par boucle ; un défilement doit avancer d'un nombre entier de périodes.
- Police : 8×8 px, 351 glyphes (ASCII, Latin-1, traits de boîte `─│┌╭╮╯╰╱╲╳` etc.). Un glyphe
  absent de la police fait échouer l'écriture.

## Règles de Mickaël (non négociables)

1. **De l'ASCII, pas du pixel art.** Jamais de glyphes de blocs `▀▁▂▃▄▅▆▇█▉▊▋▌▍▎▏▐░▒▓▔▕▖▗▘▙▚▛▜▝▞▟`
   (U+2580 à U+259F). Les formes se font avec des caractères : contours tracés en `/ \ | _ - ¯ ( )`,
   volumes par rampe de densité (`. : ; - = + * # %` avec parcimonie pour les denses, sinon on
   refait des pavés), surfaces ondulées `~ - _`, reflets `* @ °`.
2. **Riche** : beaucoup de caractères différents (un dessin à 4 caractères a été jugé « vraiment
   nul », le retenu en avait 27). Viser 20 à 40 glyphes distincts.
3. **Fonds** : pour `meme` et `character`, un seul fond uni `BG` et des glyphes colorés. Pour
   `painting` et `place`, au choix : fond uni, ou fonds de couleur par zone à la manière des
   tableaux célèbres (`build` de `classics.mjs`), chaque case gardant un glyphe.
4. **Texte réel** quand le sujet en porte (mèmes, répliques, légendes) : en anglais (la vitrine
   est en anglais), lisible, en vrais caractères. Jamais de tiret long « — » ni « – » entre espaces.
5. **Boucle continue** via `loop`. Durée de boucle de 1 à 10 s ; `ms` de 60 à 200 par image.
   Taille 64 × 36 cases. Un personnage se lit à partir de ~20 × 14 cases ; laisser du noir
   autour des yeux et de la bouche.
6. Ne rien recopier d'une image existante : dessiner de mémoire, dans l'esprit de l'œuvre.

## Ce que tu ne fais pas

Ne touche à aucun fichier hors de tes `<slug>.mjs` et de leurs sorties ; ne lance pas
`make-etudes.mjs` sans slug (tu écraserais le travail des autres) ; pas de `git commit`, pas de
cargo, pas de `verify.ps1` (la machine est saturée).

## Ce que tu rends

Pour chaque sujet : le slug, le nombre d'images et de glyphes distincts, une phrase honnête sur
ce qui marche et ce qui reste faible. Signale un sujet que tu n'as pas réussi plutôt que de le
maquiller.
