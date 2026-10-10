# Desktop text-mode art editors (ASCII / ANSI / PETSCII): competitive audit as of 10 October 2026

Scope: native desktop tools only. Research date: 2026-10-10. All "latest version" claims are dated and sourced; anything I could not verify is in the Gaps lists. Note on method: many pages were read through a fetch tool that summarises pages, and several sites were unreachable (jave.de, andyh.org/moebius, itch.io pages returned 403/connection refused). Where a fact comes only from a search-engine snippet it is marked "(snippet)". Tool profiles are in Q1; feature-specific questions follow.

---

## Q1. Tool-by-tool profiles: signature features, drawing model, platform, licence, community

### Takeaway
Three tools are genuinely alive and complementary in Oct 2026: Icy Draw (layers + 24-bit + font editors + Lua animations, Rust, very active), Durdraw (terminal-native frame animation, very active, but 16/256 colours), and Petmate9 (PETSCII, active). REXPaint is the roguelike-dev standard but frozen at 1.70 (Jan 2024, Windows-only, no animation); original Moebius and Playscii are stagnant; PabloDraw is slow-moving (last release Mar 2025). No tool combines a real timeline, live glyph editing on the canvas and free 24-bit colour: that is Asciitect's open space.

### Cited Findings

#### REXPaint (Kyzrati / Grid Sage Games)
- Cell model: each cell stores glyph index + RGB foreground + RGB background; "Images do not store font information, instead remembering only what glyph/character index belongs at each position", so the font can be switched without data loss. Palettes are only organisational: images store RGB, not palette indices. Up to 9 layers. — [REXPaint manual 1.70](https://www.gridsagegames.com/rexpaint/manual.txt)
- Free of charge, Windows only (runs under Wine on Linux/macOS), "Join thousands of other REXPaint users" is a vendor claim. — [REXPaint product page](https://www.gridsagegames.com/rexpaint/)
- Latest version found: 1.70, released January 10, 2024; 765 KB; needs VS2010 runtime DLLs; "Mac users must have 10.14 Mojave or earlier". 1.70 added font autoscaling, ANSI art import, GIMP palette (.gpl) support, command-line create/export. 1.60 added custom Unicode code points per font and glyph mirroring customisation; 1.50 added 256+ glyph fonts, multi-layer copy/paste, batch PNG export and a Cataclysm: DDA export. — [REXPaint downloads page](https://www.gridsagegames.com/rexpaint/downloads.html); 1.70 date also in [itch.io devlog (snippet)](https://kyzrati.itch.io/rexpaint/devlog/663211/rexpaint-170-released). No 1.71/2.0 found in search. — [search results](https://kyzrati.itch.io/rexpaint/devlog)
- Origin: built 2013 as an in-house tool for Cogmind; Josh Ge found existing editors (e.g. ASCIIPaint) lacking basics such as undo/redo. Used for Cogmind UI mockups ("mistaken for screenshots"), maps and spritesheets. Kyzrati himself states: no animation support; procedural animation is applied post-export. — [Game Developer: Roguelike development with REXPaint](https://www.gamedeveloper.com/design/roguelike-development-with-rexpaint)
- Native `.xp` format: gzip/zlib, version + layer count + per-layer width/height + cells (32-bit glyph code + 3 byte fg + 3 byte bg), column-major; openly documented, third-party loaders exist in C#, Node.js, Clojure. "Extreme image compression" claim is Kyzrati's. — [manual](https://www.gridsagegames.com/rexpaint/manual.txt); [Game Developer](https://www.gamedeveloper.com/design/roguelike-development-with-rexpaint)
- Community voice (HN 2018, 208 points / 26 comments): "great tool", works "flawlessly under Wine", developer engaged on Reddit/Twitter, popularised by Cogmind; a commenter noted real-time shared sessions as PabloDraw's standout, which REXPaint lacks; another wanted a web/HTML5 version. — [HN item 18648718](https://hn.algolia.com/api/v1/items/18648718); thread listing in [HN search](https://hn.algolia.com/api/v1/search?query=REXPaint&tags=story&hitsPerPage=10) (a repost on 2026-08-02 got 2 points, so no 2026 buzz).
- Other manual facts: undo history is per image but lost on exit; no mention of symmetry/mirror-draw tools or scripting; known limitations include no Capslock in text entry and ≤1 RGB shift on PNG export. — [manual](https://www.gridsagegames.com/rexpaint/manual.txt)

#### Moebius (Andy Herbert / Blocktronics), original
- "Modern ANSI & ASCII Art Editor": half-block brush ("Photoshop-like"), function/cursor key drawing, text editing carried from PabloDraw, multi-user collaboration via a server instance (password, custom ports, web viewing, hourly backups, Discord webhook), live browser preview with SAUCE. Formats: .ans + SAUCE. Win/macOS/Linux, Apache-2.0, 981 stars / 55 forks. — [GitHub README](https://github.com/blocktronics/moebius)
- Latest release 1.0.29, April 11, 2021 (earlier: 1.0.28 Nov 2020, 1.0.27 May 2020). Repo last pushed May 2, 2024; 44 open issues; not archived. — [releases API](https://api.github.com/repos/blocktronics/moebius/releases?per_page=5); [repo API](https://api.github.com/repos/blocktronics/moebius)
- Open requests that show its limits: "Implement layers" (May 2020, 6 comments), "8-bit and/or 24-bit color" (Jun 2020, 4 comments), UTF-8 import (can export but not re-load), non-F-key keyboard layouts, UTF-8 export colour bug, reference-image resize. — [open issues](https://api.github.com/repos/blocktronics/moebius/issues?state=open&per_page=30&sort=comments)
- Reviewer: the main differentiator over PabloDraw is the half-block brush, "closer to Photoshop than a text editor". — [Nodepond newsletter](https://nodepond.beehiiv.com/p/moebius-ascii-ansi-editor). The official version lacking non-standard font support (hence the forks) comes from a web-search summary (snippet). — [AlternativeTo listing](https://alternativeto.net/software/moebius-ansi-and-ascii-editor/)

#### MoebiusXBIN (hlotvonen) and Moebius XBIN GJ Edition (grymmjack)
- Fork launched 2020/2021 to support custom fonts in XBIN. Font browser (~2,400 fonts per author's blog), PNG font import/export, ~200 Lospec palettes with palette browser, hundreds of encodings, RTL/vertical text, Arabic shaper, reference image tool, PETSCII guide, tutorial. — [Glyph Drawing Club blog](https://blog.glyphdrawing.club/moebius-ansi-and-ascii-art-editor-with-custom-font-support); [hlotvonen/moebius](https://github.com/hlotvonen/moebius)
- Latest: 2.2.0 "Summer 2025", July 29, 2025 (merged grymmjack's fork, +661 fonts, canvas resize with Alt+arrows, cheat sheet). Previous release 2.0.0, Dec 6, 2021. Repo last pushed Aug 3, 2025; 90 stars, 3 forks, 4 open issues, Apache-2.0. — [releases API](https://api.github.com/repos/hlotvonen/moebius/releases?per_page=5); [repo API](https://api.github.com/repos/hlotvonen/moebius)
- GJ Edition adds reference-image opacity (Shift+wheel), grid opacity (Alt+wheel), 1x1 grid, char code in status bar, custom brush blocks via the character picker; 19 stars. — [grymmjack/moebius](https://github.com/grymmjack/moebius)
- The author's own workflow for editing fonts is external: export a font as PNG, edit in a pixel editor (or VileR's Fontraption), re-import. — [blog](https://blog.glyphdrawing.club/moebius-ansi-and-ascii-art-editor-with-custom-font-support)

#### PabloDraw (Curtis Wensley / Picoe)
- ANSI/ASCII + RIPscrip editor/viewer with multi-user drawing and chat, built on Eto.Forms. Formats listed: ANSI, ANSI/24, ASCII, ADF, Avatar, BIN, CG, IDF, Tundra, CtrlA, XBIN, "Animated ANSI"; archive browsing (ZIP/RAR/7z); baud-rate emulation; DOS fonts with legacy aspect emulation; SAUCE 0.5 editor; colour and character-set editors; access to sixteencolors.com. — [Picoe product page](https://picoe.ca/products/pablodraw)
- Win (.NET 4.8 per product page; .NET 9 per 2025 release notes), macOS 10.14+, Linux (GTK+3). Free; MIT per GitHub (an AlternativeTo listing still says "Proprietary", which looks outdated). — [Picoe](https://picoe.ca/products/pablodraw); [GitHub](https://github.com/cwensley/pablodraw); [AlternativeTo](https://alternativeto.net/software/moebius-ansi-and-ascii-editor/)
- Latest release 3.3.14-beta, March 29, 2025 ("re-release to fix version number", .NET 9, arm64 builds); prior 3.1.14-beta Feb 18, 2025; 3.3.13-beta Apr 2023. Repo pushed Mar 29, 2025; 433 stars, 46 open issues. The 3.3 line has been "beta/alpha" for years. — [releases API](https://api.github.com/repos/cwensley/pablodraw/releases?per_page=5); [repo API](https://api.github.com/repos/cwensley/pablodraw)
- Recommended editor for Synchronet BBS display files; supports Ctrl-A codes (SyncDraw is the other one that does). — [Synchronet wiki](https://wiki.synchro.net/resource:ansi_editors)
- It supports XBIN viewing but cannot load/modify custom fonts (blog claim). — [Glyph Drawing Club blog](https://blog.glyphdrawing.club/moebius-ansi-and-ascii-art-editor-with-custom-font-support)

#### Icy Draw (Mike Krüger, `icy_tools` monorepo)
- "Spiritual successor to MysticDraw", contemporary graphics-editor workflow for ANSI: full layers with transparency; tools for lines, rectangles, ellipses, fills, brushes, selections; "Full RGB colour" beyond 16 colours plus Sixel; two font editors (bitmap + TheDraw TDF); Lua animation editor; formats ANSI, ASCII, PCBoard, XBin, iCE Draw, Artworx, native `.icy`. Requires OpenGL 3.3+. Win/macOS/Linux. — [Icy Draw README](https://raw.githubusercontent.com/mkrueger/icy_tools/master/crates/icy_draw/README.md)
- Rust, Apache-2.0 and MIT dual licence; monorepo with Icy Term (BBS terminal), Icy View, Icy Play. 188 stars / 16 forks (small, but the monorepo was created April 10, 2024; the older archived `icy_draw` repo had 54 stars), 1,183 commits, last push 2026-10-09. — [icy_tools](https://github.com/mkrueger/icy_tools); [repo API](https://api.github.com/repos/mkrueger/icy_tools); [archived icy_draw](https://github.com/mkrueger/icy_draw)
- Latest IcyDraw 0.5.1, August 9, 2026 (MRU paint-char history, live brush preview + tool hints in status bar, middle-mouse pan, drag-and-drop, session state persistence, native menus, many fixes incl. "palette switching no longer loses layers"). 0.5.0 (Dec 23/24, 2025, sources differ by a day) was a full UI/UX rewrite on a new engine, Moebius-compatible collaboration (connect to or host), redesigned bitfont editor with "fontraption ideas", AV1 export, an MCP server for AI-assisted animation writing. — [0.5.1 notes](https://api.github.com/repos/mkrueger/icy_tools/releases/tags/IcyDraw0.5.1); [0.5.0 notes](https://api.github.com/repos/mkrueger/icy_tools/releases/tags/IcyDraw0.5.0); [releases list](https://api.github.com/repos/mkrueger/icy_tools/releases?per_page=6)
- Native `.icy` format = PNG container with authoritative `icYD` chunks: layers (title, role text/image, visibility/lock, XY offset, tint), Unicode chars with per-cell fg/bg (24-bit RGB or palette), "font page" per cell, PSF2 fonts in named slots, SAUCE, tags, optional Zstd, palette indices up to 255 in v2; animation is not in the spec. — [icy_spec.md](https://raw.githubusercontent.com/mkrueger/icy_tools/master/doc/icy_spec.md)
- Open issues (Oct 2026): no full Unicode in Pencil/Brush tools (only Text input) (#144, Dec 2025); editor loses keyboard focus when clicking toolbar swatches/char arrows (#189, Sep 30, 2026); polygon line/fill request (#58); Windows menu-font/input lag during animations (#126). — [issues](https://api.github.com/repos/mkrueger/icy_tools/issues?state=open&per_page=30)

#### Playscii (JP LeBreton)
- Art + animation + game creation tool; Art Mode tools: Paint, Erase, Rotate, Grab, Text, Select, Paste; selective masks for character / fg / bg / transform; layers positioned in 3D with Z-depth (parallax); frame animation with per-frame hold times and onion skin; custom charsets (bitmap image + `.char` file); palettes from images; Python "Artscripts"; CRT filter; Game Mode. — [Playscii art mode docs](https://jplebreton.com/playscii/howto_art.html); [main page](https://jplebreton.com/playscii/)
- MIT licence, Windows/macOS/Linux; needs OpenGL 2.1 + GLSL 1.30. Author says development has been "very quiet these past few years". — [main page](https://jplebreton.com/playscii/); [how-to](https://jplebreton.com/playscii/howto_main.html)
- Latest release I could find: 9.17.1, January 22, 2021 (Python 3.9.1, updated dependencies), plus 9.17.1b, May 11, 2021 (Windows 7 compatibility). — [itch devlog (snippet)](https://jp.itch.io/playscii/devlog/214916/playscii-9171). The main page fetch shows "0.8.0", which conflicts; treat the version string as unverified.
- Press/user view: "being able to convert existing images is probably my favourite feature"; supports Atari, Commodore and Intellivision charsets; commenters liked the PETSCII support. — [GamingOnLinux, Jan 2020](https://www.gamingonlinux.com/2020/01/if-you-want-to-make-some-ascii-art-animations-and-games-check-out-playscii)

#### Durdraw (Sam Foster / cmang)
- Terminal-native (Python ≥3.10) editor for Linux/macOS/Unix (Windows via WSL/Docker). Frame-based animation, 16 and 256 colour modes (no truecolor), mouse painting, custom brushes, CP437 + Unicode mixing, native `.dur` (gzip JSON), imports ANSI/ASCII/DIZ, exports ANSI, HTML, mIRC, and PNG/animated GIF via the external `ansilove` (16-colour/CP437 only). BSD-3-Clause. — [Durdraw GitHub](https://github.com/cmang/durdraw); [README](https://github.com/cmang/durdraw/blob/master/README.md)
- Latest 0.30.1, September 11, 2026; 0.30.0 (Sep 8, 2026): copy/paste animations, demoscene effects, 9 live-switchable themes, JSON interoperability, new charsets, MS-DOS export formats; 0.29.0 (Mar 2025) added Durview with browsing of 16colo.rs packs. Repo pushed Oct 9, 2026; 1,836 stars, 56 forks, 7 open issues. — [releases API](https://api.github.com/repos/cmang/durdraw/releases?per_page=5); [repo API](https://api.github.com/repos/cmang/durdraw); [durdraw.org](https://durdraw.org/)
- HN Show (Mar 9, 2026): 67 points / 27 comments; earlier HN post (Jan 2024): 154 points / 29 comments. Top-level comments were mostly non-technical; one requested an eraser which the author added. — [HN search](https://hn.algolia.com/api/v1/search?query=ANSI%20art%20editor&tags=story&hitsPerPage=15); [HN item 47313721](https://hn.algolia.com/api/v1/items/47313721)

#### Petmate (Janne Hellsten / nurpax) and Petmate9 (Wolfgang-Aaron Bochar)
- Original Petmate: Electron/React/Redux/TypeScript C64 PETSCII editor, MIT, 205 stars, 64 open issues, last push June 11, 2021, no GitHub releases listed. — [GitHub](https://github.com/nurpax/petmate); [repo API](https://api.github.com/repos/nurpax/petmate); [releases page](https://github.com/nurpax/petmate/releases)
- Features: draw/colorize/brush/stamp, undo/redo, multiple screens, arbitrary canvas sizes, custom `.64c` charsets; imports PNG (pixel-perfect vs ROM charsets), `.c` PETSCII files, directory art from `.d64`; exports PNG, GIF, assembly (KickAssembler, 64tass, ACME, CA65, c64jasm), BASIC, `.prg`, SEQ, JSON. — [Petmate docs](https://nurpax.github.io/petmate/)
- Petmate9 continues it: v0.9.20 (project page dates it 05/28/26; news article June 3, 2026), repo pushed Sep 13, 2026 but only 14 stars / 5 open issues; side-by-side install with the original. Targets C64, C128 (incl. VDC 80 col), VIC-20, PET 40/80, C16/Plus4; guide layer converting an image to PETSCII with three engines (Petsciiator, IMG2PETSCII, Pet9scii); boxes/lines/circles; find-and-replace; DirArt separators; texture generator; luminance sorting; frames as reorderable thumbnails; exports single-frame and animation PRGs, SEQ, D64, PNG; Ultimate 64 hardware integration. — [Petmate9 page](https://wbochar.com/petmate9/); [Oasis BBS news](https://theoasisbbs.com/petmate9-petscii-editor-0-9-20-released-for-windows-macos-and-linux/); [repo API](https://api.github.com/repos/wbochar/petmate9)

#### Ascii Draw (Nokse22, GNOME)
- GTK4/libadwaita/Python app for diagrams and simple art: rectangles with multiple line styles, filled rectangles, lines (Cartesian, freehand, stepped, arrows), FIGlet text, table creator, tree view, character picker, selection/rotation, flood fill; export text/clipboard; Flathub; GPLv3; 547 stars, 14 open issues. v1.3.0 Nov 28, 2025 (v1.2.0 Nov 26, 2025; v1.0.0 Sep 2024 added selection rotation and vertical text). — [GitHub](https://github.com/Nokse22/ascii-draw); [releases API](https://api.github.com/repos/Nokse22/ascii-draw/releases?per_page=4)

#### Legacy and minor tools
- TheDraw (MS-DOS): first release Jan 5, 1986, final 4.63 in Oct 1993 (abandonware); formats ANS/ASC/PCB/BBS/AVT, exports to Assembly/C/Pascal, preset animation transitions, auto line-drawing "Draw Mode", max 100 rows; ACiDDraw succeeded it (>1000 lines). — [Wikipedia: TheDraw](https://en.wikipedia.org/wiki/TheDraw)
- Synchronet's editor table lists ACiDDraw and TheDraw (DOS), SyncDraw (cross-platform, Ctrl-A, BIN, open source), TundraDraw, MysticDraw, NewDraw, R.A.G.E, VTXEdit, DuhDraw. — [Synchronet wiki](https://wiki.synchro.net/resource:ansi_editors)
- JavE (Java ASCII Versatile Editor, Markus Gebhard): freehand, shapes, brushes, GIF/HTML export, FIGlet fonts, graphic-to-ASCII conversion; Linux Pro Magazine review 2009; latest version I could see is a 6.0 release candidate "as of 2018"; removed from pkgsrc. — [Linux Pro Magazine](https://www.linuxpromagazine.com/index.php/Issues/2009/106/JavE-ASCII-Art-Editor); [AlternativeTo](https://alternativeto.net/software/jave/about/); [pkgsrc notice](https://pkgsrc.se/editors/jave); [search snippet summary](https://www.heise.de/download/product/jave-java-ascii-versatile-editor-7063)
- Aewan: multi-layer ASCII art/animation editor for Linux/BSD, GPLv2, version 1.0.01, last update June 4, 2013. — [SourceForge](https://sourceforge.net/projects/aewan/)
- iisel (nipth): free, Windows + Linux, modern UI, any bitmap font, GPL palettes, PNG export, canvas up to 256x256 cells, "infinite" layers, Brush/Eraser/Dropper/Line/Rect/Fill/Select tools, v1.2.0 (snippet; date not verified). — [iisel on itch.io (snippet)](https://nipth.itch.io/iisel)
- AsciiCanvas (Sayhi-bzb): frame timeline with onion skinning, exports JSON, GIF, asciinema `.cast`, ANSI text (snippet; I could not confirm whether it is desktop or web). — [SourcePulse listing (snippet)](https://www.sourcepulse.org/projects/32865444)
- Also exist but web-only (other researcher's scope): Sixteen Colors Draw (flagged discontinued), text0wnz (Docker image), lvllvl, Glyph Drawing Club. — [AlternativeTo](https://alternativeto.net/software/moebius-ansi-and-ascii-editor/); [text0wnz](https://hub.docker.com/r/xerostyle/text0wnz)

### Inferences
- GitHub star counts are a weak proxy: Icy Draw's 188 stars understate its use because the project moved repos in April 2024 and the community lives on BBS/Discord/16colo.rs; Moebius' ~1k and Durdraw's ~1.8k stars are the best open-source adoption signals; REXPaint's "thousands of users" is a vendor claim and its audience is roguelike developers rather than ANSI artists.
- The market splits into three tribes with different cell models: PC-ANSI (Moebius, PabloDraw, Icy Draw: CP437/16 colours with optional extras), game/roguelike (REXPaint, Playscii: tileset index + RGB), and Commodore (Petmate: ROM charset + 16 colours). Asciitect's "free 24-bit colour + live glyph editing" crosses all three.
- Only REXPaint and Icy Draw's `.icy` use 24-bit colour natively; Moebius, Durdraw and Petmate are palette-limited, and Moebius users have asked for 24-bit since 2020.

### Gaps
- Community sizes beyond GitHub/HN (Discord, r/ANSIart, r/roguelikedev, forum member counts, itch.io download counts): reddit and itch pages were not fetchable; no verified numbers.
- JavE's current status: jave.de unreachable, so latest version/date unverified beyond a 2018 RC.
- Playscii's true latest version number (conflicting evidence: 9.17.1 in 2021 vs "0.8.0" on the site fetch) and whether anything shipped after May 2021.
- SyncDraw, ACiDDraw, Mystic/Tundra drawing tools: status only from the Synchronet wiki table; no release dates verified.
- EDSCII, "ASCII Paint", Tilde, Pixelorama/Aseprite text plugins: search surfaced no verifiable desktop tool by those names; lvllvl desktop and Glyph Drawing Club offline were not found as desktop products.
- REXPaint licence terms / closed-source status: site says "free of charge"; no source on licence found.

---

## Q2. Animation support: how it works and how it compares to an Aseprite-style timeline

### Takeaway
Animation is thin everywhere: REXPaint has none; Moebius has none; PabloDraw only plays/loads ANSImation and emulates baud rate; Playscii (frames + hold times + onion skin + GIF) and Durdraw (frames, FPS and per-frame delays, terminal playback) are the closest to hand-drawn animation; Icy Draw authors animations by Lua script rather than a drawn timeline. No desktop tool offers an Aseprite-class timeline (layers x frames grid, cels, tags, ping-pong, onion skin with colour tint).

### Cited Findings
- REXPaint: no animation; procedural animation is done after export. — [Game Developer](https://www.gamedeveloper.com/design/roguelike-development-with-rexpaint)
- Moebius: no animation feature in README; layers and 24-bit colour are still open requests. — [README](https://github.com/blocktronics/moebius); [issues](https://api.github.com/repos/blocktronics/moebius/issues?state=open&per_page=30&sort=comments)
- PabloDraw: lists "Animated ANSI" among formats and "baud rate emulation" (playback at modem speeds). — [Picoe](https://picoe.ca/products/pablodraw)
- Playscii: frame menu to create/duplicate/sequence frames; each frame has its own hold time; onion skin shows previous and/or next frames; layers have names, Z-depth and visibility states (shown/dimmed/hidden); exports animated GIF preserving hold times, PNG sets of frames or layers; Python Artscripts iterate across frames and layers via a tile iterator. — [Playscii art mode](https://jplebreton.com/playscii/howto_art.html)
- Durdraw: insert/delete/move frames, FPS control and per-frame delays, playback over a custom edit range; high-speed full-frame updates (more stable than character-by-character ANSI); GIF/PNG export only through `ansilove`, restricted to 16 colours and CP437; 0.30.0 added copy/paste of animations, demoscene effects, and a "Shine" effect in 0.30.1. — [README](https://github.com/cmang/durdraw/blob/master/README.md); [GitHub](https://github.com/cmang/durdraw); [releases API](https://api.github.com/repos/cmang/durdraw/releases?per_page=5)
- Icy Draw: animations are Lua scripts (`.icyanim`): `new_buffer`, `load_buffer`, edit buffer (layers with independent offsets, `set_char`, RGB/hex colours, PCBoard `@X` codes), then `next_frame(buf)` snapshots a frame; `set_delay(ms)` per frame (default 100 ms, range 1-65535); max 4096 frames; CRT emulation globals (amber/green phosphor, scanlines, curvature, blur). Exports GIF and Asciicast, plus AV1 since 0.5.0. Icy Play replays animations on a command line or BBS. An MCP server exists to let an AI write animations. — [ANIMATION.md](https://raw.githubusercontent.com/mkrueger/icy_tools/master/crates/icy_draw/doc/ANIMATION.md); [0.5.0 notes](https://api.github.com/repos/mkrueger/icy_tools/releases/tags/IcyDraw0.5.0); [icy_tools README](https://github.com/mkrueger/icy_tools)
- Icy's `.icy` document spec does not mention animation (frames live in scripts, not in the file). — [icy_spec.md](https://raw.githubusercontent.com/mkrueger/icy_tools/master/doc/icy_spec.md)
- Petmate / Petmate9: multiple "frames" shown as reorderable thumbnails, exportable as animation PRGs, GIF/PNG export in the original; per-frame delay/onion skin not documented in what I read. — [Petmate9 page](https://wbochar.com/petmate9/); [Petmate docs](https://nurpax.github.io/petmate/)
- TheDraw (1986-1993) already had animation creation with preset transition effects. — [Wikipedia](https://en.wikipedia.org/wiki/TheDraw)
- Aewan (2013) multi-layer editor with animation; AsciiCanvas has a frame timeline with onion skinning (snippet). — [SourceForge](https://sourceforge.net/projects/aewan/); [SourcePulse (snippet)](https://www.sourcepulse.org/projects/32865444)

### Inferences
- Comparison with Aseprite is mine: none of the sources describe a layers-by-frames grid, linked cels, tags/loops, ping-pong, or per-layer onion tinting in a desktop text-mode editor. Playscii (frame menu, hold times, onion skin, GIF) is the nearest hand-drawn model; Icy's Lua model is programmatic and suits generative/scrolling effects better than frame-by-frame hand drawing.
- GIF export in the ANSI world is either via an external tool (Durdraw/ansilove, 16 colours) or native with CRT effects (Icy, Playscii); exact-colour 24-bit GIF with true font rendering from a timeline is not offered by any tool read here.

### Gaps
- Whether Playscii's UI offers a visual timeline strip (docs describe menus, not a strip).
- Petmate's frame timing/onion skin details.
- PabloDraw's ANSImation editing (vs. playback only): not documented in sources read.

---

## Q3. Font / glyph editing, and whether it is live on the canvas

### Takeaway
Real in-app glyph editing exists only in Icy Draw (bitfont editor, now "fontraption"-inspired, with live preview panels) and, via Playscii charsets, as an external-image workflow. MoebiusXBIN and REXPaint treat fonts as swappable image assets edited outside the tool. REXPaint's "images store glyph indices, not fonts" is the cleanest model for live font swapping.

### Cited Findings
- Icy Draw bitfont editor: PSF, YAFF and raw DOS (`.f16`-style) fonts; glyph heights up to 32 px; live preview panels; glyph-sheet import/export; TrueType-to-bitmap conversion with CP437 mapping; 256 or 512 (bold variants) glyph fonts. 0.5.0 rewrote it, "I took fontraption ideas and integrated them". A separate TDF (TheDraw font) editor exists. Docs of the MCP API let an AI list/get/set glyph bitmaps. — [Icy Draw README](https://raw.githubusercontent.com/mkrueger/icy_tools/master/crates/icy_draw/README.md); [BITFONT.md](https://raw.githubusercontent.com/mkrueger/icy_tools/master/crates/icy_draw/doc/BITFONT.md); [0.5.0 notes](https://api.github.com/repos/mkrueger/icy_tools/releases/tags/IcyDraw0.5.0)
- `.icy` stores PSF2 fonts in named slots with a per-cell "font page", so several fonts can coexist in one document. — [icy_spec.md](https://raw.githubusercontent.com/mkrueger/icy_tools/master/doc/icy_spec.md)
- XBIN carries an embedded font (1-32 px high) and 16-colour palette (6-bit RGB) with RLE; "512 character mode" doubles the glyph set (font selection encoded in colour bit 3). — [xbin_spec_new.md](https://raw.githubusercontent.com/mkrueger/icy_tools/master/doc/xbin_spec_new.md)
- MoebiusXBIN: font browser (~2,400 fonts), PNG font import/export; editing is done outside in a pixel editor or Fontraption and re-imported; no in-app glyph editor mentioned. — [blog](https://blog.glyphdrawing.club/moebius-ansi-and-ascii-art-editor-with-custom-font-support); [hlotvonen/moebius](https://github.com/hlotvonen/moebius)
- REXPaint: custom bitmap fonts in `data/fonts/`, 256+ glyphs (rows added), font switch live via Ctrl-PgUp/PgDn or `<`/`>`, autoscale syntax `["FontName"*3]`, per-font `_mirror.txt` (glyph mirror pairs) and `_utf8.txt` (Unicode mapping for text exports), alpha in font bitmaps, "Shift-LMB x2" swaps every occurrence of a glyph, `u` highlights all used glyphs. Fonts are edited externally as bitmaps. — [manual](https://www.gridsagegames.com/rexpaint/manual.txt); [downloads page](https://www.gridsagegames.com/rexpaint/downloads.html)
- Playscii: a charset is a bitmap of a uniform grid (pure black = transparent) plus a `.char` file; charsets for Atari, Commodore, Intellivision. Edited externally. — [art mode docs](https://jplebreton.com/playscii/howto_art.html); [GamingOnLinux](https://www.gamingonlinux.com/2020/01/if-you-want-to-make-some-ascii-art-animations-and-games-check-out-playscii)
- Petmate: system ROM charsets plus custom `.64c` charsets; Petmate9 adds pixel-density character sorting and reverse-video toggle. — [Petmate docs](https://nurpax.github.io/petmate/); [Petmate9](https://wbochar.com/petmate9/)
- PabloDraw: has colour and character-set editors; custom-font loading not supported per the XBIN blog. — [Picoe](https://picoe.ca/products/pablodraw); [blog](https://blog.glyphdrawing.club/moebius-ansi-and-ascii-art-editor-with-custom-font-support)

### Inferences
- Because Icy stores glyph bitmaps in the document and renders from them, edits in the bitfont editor should show on the canvas, but I did not see a statement or screenshot confirming a live round trip; verify by running it.
- A "glyph index in cell, font as swappable resource" model (REXPaint, XBIN, `.icy`) is the shared pattern; glyph edits then propagate for free. A per-cell font page (Icy) gives multi-font capability but complicates export to engines.

### Gaps
- How Icy Draw's bitfont editor is laid out in the UI (no screenshot/description fetched) and whether edits appear live on the main canvas.
- Glyph editing in Playscii (in-app) is not documented; I assume none.

---

## Q4. Specific UX ideas worth borrowing (how they work concretely)

### Takeaway
REXPaint holds the best compact interaction ideas (apply toggles, hover preview, right-click pick-with-colours, positional palette swap, browse mode, command-line batch). Moebius contributes half-block painting, F-key character sets and a collaboration server; Playscii contributes per-cell transforms, masks and art/game mode with CRT shader; Durdraw the terminal-native workflow; Icy Draw the MRU char history and live status-bar hints.

### Cited Findings
- REXPaint apply toggles: three independent switches, Glyph (`g`/`G`), Foreground (`f`/`F`), Background (`b`/`B`); every draw, fill and paste operation touches only the enabled attributes (e.g. recolour without changing glyphs); alternate click variants give fills, filled shapes, 8-directional fill, auto-wall/auto-box line characters. — [manual](https://www.gridsagegames.com/rexpaint/manual.txt)
- REXPaint hover preview: while hovering, the active tool shows what a left click would produce; Shift/Alt temporarily hides it. Right-clicking a glyph in the image picks that glyph with its original fg/bg. — [manual](https://www.gridsagegames.com/rexpaint/manual.txt)
- REXPaint palette tricks: palette swap (Ctrl-Shift-W then Ctrl-W remaps every colour in the image to the same position in another palette); Shift-click on a swatch edits it and replaces all matching colours in the image; Shift+LMB/RMB steps along palette rows (colour shifting); Shift-h/s/v tweaks HSV on-canvas; extract/organise-by-hue/purge-unused commands; transparency by sentinel colour 255,0,255. — [manual](https://www.gridsagegames.com/rexpaint/manual.txt)
- REXPaint layers: up to 9, visibility + lock, merge down, multi-layer copy/paste with a depth setting (`d`/Shift-d), Extended Layers Mode. Paste can flip horizontally/vertically and by default converts non-symmetrical glyphs to their mirror image (via `_mirror.txt`). — [manual](https://www.gridsagegames.com/rexpaint/manual.txt)
- REXPaint browse mode (Tab): thumbnails of `.xp` files in `/images/` and up to 4 sub-folder levels, switch with Up/Down, rename (F2), duplicate (Shift-LMB), batch export folder to PNG (Shift-RMB), unsaved indicator. Command-line: `-exportAll`, `-export:`, `-create:`, `-open:`. Skins on F4, options on F3. — [manual](https://www.gridsagegames.com/rexpaint/manual.txt)
- REXPaint ANSI mode restricts backgrounds to 8 colours and forces palette use for authentic `.ans` output, with cursor-shift optimisation in export. — [manual](https://www.gridsagegames.com/rexpaint/manual.txt)
- Moebius: half-block brush (my gloss: roughly doubles vertical resolution per cell), drawing with function and cursor keys, reference image overlay for tracing (MoebiusXBIN), collaboration through a standalone server with chat, password, web viewing and hourly backups. — [README](https://github.com/blocktronics/moebius); [Nodepond](https://nodepond.beehiiv.com/p/moebius-ascii-ansi-editor); [MoebiusXBIN](https://github.com/hlotvonen/moebius). F1-F12 insert characters and Alt+arrows navigate character sets, per a web-search summary of the MoebiusXBIN docs (snippet only, no single page confirmed). — [search result](https://blog.glyphdrawing.club/moebius-ansi-and-ascii-art-editor-with-custom-font-support)
- Icy Draw 0.5.x: connects to or hosts Moebius-compatible sessions; MRU paint-char history cycled with Alt+]/Alt+[; status bar shows per-tool hints with a live brush preview (11 languages); persists tool/brush state between runs; export dialog remembers settings. — [0.5.1 notes](https://api.github.com/repos/mkrueger/icy_tools/releases/tags/IcyDraw0.5.1)
- Playscii: paint tool applies "active character, colors, and transform" per tile (Rotate tool turns tiles 90 degrees), mask toggles for char/fg/bg/transform, Grab with the secondary mouse button from any tool, layer visibility shown/dimmed/hidden, one app for Art Mode and Game Mode, CRT filter. — [art mode docs](https://jplebreton.com/playscii/howto_art.html); [main page](https://jplebreton.com/playscii/)
- Durdraw: runs in the terminal, F1-F10 character insertion with Esc-number fallbacks, mouse painting, live theme switching, in-app browsing of 16colo.rs packs (Durview). — [README](https://github.com/cmang/durdraw/blob/master/README.md); [releases](https://api.github.com/repos/cmang/durdraw/releases?per_page=5)
- PabloDraw: multi-user session and chat, baud-rate emulation, DOS-font aspect emulation, direct access to sixteencolors.com. — [Picoe](https://picoe.ca/products/pablodraw)
- Petmate9: "guide layer" image overlay that can be converted into PETSCII; boxes/lines/circles; find-and-replace on rectangular selections. — [Oasis BBS](https://theoasisbbs.com/petmate9-petscii-editor-0-9-20-released-for-windows-macos-and-linux/)
- Clumsy points reported: Moebius F-row dependence (users without F-keys); Icy 0.5.x focus loss when clicking toolbar swatches/arrows; REXPaint undo lost on exit and Windows-only; Durdraw F-key behaviour varies by terminal. — [Moebius issues](https://api.github.com/repos/blocktronics/moebius/issues?state=open&per_page=30&sort=comments); [icy issues](https://api.github.com/repos/mkrueger/icy_tools/issues?state=open&per_page=30); [manual](https://www.gridsagegames.com/rexpaint/manual.txt); [Durdraw README](https://github.com/cmang/durdraw/blob/master/README.md)

### Inferences
- Priority borrows for Asciitect: (1) REXPaint's three apply toggles generalised to any attribute set, plus hover preview; (2) positional palette swap and "replace all matching colours"; (3) glyph indices decoupled from font (live font swap) and "replace all occurrences of glyph"; (4) browse mode for asset folders and CLI batch export (valuable for roguelike pipelines); (5) Moebius half-block brush and a Moebius-compatible collaboration protocol (Icy already interoperates with it); (6) Playscii per-cell transform and masks; (7) Icy's MRU glyph history and context-sensitive status hints.
- Anything keyboard-first (F-keys) needs an alternative mapping, as the Moebius issue tracker shows.

### Gaps
- No primary documentation read for Moebius shortcuts beyond README/secondary descriptions (wiki empty, andyh.org unreachable).
- Icy Draw's tool-by-tool UX (toolbar layout, layer panel) not read first-hand.

---

## Q5. Painting-like features: half-block, shading, brushes, stamps, symmetry, image import and dithering

### Takeaway
Half-block painting is the defining "paint" feature of the ANSI scene (Moebius; PabloDraw 3.3 has "half-mode options"). Image-to-text conversion is strongest in Playscii and Petmate9 (three conversion engines). I found no source documenting symmetry/mirror drawing, dithering controls or ░▒▓ shade-ramp brushes in any of these editors.

### Cited Findings
- Moebius half-block brush: "Photoshop-like editing". — [README](https://github.com/blocktronics/moebius)
- PabloDraw 3.3.0-beta3 added "half-mode options" and zoom improvements. — [releases API](https://api.github.com/repos/cwensley/pablodraw/releases?per_page=5)
- Brushes/stamps: Durdraw "custom brushes and selection tools"; Petmate brush/stamp; Moebius GJ custom paint-brush blocks; Playscii brush size + masks; REXPaint copy/paste patterns with depth and flips; iisel Brush/Fill/Select. — [Durdraw](https://github.com/cmang/durdraw); [Petmate docs](https://nurpax.github.io/petmate/); [GJ Edition](https://github.com/grymmjack/moebius); [Playscii](https://jplebreton.com/playscii/howto_art.html); [manual](https://www.gridsagegames.com/rexpaint/manual.txt); [iisel (snippet)](https://nipth.itch.io/iisel)
- Image import / conversion: Playscii "bitmap-to-ASCII" analyses tile-sized blocks against character/colour combos; Petmate9 guide layer + Petsciiator/IMG2PETSCII/Pet9scii engines; REXPaint CLI `-png2xp:name_WWWxHHH` (unknown glyphs become `?`, `-uniqueGlyphs` option) and `.ans`/`.txt` import; Moebius/MoebiusXBIN reference image overlay with opacity (GJ) and a PETSCII guide; Petmate PNG import only for pixel-exact ROM glyphs; JavE converts graphics to ASCII. — [Playscii](https://jplebreton.com/playscii/howto_art.html); [Oasis BBS](https://theoasisbbs.com/petmate9-petscii-editor-0-9-20-released-for-windows-macos-and-linux/); [manual](https://www.gridsagegames.com/rexpaint/manual.txt); [GJ Edition](https://github.com/grymmjack/moebius); [Petmate docs](https://nurpax.github.io/petmate/); [AlternativeTo JavE](https://alternativeto.net/software/jave/about/)
- Text-oriented tools: Ascii Draw (FIGlet fonts, tables, tree view); Icy Draw (TDF fonts, FIGfont spec shipped in docs); REXPaint auto-wall/auto-box and Text tool with history. — [Ascii Draw](https://github.com/Nokse22/ascii-draw); [icy_draw doc folder](https://api.github.com/repos/mkrueger/icy_tools/contents/crates/icy_draw/doc); [manual](https://www.gridsagegames.com/rexpaint/manual.txt)
- Icy Draw open request for polygon line/fill tools. — [issue list](https://api.github.com/repos/mkrueger/icy_tools/issues?state=open&per_page=30)

### Inferences
- No evidence of symmetry/mirror painting or dithering in any editor read (REXPaint's manual explicitly mentions none). This is a free differentiator, but "absent from sources" is not "absent from the products"; I could not test them.

### Gaps
- ░▒▓ density-ramp brushes / shading tools: no source found for any tool.
- Dithering options in Playscii/Petmate converters: not documented in sources read.
- Symmetry in Icy Draw, PabloDraw, Moebius: no source either way.

---

## Q6. Import / export formats (incl. engine-friendly formats)

### Takeaway
ANSI-scene tools speak `.ans`, `.xb`, SAUCE, TDF, iCE/Tundra/Avatar/PCBoard; game-oriented tools speak `.xp` (REXPaint de facto standard, with loaders) and PNG; animation export is GIF (Playscii, Icy, Durdraw via ansilove), Asciicast (Icy), AV1 (Icy). No tool exports a sprite-sheet-plus-metadata or engine-agnostic JSON beyond REXPaint's CSV/XML and Durdraw's JSON.

### Cited Findings
- REXPaint exports: `.xp`, PNG, TXT (ASCII or UTF-8), CSV (X,Y,ASCII,fg,bg), XML, XPM, ANS, BBCode, C:DDA (Cataclysm: DDA, max 41 chars wide); imports `.xp`, `.ans` (auto-converts to `.xp`, strips SAUCE), `.txt` and `.png` via CLI. — [manual](https://www.gridsagegames.com/rexpaint/manual.txt)
- Icy Draw: ANSI, ASCII, PCBoard, XBin, iCE Draw, Artworx, `.icy` (layers/fonts/24-bit), Sixel, GIF/Asciicast/AV1 animation export. — [README](https://raw.githubusercontent.com/mkrueger/icy_tools/master/crates/icy_draw/README.md); [0.5.0](https://api.github.com/repos/mkrueger/icy_tools/releases/tags/IcyDraw0.5.0)
- PabloDraw: ANSI, ANSI/24, ASCII, ADF, Avatar, BIN, CG, IDF, Tundra, CtrlA, XBIN, animated ANSI, RIPscrip, raster viewing (JPEG/GIF/PNG), ZIP/RAR/7z browsing. — [Picoe](https://picoe.ca/products/pablodraw)
- Moebius: `.ans` + SAUCE, UTF-8 export (colour bug open), XBIN in the XBIN forks, PNG font import/export. — [README](https://github.com/blocktronics/moebius); [issues](https://api.github.com/repos/blocktronics/moebius/issues?state=open&per_page=30&sort=comments); [blog](https://blog.glyphdrawing.club/moebius-ansi-and-ascii-art-editor-with-custom-font-support)
- Durdraw: `.dur` (gzip JSON), imports ANSI/ASCII/DIZ/ANS, exports ANSI, HTML, mIRC, PNG/GIF (via ansilove), JSON interoperability (0.30), MS-DOS export formats. — [README](https://github.com/cmang/durdraw/blob/master/README.md); [releases](https://api.github.com/repos/cmang/durdraw/releases?per_page=5)
- Petmate: PNG, GIF, assembly (KickAssembler, 64tass, ACME, CA65, c64jasm), BASIC, `.prg`, SEQ, JSON; Petmate9 adds D64 and animation PRGs. — [Petmate docs](https://nurpax.github.io/petmate/); [Petmate9](https://wbochar.com/petmate9/)
- Playscii: PNG (with CRT filter), animated GIF, PNG sets, plugin-based importers/exporters, Python Artscripts (its native file format was not documented in the pages read). — [Playscii art mode](https://jplebreton.com/playscii/howto_art.html)
- Ascii Draw: text files and clipboard. JavE: GIF and HTML. TheDraw: ANS/ASC/PCB/BBS/AVT and source-code export (Assembly, C, Pascal). — [Ascii Draw](https://github.com/Nokse22/ascii-draw); [AlternativeTo JavE](https://alternativeto.net/software/jave/about/); [Wikipedia](https://en.wikipedia.org/wiki/TheDraw)

### Inferences
- For roguelike devs, `.xp` is the interchange format to support first (documented layout, existing loaders in several languages); a documented `.icy`-like layered, font-bundled format is the ANSI-scene counterpart.

### Gaps
- Playscii's native file extension and structure: not fetched.
- Whether Moebius forks support UTF-8 import (open issue suggests no in upstream).

---

## Q7. Weaknesses and gaps per tool

### Takeaway
Each tool has a structural hole: REXPaint (Windows-only, no animation, frozen), Moebius (no layers, 16 colours, effectively frozen), PabloDraw (beta label, dated UI, no custom fonts), Icy Draw (young rewrite, Unicode only partially, focus bugs, script-only animation), Durdraw (terminal-bound, <24-bit), Playscii (stagnant, GL requirement), Petmate (original stale, fork tiny).

### Cited Findings
- REXPaint: Windows-only (Wine elsewhere), needs VS2010 runtime, Mac limited to Mojave or earlier natively, no animation, undo history lost on exit, no symmetry/scripting mentioned, 9-layer cap, last release Jan 2024. — [downloads](https://www.gridsagegames.com/rexpaint/downloads.html); [manual](https://www.gridsagegames.com/rexpaint/manual.txt); [Game Developer](https://www.gamedeveloper.com/design/roguelike-development-with-rexpaint)
- Moebius: no layers, no 8/24-bit colour, UTF-8 import missing, F-row dependent shortcuts, UTF-8 export colour bug, GPU/compositor crashes reported on Ubuntu 24.04, last release April 2021; open issues 40-44. — [issues](https://api.github.com/repos/blocktronics/moebius/issues?state=open&per_page=30&sort=comments); [releases](https://api.github.com/repos/blocktronics/moebius/releases?per_page=5)
- MoebiusXBIN: tiny community (90 stars), no in-app glyph editor, last push Aug 2025. — [repo API](https://api.github.com/repos/hlotvonen/moebius)
- PabloDraw: 3.x has been alpha/beta since 2023, last release March 2025, 46 open issues; no custom font loading; AlternativeTo data on its licence is inconsistent with GitHub. — [releases](https://api.github.com/repos/cwensley/pablodraw/releases?per_page=5); [repo API](https://api.github.com/repos/cwensley/pablodraw); [blog](https://blog.glyphdrawing.club/moebius-ansi-and-ascii-art-editor-with-custom-font-support)
- Icy Draw: 0.x versioning after a total rewrite in Dec 2025; 0.5.1 had to fix caret clamping, canvas stretching on resize, "palette switching loses layers", crafted-Sixel memory issues; Unicode not in Pencil/Brush (#144); focus-loss bug (#189, Sep 2026); animations require writing Lua; OpenGL 3.3+ needed. — [0.5.1 notes](https://api.github.com/repos/mkrueger/icy_tools/releases/tags/IcyDraw0.5.1); [issues](https://api.github.com/repos/mkrueger/icy_tools/issues?state=open&per_page=30); [README](https://raw.githubusercontent.com/mkrueger/icy_tools/master/crates/icy_draw/README.md)
- Durdraw: 16/256 colours only, no truecolor; PNG/GIF export limited to 16 colours + CP437 and needs ansilove; Python >=3.10; Windows only through WSL/Docker; function-key support varies by terminal. — [README](https://github.com/cmang/durdraw/blob/master/README.md); [GitHub](https://github.com/cmang/durdraw)
- Playscii: development "very quiet"; needs OpenGL 2.1/GLSL 1.30; last release found Jan/May 2021. — [main page](https://jplebreton.com/playscii/); [how-to](https://jplebreton.com/playscii/howto_main.html)
- Petmate (original): last push June 2021, 64 open issues, no GitHub releases; PNG import needs pixel-perfect ROM glyphs. Petmate9: 14 stars. — [repo API](https://api.github.com/repos/nurpax/petmate); [docs](https://nurpax.github.io/petmate/); [Petmate9 repo](https://api.github.com/repos/wbochar/petmate9)
- Ascii Draw: oriented to diagrams; no colour/animation features listed; Linux/GNOME (Flathub) only. — [GitHub](https://github.com/Nokse22/ascii-draw)
- JavE: appears unmaintained (pkgsrc removal, 2018 RC). TheDraw: abandonware since 1993. Aewan: untouched since 2013. — [pkgsrc](https://pkgsrc.se/editors/jave); [Wikipedia](https://en.wikipedia.org/wiki/TheDraw); [SourceForge](https://sourceforge.net/projects/aewan/)

### Inferences
- The recurring unmet needs, as evidenced by open issues and design workarounds: layers + 24-bit in a PC-ANSI-friendly editor (Moebius issues), Unicode in the paint tools (Icy #144), in-app font editing for non-Icy users (MoebiusXBIN's PNG round trip), native cross-platform REXPaint equivalent (HN 2018 comments, Wine reliance), and a genuine timeline.

### Gaps
- User-reported crash rates and performance problems are only visible through issue titles; no systematic user survey found.

---

## Q8. Maintenance status snapshot (as of 10 October 2026)

### Takeaway
Active in the last 3 months: Icy Draw (0.5.1, Aug 9, 2026; pushes through Oct 9), Durdraw (0.30.1, Sep 11, 2026; pushes through Oct 9), Petmate9 (0.9.20, May/June 2026; push Sep 2026). Slow: PabloDraw (Mar 2025), MoebiusXBIN (Jul 2025), Ascii Draw (Nov 2025). Stagnant/frozen: REXPaint (Jan 2024), Moebius original (Apr 2021 release, May 2024 last push), Playscii (2021), Petmate original (2021), JavE, TheDraw, Aewan.

### Cited Findings

| Tool | Latest version found (date) | Last repo activity | Licence | Platforms | Stars (GitHub) | Source |
|---|---|---|---|---|---|---|
| REXPaint | 1.70 (2024-01-10) | n/a (closed distribution) | Freeware; terms not verified | Windows (Wine elsewhere) | n/a | [downloads](https://www.gridsagegames.com/rexpaint/downloads.html) |
| Moebius (original) | 1.0.29 (2021-04-11) | push 2024-05-02 | Apache-2.0 | Win/macOS/Linux | 981 | [releases](https://api.github.com/repos/blocktronics/moebius/releases?per_page=5), [repo](https://api.github.com/repos/blocktronics/moebius) |
| MoebiusXBIN | 2.2.0 (2025-07-29) | push 2025-08-03 | Apache-2.0 | Win/macOS/Linux | 90 | [releases](https://api.github.com/repos/hlotvonen/moebius/releases?per_page=5), [repo](https://api.github.com/repos/hlotvonen/moebius) |
| PabloDraw | 3.3.14-beta (2025-03-29) | push 2025-03-29 | MIT (GitHub) | Win/macOS/Linux | 433 | [releases](https://api.github.com/repos/cwensley/pablodraw/releases?per_page=5), [repo](https://api.github.com/repos/cwensley/pablodraw) |
| Icy Draw | 0.5.1 (2026-08-09) | push 2026-10-09 | Apache-2.0 / MIT | Win/macOS/Linux | 188 (monorepo) | [releases](https://api.github.com/repos/mkrueger/icy_tools/releases?per_page=6), [repo](https://api.github.com/repos/mkrueger/icy_tools) |
| Durdraw | 0.30.1 (2026-09-11) | push 2026-10-09 | BSD-3 | Linux/macOS/Unix (+WSL) | 1,836 | [releases](https://api.github.com/repos/cmang/durdraw/releases?per_page=5), [repo](https://api.github.com/repos/cmang/durdraw) |
| Playscii | 9.17.1 / 9.17.1b (2021-01-22 / 2021-05-11), snippet | not verified (Heptapod unreachable) | MIT | Win/macOS/Linux | n/a | [itch devlog snippet](https://jp.itch.io/playscii/devlog/214916/playscii-9171), [site](https://jplebreton.com/playscii/) |
| Petmate (original) | no GitHub releases | push 2021-06-11 | MIT | Electron: Win/macOS/Linux | 205 | [repo](https://api.github.com/repos/nurpax/petmate) |
| Petmate9 | 0.9.20 (2026-05-28 per site) | push 2026-09-13 | MIT | Win/macOS(x64, ARM64)/Linux | 14 | [site](https://wbochar.com/petmate9/), [repo](https://api.github.com/repos/wbochar/petmate9) |
| Ascii Draw | 1.3.0 (2025-11-28) | not fetched | GPL-3.0 | Linux (Flathub) | 547 | [releases](https://api.github.com/repos/Nokse22/ascii-draw/releases?per_page=4), [GitHub](https://github.com/Nokse22/ascii-draw) |
| JavE | 6.0 RC (as of 2018, snippet) | unverified | open source (per search snippet) | Java: Win/macOS/Linux | n/a | [Linux Pro Mag](https://www.linuxpromagazine.com/index.php/Issues/2009/106/JavE-ASCII-Art-Editor), [pkgsrc](https://pkgsrc.se/editors/jave) |
| TheDraw | 4.63 (1993-10) | none | shareware/abandonware | MS-DOS | n/a | [Wikipedia](https://en.wikipedia.org/wiki/TheDraw) |
| Aewan | 1.0.01 (2013-06-04) | none | GPLv2 | Linux/BSD | n/a | [SourceForge](https://sourceforge.net/projects/aewan/) |
| iisel | 1.2.0 (date unverified, snippet) | unverified | free (not stated OSS) | Win/Linux | n/a | [itch (snippet)](https://nipth.itch.io/iisel) |

### Inferences
- A new editor would face direct, active competition only from Icy Draw (feature depth) and Durdraw (terminal niche); the REXPaint niche (roguelike devs, `.xp`) is served by a frozen binary, which is the clearest opening.
- Icy Draw's extremely high activity (daily pushes) means any feature gap noted here may close quickly; recheck before final positioning.

### Gaps
- Exact last commit dates for Playscii, Ascii Draw, REXPaint (closed).
- Whether Moebius original received unreleased commits after May 2024 (API shows "updated" Oct 6, 2026, which reflects stars/metadata rather than code pushes).
- Icy Draw 0.4.2 (reported as Oct 23, 2025 in one fetch summary) was not independently confirmed.
