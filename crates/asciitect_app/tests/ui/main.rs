//! The tests of the window, in one program: one link and one binary instead of one per file.
//! Each file is a module; a test is named after it, e.g.
//! `font_library::a_kept_font_is_listed_and_opens_from_the_list`.

mod common;

mod acceptance;
mod animation;
mod atelier;
mod canvas;
mod colors;
mod commands;
mod failure;
mod files;
mod film;
mod font_library;
mod gif_export;
mod glyphs;
mod layout;
mod masks;
mod mirror;
mod onion;
mod paste_text;
mod playback;
mod preferences;
mod recovery;
mod reference;
mod resize;
mod right_click;
mod savepoints;
mod selection;
mod shapes;
mod square_cells;
mod startup;
mod steady;
mod text;
mod text_export;
mod theme;
mod turn;
mod typographer;
mod web_backup;
mod web_export;
mod web_fonts;
mod web_open;
mod web_save;
mod web_session;
mod web_shortcuts;
mod workshop;
