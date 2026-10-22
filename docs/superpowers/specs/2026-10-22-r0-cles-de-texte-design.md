# R0 : les textes de l'interface passent par des clés

Date : 2026-10-22. Premier lot de la feuille de route
`docs/superpowers/plans/2026-10-22-feuille-de-route-reprises.md`.

## Intention

La traduction est décidée (`CLAUDE.md`, point 6) mais pas pour tout de suite. Les lots R1 à R11
vont ajouter beaucoup de textes. S'ils les écrivent en dur, il faudra les reprendre un par un le
jour du français. R0 pose donc **maintenant** le système : chaque texte visible a une clé et une
phrase anglaise rangée dans une table ; le jour venu, ajouter le français revient à écrire une
seconde table, sans toucher aux écrans.

## Décisions de Mickaël (2026-10-22)

- **Table maison** (A1) : liste des clés dans le code, une table Rust par langue ; un texte oublié
  empêche de compiler ; aucune dépendance.
- **Clés seules** pour l'instant (A1) : anglais seulement, aucune phrase française dans ce lot.
- **Journal des versions en anglais seulement** (A2) : `changelog.json` et son affichage restent
  hors du système de clés.

## Ce que le lot livre

1. Une petite crate sans dépendance, `asciitect_text` :
   - `enum Text` : une variante par texte. Un texte à variables porte ses valeurs dans la variante
     (`Text::LayerVisible { number: usize }`). Les variables sont donc les mêmes dans toutes les
     langues, vérifié par le compilateur.
   - `enum Lang { En }` et une table par langue : une fonction avec un `match` exhaustif
     (`fn en(text: &Text) -> Cow<'static, str>`). Une clé sans phrase ne compile pas.
   - La langue courante, globale, lue par `text.show()` (ou équivalent) ; elle vaut `En` et ne se
     règle nulle part dans ce lot.
2. **Tous les textes visibles de l'application** passent par `Text` : `asciitect_app` (bureau et
   version web), y compris les messages d'erreur de `asciitect_core`, `asciitect_io` et
   `asciitect_convert` que l'application affiche. Ces crates gardent leur `Display` en anglais pour
   la ligne de commande, mais le tirent de la même table, pour qu'une phrase n'existe qu'une fois.
3. **Contrôle automatique rattaché à `verify.ps1`** : un test qui parcourt les sources de
   l'application (hors tests) et refuse toute chaîne qui ressemble à un texte affiché (au moins
   un mot de deux lettres). Une chaîne voulue (identifiant, nom de fichier, format, clé de
   préférence) porte `text-ok` en commentaire, comme `dash-ok` pour les tirets.
4. Le contrôle des tirets longs (`check-dashes.ps1`) couvre la nouvelle table.

## Ce qui ne bouge pas

- **Ce que l'utilisateur voit est identique au caractère près.** Aucun texte ne change dans ce
  lot. Les tests d'interface qui cherchent un bouton par son libellé anglais restent valides tels
  quels.
- Pas de choix de langue, ni dans les réglages, ni dans l'installateur, ni dans la page web.
- Hors lot : l'installateur (`asciitect.iss`), le site vitrine, la ligne de commande, le journal
  des versions, la mini-table anglais-français déjà présente dans `packaging/web/index.html`.

## Ce qui viendra avec le français (pas dans ce lot)

Table `fr`, choix de la langue (installateur, premier lancement selon la langue du système,
réglages, page web), contrôle des longueurs (l'anglais sert d'étalon), relecture. Règles du
point 6 de `CLAUDE.md`.

## Mes choix (à revoir si besoin)

- Le contrôle du point 3 parcourt `asciitect_app` seulement : les messages des autres crates
  passent déjà par la table, et les parcourir demanderait beaucoup d'exemptions sans rien gagner.
- `asciitect_core`, `asciitect_io` et `asciitect_convert` dépendent de `asciitect_text`. C'est
  acceptable : la crate n'a aucune dépendance et ne contient que des textes.

## Laissé au constructeur

- Nom exact des variantes et découpage de la table en plusieurs fichiers par domaine.
- Forme de l'appel côté egui (fonction, trait sur `Text`, macro légère).
- Liste exacte des chaînes exemptées par `text-ok`, du moment que le contrôle passe.
- Les textes d'accessibilité (noms accesskit lus par un lecteur d'écran) sont des textes visibles :
  ils passent aussi par `Text`.
