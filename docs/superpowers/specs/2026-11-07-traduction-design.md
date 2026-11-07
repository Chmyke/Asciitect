# Traduction : table française et choix de la langue

Date : 2026-11-07. Lot décidé (`CLAUDE.md`, point 6, règle Méthode du 2026-10-16), placé après
R5b et avant R5c (feuille de route, État du 2026-10-30). R0 a posé les clés (`asciitect_text`) ;
ce lot ajoute la deuxième langue et tout ce qui la choisit.

## Intention

Asciitect parle anglais et français. Une personne francophone installe, ouvre et utilise
l'application, la version web et l'installateur sans voir un mot d'anglais, sauf les noms de
fonction connus de tous. Le jour où une troisième langue arrive, on ajoute une table, rien
d'autre.

## Ce qui est décidé

Par la règle du 2026-10-16 (Mickaël) :

- Langues : anglais et français au minimum.
- Choix à l'installation (installeur Windows ; Steam plus tard) ; sinon, au premier lancement,
  préréglage sur la langue du système ; modifiable ensuite dans les réglages.
- Aucun texte affiché en dur (déjà acquis par R0 et `raw_text.rs`) ; toute clé créée est
  traduite dans toutes les langues dans le même lot.
- On traduit le sens, pas les mots. Un nom de fonction connu de tous peut rester en anglais ; les
  explications se traduisent.
- L'anglais est l'étalon de longueur : d'abord un mot plus court ou une abréviation, sinon
  agrandir la zone, sinon réduire la police. Jamais de texte coupé.
- Contrôle automatique dans `verify.ps1` : clé présente dans chaque langue, mêmes variables,
  longueur maximale.
- Vaut pour l'application, la version web et l'installateur. Le site vitrine n'est pas concerné.

Par Mickaël, 2026-11-07 (question à choix, A1) :

- **Un bouton Réglages** (roue dentée) dans la barre du haut ouvre un petit panneau « Settings »
  qui porte la langue. Le thème clair de R10 et les futurs réglages s'y rangeront, sans nouveau
  bouton dans la barre.

## Comportement

### Panneau Settings

- Roue dentée dans la barre du haut, **à la place du bouton clavier** (raccourcis et crédits) ;
  info-bulle « Settings ». Le panneau porte un bouton « Shortcuts and credits » qui ouvre la liste
  des raccourcis ; F1 l'ouvre toujours. (Mickaël, 2026-11-07, A1 : à 880 × 560 la barre n'avait
  pas la place d'un bouton de plus sans réduire le nom du dessin à une ou deux lettres.)
  Rien ne bouge au survol ni au clic (règle « rien ne bouge », tests `steady.rs`).
- Le panneau est un petit panneau du même style que les autres (pas une fenêtre système), fermé
  par la croix ou Échap. Une seule ligne pour l'instant : « Language », suivie d'une liste.
- Chaque langue s'écrit **dans sa propre langue**, quelle que soit la langue courante :
  « English », « Français ». Ce sont des noms propres, pas des clés traduites.
- Le changement s'applique **tout de suite**, sans redémarrer, et s'enregistre dans les
  préférences. Il n'entre pas dans l'annulation (Ctrl+Z) : ce n'est pas une retouche du dessin.

### D'où vient la langue au lancement

Dans l'ordre, la première réponse gagne :

1. La langue enregistrée dans les préférences (choisie dans Settings, ou retenue d'un lancement
   précédent).
2. Sur Windows installé : la langue choisie dans l'installeur.
3. La langue du système : Windows (langue de l'interface de l'utilisateur), Linux (`LC_ALL`,
   puis `LC_MESSAGES`, puis `LANG`), web (`navigator.languages`, dans l'ordre).
4. L'anglais.

Toute langue dont le code commence par `fr` donne le français ; toute autre donne l'anglais.
La langue retenue au premier lancement s'enregistre aussitôt dans les préférences : elle ne
bouge plus ensuite si le système change, seul Settings la change.

Préférences : une ligne de plus dans `preferences.txt` (bureau) et dans le `localStorage` (web),
avec le code de la langue (`en`, `fr`). Un fichier sans cette ligne s'ouvre comme avant et passe
par les étapes 2 à 4. Une valeur inconnue (écrite par une version future) donne l'anglais sans
effacer la ligne.

### Installeur Windows

- Inno Setup en anglais et en français, avec son dialogue de choix de langue au début, préréglé
  sur la langue du système. Les messages propres à Asciitect dans le script (`[CustomMessages]`,
  textes des pages, raccourcis) sont traduits.
- L'installeur dépose la langue choisie là où l'application la lit à l'étape 2. Cette indication
  ne remplace jamais une langue déjà enregistrée dans les préférences.
- `test-installer.ps1` vérifie les deux langues.

### Version web

- L'application dans la page suit les mêmes règles (préférences en `localStorage`).
- Les textes de `packaging/web/index.html` visibles avant ou autour de l'application
  (chargement, navigateur non pris en charge, avertissements) passent dans la langue retenue.

### Ce qui ne se traduit pas

- Les noms propres et noms de fonction connus de tous (« GIF », « PNG », « FIGlet », « Bayer »).
- Les fichiers et leurs formats : le format ne change pas, aucune étiquette de langue n'y entre.
  Seule exception, voulue : les noms donnés par défaut à la création (« Layer 1 », « Layer N »,
  « Group N », dans `asciitect_core` et la session) prennent la langue courante au moment où ils
  sont créés (« Calque 1 », « Groupe 2 »). Une fois créé, un nom appartient au dessin comme s'il
  avait été tapé : il ne se retraduit pas si la langue change. Le cœur reçoit ces noms par une
  clé, sans connaître la langue lui-même. (Choix du constructeur de la spec, 2026-11-07.)
- `asciitect_cli` reste en anglais : outil de développeur, hors de la règle (application, web,
  installeur). Il appelle `in_lang(Lang::En)` ou ne touche pas à la langue courante, qui vaut
  l'anglais par défaut.
- Les nombres gardent leur écriture actuelle dans ce lot (point décimal compris).
- Le journal des versions est déjà bilingue ; il n'est pas touché, sauf l'entrée de la version.

## Le texte français

- Ton : celui de l'interface anglaise, simple et direct, tutoiement exclu (« Enregistrer », pas
  « Enregistre »). Les messages d'erreur disent ce qui s'est passé et quoi faire, comme en
  anglais.
- Un **glossaire** court (`docs/traduction/glossaire.md`) fixe chaque terme récurrent une fois
  pour toutes (outils, calque, image clé, pelure d'oignon, case, glyphe, police, etc.) et dit les
  termes laissés en anglais. Toute la table le suit.
- Pas de tiret long (contrôle `check-dashes.ps1` déjà en place, il lit aussi la table
  française).
- Les accords suivent les nombres (« 1 caractère », « 3 caractères ») comme l'anglais le fait
  déjà.
- Mickaël relit à l'œil les écrans principaux en français : la liste figurera dans l'État du
  plan. Le glossaire n'est pas un point d'arrêt avant la traduction : il est livré avec le lot,
  et changer un terme ensuite reste un remplacement simple dans la table.

## Mise en page

Une seule mise en page pour toutes les langues. Quand un texte français ne tient pas et qu'aucun
mot plus court ne convient, la zone s'agrandit pour les deux langues : l'anglais y gagne un peu
d'air, rien de plus. Les tests « rien ne bouge » restent valables et tournent aussi en français.

## Contrôles automatiques (dans `verify.ps1`)

1. **Clé présente dans chaque langue** : chaque langue est une fonction `match` exhaustive par
   domaine ; une clé oubliée ne compile pas. Un test vérifie en plus qu'aucun texte français
   n'est vide ni identique à l'anglais, sauf une liste déclarée (noms propres, symboles comme
   « × », mots identiques dans les deux langues).
2. **Mêmes variables** : chaque clé à variables est rendue dans chaque langue avec des valeurs
   sentinelles ; chaque sentinelle doit apparaître dans chaque langue. Il faut pour cela pouvoir
   énumérer toutes les clés de chaque domaine avec des valeurs d'exemple.
3. **Longueur** : chaque texte qui vit dans une zone de largeur fixe (bouton, onglet, case de la
   barre, titre de colonne, libellé d'outil) est mesuré dans la police de l'interface ; le
   français ne doit pas dépasser la place que la zone lui donne. Les textes qui passent à la
   ligne (messages, info-bulles, erreurs) en sont exemptés. Un dépassement voulu (zone agrandie)
   se déclare dans le test avec sa raison.
4. **Écrans** : une partie des tests d'écran existants tourne aussi en français, à la plus
   petite taille de fenêtre (880 × 560) : barre du haut, colonne d'outils, panneaux de droite,
   timeline, panneau des polices, atelier de conversion, Settings. Aucun texte rogné, rien qui
   bouge.
5. Installeur : `test-installer.ps1` couvre le dialogue de langue et l'indication déposée.

## Hors du lot

- Toute autre langue que l'anglais et le français.
- Le site vitrine.
- L'écriture des nombres à la française.
- La police d'interface couvrant d'autres écritures, les chemins accentués, le canevas de droite
  à gauche (proposés avec la traduction, pas décidés ; le français n'en a pas besoin, sauf les
  chemins accentués qu'un test peut couvrir s'il ne coûte rien).
- Steam.

## Laissé au constructeur

- Où vit la langue courante : aujourd'hui un atomique global. Le rendre propre au fil d'exécution
  (ou le passer au contexte de l'interface) pour que les tests d'écran en français tournent en
  parallèle des tests en anglais.
- Comment lire la langue du système Windows et où l'installeur dépose son choix, sans dépendance
  nouvelle si possible (`windows-sys` est déjà dans l'arbre des dépendances).
- Comment classer les clés « zone fixe » et « texte qui passe à la ligne » pour le contrôle de
  longueur.
- L'icône de la roue dentée, dans le style des icônes existantes (`icons.rs`).
- Le découpage en morceaux et l'ordre des commits.

## Version

Une version nouvelle (0.1.13), entrée du journal en anglais et en français : Asciitect parle
français, et se règle dans le nouveau panneau Settings.
