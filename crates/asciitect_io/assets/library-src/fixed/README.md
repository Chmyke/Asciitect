# Fixed 5×8 (sources)

- Police « misc-fixed » de X11, extension Unicode coordonnée par Markus Kuhn (université de
  Cambridge). Les créateurs d'origine ne sont pas documentés.
- Source : https://www.cl.cam.ac.uk/~mgk25/ucs-fonts.html (page lue le 2026-10-17) ; archive
  https://www.cl.cam.ac.uk/~mgk25/download/ucs-fonts.tar.gz, dont seul `5x8.bdf` est gardé,
  sans modification (`$Id: 5x8.bdf,v 1.32 2006-01-05`).
- Licence : domaine public. Le fichier porte la propriété `COPYRIGHT "Public domain font.  Share
  and enjoy."` ; le générateur (`examples/gen_library`) refuse de convertir si cette mention
  disparaît. La page officielle explique que les contributeurs de l'extension ont accepté de ne
  pas changer ces mentions.
- Format : BDF. Lu par `examples/gen_library/bdf.rs`.
