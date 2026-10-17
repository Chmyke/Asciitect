# Unscii (sources)

- Auteur : viznut (Ville-Matias Heikkilä), version 2.1.
- Source : http://viznut.fi/unscii/ (page lue le 2026-10-17) ; fichiers `unscii-8.hex` et
  `unscii-16.hex` téléchargés sur cette page, sans modification.
- Licence : domaine public. Phrase de la page officielle : « "unscii-16-full" falls under GPL
  because of how Unifont is licensed; the other variants are in the Public Domain. »
- **Pas** `unscii-16-full.hex` : cette variante est sous GPL et n'est pas dans le dépôt.
- Format : une ligne `CODE:HEX` par glyphe, 8 pixels de large, un octet par ligne de pixels
  (bit de poids fort à gauche). Lu par `examples/gen_library/hex.rs`.
- Les fichiers `.asciifont` du dossier `../../library/` en sont tirés par
  `cargo run -p asciitect_io --example gen_library`, avec le sous-ensemble `SUBSET` (sans la zone
  d'usage privé).
