# User feedback on ASCII / ANSI / text-mode art editors (state as of 10 Oct 2026)

**How to read these notes.** Every item carries a source URL and a date. Frequency tag: `once` = one person/thread; `recurring` = 2-4 independent mentions; `very frequent` = 5+ independent mentions or the dominant theme of several threads. Provenance tag: `[raw]` = text read directly from the HN Algolia API or GitHub API (verbatim); `[summ]` = came through the fetch tool's summariser, so the quote may be paraphrased, verify before quoting; `[archive]` = Reddit text read through the third-party PullPush archive (reddit.com itself returns 403, the search tool blocks it); `[snippet]` = search-result snippet only. Quotes are shortened to under 15 words. Evidence from before 2022 is marked "(older)" and only kept when a 2024-2026 source shows it is still valid.

**Coverage actually achieved.** Good: Hacker News (Monodraw 2022/2024/2025/2026, Durdraw 2024/2026, MoebiusXBIN 2025, AsciiSketch 2026, MonoSketch 2026, ASCIIFlow 2025), GitHub issue trackers (moebius, icy_tools, durdraw, ascii-draw, ASCII_Art_Paint, asciiflow, Ascii-Motion, MonoSketch, pablodraw), a few Reddit threads via archive. Poor or none: itch.io comments (Cloudflare 403), Grid Sage Games forum (login required since March 2026), Playscii tracker (heptapod blocked by Anubis), Mac App Store (only ~10 old reviews), Flathub, Product Hunt, Steam, Lospec, 16colo.rs community pages, Discord. See Gaps in each section.

**Adoption proxies (GitHub stars on 10 Oct 2026, via GitHub API):** asciiflow 5958, Durdraw 1836, MonoSketch 1822, Moebius 981, Ascii-Motion 920, ascii-draw 547, ASCII_Art_Paint 503, PabloDraw 433, icy_tools 188. Last push: Moebius 2024-05-02, PabloDraw 2025-03-29, all others 2026-07 to 2026-10. Sources: [Moebius](https://github.com/blocktronics/moebius), [PabloDraw](https://github.com/cwensley/pablodraw), [icy_tools](https://github.com/mkrueger/icy_tools), [Durdraw](https://github.com/durdraw/durdraw), [Ascii-Motion](https://github.com/CameronFoxly/Ascii-Motion), [MonoSketch](https://github.com/tuanchauict/MonoSketch), [asciiflow](https://github.com/lewish/asciiflow), [ascii-draw](https://github.com/Nokse22/ascii-draw), [ASCII_Art_Paint](https://github.com/Kirilllive/ASCII_Art_Paint).

---

## 1. Most frequent complaints about existing editors

### Takeaway
The dominant complaint by far is platform lock-in (Monodraw Mac-only, REXPaint Windows-only, PabloDraw/Durdraw flaky on Linux/Windows/macOS), followed by missing capabilities in the "classic" art editors (true colour, layers, Unicode import, animation) and by tools that stall or fragment into forks. Dated UI and learning curve are secondary but recurrent for the free/hobby tools.

### Cited Findings

#### A. Platform lock-in (very frequent)
- Monodraw is repeatedly asked for on Linux/Windows. "Windows version in the future?" — SirFatty, 2025-08-27 [raw]; "is there anything comparable for Linux?" — elashri, 2025-08-27 [raw]; "Any plans for a Linux version?" — therealfiona, 2025-08-27 [raw]. Source thread: [HN 45037904](https://news.ycombinator.com/item?id=45037904). Developer reply: "porting means a full rewrite" — milen, 2025-08-27 [raw], [comment](https://news.ycombinator.com/item?id=45038249).
- Same pattern in the 2022 thread: "I have a rough time buying into apps that are built for one platform only." — brimstedt, 2022-07-18 [raw], [HN 32134469](https://news.ycombinator.com/item?id=32135148). "I cannot install Monodraw, even with money." — tomxor, 2022-07-18 [raw], [comment](https://news.ycombinator.com/item?id=32141407).
- Still true in Feb 2026: "This is my most missed app since switching from Mac to Windows." — ezekg, 2026-02-13 [raw], [HN 47001871](https://news.ycombinator.com/item?id=47006035); "I used to love monodraw when I had a mac." — rcv, 2026-02-13, now on Linux and "searching for a suitable replacement" [raw], [comment](https://news.ycombinator.com/item?id=47005764). Lock-in of files, not only of the app: "can no longer access any of my Monodraw sketches" — Hackbraten, 2026-02-13 [raw], [comment](https://news.ycombinator.com/item?id=47005596).
- Mac App Store reviews (2019-2022) repeat it: a reviewer on 2021-10-05 complains of being limited to Mac OS only [summ], [reviews page](https://apps.apple.com/us/app/monodraw/id920404675?see-all=reviews).
- REXPaint is Windows-only: the official page says it "runs nicely under Wine in Linux/OSX" [summ], [REXPaint page](https://www.gridsagegames.com/rexpaint/). In April 2026 a Mac user asked on r/roguelikedev for an alternative; the REXPaint author answered "it doesn't support Mac natively" and pointed to asciiflow.com or CrossOver-type layers; another replied that a suggested alternative has "no layers, no cp437, no ansi" [archive], [thread](https://www.reddit.com/r/roguelikedev/comments/1sntbm1/looking_for_rexpaint_alternative_for_macdoes_not/). Older but consistent: "there's no native build" but "a sizeable portion of the roguelike dev community uses non-Windows platforms" — Kyzrati, 2018-12-11 (older) [raw], [HN 18648718](https://news.ycombinator.com/item?id=18653521).
- Durdraw (terminal/curses) does not run natively on Windows; the author's advice: "the best way to run it in WSL" — indyjoenz, 2024-01-01 [raw], [HN 38830687](https://news.ycombinator.com/item?id=38834336). A user could not launch it at all on Windows PowerShell (same thread, [comment](https://news.ycombinator.com/item?id=38832968)). macOS-specific bugs: [issue #4](https://github.com/durdraw/durdraw/issues/4) (macOS Terminal.app and extended ANSI, 2023-02-28, 21 comments), [#10](https://github.com/durdraw/durdraw/issues/10) (crash on macOS 14.1.1, 2023-12-05).
- PabloDraw: recurring Linux start-up crashes in 2023-2024 ([#91](https://github.com/cwensley/pablodraw/issues/91) 2023-05-01, [#102](https://github.com/cwensley/pablodraw/issues/102) 2024-03-31, [#104](https://github.com/cwensley/pablodraw/issues/104) 2024-04-02, [#112](https://github.com/cwensley/pablodraw/issues/112) 2024-08-15). Older: macOS 32-bit break in 2019 ([#24](https://github.com/cwensley/pablodraw/issues/24), fixed 2021-01).
- Linux packaging burden hits small projects: "getting things to distribute seems impossible with so many distributions" — mkrueger (Icy Draw), 2025-02-18 [raw], [icy_tools #96](https://github.com/mkrueger/icy_tools/issues/96). ascii-draw as packaged by Debian shows only ASCII glyph rendering ([#72](https://github.com/Nokse22/ascii-draw/issues/72), 2026-02-07, open) and "does not use mono font" ([#30](https://github.com/Nokse22/ascii-draw/issues/30), 2024-03-20, open).

#### B. Stalled, "maintenance mode", abandoned or forked projects (recurring)
- Moebius: last push 2024-05-02, 44 open issues/PRs; user needs are met through forks. A fork adds XBIN and font change ([MoebiusXBIN](https://blog.glyphdrawing.club/moebiusxbin-ascii-and-text-mode-art-editor-with-custom-font-support/), HN 2025-07-30); a 2020 fork adds animation and reference-image fixes ([issue #148](https://github.com/blocktronics/moebius/issues/148), [#162](https://github.com/blocktronics/moebius/issues/162)); a user reports "I fixed this in my fork" on a 2022 bug, 2026-04-20 ([#215](https://github.com/blocktronics/moebius/issues/215)); a post titled "Moebius ANSI Editor updated with ANSI256 / True Color support" appeared on 2026-04-22 [archive], [r/ANSIart post, cross-linked to r/bbs](https://www.reddit.com/r/bbs/comments/1sshzu4/moebius_ansi_editor_updated_with_ansi256_true/) (title only, content not read, so the fork's identity is unverified).
- Monodraw: HN story "Monodraw: Maintenance Mode" ([2020-08-11](https://news.ycombinator.com/item?id=24118126), title only) and "Mono draw is in maintenance mode and non-free." — Apreche, 2026-02-13 [raw], [comment](https://news.ycombinator.com/item?id=47002243). Counterpoint from a user: "It isn't being changed, but it doesn't need to." — jen729w, 2026-02-13 [raw]. Developer: "family life and day job take up all my time" — milen, 2026-02-13 [raw], [comment](https://news.ycombinator.com/item?id=47007297).
- PabloDraw: "is this project still alive?" ([#22](https://github.com/cwensley/pablodraw/issues/22), 2018) answered "this is more of an archive" in 2021-01 (older); last push 2025-03-29.
- REXPaint: no sourced evidence of recent releases in this research (see Gaps). One 2025 user: "the editor is clunky and format too limited" — klik99, 2025-08-28 [raw], [comment](https://news.ycombinator.com/item?id=45046891).
- Durdraw: a 2026-03-09 HN thread contained unverified speculation about the maintainer's availability (personal, not relied upon); the repo shows maintainer replies on 2026-07-13 and 2026-08-08 and pushes until 2026-10-09 ([issue #47](https://github.com/durdraw/durdraw/issues/47), [#17](https://github.com/durdraw/durdraw/issues/17)). A fork-ability remark: "nothing stopping someone from forking Durdraw" — icecheese, 2026-03-10 [raw], [HN 47313721](https://news.ycombinator.com/item?id=47319418).
- Solo-maintainer dependence is the pattern: Monodraw (1 dev), Durdraw (1 dev), Icy Draw (1 dev), MonoSketch (1 dev, "porting from scratch").

#### C. Missing capabilities in the "classic" art editors (recurring to very frequent)
- True colour / 256 colour in Moebius: [issue #157](https://github.com/blocktronics/moebius/issues/157) "8-bit and/or 24-bit color", opened 2020-06-25, still open, 8 reactions, +1s through 2022; "I haven't been able to find a true color editor" — iworkinpixels, 2020-09-10 [raw]; "would love 8-bit color support" — tronster, 2022-06-11 [raw]. Duplicate [#201](https://github.com/blocktronics/moebius/issues/201) (2021-11-08).
- On the same issue, bart-d says PabloDraw has supported 24-bit since 3.2 (2014) (2020-10-24 [raw]); christiansacks answers that the saved colour codes are not recognised "for the terminal" (2022-06-15 [raw]): colour support exists but the output is not usable in terminals.
- Layers in Moebius: [#148](https://github.com/blocktronics/moebius/issues/148), open since 2020-05-11: "I myself waste the most time on integrating things." — bart-d, 2020-05-12 [raw]; the maintainer said layers were reserved for a "2.0" because the canvas is "a jumbled mess of absolutely-positioned HTML elements" [raw]. Layers requested again in other trackers: [MonoSketch #601](https://github.com/tuanchauict/MonoSketch/issues/601) (2024-03-27), [Ascii-Motion #62](https://github.com/CameronFoxly/Ascii-Motion/issues/62) (2026-01-30, shipped in v2.0.0 on 2026-02-17).
- UTF-8 import in Moebius: "once I do I cannot load them back into the editor" — [#160](https://github.com/blocktronics/moebius/issues/160), 2020-09-10, open, bumped 2023-01 and 2023-07.
- Palette handling: Icy Draw built a palette from imported files, so art copied between files was re-coloured wrongly ([#145](https://github.com/mkrueger/icy_tools/issues/145), 2025-12-08); the maintainer says the redesigned colour model (comment 2026-09-27) now keeps indexed, xterm-256 and RGB colours separate.
- Durdraw 256 background colours blocked by a Python curses bug ([#47](https://github.com/durdraw/durdraw/issues/47), 2024-02-08, "Any update on this?" 2026-04-03); maintainer says the fix arrives with Python 3.16 (2026-07-13).
- ASCII Art Paint: users ask for colour via ANSI codes ([#1](https://github.com/Kirilllive/ASCII_Art_Paint/issues/1), 2022-06-07, +1s in 2023 and 2024) and report slowness when the symbol palette is large ([#4](https://github.com/Kirilllive/ASCII_Art_Paint/issues/4), 2024-04-06: "i was going to use this ... for my roguelike game").
- MonoSketch: colour request ([#608](https://github.com/tuanchauict/MonoSketch/issues/608), 2024-07-18, 4 reactions) and plain-ASCII mode for IETF drafts ([#586](https://github.com/tuanchauict/MonoSketch/issues/586), 2024-02-20).

#### D. Dated UI, discoverability, learning curve, ergonomics (recurring)
- ascii-draw: "I did not even see that button." — fernstedt, 2024-09-26 ([#54](https://github.com/Nokse22/ascii-draw/issues/54)); "is a Help page possible" — orowith2os, 2025-01-17 (same issue); [#17](https://github.com/Nokse22/ascii-draw/issues/17) "Low user interface visibility" (2023-09-30), dark-mode issues [#25](https://github.com/Nokse22/ascii-draw/issues/25), [#4](https://github.com/Nokse22/ascii-draw/issues/4).
- asciiflow: a 2022-05-27 usability review ([#238](https://github.com/lewish/asciiflow/issues/238)) led to a UI overhaul (terminal-style top bar, dark mode) reported on 2026-02-16 by the maintainer; shortcuts as letter mnemonics were a key ask (maintainer, 2026-02-14, and older tickets [#60](https://github.com/lewish/asciiflow/issues/60) from 2016 and [#90](https://github.com/lewish/asciiflow/issues/90) from 2017).
- Icy Draw: the author wrote "Users told me that icy draw should be a bit more like moebius/pablo draw" when releasing 0.5.0 on 2025-12-24 [archive], [r/ANSIart](https://www.reddit.com/r/ANSIart/comments/1pug22v/icy_draw_050/). Earlier, a user asked for "selection tools" that already existed ([#22](https://github.com/mkrueger/icy_tools/issues/22), 2024-07-03), i.e. a discoverability/mental-model mismatch with TheDraw/Moebius habits; the maintainer replied that he wants "cut & paste working as in other graphic tools".
- Playscii: "powerful little thing, but will take some time for me to get comfortable" — grimgrin, 2026-02-13 [raw], [HN 47003109](https://news.ycombinator.com/item?id=47003109).
- Old and still-cited: "Most are fairly inscrutable with limited documentation" about Linux CLI ANSI editors — merlincorey, 2018-12-11 (older) [raw], [HN 18648718](https://news.ycombinator.com/item?id=18652755).
- Input details that irritate: trackpad horizontal scroll and the missing ESC to dismiss popups in Monodraw ("please please please implement discarding text edit popups using ESC" — curldivergence, 2026-02-13 [raw], [comment](https://news.ycombinator.com/item?id=47004308)); "I had trouble getting the rectangle to move instead of enlarge" (MonoSketch, AdamH12113, 2026-02-13 [raw], [comment](https://news.ycombinator.com/item?id=47004881)); stuck mouse button in Durdraw ([#17](https://github.com/durdraw/durdraw/issues/17), 2023-12-28, "renders the whole application almost unusable for me", 2025-08-25 [raw]); middle-mouse panning in Icy Draw ([#155](https://github.com/mkrueger/icy_tools/issues/155), 2026-01-02).
- Monodraw Mac App Store: limited zoom-out (2019), no inverted font/background colour (2022-12-10) [summ], [reviews page](https://apps.apple.com/us/app/monodraw/id920404675?see-all=reviews). Thin.

#### E. Crashes
- Mostly in tracker titles: Moebius [#136](https://github.com/blocktronics/moebius/issues/136) "File > Open ... crashes the app" (2020-05-02, 24 comments, older), icy_term/icy_draw start-up crashes in 2024-2025 ([#37](https://github.com/mkrueger/icy_tools/issues/37), [#16](https://github.com/mkrueger/icy_tools/issues/16)), PabloDraw Linux (above). Not a leading theme in any thread; `recurring`, low weight. Many icy_tools issues concern the BBS terminal (icy_term), not the art editor; evidence for Icy Draw itself is thin (161 issues in total).

### Inferences
- A new desktop editor that ships natively on Windows, macOS and Linux would address the single most repeated unmet demand, and the demand is expressed by people who say they would pay (see section 6). Packaging for Linux is itself a cost that kills small projects.
- Forking is the community's substitute for roadmap: the most wanted extras (animation, reference-image control, UTF-8 import, XBIN, true colour) all exist only in forks of Moebius. The upstream gap is real and has lasted 4-6 years.
- "Saved format is not recognised by the terminal" and "file I made cannot be opened any more" are lock-in/interop complaints; open text-friendly formats and lossless import/export are a selling point.

### Gaps
- No quantitative complaint ranking; frequency tags are my judgement from the threads read.
- itch.io comments for REXPaint, Playscii and ASCII Art Paint were not accessible (Cloudflare 403), nor the Grid Sage forum (login-gated since March 2026), nor Playscii's tracker (blocked). The REXPaint and Playscii entries are therefore under-represented.
- Flathub, Steam, Product Hunt and Lospec reviews were not retrieved.
- Icy Draw 0.5/0.6 feedback after the Dec 2025 UI rewrite is thin (only the maintainer's own words).

---

## 2. Most requested features (issue trackers and forums)

### Takeaway
The most-requested items cluster in seven families: true colour with clean ANSI/terminal export, layers, animation/timeline with video/GIF export, Unicode (box drawing, block mosaics, octants, CJK width) and custom fonts, reference-image/photo import, richer selection/shape tools in the style of pixel-art editors, and scripting/AI-agent hooks. Collaboration and game-engine export are requested by smaller but vocal groups. I found no explicit ask for symmetry tools.

### Cited Findings

#### True colour and terminal-ready export (very frequent)
- Moebius #157 (above, open since 2020); Ascii-Motion [#145](https://github.com/CameronFoxly/Ascii-Motion/issues/145): "I really need pure old style console ANSI + xterm256 + truecolor export." — ocodo, 2026-06-18 [raw]; delivered by the maintainer on 2026-10-06. Same issue: "I hate how much I love this tool! Just amazing."
- HN Monodraw 2025: "export to text with escape sequences for the colors" — elcapitan, 2025-08-27 [raw], [comment](https://news.ycombinator.com/item?id=45038370); "doesn't appear to include a color palette" — thevinchi, 2025-08-27 [raw], [comment](https://news.ycombinator.com/item?id=45038064).
- ANSI wrapping/line-ending portability: Moebius [#215](https://github.com/blocktronics/moebius/issues/215) and PabloDraw [#70](https://github.com/cwensley/pablodraw/issues/70) (both 2022-10-29, both open): "A 29-row ansi art has only 6-rows on macOS terminal"; Moebius [#173](https://github.com/blocktronics/moebius/issues/173) "utf8 export - wrong colors (light gray = white)" (2020-11-14, open); Durdraw [#66](https://github.com/durdraw/durdraw/issues/66) "the width is hardcoded to 80 columns" (2024-06-13).
- A terminal-game developer: "most modern OS's still don't support 16m colors out of the box" — tronster, 2025-07-18 [raw], [HN 44603713](https://news.ycombinator.com/item?id=44603713), i.e. truecolour output needs graceful fallback (256/16-colour quantisation).

#### Layers and compositing (recurring)
- See section 1C. Additional: Ascii-Motion users want layers per frame and merging ([#62](https://github.com/CameronFoxly/Ascii-Motion/issues/62)); a Krita-plugin author builds ANSI layers inside a paint tool and reports he cannot merge ANSI layers with paint layers (r/ANSIart, 2026-06-10) [archive], [thread](https://www.reddit.com/r/ANSIart/comments/1sv076v/would_anyone_be_interested_in_a_tool_that_allows/).
- Layers transparency convention: Moebius requester wants "just spaces being the transparent part" ([#148](https://github.com/blocktronics/moebius/issues/148)).

#### Animation, timeline, GIF/MP4/video export (recurring; detail in section 7)
- Ascii-Motion: keyframe interpolation ([#50](https://github.com/CameronFoxly/Ascii-Motion/issues/50)), layer-group keyframing ([#162](https://github.com/CameronFoxly/Ascii-Motion/issues/162), 2026-10-04), next/previous keyframe ([#167](https://github.com/CameronFoxly/Ascii-Motion/issues/167), 2026-10-06), "Ansimation export" ([#37](https://github.com/CameronFoxly/Ascii-Motion/issues/37), 2025-11-14, open), more than 300 video frames ([#96](https://github.com/CameronFoxly/Ascii-Motion/issues/96), 2026-03-21, cap removed 2026-03-23).
- Durdraw: "Is animation supported?" — kid64, 2024-01-01 [raw], [HN 38830933](https://news.ycombinator.com/item?id=38830933).

#### Unicode, block mosaics, braille, octants, emoji, CJK (recurring)
- "Does it support the new 3x2 and 4x2 mosaic characters" — rbanffy, 2025-08-27 [raw], [comment](https://news.ycombinator.com/item?id=45043939); "What is the Unicode support?" with "sub-character 'octant pixel' precision" and Braille — myfonj, 2025-08-29 [raw], [comment](https://news.ycombinator.com/item?id=45062718); "Having all the Unicode emoji galore as an option would be great." — tsewama, 2025-08-27 [raw], [comment](https://news.ycombinator.com/item?id=45038620). MoebiusXBIN thread compares its font to "Symbols for Legacy Computing" ([HN 44733742](https://news.ycombinator.com/item?id=44737300), 2025-07-30). Three independent commenters across two 2025 threads: `recurring`.
- Sub-character blocks also requested on the Moebius tracker (nnako, 2023-07-21, [#160](https://github.com/blocktronics/moebius/issues/160)).
- Box-drawing styles in diagram tools: asciiflow [#241](https://github.com/lewish/asciiflow/issues/241) (2022-05-29, open) plus consolidated #260 rounded corners, #192 double lines, #326 basic ASCII mode (maintainer comment 2026-02-14); CJK double-width [#85](https://github.com/lewish/asciiflow/issues/85) (2017, still open, 6 reactions); MonoSketch plain ASCII [#586](https://github.com/tuanchauict/MonoSketch/issues/586). Maintainer's rationale for the plain mode: "Unicode box-drawing characters don't render correctly in all environments" — lewish, 2026-02-14 [raw].

#### Custom fonts and TheDraw fonts (recurring; detail in section 8)
- MoebiusXBIN exists because "You can't change the font!" in other editors [summ], [blog](https://blog.glyphdrawing.club/moebiusxbin-ascii-and-text-mode-art-editor-with-custom-font-support/); Ascii-Motion [#51](https://github.com/CameronFoxly/Ascii-Motion/issues/51) C64 font request (2025-12-02), implemented the same day with IBM VGA/DOS fonts and a C64 palette; Moebius [#101](https://github.com/blocktronics/moebius/issues/101) TheDraw fonts (2019, declined: "they serve no purpose" per a project member, older); r/ANSIart 2026-05-10: "dying for an ANSI/ascii/text-mode art editor that lets you use different tilesets at the same time" — Antistyl [archive], [thread](https://www.reddit.com/r/ANSIart/comments/1sv076v/would_anyone_be_interested_in_a_tool_that_allows/).

#### Image import, tracing, reference layer, photo/video to text (recurring)
- "I love the image overlay since I mainly enjoy making ascii renditions of pictures" — butlike, 2025-08-28 [raw], [Monodraw HN](https://news.ycombinator.com/item?id=45045886). Moebius reference-image resizing [#162](https://github.com/blocktronics/moebius/issues/162) (2020-09-30, open); newcomers: "Convert jpg to ANSI and save in .ans file" (r/ANSIart, 2025-11-02, author says "zero talent" at drawing in ASCII editors) [archive], [thread](https://www.reddit.com/r/ANSIart/comments/1omjrpx/convert_jpg_to_ansi_and_save_in_ans_file/); the answers were tools outside any editor (ansilove, gifterm, chafa). Durdraw HN: "Does it have a function to convert images to ascii art?" — okmg, 2024-01-01 [raw], [comment](https://news.ycombinator.com/item?id=38831246). Ascii-Motion video import ([#96](https://github.com/CameronFoxly/Ascii-Motion/issues/96)). Video-to-ASCII is popular as a toy ([HN, 2024-08-29, 121 points](https://news.ycombinator.com/item?id=41389326), title only).

#### Selection transforms, shape and brush tools (recurring)
- Rotate selection ([ascii-draw #50](https://github.com/Nokse22/ascii-draw/issues/50), 2024-09-17); full-block brush ([icy_tools #153](https://github.com/mkrueger/icy_tools/issues/153), 2026-01-01); polygon line/fill tool taken from Grafx2: "The benefit is just remaining in the flow state." — grymmjack, 2025-02-17 ([icy_tools #58](https://github.com/mkrueger/icy_tools/issues/58), still open; maintainer: "I don't see much benefit here over the selection mode"); rectangle outline/circle fill ([Moebius #101](https://github.com/blocktronics/moebius/issues/101)); add/subtract selection and crop-to-selection ([Ascii-Motion #1](https://github.com/CameronFoxly/Ascii-Motion/issues/1), [#39](https://github.com/CameronFoxly/Ascii-Motion/issues/39)).
- Symmetry/mirror drawing: no request found in any tracker or thread read.

#### Connectors, object model, round-trip (diagram segment; recurring)
- "I want to be able to connect boxes with lines/arrows, then drag the boxes" — greggman65, 2026-01-14 [raw], [AsciiSketch HN](https://news.ycombinator.com/item?id=46611976); "I'd love some version of these tools that could reliably round-trip pure text." — thom, 2026-02-13 [raw], [HN 47002593](https://news.ycombinator.com/item?id=47002593); asciiflow object model [#58](https://github.com/lewish/asciiflow/issues/58) (2016, open).

#### Scripting, plugins, AI agents (recurring)
- "I'd love some scripting features, to create and edit designs through code." — benjaminleonard (uses Monodraw for ASCII assets/animations for a company site), 2025-08-27 [raw], [comment](https://news.ycombinator.com/item?id=45043792). Icy Draw already has Lua macros but "didn't think that anyone will play around with the macros" — mkrueger, 2025-02-12 [raw], [icy_tools #84](https://github.com/mkrueger/icy_tools/issues/84): scripting exists but is under-discovered.
- AI-agent angle (2026): Yuzudraw author — Claude "only gets about 80% there and then the last 20% of polish is painful" (2026-03-17 [raw], [HN 47414536](https://news.ycombinator.com/item?id=47414536)); a user fed a Monosketch export to a model that "nailed the file format" (cowlby, 2026-02-13 [raw], [comment](https://news.ycombinator.com/item?id=47006957)); Ascii-Motion ships an MCP server (bugs #152-155, 2026-08-04). Open, human-readable file formats are now an AI-interop feature.

#### Collaboration (smaller but loyal)
- "Does REXPaint support real-time shared sessions?" — jaytaylor, 2018-12-11 (older) [raw], [HN 18653003](https://news.ycombinator.com/item?id=18653003), calling PabloDraw's session sharing its "killer feature". Icy Draw 0.5.0 added Moebius-compatible collaboration (2025-12-24 [archive]); text0wnz offers real-time sessions (r/ANSIart, 2025-10-30 [archive]). Ascii-Motion built a community gallery after a request (issue [#21](https://github.com/CameronFoxly/Ascii-Motion/issues/21), 2025-09-30 to 2025-11-12).

#### Game-engine / data export (small but specific)
- "rex format is not very flexible" (metadata baked "through hacky ways") — klik99, 2025-08-29 [raw], [comment](https://news.ycombinator.com/item?id=45066694); "Would you consider adding an '8-bit character bitmap' mode" for retro game levels — MomsAVoxell, 2025-08-27 [raw], [comment](https://news.ycombinator.com/item?id=45038155). Terminal-UI component exports in Ascii-Motion (Ink, OpenTUI, Bubbletea per its docs [summ], [docs](https://docs.ascii-motion.com)); ratatui export request ([#99](https://github.com/CameronFoxly/Ascii-Motion/issues/99), 2026-03-24).

#### HTML/SVG export
- "I want to export the images as svgs." — eduardconstantin, 2026-02-19 ([Ascii-Motion #69](https://github.com/CameronFoxly/Ascii-Motion/issues/69)); Durdraw offers HTML and IRC colour output (author, [HN 38830687](https://news.ycombinator.com/item?id=38830687)). Evidence: `once` to `recurring`.

### Inferences
- The shortest path to a unique offer is the combination that no single tool yet owns: desktop + true colour with sane ANSI/256/16 fallbacks + timeline + live font/glyph editing + exports. Each element has a documented request, but they live in different products or forks.
- Tooling in this niche is shifting to "tools for AI-assisted authoring and documentation" in 2026; open/readable formats and scripting are rising demands (tentative).
- The Grafx2/Piskel/After Effects references in feature requests suggest artists measure text-mode tools against pixel-art and motion-graphics editors, not against TheDraw.

### Gaps
- No evidence on symmetry, brushes with stamps/patterns, or glyph-aware flood fill beyond the items above.
- No data from the Aseprite or Lospec communities (searches returned nothing relevant; HN search "aseprite ascii" returned zero comments).
- No direct request for lossless-GIF, exact-file-size or palette-fidelity GIF found.

---

## 3. What gets explicit praise and loyalty

### Takeaway
Praise attaches to feel and restraint rather than to feature counts: Monodraw is called native, clean, stable and "done", with plain-text output and no subscription; REXPaint is loved by roguelike developers for speed, hotkeys and a thorough manual; Icy Draw and Moebius for selection and workflow; Ascii-Motion for an After-Effects-like timeline and an engaged maintainer. "Elegant" and "joy to use" are mostly about speed, familiarity and polish.

### Cited Findings
- Monodraw (very frequent, 2022-2026). "This is the cleanest ascii-art tool I've seen, so far." — x187463, 2025-08-27 [raw], [comment](https://news.ycombinator.com/item?id=45038651). "This is the god damn holy grail of ascii chart editing." — abtinf, 2025-08-28 [raw], [comment](https://news.ycombinator.com/item?id=45056236). "Such an underrated app." — mrzool, 2025-08-27, who says it "works way better than every pricey specialized tool" [raw], [comment](https://news.ycombinator.com/item?id=45038018). "attention to detail that sets Monodraw apart" — thimabi, 2025-08-28 [raw], [comment](https://news.ycombinator.com/item?id=45051388). Nativeness: "worth much more than $10 to me" is the native-versus-web difference — abm53, 2025-08-27 [raw], [comment](https://news.ycombinator.com/item?id=45038341); the developer's own pitch is "fully native AppKit" (milen). Stability and finish: "It isn't being changed, but it doesn't need to." — jen729w, 2026-02-13 [raw].
- Monodraw specifics users love: copy to clipboard and re-import "reconstruct all the shapes etc. almost flawlessly" — randomgermanguy, 2025-08-27 [raw], [comment](https://news.ycombinator.com/item?id=45038211); the image overlay for tracing (butlike, above); old-school aesthetic of outputs (mrzool); output that "can be opened by any other tool" — Brajeshwar, 2022-07-18 [raw], [comment](https://news.ycombinator.com/item?id=32135392); "best $10 I've ever spent" — neilpanchal, 2022-07-18 [raw], [comment](https://news.ycombinator.com/item?id=32135244).
- Web newcomers are praised for matching Monodraw's feel: "Very Monodraw-like, but web-based." — ynac, 2026-01-14 [raw], [AsciiSketch HN](https://news.ycombinator.com/item?id=46610601); MonoSketch: "Simple and self-explanatory. Hits the same notes as excalidraw." — lemontheme, 2026-02-13 [raw], [HN 47002513](https://news.ycombinator.com/item?id=47002513); asciiflow: "Great time saver" for Markdown docs without images ([asciiflow #319](https://github.com/lewish/asciiflow/issues/319), 2024-09-10).
- REXPaint (recurring, mostly via roguelike community): the developer describes the hotkey-driven workflow — instant swap to the last-opened image, right-click to copy a glyph, shift/alt-click colour shifting — and live preview of UI/maps/art together [summ], [Game Developer article](https://gamedeveloper.com/design/roguelike-development-with-rexpaint) (undated, earlier than 2019). Community: "REXPaint is a great tool" — hhh, 2018-12-11 (older) [raw], [HN 18648718](https://news.ycombinator.com/item?id=18653052); the author is "active in the Roguelike Discord server". The manual is "lengthy ... covering all of its features in detail" (Kyzrati, [comment](https://news.ycombinator.com/item?id=18653521)). 2025-2026 mentions are neutral-to-positive recommendations: r/roguelikedev regulars still use it ("just use RP myself", Kyzrati, 2026-04-17 [archive]); counter: "clunky" (klik99, 2025).
- Icy Draw: "the selection tools you have in place are dope" — livejamie, 2024-07-03 [raw], [icy_tools #22](https://github.com/mkrueger/icy_tools/issues/22); "a very good newschool ANSI editor" (Durdraw author about it, 2024-01-01 [raw], [HN](https://news.ycombinator.com/item?id=38834412)).
- Moebius: "this editor is very, VERY close to what I want it to be" — iworkinpixels, 2020-09-10 [raw]; "I recommend Moebius for traditional ASCII and ANSI art." — california-og, 2026-04-08 [raw], [HN 47689864](https://news.ycombinator.com/item?id=47689864); used for "a new corporate logo that couldn't be drawn in plain ASCII" (kevin_thibedeau, 2024-01-01 [raw], [comment](https://news.ycombinator.com/item?id=38832985)).
- Durdraw: "I've been waiting for something like this." — kid64, 2024-01-01 [raw]; keyboard-first, TheDraw-like UI by design (author [HN 38830687](https://news.ycombinator.com/item?id=38830687)).
- Ascii-Motion: "I hate how much I love this tool! Just amazing." — ocodo, 2026-06-18 ([#145](https://github.com/CameronFoxly/Ascii-Motion/issues/145)); "I like the idea of the AE inspired timeline!" — CuriousFurBytes, 2026-01-31 ([#62](https://github.com/CameronFoxly/Ascii-Motion/issues/62)); community gallery: "SIMPLY AWESOME" — h3rmel, 2025-11-19 ([#21](https://github.com/CameronFoxly/Ascii-Motion/issues/21)). Maintainer responsiveness is itself a praised quality: C64 font, palette and aspect fix within a day ([#51](https://github.com/CameronFoxly/Ascii-Motion/issues/51)), 2026-10-05 export bug fixed the same day ([#163](https://github.com/CameronFoxly/Ascii-Motion/issues/163)).
- Familiar-flow qualities: "flow state ... minimal context switching" (grymmjack on pixel-editor tools, [icy_tools #58](https://github.com/mkrueger/icy_tools/issues/58)); Mac HN reviewers value "no subscription, no DRM" as a trust signal (nati0n, 2025-08-27 [raw], [comment](https://news.ycombinator.com/item?id=45040640)).
- Aseprite as an explicit reference point: not found in any ASCII-editor feedback I read. Pixel-editor references that do appear: Grafx2 (grymmjack, 2025), Piskel ("the wonderful Piskel 2D sprite drawing tool", ArtWomb, 2018-12-11 older [raw]), After Effects (Ascii-Motion maintainer, 2026-10-06).

### Inferences
- What people call "elegant/a joy": native feel and speed (no web latency), one clear mental model, shortcuts, predictable undo, no accounts/subscription, clean plain-text output, and visible author care. This transfers to an Aseprite-like desktop app, but the explicit "Aseprite" comparison is my inference, not a quoted user demand.
- Loyalty is to people as much as to products (REXPaint's author on Discord, Monodraw's developer answering in every HN thread, Ascii-Motion's maintainer fixing in hours).

### Gaps
- No Steam/Flathub/Product Hunt praise corpus; App Store reviews are only ~10 and old.
- I could not verify an explicit "Aseprite-like timeline" request from any ASCII artist.

---

## 4. User segments and how their needs differ

### Takeaway
Seven segments show up. The ANSI scene is small, conservative and format-strict; roguelike/game developers are the most loyal and underserved on macOS/Linux; developers documenting code are the biggest paying audience but are not artists; creative-coder/motion users and terminal-tool authors are the growth segments and the ones most poorly served by animation tooling.

### Cited Findings

| Segment | Needs seen in sources | Underserved? | Key evidence |
|---|---|---|---|
| ANSI/ASCII scene artists (16colo.rs, Blocktronics, BBS) | CP437 fidelity, SAUCE, XBIN, TheDraw/Moebius-style selection, collaboration, 16-colour discipline; wary of change | Partly (Moebius stalled, Icy Draw in rewrite) | [Moebius #157](https://github.com/blocktronics/moebius/issues/157), [#148](https://github.com/blocktronics/moebius/issues/148); "pushback from someone out there who wants to keep it 'old school'" — chairmanmow, 2026-04-25 [archive]; "even though i've always hated animated ansis" — ollipelkonen, 2020-10-21 [raw] |
| Roguelike / game developers | Fast glyph painting, layers, tilesets/fonts, engine-readable format with metadata, Mac/Linux | Yes (Windows-only REXPaint, format "not very flexible") | Sections 1A and 2; [ASCII_Art_Paint #4](https://github.com/Kirilllive/ASCII_Art_Paint/issues/4) |
| Terminal/CLI authors (logos, banners, login animations, TUI prototypes) | Truecolour + 256 + 16 export, 80-col, README/Markdown paste, playback | Partly | [Durdraw #59](https://github.com/durdraw/durdraw/issues/59); [Ascii-Motion docs](https://docs.ascii-motion.com); [ascdraw HN](https://news.ycombinator.com/item?id=48984534) |
| Developer-documentation users (diagrams in comments/RFCs) | Boxes, connectors, plain ASCII fallback, round-trip text, Linux/Windows | Yes on Linux/Windows; not an "art" segment | [HN 45037904](https://news.ycombinator.com/item?id=45037904), [HN 47001871](https://news.ycombinator.com/item?id=47001871), [MonoSketch #586](https://github.com/tuanchauict/MonoSketch/issues/586) |
| Creative coders / motion designers | Timeline, keyframes, video import, MP4/GIF/SVG/React export, scripting/MCP | Yes | [Ascii-Motion issues](https://github.com/CameronFoxly/Ascii-Motion/issues); Oxide's use of Monodraw for "ASCII assets / animations" ([comment](https://news.ycombinator.com/item?id=45043792)) |
| Social/Discord/Reddit posters | Copy-paste that survives monospace rendering; image-to-text conversion | Evidence thin | [r/ANSIart jpg-to-ANSI post](https://www.reddit.com/r/ANSIart/comments/1omjrpx/convert_jpg_to_ansi_and_save_in_ans_file/) [archive] |
| Educators / kids / hobby game makers | Approachable UI, tablet use | Evidence thin | [kaddar (iPad)](https://news.ycombinator.com/item?id=47315335), ["high school girls" project](https://www.reddit.com/r/ANSIart/comments/1k8z2fe/1st_look_of_what_my_ansi_art_and_game_editor/) [archive] |

- Scene: "They showed around 30 ANSI art packs published for the year 2023." — indyjoenz, 2024-01-01 [raw], [HN 38830754](https://news.ycombinator.com/item?id=38830754): the scene is small. Another scene voice: a Durdraw HN reader asks "what use is that sort of thing nowadays?" — sgbeal, 2024-01-01 [raw], and the author answers: art scene, README art, "good creative fun". Demoscene use: ANSI editors were "used for almost all graphics" in a 2022 PC demo — viler, 2022-08-10 [raw], [HN 32409757](https://news.ycombinator.com/item?id=32409757).
- Scene gate-keeping and format discourse: SAUCE "doesn't really work for describing ... Utf-8, 256 color or RGB ANSI art" — icecheese, 2025-07-31 [raw], [HN 44742761](https://news.ycombinator.com/item?id=44742761); a Moebius maintainer-side reply that TheDraw fonts "serve no purpose" ([Moebius #101](https://github.com/blocktronics/moebius/issues/101), 2020).
- Game developers: "i was going to use this ascii art editor for my roguelike game" ([ASCII Art Paint #4](https://github.com/Kirilllive/ASCII_Art_Paint/issues/4), 2024-04-06); "my current project uses rex files" (klik99, 2025-08-29 [raw], [comment](https://news.ycombinator.com/item?id=45066694)); Cogmind and Caves of Qud style artwork still made with REXPaint (r/cavesofqud 2026-08-07 and r/graphic_design 2026-07-06 mentions [archive]); pixel-game sprites from ANSI (pengaru, 2024-01-01 [raw], [comment](https://news.ycombinator.com/item?id=38833356)); an educator project: "My high school girls will be using this to make their upcoming adventure game" — Vast_Brother6798, 2025-04-27 [archive], [r/ANSIart](https://www.reddit.com/r/ANSIart/comments/1k8z2fe/1st_look_of_what_my_ansi_art_and_game_editor/).
- Terminal authors: "I use durdraw -p to play a file when I log into my machine" — [Durdraw #59](https://github.com/durdraw/durdraw/issues/59), 2024-05-15 (feature "wait x" implemented in 0.27); a terminal-game author says "Also no really good modern ANSI editors out there." — tronster, 2025-07-18 [raw], [HN 44603713](https://news.ycombinator.com/item?id=44603713) (the clearest single demand quote); TUI wireframing and diagrams for LLMs ([ascdraw](https://news.ycombinator.com/item?id=49019003), 2026-07-23 [raw]).
- Developer-docs: "ASCII assets" and "login banners", "code comments" use cases dominate Monodraw HN; MonoSketch got 876 points on HN (2026-02-13) and Monodraw 605 and 996 points (2025-08-27, 2024-03-09, titles per Algolia): attention is large, [HN 47001871](https://news.ycombinator.com/item?id=47001871).
- Creative coders: Oxide uses Monodraw for ASCII assets/animations (benjaminleonard, above); "A terminal weather app with ASCII animations" got 266 points (2026-02-19, [HN 47076659](https://news.ycombinator.com/item?id=47076659), title only), "Open-source React UI library for ASCII animations" (2026-02-17, [HN 47042761](https://news.ycombinator.com/item?id=47042761)); Ascii-Motion's export list targets React and TUI frameworks.
- Hobbyist retro/PETSCII: "PETSCII (C64 font) is widely recognised in the C64 demoscene" — og2t, 2025-12-02 ([Ascii-Motion #51](https://github.com/CameronFoxly/Ascii-Motion/issues/51)); hobbyist DOS-game maker drawing on an iPad built a web app because nothing fit (kaddar, 2026-03-09 [raw], [HN 47315335](https://news.ycombinator.com/item?id=47315335)).
- Social/Discord: only indirect evidence: "millions of social media content creators" as a possible audience for Unicode/emoji (tsewama, 2025-08-27 [raw]); Discord monospace support threads exist ([snippet only](https://support.discord.com/hc/vi/community/posts/13131718018071-Monospaced-font-isn-t-fully-monospaced), date unknown).

### Inferences
- Most under-served combination: motion/creative-coding users who want a real timeline and video/GIF export plus true colour on desktop; and roguelike/game developers on macOS/Linux needing a REXPaint-class workflow with an open, richer file format.
- The scene segment is culturally resistant to novelty (animations, filters, new colour depth); a new tool should not require scene approval to succeed, but should keep CP437/XBIN/SAUCE import-export for credibility.
- Developer-docs is a large attention pool but a different product (connectors, auto-layout); a glyph-art editor should not chase it.

### Gaps
- No survey data; segment sizes are unknown. Educators/kids and social-media posters rest on one or two anecdotes.
- r/asciiart, r/ASCII, r/unixporn and Mastodon were not sampled.

---

## 5. Reactions to showcase posts: what makes people try or reject a new editor

### Takeaway
The recurring first questions are platform, price/licence (free or open source), export formats, and "how does it compare to X". People adopt on three triggers: native/fast feel, free or one-time price with open output, and instant access (browser). They reject on platform mismatch, missing export (.ans, plain ASCII, colour), missing layers/cp437, proprietary formats, and cultural purism.

### Cited Findings
- Platform: Monodraw 2025 thread (above) is dominated by Linux/Windows asks; Durdraw 2024: "Is animation supported? Any plans for Android support?" — kid64 [raw]; "Windows version in the future?" — SirFatty. `very frequent`.
- Price/licence/open source: "how does this compare to asciiflow.com which is free and open-source?" — nikolayasdf123, 2025-08-27 [raw], [comment](https://news.ycombinator.com/item?id=45038080); AsciiSketch: "Is this FOSS?" — prabal97, 2026-01-13 [raw], [comment](https://news.ycombinator.com/item?id=46609766); "Mono draw is in maintenance mode and non-free." (Apreche, 2026-02-13) presented as a reason to prefer MonoSketch. `very frequent`.
- Export formats: "No export option for .ans?" — d_Composer on a new browser editor, r/ANSIart, 2026-05-25 [archive], [thread](https://www.reddit.com/r/ANSIart/comments/1tmz8zw/browserbased_textmode_editor_with_optional/); "export to text with escape sequences for the colors" (Monodraw 2025); "Can i export to some kind of colored text file with it?" — axredneck on Playscii, 2020-01-13 (older) [summ], [GamingOnLinux](https://www.gamingonlinux.com/2020/01/if-you-want-to-make-some-ascii-art-animations-and-games-check-out-playscii); MonoSketch creator: "feedback around export visibility" (2026-02-14 [raw], [comment](https://news.ycombinator.com/item?id=47011249)); lemontheme could not find how to copy the drawing (2026-02-13 [raw]). `very frequent`.
- Feature parity checks: "What is the current feature parity with REXPaint?" — Sathandi, r/textmode, 2026-05-25 [archive], [thread](https://www.reddit.com/r/textmode/comments/1tmu4vl/browserbased_textmode_editor_with_optional/); "no layers, no cp437, no ansi" (r/roguelikedev 2026-04-18 [archive]). `recurring`.
- Basic drawing ergonomics are scrutinised: "How does one erase the drawings made with the pencil tool?" (prabal97, 2026-01-13 [raw]); drag-to-paint characters ("click and drag across the canvas", mynti, 2025-07-23 [raw], [glypheditor HN](https://news.ycombinator.com/item?id=44657811)); eraser missing (reconnecting, 2026-03-09 [raw], [HN 47316240](https://news.ycombinator.com/item?id=47315676)).
- Demo and docs expectations: "If you can record some gif and embed it in the README.md, it'd be better" — dmsehuang, 2026-07-23 [raw], [ascdraw HN](https://news.ycombinator.com/item?id=49017003); ascii-draw users ask for a help page (above). `recurring`.
- Familiarity as a draw: "Same UI makes it an easy road replacement" (ynac); "Icy Draw should be a bit more like moebius/pablo draw" (above).
- Skepticism toward AI-built tools: AsciiSketch's author disclosed "CC + minor tweaks by hand" and commenters spotted glitches caused by it ("backslashes in your circles mixed up", dandersch, 2026-01-14 [raw], [comment](https://news.ycombinator.com/item?id=46610511)); another commenter judged a tool's sample schematic "AI-generated hallucination" (SAI_Peregrinus, 2026-02-13 [raw]); a craft-values comment: "Everything generated or thought cheaply generated on whims" — arghgh, 2025-08-27 [raw], [comment](https://news.ycombinator.com/item?id=45038545). `recurring` but small.
- Terminology purism on HN: "ASCII doesn't contain box-drawing characters or arrows." — Sharlin, 2026-02-13 [raw], [comment](https://news.ycombinator.com/item?id=47002443) (tangential, signals that naming claims invite pushback); saulpw: "ASCII-only art is a relic like trigraphs." (2023-12-28 [raw], [HN 38796383](https://news.ycombinator.com/item?id=38796383)).
- Competition glut: readers note many similar tools posted in the same weeks (johnisgood, 2025-08-27 [raw], [comment](https://news.ycombinator.com/item?id=45041371); smusamashah lists five web alternatives, 2026-02-13 [raw], [comment](https://news.ycombinator.com/item?id=47003781)). At least 9 editors were launched or resurfaced between mid-2025 and mid-2026: Ascii-Motion, MonoSketch (HN 2026-02), [AsciiSketch](https://news.ycombinator.com/item?id=46609389), [text0wnz](https://www.reddit.com/r/ANSIart/comments/1ok861d/try_my_new_webbased_editor/) [archive], [ascdraw](https://news.ycombinator.com/item?id=48984534), [Perkins](https://news.ycombinator.com/item?id=48082576), [Yuzudraw](https://news.ycombinator.com/item?id=47414536), [kaddar's textmode web app](https://news.ycombinator.com/item?id=47315335), and a 2026-05 browser editor with layers, fonts and multiplayer [archive]. Free browser editors are commoditised.
- Cultural gate: "you can always expect some sort of pushback from someone ... who wants to keep it 'old school'" — chairmanmow, 2026-04-25 [archive], [thread](https://www.reddit.com/r/ANSIart/comments/1sv076v/would_anyone_be_interested_in_a_tool_that_allows/).

### Inferences
- Before launch, publish: platform list, price/licence, file formats (including .ans/.xp/.txt/.png/.gif), a short GIF of the timeline and the glyph editor, and a feature-parity table against REXPaint/Moebius/Icy Draw; these answer the questions showcase posts always get.
- Because new web editors appear weekly, the credible differentiators are those the free browser tools lack: live glyph/font editing, timeline with lossless GIF, desktop performance, true colour with fallbacks.

### Gaps
- Reddit comment sections for most showcase posts could not be read in full; PullPush was rate-limited, so r/ANSIart and r/ASCII coverage is partial and quotes are archive-only.
- No Product Hunt or itch.io comment data.

---

## 6. Willingness to pay

### Takeaway
There is real but modest willingness to pay for polish: Monodraw at $9.99 one-time is repeatedly called a bargain and subscription-free is a selling point; yet its developer says "the financials didn't work out", and free competitors anchor expectations. The only freemium art-animation tool found (Ascii-Motion, $5/month for cloud storage) has at least one paying user. No usable evidence on itch.io pay-what-you-want or on Aseprite's niche pricing.

### Cited Findings
- Monodraw price and sentiment (very frequent): perpetual licence "$9.99" (endymion-light, 2025-08-27 [raw], [comment](https://news.ycombinator.com/item?id=45037951)); "If I could change one thing, I would make it more expensive." — jonpalmisc, 2025-08-27 [raw], [comment](https://news.ycombinator.com/item?id=45038645); "best $10 I've ever spent" (neilpanchal, 2022); "I felt comfortable purchasing because it wasn't a subscription." — nati0n, 2025-08-27 [raw]; "Is non-subscription a feature?" — alophawen, 2022-07-18 [raw], [comment](https://news.ycombinator.com/item?id=32137544), with the 2022 story titled as "a non-subscription ... editor" (145 points).
- Latent demand for a paid cross-platform version: "I'd pay the 10$ instantly if it get's linux support." — pablo1, 2022-07-18 [raw], [comment](https://news.ycombinator.com/item?id=32138135); "I know I'd pay € for it." (Windows) — trevvr, 2022-07-18 [raw]; "Would be a buyer for sure." — ezekg, 2025-08-27 [raw], [comment](https://news.ycombinator.com/item?id=45040235). Stated intent, not purchases.
- Evidence the niche is hard to monetise: Monodraw's developer: "the financials didn't work out" so he returned to a job — milen, 2025-08-27 [raw], [comment](https://news.ycombinator.com/item?id=45038231); a commenter argues there are "even fewer customers who are willing to pay for ASCII/TUI tools" — leohart, 2025-08-27 [raw], [comment](https://news.ycombinator.com/item?id=45042392) (opinion). The developer stresses "no activation, no DRM, no subscription, no fine print" — milen, 2025-08-27 [raw], [comment](https://news.ycombinator.com/item?id=45041069).
- Free anchors: asciiflow (free, MIT), MonoSketch (FOSS), AsciiSketch (free), Moebius/Icy Draw (Apache-2.0), REXPaint (free of charge per [its page](https://www.gridsagegames.com/rexpaint/) [summ]). "$10? how does this compare to asciiflow.com which is free" (nikolayasdf123, above). FOSS preference: "Mono draw is ... non-free" (Apreche).
- Ascii-Motion: docs list a Free plan with "all tools" and 3 cloud projects and a Premium plan at $5/month "coming soon" for unlimited cloud storage [summ], [docs](https://docs.ascii-motion.com); but a user wrote "I am pro but it doesn't let me add more layers" on 2026-05-06 and the maintainer thanked them "for signing up for a pro account" ([#123](https://github.com/CameronFoxly/Ascii-Motion/issues/123)): the paid tier is live (docs seem stale). It uses an open-core split (premium package in a closed repo, [#92](https://github.com/CameronFoxly/Ascii-Motion/issues/92), 2026-03-13). No complaint about the subscription was found, but no mass evidence either.
- Aseprite: README states source and official binaries are under a proprietary EULA ([GitHub README](https://github.com/aseprite/aseprite)); the download page lists "Windows, macOS, Ubuntu + a Steam key" [summ], [buy page](https://www.aseprite.org/download/). No ASCII-community discussion of Aseprite's pricing found.
- Purchasing friction mentioned once: "Let me pay without 20 field form" about Monodraw's checkout (coffeemug, 2024-03-09 [summ], [HN 39651796](https://news.ycombinator.com/item?id=39654373)).

### Inferences
- A one-time price in the $10-20 range for a polished desktop tool is consistent with sentiment, but plan for a small market: the single data point on Monodraw suggests a solo paid ASCII tool does not fund full-time work (n=1).
- A free tier or open file formats with a paid editor (Aseprite-style, "pay for convenience/support") fits the FOSS-leaning audience better than a subscription; a subscription is explicitly disliked by this audience.

### Gaps
- Nothing on itch.io pay-what-you-want revenue or comment behaviour (Cloudflare blocked).
- No conversion numbers for Monodraw, Ascii-Motion Pro or Aseprite in this niche.
- Aseprite's price was not retrieved from a source.

---

## 7. Pain points specific to ASCII animation

### Takeaway
Animation is where the tooling is thinnest: classic editors have none or a limited frame model, the scene is ambivalent, and the new web timeline tools hit performance ceilings and UX friction. Users want frame/keyframe control with timing, layers per frame, video import, and exports (GIF/MP4/ANSI animation/asciicast) that preserve colour and font.

### Cited Findings
- Origin of Durdraw: "found it incredibly tedious" to animate ASCII with PabloDraw and Photoshop — indyjoenz, 2024-01-01 [raw], [HN 38830967](https://news.ycombinator.com/item?id=38830967). `once` but explicit.
- Scene ambivalence: "even though i've always hated animated ansis" — ollipelkonen (who still added animation to a Moebius fork), 2020-10-21 [raw], [Moebius #148](https://github.com/blocktronics/moebius/issues/148) (older); Durdraw's author notes "a different philosophy on animation" than Icy Draw (2024-01-01 [raw]), i.e. per-frame delays and FPS control versus traditional ansimation files.
- REXPaint: no native animation, workarounds with layers [summ], [Game Developer article](https://gamedeveloper.com/design/roguelike-development-with-rexpaint).
- Icy Draw ships an animation engine with GIF, Asciicast and (0.5.0, 2025-12-24) AV1 export; the author is "researching how to sanely support H256 without making the binary 50MB bigger" [archive], [r/ANSIart](https://www.reddit.com/r/ANSIart/comments/1pug22v/icy_draw_050/): shows the cost of bundling video encoders in a desktop binary.
- Ascii-Motion (web, After-Effects-style): timeline and keyframes arrived in v2.0.0 on 2026-02-17 after a user ask for layers on frames; follow-ups show timeline friction — undo bug with timeline ([#8](https://github.com/CameronFoxly/Ascii-Motion/issues/8), 2025-09-25), tabbable duration fields ([#3](https://github.com/CameronFoxly/Ascii-Motion/issues/3), [#14](https://github.com/CameronFoxly/Ascii-Motion/issues/14)), "new layers: first frame" ([#166](https://github.com/CameronFoxly/Ascii-Motion/issues/166), 2026-10-06), J/K keyframe navigation and auto-select ([#167](https://github.com/CameronFoxly/Ascii-Motion/issues/167), fixed the same day), layer-group keyframes ([#162](https://github.com/CameronFoxly/Ascii-Motion/issues/162)).
- Performance and memory ceilings: canvas size capped because at the current limit "full frames of character content" lose 60 fps for UI and playback; 300-frame video cap removed but memory "has to be held in the browser" for real-time playback (maintainer, 2026-02-19 and 2026-03-23; [#69](https://github.com/CameronFoxly/Ascii-Motion/issues/69), [#96](https://github.com/CameronFoxly/Ascii-Motion/issues/96)). A desktop app can avoid this class of limit.
- Export friction: all exports ignored the chosen font family until 2026-10-05 ([#163](https://github.com/CameronFoxly/Ascii-Motion/issues/163)); GIF is not listed among Ascii-Motion's documented export formats (docs list raster with transparency, SVG, MP4, WebM, HTML, JSON, React, TUI components, ANSI) [summ], [docs](https://docs.ascii-motion.com); "standard ansimation file with broad support" request still open ([#37](https://github.com/CameronFoxly/Ascii-Motion/issues/37)); another new editor saves only a proprietary format, PNG and GIF (reply "No export option for .ans?", 2026-05-25 [archive]).
- Terminal playback needs: holding the last frame / delays ([Durdraw #59](https://github.com/durdraw/durdraw/issues/59)); "optional clear" so the animation stays on screen; Durdraw's own .dur format is gzipped JSON with FPS and per-frame delay (author, [HN 38830958](https://news.ycombinator.com/item?id=38830958)).
- Demand signals for ASCII animation as a visual style: Oxide uses Monodraw-made ASCII animations on its site (benjaminleonard, 2025-08-27 [raw]; a reader replied "That animated ascii art on your site is really cool", ciaranmca [raw]); ASCII weather-app HN hit (266 points, 2026-02-19, title only).
- GIF-specific evidence: README GIF demos are expected by readers (dmsehuang, above). No source mentions lossless GIF, colour-quantisation damage to 24-bit text art, or exact file-size targets.

### Inferences
- A real timeline (frames with per-frame delay, layers per frame, onion skin, scrubbing, J/K-style keyframe keys) is a documented gap in desktop tools; the web competitor shows what users ask for next (keyframes, per-layer tweening, long video import) and where it breaks (memory, 60 fps, exports ignoring fonts).
- GIF's 256-colour limit versus 24-bit text art is not discussed by users in my sources; "lossless GIF" is therefore a hypothesis about a latent pain, not a documented demand. Export fidelity bugs (font ignored) are documented.

### Gaps
- No Reddit/Discord evidence about GIF vs MP4 for social posting.
- No data on animation workflows in REXPaint community (forum inaccessible).
- Aewan and `aaa` appear in search snippets as terminal animation tools but no user feedback was found.

---

## 8. Pain points specific to fonts, typography, cell aspect ratio and copy/paste fidelity

### Takeaway
Text art is a pairing of glyphs and a font; users meet this as breakage (lines not joining, missing box characters, proportional or italic fonts, wrong width), as a creative lever (custom fonts, tilesets, C64/VGA looks), and as an interoperability tax (CP437 vs UTF-8, 80 columns, line endings). Cell aspect ratio matters and is currently handled by manual hacks.

### Cited Findings

#### Breakage when fonts differ (recurring)
- Needing a specific font so box lines join: "otherwise lines wouldn't line up correctly" — aaronius on MonoSketch, 2025-08-27 [raw], [comment](https://news.ycombinator.com/item?id=45038327); MonoSketch export with Fira Code from Google Fonts lacked box-drawing glyphs ([#374](https://github.com/tuanchauict/MonoSketch/issues/374), 2023-03-27).
- Rendering context breaks art: "plain-text email is rendered in proportional fonts which don't work for ASCII art" — b5, 2023-12-28 [raw], [HN 38794155](https://news.ycombinator.com/item?id=38794155); "If somebody (a color theme) uses italic text for comments, ASCII arts breaks." — ReleaseCandidat, 2023-12-28 [raw], [HN 38796984](https://news.ycombinator.com/item?id=38796984); "How does one make sure their console can display all the necessary characters?" — tasuki, 2025-08-27 [raw], [comment](https://news.ycombinator.com/item?id=45044203). Discord monospace inconsistencies exist in Discord's own support threads (titles "don't get rid of the monospace font", "Monospaced font isn't fully monospaced?") [snippet], [example](https://support.discord.com/hc/vi/community/posts/13131718018071-Monospaced-font-isn-t-fully-monospaced).
- Fallback fonts in a GTK app wrecked non-ASCII glyphs (ascii-draw #72, #30, above).
- Variable widths: Unicode "brings its own set of challenges ... also variable character widths" — adityaathalye, 2023-12-28 [raw], [HN 38797309](https://news.ycombinator.com/item?id=38797309); CJK double width ([asciiflow #85](https://github.com/lewish/asciiflow/issues/85), open since 2017, still referenced).
- Export naming confusion: "ASCII" vs "ASCII extended" actually emitted UTF-8 box characters (staplung, 2025-08-27 [raw], [comment](https://news.ycombinator.com/item?id=45039883)); renamed "ASCII Basic/Extended" with "+" corners (numpad0, 2025-08-28 [raw]).

#### Cell aspect ratio (once to recurring)
- Ascii-Motion maintainer: "the C64 character aspect ratio is wider than modern fonts"; workaround of "increase the character spacing in the canvas to about 1.65x", with automatic aspect-ratio detection planned later — [#51](https://github.com/CameronFoxly/Ascii-Motion/issues/51), 2025-12-02 [raw].
- VGA history: cell shapes vary; "An 8x8 font wouldn't look square in that graphics mode." — duskwuff, 2025-08-18 [raw], [HN 44943560](https://news.ycombinator.com/item?id=44943560); "There are many aspect ratios of fixed width fonts" — Aardwolf, 2025-08-18 [raw].
- Ascii-Motion canvas font size cannot go below 8 px (eduardconstantin, 2026-02-19, [#69](https://github.com/CameronFoxly/Ascii-Motion/issues/69)).

#### Wanting a specific retro or custom font (recurring)
- "The problem? You can't change the font!" is the stated reason for MoebiusXBIN [summ], [blog](https://blog.glyphdrawing.club/moebiusxbin-ascii-and-text-mode-art-editor-with-custom-font-support/); HN reaction: "The TES-SYMB5 font seems to be quite something." — msephton, 2025-07-30 [raw], [HN 44733742](https://news.ycombinator.com/item?id=44734099); XBIN praised because it "is based on what a real VGA chip can do" (jlundberg, 2025-07-30 [raw]).
- Font advice in the 16colo.rs thread: "Also look for the Perfect DOS VGA 437 font." — ilaksh, 2025-07-27 [raw]; "I would suggest this range of fonts over Perfect DOS VGA 437" (int10h's Oldschool PC Fonts) — LocalH [raw]; Durdraw's alternative: it converts CP437 to UTF-8 so "you don't need a custom font" — icecheese, 2025-07-27 [raw], [HN 44665816](https://news.ycombinator.com/item?id=44702760).
- Ascii-Motion added IBM VGA 9x14, DOS ISO9 and C64 fonts after one request (2025-12-02).
- Icy Draw: author claims "full TDF support (even creating new ones), BitFont creation" (r/ANSIart, 2025-01-18 [archive]) and in 0.5.0 reworked the bitfont editor using "fontraption ideas"; Moebius declined TheDraw fonts in 2020.
- Mixed tilesets on one canvas: Antistyl (above, 2026-05-10 [archive]).
- Game-dev tile fonts: REXPaint's strengths and the klik99 criticism of format flexibility; a Playscii user says "It supports multiple character sets" — Liam Squires-Hand, 2020-01-13 (older) [summ], [GamingOnLinux](https://www.gamingonlinux.com/2020/01/if-you-want-to-make-some-ascii-art-animations-and-games-check-out-playscii).

#### Copy-as-text surviving other apps (recurring)
- Praised when it works: Monodraw clipboard export that re-imports (randomgermanguy, above) and "Easy to copy a selection into another app" (App Store review, 2022-02-21 [summ], [reviews page](https://apps.apple.com/us/app/monodraw/id920404675?see-all=reviews)).
- Fails when it does not: ANSI file shows 6 rows instead of 29 in macOS terminal (Moebius #215 / PabloDraw #70); Durdraw assumes 80 columns; "ASCII on website never appears with correct spacing" — joshstrange, 2024-03-09 [summ], [HN 39651796](https://news.ycombinator.com/item?id=39658331); plain-ASCII mode requested because Unicode box characters fail in plain-text email, terminals and some Markdown renderers (asciiflow maintainer, 2026-02-14).
- Compatibility choices users must make: CP437 vs UTF-8 (tracker1: "Being able to mark files as UTF8 or CP437" — [Moebius #160](https://github.com/blocktronics/moebius/issues/160), 2023-01-09 [raw]); "SAUCE ... doesn't really work for ... Utf-8, 256 color or RGB" (icecheese, above).

### Inferences
- A live glyph/font editor plus a per-document font with automatic cell aspect ratio solves documented hacks (1.65x spacing, fonts missing box glyphs, custom XBIN fonts). Exports should embed or reference the font and warn when the target (Discord/Reddit/email/terminal) will not render it identically.
- Offering an "export as text" mode with selectable charset (CP437/UTF-8/ASCII-safe), column width and line-ending policy tackles a list of open, multi-year bugs in Moebius, PabloDraw and Durdraw.

### Gaps
- No direct Reddit/Discord complaint threads on pasted art breaking were retrieved, only support-forum titles and HN commentary.
- No quantitative evidence on how often users switch fonts per piece.
- Playscii's character-set and font handling feedback was not accessible.
