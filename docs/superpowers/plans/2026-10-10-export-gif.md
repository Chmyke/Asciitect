# Export GIF exact — plan de réalisation

> Exécution dans la session courante avec `superpowers:executing-plans`, tests avant
> implémentation avec `superpowers:test-driven-development`.

**Objectif :** développer l'export GIF A1 avec optimisation sans perte, aperçu animé
du fichier décodé et poids exact avant enregistrement.

**Spec :** `docs/superpowers/specs/2026-10-02-asciitect-design.md`,
« Détail du lot 4 — export GIF », décision du 2026-10-10.

**Architecture :** `asciitect_io` encode, décode et compose les images ;
`asciitect_render` reste la référence des pixels ; le dialogue possède les réglages,
la préparation et la lecture. L'enregistrement reçoit les octets déjà préparés.

**Technologies :** Rust, egui/eframe existants. Proposition soumise à accord :
`gif = { version = "0.14.2", default-features = false, features = ["std"] }`
dans `asciitect_io`. Sa dépendance `weezl` est déjà présente dans le verrou du projet.
Ni installation ni changement de manifeste avant cet accord.

## Contraintes

- Pixels exacts, échelle entière existante, aucune quantification ni tramage.
- Aucune nouvelle dépendance sans accord explicite.
- Compilation `wasm32-unknown-unknown` ; accès aux fichiers web toujours au lot 5.
- Interface en anglais, documentation en français.
- Ne pas développer la timeline, les calques, les spritesheets ou le texte brut ici.
  Le modèle possède déjà les frames ; le GIF exporte leur séquence complète.
- Conserver le PNG existant et son export de la frame courante.
- Travailler dans l'arbre courant ; commits ciblés, pas de branche ni worktree ajouté.

## Risques à couvrir

1. Opaque devenu transparent et raccord de boucle : aucun pixel résiduel.
2. Plus de 256 couleurs dans le document mais peu utilisées : pas de refus abusif.
3. Réglage changé pendant un calcul : ancien résultat jamais exportable comme le nouveau.
4. Images volumineuses ou nombreuses : validation des dimensions, mémoire bornée,
   préparation annulable, pas d'accumulation de travailleurs obsolètes.
5. Enregistrement : conserver les octets prévisualisés, refuser d'écraser un projet,
   préserver la destination en cas d'échec d'écriture.

## 1. Codec et optimisation

Fichiers : créer `crates/asciitect_io/src/gif_export.rs` et ses sous-modules
`palette.rs`, `decode.rs`, `tests.rs` ; modifier `asciitect_io/src/lib.rs`,
`asciitect_io/Cargo.toml` et `Cargo.lock` après accord.

Interface prévue : `export_gif(&Document, GifOptions) -> Result<GifExport, GifError>` ;
`GifOptions { scale: u32, looping: bool }` ; `GifExport` conserve les octets encodés
et l'information d'adaptation des durées. `GifPlayback` décode les octets, compose
les rectangles et fournit l'image courante et sa durée sans retenir toutes les
images RGBA de l'animation.

- [ ] Écrire puis lancer les tests d'aller-retour avant le codec : dessin 2 × 1,
  deux couleurs, deux frames, échelle ×2 ; comparer les images décodées à
  `render_frame(&doc, frame, 2)`, et vérifier les durées et la boucle.
- [ ] Vérifier le refus explicite d'une frame qui dépasse les couleurs représentables,
  et la réussite avec une grande palette dont la majorité des entrées est inutilisée.
- [ ] Construire les indices à partir des RGB exacts. Utiliser une table globale lorsque
  l'ensemble tient, sinon des tables locales. Réserver l'indice transparent si nécessaire.
- [ ] Pour les séquences opaques, comparer image complète et rectangle de différences ;
  conserver une représentation exacte et avantageuse. Pour les images transparentes,
  gérer explicitement l'effacement avant la suivante ; ne pas confondre un pixel
  transparent avec une instruction d'effacement.
- [ ] Ajouter les tests rouge puis vert d'effacement, de palettes locales, de boucle,
  d'images identiques et de durées longues nécessitant plusieurs blocs GIF.
- [ ] Adapter les durées au pas GIF avec détection explicite des changements ; vérifier
  les durées nulles, non multiples de 10 et supérieures au délai d'un bloc GIF.
- [ ] Tester dimensions invalides et limites de mémoire avant toute allocation excessive.
- [ ] Lancer `cargo test -p asciitect_io`, puis committer les fichiers de cette étape.

## 2. Préparation et aperçu dans le dialogue

Fichiers : créer `crates/asciitect_app/src/dialogs/gif_export.rs` et
`gif_preview.rs` ; adapter `dialogs.rs` en conservant le chemin PNG.

Interface : le dialogue retourne `Answer::ExportGif { bytes: Vec<u8> }` uniquement
lorsqu'un résultat correspondant aux réglages actuels est prêt. La préparation détient
un instantané immuable du document et une identité de requête ; la lecture appartient
au dialogue et s'arrête à sa fermeture.

- [ ] Tester avant implémentation l'invalidation immédiate du résultat quand l'échelle
  ou la boucle change et le rejet d'un résultat ancien arrivé tardivement.
- [ ] Ajouter le choix PNG/GIF, l'échelle existante, les dimensions et la boucle.
  Le PNG conserve son comportement initial ; les options GIF n'apparaissent qu'en GIF.
- [ ] Préparer en arrière-plan sur bureau, avec annulation ou sérialisation empêchant
  plusieurs encodages coûteux concurrents ; reporter les erreurs sans résultat périmé.
- [ ] Lire le GIF préparé avec son décodage réel, ses délais, son effacement et sa boucle.
  Prévoir un aperçu ajusté et un affichage 1:1 défilable, sans lissage.
- [ ] Afficher le poids calculé par `bytes.len()` et l'adaptation éventuelle des durées.
  N'activer Export qu'une fois le résultat actuel prêt.
- [ ] Tester la lecture unique, la boucle, l'invalidation, les erreurs, le zoom et
  l'accessibilité des commandes dans la fenêtre minimale par `egui_kittest`.
- [ ] Lancer `cargo test -p asciitect_app`, puis committer cette étape.

## 3. Enregistrement et vérification intégrée

Fichiers : modifier `crates/asciitect_app/src/files.rs`, `app.rs`,
`crates/asciitect_io/src/save.rs` et `lib.rs` ; ajouter
`crates/asciitect_app/tests/gif_export.rs`.

- [ ] Tester l'enregistrement des octets préparés et la protection de tout chemin
  `.asciitect`, même sans projet courant enregistré.
- [ ] Ajouter `Picker::save_gif` et le dialogue natif filtré sur `.gif`.
- [ ] Étendre l'écriture atomique existante aux octets sans changer le contrat texte.
  Tester l'aller-retour binaire et la conservation de la destination en cas d'échec.
- [ ] Relier `Answer::ExportGif` à l'enregistrement sans nouvel encodage.
- [ ] Tester le parcours complet ouvrir export → GIF → attendre préparation → enregistrer,
  avec un document animé, et comparer le fichier au résultat préparé.
- [ ] Lancer `verify.ps1` : format, Clippy, tests workspace et compilation wasm32.
- [ ] Effectuer une revue du diff et des cinq risques ; corriger les défauts importants
  avec leurs tests de régression, puis revérifier ce qui a changé.
- [ ] Mettre à jour l'état de ce plan, committer et fournir le résultat vérifié.

## État

2026-10-10 : spec A1 validée, développement demandé explicitement. Exploration terminée.
Accord demandé pour `gif` 0.14.2 ; dépendance non ajoutée, implémentation non commencée.
