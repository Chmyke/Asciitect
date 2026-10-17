# Asciitect — les deux sites

Morceau 5 c du lot 5 (spec principale, « Détail du lot 5 — découpage »). Écrite le
2026-10-17. **Maquette validée par Mickaël le même jour** (section 3.5). Le plan s'écrit sur
ce document.

## 1. Deux sites, deux choses différentes

Asciitect a **deux sites**, qu'on ne confond jamais (décision de Mickaël, 2026-10-17) :

| | Site vitrine | Site de l'application en ligne |
|---|---|---|
| Rôle | Donner envie, expliquer, faire télécharger | Faire essayer le logiciel sans rien installer |
| On y vient pour | Découvrir ce qu'est Asciitect | Dessiner, tout de suite |
| Contenu | GIF du logiciel en action, description, téléchargements, questions | Le logiciel entier, dans l'onglet |
| Il renvoie vers l'autre | Il **fait la publicité** de l'application en ligne | Il **rappelle** qu'on peut télécharger la version Windows ou Linux |
| Modèle | La page de Shotoshot | Un outil plein écran, comme un logiciel installé |

Le vocabulaire suit cette distinction dans toute la documentation : « site vitrine » pour le
premier, « application en ligne » pour le second. « La page du site » (ancien nom du morceau
5 c) ne s'emploie plus.

## 2. Décisions

| Sujet | Décision | Source |
|---|---|---|
| Nombre de sites | Deux, au rôle et au design distincts | Mickaël, 2026-10-17 |
| Adresses | Deux sous-dossiers du site existant : `mickaelmancini.com/asciitect/` (vitrine) et `mickaelmancini.com/asciitect/app/` (application en ligne) | Mickaël, 2026-10-17 (question à choix) |
| Linux | Dans la première version publique, en morceau à part (5 e) après les sites ; les deux sites annoncent Windows et Linux dès le lancement | Mickaël, 2026-10-17 (question à choix) |
| Rappel du téléchargement dans l'application en ligne | Un mince bandeau en haut de l'onglet, écrit dans la page et non dans le logiciel | Mickaël, 2026-10-17 (question à choix) |
| Langue visuelle de la vitrine | Celle de la page Shotoshot, avec la palette du logiciel | Mickaël, 2026-10-10 |
| Ordre de la vitrine | Voir 3.2 | Mickaël, 2026-10-10 |
| Tournage du logiciel en action | Rejoué par commande à partir des scénarios de test, rendu hors écran ; repli : la méthode Sortypix. Ne pas reproposer l'enregistrement à la main | Mickaël, 2026-10-10 |
| Téléphone | Aucune cible, rien de prévu pour lui, sur aucun des deux sites | Mickaël, 2026-10-11 |
| Œuvres de la galerie | Générées par script (comme le coucher de soleil), puis retouchées par Mickaël dans Asciitect | Mickaël, 2026-10-17 (question à choix ; ma recommandation était qu'il les dessine) |
| Langue de la vitrine | Anglais seulement, comme les autres pages du site ; la règle des traductions vaut pour le logiciel, l'application en ligne et l'installateur | Mickaël, 2026-10-17 (question à choix) |
| Compteur de téléchargements | Oui, comme Shotoshot : un compteur côté serveur, sans cookie ni suivi | Mickaël, 2026-10-17 (question à choix) |
| Mise en ligne | Maintenant, sans attendre la fin des fonctionnalités de la v1 : la vitrine complète et l'application en ligne, vérifiées en local, puis publiées avec un lien sur l'accueil du site. Remplace « le site attend la fin des fonctionnalités » | Mickaël, 2026-10-17 (« il faut publier le site », puis question à choix) |
| Linux au lancement | Annoncé « coming soon » : la carte Linux est là, sans fichier ni lien ; on télécharge Windows ou on essaie en ligne. Remplace « les deux sites annoncent Windows et Linux dès le lancement » ; Linux (5 e) suit | Mickaël, 2026-10-17 (question à choix) |
| Code source | Le dépôt `Chmyke/asciitect` devient public au lancement ; la vitrine porte un lien « Source on GitHub ». Avant : chercher secrets et chemins personnels dans tout l'historique | Mickaël, 2026-10-17 (question à choix, contre ma recommandation de rester privé) |
| Galerie au lancement | Les œuvres du script partent telles quelles ; Mickaël les retouche plus tard, une commande remet la galerie à jour | Mickaël, 2026-10-17 (question à choix) |
| Relecture des textes | Sur la page construite, par une capture envoyée avant la publication (remplace « validés avant le plan », section 9) | Mickaël, 2026-10-17 (question à choix) |
| Maquette de référence | `vitrine-v4` (3.5) ; la direction « L'atelier » (`ascii-atelier*.html`, faite ensuite) n'est pas retenue | Mickaël, 2026-10-17 (question à choix) |
| Grille « Eight characters » | Retirée de la vitrine, avec son image ; la section « Online » devient la 05 | Mickaël, 2026-10-17 (« toute la partie 8 caractères, on supprime ») |

**Ce que ces choix remplacent dans la spec principale** : la « page du site » unique (lot 5 et
morceau 5 c), et « Windows 64 bits seulement » pour la première version (morceau 5 a, qui reste
un installateur Windows ; Linux vient au morceau 5 e).

## 3. Le site vitrine

### 3.1 Intention

Une personne arrive par un lien et repart, en moins d'une minute, en sachant ce que fait
Asciitect, en ayant vu le logiciel bouger, et avec l'envie de l'essayer en ligne ou de le
télécharger. La première chose visible est **le logiciel en action** : c'est, pour Mickaël,
l'élément le plus important de la page.

### 3.2 Contenu, dans l'ordre

Ordre dicté par Mickaël le 2026-10-10 sur les planches de `docs/maquettes/site/`
(planche retenue v2 : `planche-RETENUE.png`, régénérée par `python shoot.py retenue`) :

1. **En-tête** : marque, navigation, bouton **« Try it online »** (accent), vers l'application
   en ligne.
2. **Titre en ASCII**, juste au-dessus du **logiciel en action** : un GIF où l'on voit les
   outils, le choix d'un glyphe, le changement de couleur et le tracé (« il faut qu'il soit
   vivant »). Le bloc « éditeur de glyphe » à côté du titre est supprimé (Mickaël,
   2026-10-10).
3. **« And underneath, a complete editor »** : le logiciel avec le coucher de soleil
   (`campfire.asciitect`, un vrai projet).
4. **« Change one glyph »** : un GIF du logiciel, à la place de l'avant / après (Mickaël,
   2026-10-17 : « comme ça, on comprend, et on voit sur quel bouton faire »). On y clique sur
   `#` dans la planche de glyphes, puis on le redessine en briques dans l'éditeur de glyphe ;
   les murs du donjon suivent à chaque pixel. Le film part de `walls-before.asciitect` et doit
   finir sur `walls-after.asciitect` (`crates/asciitect_app/tests/ui/film/glyph.rs`).
5. **« Made in Asciitect »** : la galerie d'œuvres. Chacune est un vrai projet
   `.asciitect`, généré par un script (précédent : `docs/maquettes/site/make-sample.js`), puis
   retouché par Mickaël dans le logiciel ; l'image publiée sort de l'export du logiciel, sans
   tournage. Le nombre d'œuvres se fixe au plan.
6. **« Layers and frames »**, avec son bloc d'animation.
7. **Publicité de l'application en ligne** (ajoutée le 2026-10-17, demande de Mickaël) : une
   section à elle, avec une capture de l'application en ligne et le bouton « Try it in your
   browser ». Le message est : rien à installer, le logiciel entier, rien ne quitte le
   navigateur. Elle se place juste avant le téléchargement, pour que la personne qui hésite à
   installer ait une porte de sortie (validé avec la maquette).
8. **Téléchargement** : deux cartes, Windows (installateur) et Linux (archive), chacune avec
   sa taille, sa version et son empreinte SHA-256, comme Shotoshot.
9. **Questions** : au minimum l'avertissement « éditeur inconnu » de Windows (installateur
   non signé, spec principale, morceau 5 a) et l'empreinte à comparer ; la licence MIT ; ce
   que l'application en ligne n'a pas (copie de secours, « Your fonts », ouverture par
   double-clic, Ctrl+N et Ctrl+Maj+S).
10. **Pied de page**, avec les crédits (`THIRD-PARTY-NOTICES.txt`).

Ajoutés par moi le 2026-10-10 sans que Mickaël les ait listés, puis **confirmés avec la
maquette du 2026-10-17** : la grille « Eight characters » (section « 04 — Glyph sheet ») et le
bloc de téléchargement, devenu deux cartes Windows et Linux. La grille a été **retirée** le
2026-10-17 au soir, à la demande de Mickaël (section 2).

### 3.5 Maquette validée

Validée par Mickaël le 2026-10-17 : `docs/maquettes/site/planche-DEUX-SITES.png` (les deux
sites côte à côte) et `vitrine-v4.png` (la vitrine en grand). `python shoot_deux_sites.py`
les régénère depuis `vitrine-v4.html`, `app-en-ligne.html` et `deux-sites.html`. Ce qu'elle
fixe :

- **Vitrine.** L'en-tête porte deux boutons, « Try it online » (accent) et « Download ». La
  navigation gagne « [ ONLINE ] ». Sous le titre, deux boutons empilés : « Try it in your
  browser » (accent) au-dessus de « Download for Windows & Linux ». Les qualités annoncent
  « Windows and Linux » et « Runs in your browser too ». Ensuite viennent la section
  « 05 — Online » (titre, trois arguments « All of it », « Private », « Your files », bouton,
  capture de l'application en ligne dans un cadre accent avec son adresse), puis le bloc
  « Download » : l'accroche, les cartes Windows et Linux, et le lien « Rather not install
  anything? Try it in your browser → ».
- **Application en ligne.** Le bandeau de 30 pixels décrit en 4.2, au-dessus du logiciel ; le
  même bandeau sur l'écran « This browser cannot run Asciitect », qui gagne « Download for
  Windows or Linux → ».

Ce qui est factice dans la maquette, et qui ne fait donc pas foi : les dessins de la galerie
et des sections, tous les textes, versions, tailles et empreintes. Les textes définitifs
suivent la section 9.

### 3.3 Design

- Mise en page de Shotoshot : colonne centrée large (1 240 px au plus), grands titres
  serrés, sur-titres en chasse fixe, sections espacées qu'on fait défiler, une carte de
  téléchargement, des questions qui se déplient.
- Palette du logiciel (famille Sortypix : fond `#0d1117`, panneaux `#161b22`, filets
  `#283039`, texte `#e6edf3`, accent bleu `#58a6ff`). C'est aussi celle de Shotoshot.
- Le titre est dessiné en glyphes de la police d'Asciitect : c'est la signature de la vitrine.
- Les images ne mentent pas : la planche du 2026-10-10 contient du faux (logiciel redessiné,
  textes inventés). Sur le site publié, tout ce qui montre le logiciel sort du tournage ou de
  l'export ; tout ce qui reste factice est dit en tête dans toute maquette montrée à Mickaël.

### 3.4 Fabrication et vérification

Dans le dépôt du site (`Desktop\MickaelMancini`), comme les autres produits :

- un dossier autonome `asciitect/` (`index.html`, `style.css`, `assets/`, `downloads/`) ;
- un lien sur l'accueil, une entrée dans `sitemap.xml` ;
- un contrôleur `tools/check-asciitect.py` chaîné dans `npm test` ;
- les chemins publics déclarés dans `PERSONAL_PUBLIC` de `tools/check-live.py`, pour
  `npm run check:live` après déploiement ;
- le compteur de téléchargements de Shotoshot (`worker/downloads.js` et sa base), étendu à
  Asciitect avec ses tests, plutôt qu'un second mécanisme.

Le contrôleur vérifie au moins : chaque lien vers l'application en ligne et chaque lien de
téléchargement mène à un fichier présent ; l'empreinte affichée est celle de `SHA256.txt` et
celle du fichier ; la version affichée est celle des fichiers ; chaque image référencée existe.
Avant tout déploiement : `git status` propre dans le dépôt du site, car `wrangler deploy`
publie le dossier tel quel (constat du 2026-10-10).

Les GIF du logiciel en action se fabriquent par une commande d'Asciitect (sonde réussie le
2026-10-10, `docs/maquettes/site/sonde-tournage/`). Le plan dira comment ils passent dans le
dépôt du site ; la régénération n'a pas à tourner dans `verify.ps1` à chaque fois, mais une
commande unique doit la refaire sans humain.

## 4. Le site de l'application en ligne

### 4.1 Intention

On ouvre l'adresse et on dessine. Rien ne s'interpose entre la personne et le logiciel :
pas de page d'accueil, pas de défilement, pas de bannière à fermer. Le seul ajout au logiciel
est le bandeau, qui rappelle qu'Asciitect existe aussi pour Windows et Linux.

### 4.2 Contenu

- Le dossier web du morceau 5 b (`packaging/out/web/`), posé tel quel dans
  `mickaelmancini.com/asciitect/app/`. Le logiciel entier, en anglais aujourd'hui (voir 6).
- **Le bandeau**, en haut, sur toute la largeur (validé avec la maquette) : 30 pixels de
  haut, fond des panneaux du logiciel, filet du bas ; à gauche le carré de la marque,
  « Asciitect » et la mention « ONLINE » en chasse fixe, vers la vitrine ; à droite « Get it
  for Windows and Linux → » en couleur d'accent, vers la section téléchargement de la vitrine.
  Le bandeau ne se ferme pas : il est assez mince pour ne pas gêner.
- Le bandeau reste visible sur les trois écrans de la page : chargement, « This browser cannot
  run Asciitect. The desktop app can. » et « Asciitect stopped. » Les deux derniers gagnent
  le lien vers le téléchargement promis par le morceau 5 b.
- Le canevas du logiciel occupe tout le reste de l'onglet, sous le bandeau.
- Le titre de l'onglet reste celui de la fenêtre du bureau (spec du morceau 5 b) : nom du
  dessin, étoile s'il est modifié, « — Asciitect ».

### 4.3 Design : ce qui le distingue de la vitrine

La vitrine se lit comme un magazine ; l'application en ligne se manie comme un outil. Les
deux partagent la palette, pour qu'on sache qu'il s'agit du même produit ; tout le reste les
oppose :

| | Vitrine | Application en ligne |
|---|---|---|
| Défilement | Une longue page | Aucun : l'onglet entier, fixe |
| Typographie | Grands titres, titre en glyphes | Celle du logiciel ; le bandeau en petit, chasse fixe |
| Densité | Aérée, une idée par section | Dense, celle d'un logiciel de dessin |
| Appel à l'action | Grands boutons (essayer, télécharger) | Un seul lien discret, dans le bandeau |
| Ce qui domine | Les GIF et les mots | Le canevas |

### 4.4 Ce que la page ne fait pas

- Après le chargement de ses fichiers, elle ne contacte plus personne : ni mesure d'audience,
  ni police distante, ni cookie (spec du morceau 5 b). Le bandeau n'y change rien : texte et
  liens seulement, aucune image ni police chargée d'ailleurs.
- Elle n'avertit pas avant de quitter l'onglet, sauf si le dessin n'est pas enregistré (5 b).
  Les liens du bandeau s'ouvrent dans un nouvel onglet, pour ne jamais faire perdre un dessin
  (écrit sur la maquette validée).

### 4.5 Fabrication et vérification

- Le bandeau s'écrit dans `packaging/web/index.html` (Asciitect), pas dans le dépôt du site :
  le dossier web reste ce que `verify.ps1` a fabriqué et essayé. Le banc Edge du 5 b vérifie
  en plus que le bandeau est là, que ses deux liens visent les bonnes adresses relatives, et
  que le canevas ne passe pas dessous.
- La copie de `packaging/out/web/` vers `MickaelMancini/asciitect/app/` est un geste du plan,
  vérifié par `tools/check-asciitect.py` (fichiers présents, aucun fichier en trop).
- Les liens entre les deux sites sont **relatifs** (`../` depuis l'application en ligne), ce
  qui garde le dossier web posable dans n'importe quel sous-dossier.
- À vérifier en ligne, par `check:live` : le fichier `.wasm` est servi avec le type
  `application/wasm` et compressé (5,6 Mio bruts, 1,6 Mio compressés relevés en sonde).

## 5. Linux (morceau 5 e)

Les sites annoncent Linux dès le lancement ; la première version publique attend donc le
morceau 5 e, **à cadrer dans sa propre spec**. Ce qu'on sait déjà :

- Précédent : Shotoshot publie des archives `.tar.gz` pour Linux (x86_64 et ARM64), marquées
  « preview ».
- La session cloud « santé » a compilé et testé Asciitect sous Linux ; la fabrication d'une
  archive Linux et sa vérification ne peuvent pas passer par `verify.ps1` tel qu'il est
  (Windows). C'est le point dur du morceau.
- À trancher au cadrage : format (archive seule ou aussi AppImage / paquet), architectures,
  mention « preview », ouverture des `.asciitect` d'un double-clic.

## 6. Traduction

La règle Méthode du 2026-10-16 (plusieurs langues, au moins anglais et français, aucun texte
en dur) vaut pour l'application, la version web et l'installateur : **le texte du bandeau et
des trois écrans de la page web entre dans les clés traduites**. Le lot de traduction est
inscrit à part (`CLAUDE.md` du projet) ; s'il passe après les sites, le bandeau naît en clés
et en deux langues, pas en dur.

**Le site vitrine reste en anglais seulement** (Mickaël, 2026-10-17), comme les autres pages
du site. Les liens du bandeau mènent donc à une vitrine en anglais, quelle que soit la langue
du logiciel.

## 7. Hors de ce morceau

Le téléphone ; la mesure d'audience sur l'application en ligne (le compteur ne compte que les
téléchargements de la vitrine) ; un nom de domaine propre ;
la signature de l'installateur ; un bouton « Get the desktop app » dans le logiciel lui-même
(écarté le 2026-10-17 au profit du bandeau).

## 8. Points ouverts

Tranchés par la maquette du 2026-10-17 : le bandeau, la place de la section publicité, la
grille « Eight characters ». Restent, sans bloquer le plan :

1. Une section de soutien comme celle de Shotoshot (« A little boost ») : absente de la
   maquette validée, donc absente.
2. La date de mise en ligne : non décidée ; ne pas la reposer avant qu'un installeur et une
   archive Linux existent, ou que Mickaël en reparle.

## 9. Choix faits en écrivant (les miens, révisables)

- **Mise en ligne d'un bloc.** Les deux sites partent ensemble, avec l'installateur
  (l'archive Linux viendra plus tard, voir la décision « Linux au lancement »). Le contrôleur
  échoue si une carte promet un fichier absent : c'est voulu, la vitrine ne promet pas un
  fichier qui n'existe pas. Le plan livre des sites « prêts et vérifiés en local ».
  **Le déploiement est une publication : il attend l'accord de Mickaël**, après le tri du
  travail non commité du dépôt du site.
- **Un seul jeu de fichiers à télécharger** dans `asciitect/downloads/` : la version courante,
  pas les anciennes (le dépôt Sortypix pèse 400 Mo à cause des siennes).
- **Contrat entre Asciitect et le site** : la fabrication d'Asciitect produit les fichiers et
  `SHA256.txt` au format de Sortypix (`empreinte  nom`) ; la version vient de `Cargo.toml` et
  se lit dans le nom des fichiers ; le contrôleur du site la recoupe avec ce que la page
  affiche. Le plan fixe le détail.
- **Les images animées du logiciel** : le format (GIF ou WebP animé) et un plafond de poids
  par clip sont fixés par le plan, après mesure. Le piège P11 (Edge ralentit les GIF de 10 ms)
  vaut ici aussi. Deux tournages : le logiciel en action (section 2 de la vitrine) et
  « Layers and frames » (section 6).
- **Les textes** de la vitrine sont rédigés par moi, puis relus et validés par Mickaël avant
  le plan. Ceux de la planche du 2026-10-10 sont inventés.
- **Langue du bandeau** : la même que celle du logiciel en ligne (même préférence) ; tant que
  le lot de traduction n'existe pas, celle du navigateur. À reprendre avec ce lot.

## 10. Contraintes et validation

- Asciitect : aucune nouvelle dépendance, aucun changement du format de projet ni du
  logiciel (le bandeau est dans la page web). `verify.ps1` reste la seule commande qui fait
  autorité pour le dossier web.
- Site : `npm test` (dont `check-asciitect.py`) fait autorité avant déploiement,
  `npm run check:live` après.
- **Terminé quand** : les deux sites se fabriquent et se vérifient par commande, sans
  intervention humaine ; chacun mène à l'autre ; la vitrine montre le logiciel en action
  depuis le tournage rejoué ; les téléchargements Windows et Linux affichés correspondent aux
  fichiers et à leurs empreintes.
