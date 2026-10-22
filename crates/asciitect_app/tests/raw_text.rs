//! No visible text is spelled out in the program: every one goes through a key of
//! `asciitect_text`. This reads the source of the app and flags each string literal that holds a
//! word.
//!
//! A string that is not a visible text (a file extension, a stable identifier) carries
//! `text-ok` in the `//` comment that ends its line, or in a comment line right above it.

use std::fs;
use std::path::{Path, PathBuf};

/// One flagged string literal.
#[derive(Debug, PartialEq, Eq)]
struct Flag {
    line: usize,
    text: String,
}

/// Calls whose string arguments are never shown: identifiers, messages for developers, build
/// inputs. A literal anywhere inside the parentheses of one of them is left alone.
fn is_exempt_call(path: &str) -> bool {
    const EXACT: &[&str] = &[
        "id_salt",
        "expect",
        "panic!",
        "unreachable!",
        "env!",
        "include_bytes!",
        "include_str!",
    ];
    EXACT.contains(&path)
        || path.ends_with("Id::new")
        || path.starts_with("assert")
        || path.starts_with("debug_assert")
        || path.starts_with("log::")
}

/// Whether `text` (what follows an opening `{`) starts a `{...}` placeholder of a format string:
/// a name or a number, then maybe `:` and a format spec, then `}`. Returns the length of the
/// placeholder after the `{`. A brace that opens no such placeholder is a plain character.
fn placeholder_len(text: &[char]) -> Option<usize> {
    let end = text.iter().position(|&c| c == '}')?;
    let inside = &text[..end];
    let name_len = inside
        .iter()
        .position(|&c| c == ':')
        .unwrap_or(inside.len());
    let is_name = inside[..name_len]
        .iter()
        .all(|c| c.is_alphanumeric() || *c == '_');
    let spec_is_plain = inside[name_len..].iter().all(|&c| c != '{');
    (is_name && spec_is_plain).then_some(end + 1)
}

/// Whether the content of a literal can be read by a person: it has a letter once the escapes
/// and the `{...}` placeholders of a format string are taken out (a raw string has no escapes).
/// `{{` and `}}` are braces to print, and a `{` that opens no placeholder is a plain character:
/// neither hides the letters around it.
fn has_words(content: &str, raw: bool) -> bool {
    let chars: Vec<char> = content.chars().collect();
    let mut i = 0;
    while i < chars.len() {
        match chars[i] {
            '\\' if !raw => {
                // An escape: `\n`, `\"`, `\u{2014}`.
                i += 1;
                if chars.get(i) == Some(&'u') && chars.get(i + 1) == Some(&'{') {
                    while i < chars.len() && chars[i] != '}' {
                        i += 1;
                    }
                }
                i += 1;
            }
            '{' if chars.get(i + 1) == Some(&'{') => i += 2,
            '}' if chars.get(i + 1) == Some(&'}') => i += 2,
            '{' => match placeholder_len(&chars[i + 1..]) {
                Some(len) => i += 1 + len,
                None => i += 1,
            },
            c if c.is_alphabetic() => return true,
            _ => i += 1,
        }
    }
    false
}

/// Whether a line is a top-level attribute that builds only for tests: `#[cfg(test)]` or
/// `#[cfg(all(test, ...))]`.
fn is_test_cfg(line: &str) -> bool {
    line == "#[cfg(test)]" || (line.starts_with("#[cfg(all(test,") && line.ends_with(")]"))
}

/// The part of a file that the check reads: everything above a test module at the top level.
fn production_part(source: &str) -> &str {
    let lines: Vec<&str> = source.split_inclusive('\n').collect();
    let mut offset = 0;
    for (i, line) in lines.iter().enumerate() {
        if is_test_cfg(line.trim_end())
            && lines
                .get(i + 1)
                .is_some_and(|next| next.starts_with("mod ") && next.trim_end().ends_with('{'))
        {
            return &source[..offset];
        }
        offset += line.len();
    }
    source
}

/// A `//` comment that carries `text-ok`.
struct Mark {
    line: usize,
    /// Whether the comment is alone on its line, so that it speaks for the line below.
    alone: bool,
}

/// Where the scanner is: what the literal under it sits inside.
struct Context {
    /// The call each open parenthesis belongs to (empty when it follows no name).
    calls: Vec<String>,
    /// Open brackets of the attribute being read, 0 outside one.
    attribute_depth: usize,
    /// The `//` comments read so far that say `text-ok`. A mark found in a literal or in a block
    /// comment is none: only a line comment, read as such, counts.
    marks: Vec<Mark>,
}

impl Context {
    /// Whether a literal starting on `line` sits where a mark speaks for it: in the comment that
    /// ends its line, or in a comment line right above it (a string that runs over several lines
    /// cannot take a comment after its start).
    fn marked_ok(&self, line: usize) -> bool {
        self.marks
            .iter()
            .any(|mark| mark.line == line || (mark.alone && mark.line + 1 == line))
    }

    /// Whether a literal starting on `line` holds a text a person reads, here.
    fn is_visible(&self, content: &str, raw: bool) -> bool {
        self.attribute_depth == 0
            && !self.calls.iter().any(|call| is_exempt_call(call))
            && has_words(content, raw)
    }
}

/// Every string literal of `source` that holds a visible text.
fn scan(source: &str) -> Vec<Flag> {
    let source = production_part(source);
    let src: Vec<char> = source.chars().collect();
    let lines: Vec<&str> = source.lines().collect();
    let mut cx = Context {
        calls: Vec::new(),
        attribute_depth: 0,
        marks: Vec::new(),
    };
    let mut flags = Vec::new();
    let mut line = 1usize;
    let mut i = 0;
    // The path (`Id::new`, `panic!`) read just before the current position.
    let mut last_path = String::new();
    while i < src.len() {
        let c = src[i];
        match c {
            '\n' => {
                line += 1;
                i += 1;
            }
            '/' if src.get(i + 1) == Some(&'/') => {
                let start = i;
                while i < src.len() && src[i] != '\n' {
                    i += 1;
                }
                if src[start..i].iter().collect::<String>().contains("text-ok") {
                    let alone = lines
                        .get(line - 1)
                        .is_some_and(|text| text.trim_start().starts_with("//"));
                    cx.marks.push(Mark { line, alone });
                }
            }
            '/' if src.get(i + 1) == Some(&'*') => {
                let mut nesting = 0;
                while i < src.len() {
                    if src[i] == '/' && src.get(i + 1) == Some(&'*') {
                        nesting += 1;
                        i += 2;
                    } else if src[i] == '*' && src.get(i + 1) == Some(&'/') {
                        nesting -= 1;
                        i += 2;
                        if nesting == 0 {
                            break;
                        }
                    } else {
                        if src[i] == '\n' {
                            line += 1;
                        }
                        i += 1;
                    }
                }
            }
            '#' if src.get(i + 1) == Some(&'[')
                || (src.get(i + 1) == Some(&'!') && src.get(i + 2) == Some(&'[')) =>
            {
                cx.attribute_depth = 1;
                i += if src[i + 1] == '[' { 2 } else { 3 };
            }
            '[' if cx.attribute_depth > 0 => {
                cx.attribute_depth += 1;
                i += 1;
            }
            ']' if cx.attribute_depth > 0 => {
                cx.attribute_depth -= 1;
                i += 1;
            }
            '(' => {
                cx.calls.push(std::mem::take(&mut last_path));
                i += 1;
            }
            ')' => {
                cx.calls.pop();
                last_path.clear();
                i += 1;
            }
            '\'' => {
                // A character literal, or a lifetime.
                if src.get(i + 1) == Some(&'\\') {
                    // Skip the escaped character (it may be the quote), then up to the closing quote.
                    i += 3;
                    while i < src.len() && src[i] != '\'' {
                        i += 1;
                    }
                    i += 1;
                } else if src.get(i + 2) == Some(&'\'') {
                    i += 3;
                } else {
                    i += 1;
                }
                last_path.clear();
            }
            '"' => {
                let start_line = line;
                let (content, next, newlines) = read_string(&src, i + 1);
                line += newlines;
                i = next;
                // The ABI of an `extern` block (`"C"`) is a name for the compiler, not a text.
                if last_path != "extern" && cx.is_visible(&content, false) {
                    flags.push(Flag {
                        line: start_line,
                        text: content,
                    });
                }
                last_path.clear();
            }
            c if c.is_alphabetic() || c == '_' => {
                let start = i;
                while i < src.len() && (src[i].is_alphanumeric() || src[i] == '_') {
                    i += 1;
                }
                let word: String = src[start..i].iter().collect();
                // A raw string: `r"..."`, `r#"..."#`, `br"..."`.
                if (word == "r" || word == "br") && matches!(src.get(i), Some('"' | '#')) {
                    let mut hashes = 0;
                    while src.get(i + hashes) == Some(&'#') {
                        hashes += 1;
                    }
                    if src.get(i + hashes) == Some(&'"') {
                        let start_line = line;
                        let (content, next, newlines) =
                            read_raw_string(&src, i + hashes + 1, hashes);
                        line += newlines;
                        i = next;
                        if cx.is_visible(&content, true) {
                            flags.push(Flag {
                                line: start_line,
                                text: content,
                            });
                        }
                        last_path.clear();
                        continue;
                    }
                }
                // Keep the path that leads to a call: `Id`, `::`, `new` read as `Id::new`.
                if last_path.ends_with("::") {
                    last_path.push_str(&word);
                } else {
                    last_path = word;
                }
                if src.get(i) == Some(&'!') {
                    last_path.push('!');
                    i += 1;
                }
            }
            ':' if src.get(i + 1) == Some(&':') && !last_path.is_empty() => {
                last_path.push_str("::");
                i += 2;
            }
            c if c.is_whitespace() => {
                i += 1;
            }
            _ => {
                last_path.clear();
                i += 1;
            }
        }
    }
    // A mark may come after the literal it speaks for, on the same line.
    flags.retain(|flag| !cx.marked_ok(flag.line));
    flags
}

/// Reads a normal string from the character after its opening quote: its content as written,
/// where it ends, and how many lines it spans.
fn read_string(src: &[char], mut i: usize) -> (String, usize, usize) {
    let mut content = String::new();
    let mut newlines = 0;
    while i < src.len() && src[i] != '"' {
        if src[i] == '\\' {
            content.push('\\');
            i += 1;
        }
        if i < src.len() {
            if src[i] == '\n' {
                newlines += 1;
            }
            content.push(src[i]);
            i += 1;
        }
    }
    (content, i + 1, newlines)
}

/// Reads a raw string from the character after its opening quote, up to a quote followed by as
/// many `#` as it opened with.
fn read_raw_string(src: &[char], mut i: usize, hashes: usize) -> (String, usize, usize) {
    let mut content = String::new();
    let mut newlines = 0;
    while i < src.len() {
        if src[i] == '"' && (1..=hashes).all(|k| src.get(i + k) == Some(&'#')) {
            return (content, i + 1 + hashes, newlines);
        }
        if src[i] == '\n' {
            newlines += 1;
        }
        content.push(src[i]);
        i += 1;
    }
    (content, i, newlines)
}

/// Whether a file holds tests only, so its strings are not read.
fn is_test_file(path: &Path) -> bool {
    let name = path.file_name().and_then(|n| n.to_str()).unwrap_or("");
    name == "tests.rs" || name == "test_fonts.rs" || name.ends_with("_tests.rs")
}

fn rust_files(dir: &Path, out: &mut Vec<PathBuf>) {
    let mut entries: Vec<PathBuf> = fs::read_dir(dir)
        .unwrap_or_else(|e| panic!("cannot read {}: {e}", dir.display()))
        .map(|entry| entry.expect("directory entry").path())
        .collect();
    entries.sort();
    for path in entries {
        if path.is_dir() {
            rust_files(&path, out);
        } else if path.extension().is_some_and(|ext| ext == "rs") {
            out.push(path);
        }
    }
}

/// The flagged strings of every file of `src`, by path relative to it.
fn flagged_files() -> Vec<(String, Vec<Flag>)> {
    let src = Path::new(env!("CARGO_MANIFEST_DIR")).join("src");
    let mut files = Vec::new();
    rust_files(&src, &mut files);
    let mut found = Vec::new();
    for path in files.iter().filter(|path| !is_test_file(path)) {
        let text = fs::read_to_string(path)
            .unwrap_or_else(|e| panic!("cannot read {}: {e}", path.display()));
        let flags = scan(text.trim_start_matches('\u{feff}'));
        if !flags.is_empty() {
            let rel = path
                .strip_prefix(&src)
                .expect("under src")
                .to_string_lossy()
                .replace('\\', "/");
            found.push((rel, flags));
        }
    }
    found
}

#[test]
fn no_raw_text_in_the_app() {
    let problems: Vec<String> = flagged_files()
        .iter()
        .flat_map(|(file, flags)| {
            flags
                .iter()
                .map(move |flag| format!("{file}:{}: {:?}", flag.line, flag.text))
        })
        .collect();
    assert!(
        problems.is_empty(),
        "visible text must go through a key of asciitect_text (or carry `text-ok`):\n{}",
        problems.join("\n")
    );
}

mod scanner {
    use super::*;

    fn texts(source: &str) -> Vec<String> {
        scan(source).into_iter().map(|flag| flag.text).collect()
    }

    #[test]
    fn flags_a_visible_label() {
        assert_eq!(
            scan("fn f() {\n    ui.label(\"Apply font\");\n}\n"),
            vec![Flag {
                line: 2,
                text: "Apply font".into()
            }]
        );
    }

    #[test]
    fn leaves_numbers_and_placeholders_alone() {
        let source = r#"
            ui.label("99");
            ui.label("{n}");
            ui.label("{name} · {ms}");
            ui.label("{fps:.decimals$}");
        "#;
        assert!(texts(source).is_empty());
    }

    #[test]
    fn ignores_comments_attributes_and_text_ok_lines() {
        let source = "// ui.label(\"in a comment\");\n\
            /* ui.label(\"in a block\"); */\n\
            #[allow(clippy::too_many_lines, reason = \"a long reason\")]\n\
            let ext = \"png\"; // text-ok\n";
        assert!(texts(source).is_empty());
    }

    #[test]
    fn ignores_the_arguments_of_exempt_calls() {
        let source = r#"
            let a = egui::Id::new("some id");
            ui.id_salt("salt");
            x.expect("has a value");
            panic!("broken here");
            unreachable!("never");
            debug_assert!(ok, "message");
            assert_eq!(a, "text");
            log::warn!("something odd");
            let b = env!("CARGO_PKG_NAME");
            let c = include_bytes!("assets/icon.png");
            let d = include_str!("assets/words.txt");
            x.expect(&format!("nested {}", "words"));
        "#;
        assert!(texts(source).is_empty());
    }

    #[test]
    fn concat_is_not_exempt() {
        assert_eq!(
            texts("let v = concat!(\"Asciitect \", env!(\"CARGO_PKG_VERSION\"));"),
            vec!["Asciitect ".to_string()]
        );
        assert!(texts("let v = concat!(\"Asciitect \", \"x\"); // text-ok").is_empty());
    }

    #[test]
    fn a_mark_counts_only_in_the_comment_that_ends_the_line() {
        // Inside a literal, even the literal that is flagged.
        assert_eq!(
            texts("ui.label(\"text-ok shown\");"),
            vec!["text-ok shown".to_string()]
        );
        assert_eq!(
            texts("ui.label(\"see // text-ok here\");"),
            vec!["see // text-ok here".to_string()]
        );
        // Inside a block comment.
        assert_eq!(
            texts("ui.label(\"Shown\"); /* text-ok */"),
            vec!["Shown".to_string()]
        );
        // In a comment after the literal, on its line.
        assert!(texts("ui.label(\"Hidden\"); // text-ok: id").is_empty());
        // A trailing comment speaks for its own line only.
        assert_eq!(
            texts("let a = 1; // text-ok\nlet b = \"Shown\";\n"),
            vec!["Shown".to_string()]
        );
        // A comment alone on the line above speaks for the line below.
        assert!(texts("// text-ok: id\nlet b = \"Hidden\";\n").is_empty());
    }

    #[test]
    fn escaped_and_unclosed_braces_do_not_hide_letters() {
        assert!(has_words("{{Hidden}}", false));
        assert!(!has_words("{{", false));
        assert!(has_words("{n} {{items}}", false));
        assert!(has_words("open { brace", false));
        assert!(has_words("{n} items {", false));
        assert!(has_words("{ letters", false));
        assert!(!has_words("{n}", false));
        assert!(!has_words("{}", false));
        assert!(!has_words("{0} {1:>5}", false));
        assert!(!has_words("{fps:.decimals$}", false));
        assert!(!has_words("{{}}", false));
        assert!(!has_words("{n}\\n", false));
    }

    #[test]
    fn a_comment_line_right_above_marks_a_multi_line_string() {
        let marked = "// text-ok: command line\nlet a = \"first line\n\\n second\";\n";
        assert!(texts(marked).is_empty());
        let far = "// text-ok\n\nlet a = \"first\";\n";
        assert_eq!(texts(far), vec!["first".to_string()]);
        let code = "let b = 1; // text-ok\nlet a = \"first\";\n";
        assert_eq!(texts(code), vec!["first".to_string()]);
    }

    #[test]
    fn leaves_the_abi_of_an_extern_block_alone() {
        assert!(texts("extern \"C\" {\n    fn f();\n}\n").is_empty());
        assert!(texts("pub extern \"system\" fn f() {}\n").is_empty());
    }

    #[test]
    fn a_literal_after_an_exempt_call_is_flagged_again() {
        let source = "x.expect(\"fine\"); ui.label(\"Shown\");";
        assert_eq!(texts(source), vec!["Shown".to_string()]);
    }

    #[test]
    fn reads_raw_strings_escapes_and_lifetimes() {
        let source = "fn f<'a>(x: &'a str) {\n\
            ui.label(r\"Raw text\");\n\
            ui.label(r#\"Has \"quotes\" inside\"#);\n\
            ui.label(\"Say \\\"hi\\\"\");\n\
            let q = '\"'; let n = '\\n';\n\
            ui.label(\"After chars\");\n\
            }\n";
        assert_eq!(
            texts(source),
            vec![
                "Raw text".to_string(),
                "Has \"quotes\" inside".to_string(),
                "Say \\\"hi\\\"".to_string(),
                "After chars".to_string(),
            ]
        );
    }

    #[test]
    fn counts_the_lines_of_a_string_that_spans_several() {
        let source = "let a = \"first\nsecond\";\nui.label(\"Third\");\n";
        let flags = scan(source);
        assert_eq!(flags.len(), 2);
        assert_eq!(flags[1].line, 3);
    }

    #[test]
    fn stops_at_the_test_module() {
        let source = "ui.label(\"Kept\");\n#[cfg(test)]\nmod tests {\n    fn t() { ui.label(\"Skipped\"); }\n}\n";
        assert_eq!(texts(source), vec!["Kept".to_string()]);
    }

    #[test]
    fn stops_at_a_test_module_behind_a_compound_cfg() {
        let source = "ui.label(\"Kept\");\n#[cfg(all(test, not(target_arch = \"wasm32\")))]\nmod tests {\n    fn t() { ui.label(\"Skipped\"); }\n}\n";
        assert_eq!(texts(source), vec!["Kept".to_string()]);
    }

    #[test]
    fn reads_on_after_an_escaped_quote_character() {
        let source = "let q = '\\''; ui.label(\"After quote\");\n";
        assert_eq!(texts(source), vec!["After quote".to_string()]);
    }

    #[test]
    fn a_raw_string_keeps_its_backslashes() {
        assert!(has_words("\\n", true));
        assert!(!has_words("\\n", false));
        assert_eq!(texts("ui.label(r\"\\n\");"), vec!["\\n".to_string()]);
    }

    #[test]
    fn keeps_reading_after_a_test_only_declaration() {
        let source = "#[cfg(test)]\nmod test_fonts;\nui.label(\"Still read\");\n";
        assert_eq!(texts(source), vec!["Still read".to_string()]);
    }

    #[test]
    fn skips_the_files_that_hold_tests() {
        assert!(is_test_file(Path::new("src/recovery/tests.rs")));
        assert!(is_test_file(Path::new("src/recovery/concurrency_tests.rs")));
        assert!(is_test_file(Path::new("src/test_fonts.rs")));
        assert!(!is_test_file(Path::new("src/dialogs.rs")));
    }
}
