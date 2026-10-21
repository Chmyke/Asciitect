# Publier une version d'Asciitect

La publication passe par une seule commande, qui remplit le dossier `asciitect/` du dépôt du
site (`MickaelMancini`) ; la mise en ligne se fait ensuite depuis ce dépôt, à la main.

1. Choisir le numéro : `version` de `[workspace.package]` dans `Cargo.toml` (puis
   `cargo update -w` pour que `Cargo.lock` suive).
2. Écrire l'entrée de ce numéro en tête de `changelog.json` (règle dans `CLAUDE.md`, partie
   « Journal des versions »), puis `node scripts/changelog.mjs write` refait `CHANGELOG.md`.
   `node scripts/changelog.mjs notes <version>` affiche les notes en anglais de ce numéro.
3. Commiter, puis `verify.ps1 -Installer`.
4. `packaging/site/build-site.ps1 -Site <dépôt du site>`.

## Les verrous

- **Pas de version sans son entrée.** `build-site.ps1` lance `node scripts/changelog.mjs check`
  et refuse si le JSON est invalide, s'il manque une langue, si les numéros ne sont pas uniques
  et rangés du plus récent au plus ancien, si la version de `Cargo.toml` n'est pas l'entrée la
  plus récente, ou si `CHANGELOG.md` n'est pas à jour. `verify.ps1` fait le même contrôle.
- **Nouveau contenu, nouveau numéro.** Au premier passage réussi d'un numéro, `build-site.ps1`
  pose l'étiquette git locale `v<version>` sur le commit. Il refuse ensuite de refaire ce numéro
  si les sources du programme (`crates`, `Cargo.toml`, `Cargo.lock`, `LICENSE`,
  `packaging/asciitect.iss`, `packaging/web`, `packaging/THIRD-PARTY-NOTICES.txt`) ont changé
  depuis. Refaire le même programme (pour les films ou la page, par exemple) reste permis.
  Un numéro construit mais jamais mis en ligne se libère par `git tag -d v<version>`.

## Historique des numéros

L'installateur a été remplacé deux fois sous le même numéro 0.1.0. Le journal renumérote donc
après coup : 0.1.0, puis 0.1.1 et 0.1.2 (le 2026-10-21, sources passées en 0.1.2). L'étiquette
`v0.1.0` existante marque le commit `691644f`. Le fichier en ligne garde le nom 0.1.0 jusqu'à la
prochaine publication.
