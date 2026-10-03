# Lot 1c — ergonomie : suites

Suite du 2026-10-03 : les arbitrages Atelier et les corrections de performance sont suivis
dans [Atelier — socle et optimisations](2026-10-03-atelier-socle.md). Les notes ci-dessous
décrivent l'état de fin du lot 1c ; la nouvelle spec remplace notamment le sélecteur d'ancrage
par les bords manipulables et traite les reports fill, cache des glyphes et copies de resize.

État au 2026-10-03 : les neuf tâches du plan `2026-10-03-lot1c-ergonomie.md` sont livrées sur
la branche `lot1c-ergonomie`, relues une à une, puis relues d'ensemble ; la vague de correction
qui a suivi a été relue à son tour. `verify.ps1` → `PASS` observé sur `f3e482d`. L'application a
été lancée et regardée : disposition, palette, case-pinceau, sélecteur, pastille de taille et
poignées s'affichent comme prévu.

## À regarder par Mickaël (seul contrôle non automatisé)

- L'élégance d'ensemble de la nouvelle disposition.
- L'icône dans la barre des tâches et sur le fichier `.exe`.

## Arbitrages pris pendant l'exécution

| Arbitrage | Raison | Coût si c'est faux |
|---|---|---|
| Sélecteur de couleur maison (carré saturation/valeur + bande de teinte) au lieu de celui d'egui | Celui d'egui impose une rangée « U8 / R G B » illisible à cette largeur et modifie un réglage global d'egui ; la spec ne demande que teinte, saturation, valeur et hex | Un widget de plus à maintenir (`picker.rs`, ~200 lignes, testé) |
| Toute la colonne couleurs défile si la fenêtre est trop basse | À la hauteur minimale, le champ hex sortait de la fenêtre | Aucun visible |
| « + » et le clic droit sur un bloc valident d'abord une modification de bloc en cours | Sinon on ajoutait ou assignait la couleur en cours d'aperçu | Aucun visible |
| Échap qui ferme le volet, annule une modification de bloc ou un geste de poignée ne désélectionne plus | La sélection était perdue en silence | Il faut un second Échap pour désélectionner |
| Les poignées sont inertes et masquées tant que le volet de taille est ouvert ; le clic qui ferme le volet ne dessine pas | Deux façons de redimensionner en même temps se marchaient dessus ; un clic de fermeture peignait une case | Aucun visible |
| Le zoom « ajusté » garde 14 pt de marge autour du dessin | Sans marge, les poignées disparaissaient à certains zooms | Le dessin ajusté est parfois un cran de zoom plus petit |
| Une couleur libre n'entre dans la palette que si le trait l'utilise vraiment (pas sur un calque verrouillé, pas la couleur de glyphe sans glyphe) | La palette ne sait pas supprimer une entrée | Aucun visible |
| Le test « les 8 poignées existent au zoom ajusté » ne porte que sur les cas où le dessin tient à l'échelle 1 | Le zoom ne descend pas sous 1 : un dessin plus large que la zone déborde forcément | Voir le premier report ci-dessous |

## Reports

Rien de bloquant. Par ordre d'intérêt :

- **Un grand dessin n'a pas de poignées visibles** : le zoom est entier et ne descend pas sous
  1, donc 80 × 25 (640 px) déborde d'une fenêtre à la taille minimale, et ne s'affiche qu'à
  l'échelle 1 dans la fenêtre par défaut. Le volet de taille reste disponible. Un zoom inférieur
  à 1, ou fractionnaire, réglerait les deux ; c'est un choix visible, à trancher avec Mickaël.
- **Coût mémoire de l'annulation d'un redimensionnement** : l'étape garde l'ancien et le nouveau
  dessin en entier, et l'historique n'a pas de plafond. Négligeable avec un calque et une image ;
  à revoir avec les calques et les images du lot 3 (opération par différence, ou plafond).
- **Un remplissage qui ne change rien** fait quand même entrer une couleur libre dans la palette
  (`session.rs`, `fill`).
- `GlyphSheet::sync` compare toute la police deux fois par image (case-pinceau et planche) :
  sans effet avec 95 glyphes, à remplacer par un numéro de révision quand le lot 2 apportera de
  grandes polices.
- `editor.rs` et `resize.rs` s'importent l'un l'autre (l'état de l'aperçu et du geste est dans
  `Editor`) : à ranger dans `layout::Panels` si `resize.rs` grossit encore.
- `Session::brush` reste un champ public modifiable alors qu'une couleur libre peut le masquer :
  l'interface ne passe que par `set_brush_color`. À rendre privé si un autre écrivain apparaît.
- Le volet de taille garde ses valeurs si le document change pendant qu'il est ouvert (annuler,
  nouveau document) ; l'ancre choisie n'a pas d'état « sélectionné » pour un lecteur d'écran.
- Le filet de sécurité d'un geste de poignée perdu (bouton relâché hors fenêtre) n'a pas de test.
- L'égalité octet pour octet de l'icône dépend de l'encodeur PNG ; `Cargo.lock` le fige et le
  message d'échec donne la commande de régénération.

## Environnement

- `./verify.ps1` appelé directement depuis l'outil PowerShell sort en erreur même quand tout
  passe (la sortie d'erreur de cargo devient une erreur bloquante sous PowerShell 5.1). Le
  lancer par `cmd /c "powershell -NoProfile -ExecutionPolicy Bypass -File verify.ps1 > %TEMP%\verify.txt 2>&1"`
  et lire la dernière ligne du fichier.
- Un `cargo` isolé a besoin de la chaîne d'outils : `. .\scripts\toolchain.ps1; cargo test …`.
- Si l'application est ouverte, l'exécutable est verrouillé : compiler ailleurs avec
  `CARGO_TARGET_DIR`.
