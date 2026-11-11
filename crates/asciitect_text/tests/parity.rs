//! The French table says what the English one says: the same keys, the same values shown, and
//! a French text of its own for each key. Read from the sources, so it needs no list of keys:
//! each table is a `match` per domain, and every arm `Alias::Variant … =>` is a key.
//!
//! A key missing from a table does not compile already (no catch-all arm); this test adds what
//! the compiler cannot see: a value shown in one language and not in the other, and a text left
//! in English.

use std::collections::{BTreeMap, BTreeSet};
use std::path::{Path, PathBuf};

/// Keys whose French text is rightly the English one, with the reason.
const SAME_IN_BOTH: &[(&str, &str)] = &[
    // Symbols and names that do not translate.
    ("common.rs", "CommonText::CloseMark"), // the × of a close button
    ("common.rs", "CommonText::Ok"),        // « OK » is French too
    // Words spelled the same in French.
    ("dialogs.rs", "D::Pause"),
    ("dialogs.rs", "D::Timeline"),
    ("effects.rs", "E::Amplitude"),
    ("effects.rs", "E::Direction"),
    ("effects.rs", "E::Distance"),
    ("effects.rs", "E::Saturation"),
    ("errors.rs", "MirrorAxis::Horizontal"),
    ("errors.rs", "MirrorAxis::Vertical"),
    ("file.rs", "F::FilterImages"),
    ("layer.rs", "LayerProperty::Position"),
    ("layer.rs", "LayerProperty::Rotation"),
    ("shortcuts.rs", "S::ColAction"),
    ("shortcuts.rs", "S::GroupAnimation"),
    ("shortcuts.rs", "S::ActionEllipse"),
    ("shortcuts.rs", "S::ActionLasso"),
    ("shortcuts.rs", "S::ActionRect"),
    ("tools.rs", "T::BoxDouble"),
    ("tools.rs", "T::FillTouchingShort"),
    ("tools.rs", "T::GradientRadial"),
    ("tools.rs", "T::Visible"),
    ("workshop.rs", "T::Gamma"),
    ("workshop.rs", "T::SectionImage"),
    // Names, units, formats and keys known to all.
    ("dialogs.rs", "D::AppVersion"),
    ("dialogs.rs", "D::ReleaseTitle"),
    ("dialogs.rs", "D::ExportPixels"),
    ("dialogs.rs", "D::FormatGif"),
    ("dialogs.rs", "D::FormatPng"),
    ("dialogs.rs", "D::FormatTxt"),
    ("file.rs", "F::AppName"),
    ("file.rs", "F::WindowTitle"),
    ("fonts.rs", "F::GlyphCode"),
    ("fonts.rs", "F::Pixels"),
    ("fonts.rs", "F::PixelsSuffix"),
    ("fonts.rs", "F::TabBraille"),
    ("fonts.rs", "F::TypeSizePixels"),
    ("layer.rs", "L::AxisField"),
    ("layer.rs", "L::AxisX"),
    ("layer.rs", "L::AxisY"),
    ("shortcuts.rs", "S::ModCmd"),
    ("shortcuts.rs", "S::ModCtrl"),
    ("shortcuts.rs", "S::KeyPair"),     // two keys and a slash
    ("shortcuts.rs", "S::SheetPageUp"), // the key as printed on a keyboard
    ("shortcuts.rs", "S::SheetPageDown"),
    ("shortcuts.rs", "S::NameKey"), // a name and its key
    ("shortcuts.rs", "S::KeyLeft"),
    ("shortcuts.rs", "S::KeyRight"),
    ("shortcuts.rs", "S::KeyUp"),
    ("shortcuts.rs", "S::KeyDown"),
    ("timeline.rs", "T::DurationSuffix"),
    ("timeline.rs", "T::Milliseconds"), // a number and its unit
    ("timeline.rs", "T::Rate"),         // a number alone
    ("timeline.rs", "T::LongestDuration"),
    ("timeline.rs", "T::SoloMark"),
    ("tools.rs", "T::BoxAscii"),
    ("tools.rs", "T::HexField"),
    ("tools.rs", "T::SizeLabel"),
    ("tools.rs", "T::SizePixels"),
];

/// One arm of a table: the fields its pattern binds, the placeholders of its texts and its
/// string literals.
#[derive(Debug, Default)]
struct Arm {
    fields: BTreeSet<String>,
    placeholders: BTreeSet<String>,
    literals: Vec<String>,
    has_rest: bool,
}

fn tables(lang: &str) -> PathBuf {
    Path::new(env!("CARGO_MANIFEST_DIR")).join("src").join(lang)
}

/// The leading spaces of a line.
fn indent(line: &str) -> usize {
    line.len() - line.trim_start().len()
}

/// `Alias::Variant` when the line starts an arm (a pattern, possibly one of several joined by
/// `|`), with the rest of the line after it.
fn arm_start(line: &str) -> Option<(String, &str)> {
    let trimmed = line.trim_start().trim_start_matches("| ");
    let mut chars = trimmed.char_indices();
    let (_, first) = chars.next()?;
    if !first.is_ascii_uppercase() {
        return None;
    }
    let sep = trimmed.find("::")?;
    let alias = &trimmed[..sep];
    if !alias.chars().all(|c| c.is_ascii_alphanumeric()) {
        return None;
    }
    let after = &trimmed[sep + 2..];
    let end = after
        .find(|c: char| !(c.is_ascii_alphanumeric() || c == '_'))
        .unwrap_or(after.len());
    let variant = &after[..end];
    let rest = &after[end..];
    let starts_arm = rest.contains("=>")
        || rest.trim_start().starts_with('{')
        || rest.trim_start().starts_with('(')
        || rest.trim_start().starts_with('|')
        || rest.trim().is_empty();
    (!variant.is_empty() && starts_arm && line.contains("=>") || rest.trim_start().starts_with('|'))
        .then(|| (format!("{alias}::{variant}"), rest))
}

/// The string literals of a piece of code (plain `"…"`, escapes kept as written).
fn literals(code: &str) -> Vec<String> {
    let mut out = Vec::new();
    let mut chars = code.chars().peekable();
    let mut in_comment = false;
    let mut prev = ' ';
    while let Some(c) = chars.next() {
        if in_comment {
            if c == '\n' {
                in_comment = false;
            }
            prev = c;
            continue;
        }
        if c == '/' && chars.peek() == Some(&'/') {
            in_comment = true;
            continue;
        }
        if c == '\'' && prev != '\\' {
            // A char literal: skip it whole, so a '"' inside it opens nothing.
            let mut lit = String::new();
            for d in chars.by_ref() {
                if d == '\'' && !lit.ends_with('\\') {
                    break;
                }
                lit.push(d);
                if lit.len() > 12 {
                    break; // a lifetime, not a char
                }
            }
            prev = '\'';
            continue;
        }
        if c == '"' {
            let mut lit = String::new();
            let mut escaped = false;
            for d in chars.by_ref() {
                if escaped {
                    lit.push(d);
                    escaped = false;
                } else if d == '\\' {
                    lit.push(d);
                    escaped = true;
                } else if d == '"' {
                    break;
                } else {
                    lit.push(d);
                }
            }
            out.push(lit);
        }
        prev = c;
    }
    out
}

/// The `{name}` and `{name:…}` placeholders of the literals.
fn placeholders(literals: &[String]) -> BTreeSet<String> {
    let mut out = BTreeSet::new();
    for lit in literals {
        let mut rest = lit.as_str();
        while let Some(open) = rest.find('{') {
            let escape = rest[..open].ends_with("\\u");
            rest = &rest[open + 1..];
            if escape {
                // `\u{201c}`: a character written by its code, not a value.
                continue;
            }
            if rest.starts_with('{') {
                rest = &rest[1..];
                continue;
            }
            let Some(close) = rest.find('}') else { break };
            let inner = &rest[..close];
            let name = inner.split(':').next().unwrap_or("");
            if !name.is_empty() && name.chars().all(|c| c.is_ascii_alphanumeric() || c == '_') {
                out.insert(name.to_owned());
            }
            rest = &rest[close..];
        }
    }
    out
}

/// The field names a pattern binds: `{ count, name }` or `{ property, y: true }`.
fn fields(pattern: &str) -> (BTreeSet<String>, bool) {
    let mut out = BTreeSet::new();
    let mut rest_seen = false;
    let Some(open) = pattern.find('{') else {
        return (out, false);
    };
    let Some(close) = pattern[open..].find('}') else {
        return (out, false);
    };
    for part in pattern[open + 1..open + close].split(',') {
        let part = part.trim();
        if part == ".." {
            rest_seen = true;
        } else if !part.is_empty() {
            let name = part.split(':').next().unwrap_or("").trim();
            out.insert(name.to_owned());
        }
    }
    (out, rest_seen)
}

/// Every arm of a table file, by `Alias::Variant`.
fn arms(path: &Path) -> BTreeMap<String, Arm> {
    let text = std::fs::read_to_string(path).unwrap();
    let lines: Vec<&str> = text.lines().collect();
    let mut out: BTreeMap<String, Arm> = BTreeMap::new();
    let mut i = 0;
    while i < lines.len() {
        let line = lines[i];
        if line.trim_start().starts_with("//") {
            i += 1;
            continue;
        }
        let Some((key, _)) = arm_start(line) else {
            i += 1;
            continue;
        };
        let level = indent(line);
        // The pattern runs to the `=>`, the body to the next line at this indentation or less
        // that is not a continuation.
        let mut end = i + 1;
        while end < lines.len() {
            let next = lines[end];
            let trimmed = next.trim();
            if !trimmed.is_empty()
                && indent(next) <= level
                && !trimmed.starts_with(')')
                && !trimmed.starts_with('.')
            {
                break;
            }
            end += 1;
        }
        let code = lines[i..end].join("\n");
        let arrow = code.find("=>").unwrap_or(code.len());
        let (pattern, body) = code.split_at(arrow);
        let (bound, has_rest) = fields(pattern);
        let lits = literals(body);
        let arm = out.entry(key).or_default();
        arm.fields.extend(bound);
        arm.has_rest |= has_rest;
        arm.placeholders.extend(placeholders(&lits));
        arm.literals.extend(lits);
        i += 1; // nested arms are keys too
    }
    out
}

fn domain_files() -> Vec<String> {
    let mut names: Vec<String> = std::fs::read_dir(tables("en"))
        .unwrap()
        .map(|entry| entry.unwrap().file_name().to_string_lossy().into_owned())
        .filter(|name| name.ends_with(".rs") && name != "mod.rs")
        .collect();
    names.sort();
    names
}

#[test]
fn both_tables_have_the_same_domains() {
    for name in domain_files() {
        assert!(tables("fr").join(&name).exists(), "fr/{name} is missing");
    }
}

#[test]
fn each_key_shows_the_same_values_in_both_languages() {
    let mut problems = Vec::new();
    for name in domain_files() {
        let en = arms(&tables("en").join(&name));
        let fr = arms(&tables("fr").join(&name));
        assert!(!en.is_empty(), "no arm read in en/{name}");
        for (key, english) in &en {
            let Some(french) = fr.get(key) else {
                problems.push(format!("{name}: {key} has no French arm"));
                continue;
            };
            if english.fields != french.fields {
                problems.push(format!(
                    "{name}: {key} binds {:?} / {:?}",
                    english.fields, french.fields
                ));
            }
            if french.has_rest {
                problems.push(format!("{name}: {key} hides fields behind `..` in French"));
            }
            if english.placeholders != french.placeholders {
                problems.push(format!(
                    "{name}: {key} shows {:?} in English, {:?} in French",
                    english.placeholders, french.placeholders
                ));
            }
        }
        for key in fr.keys().filter(|key| !en.contains_key(*key)) {
            problems.push(format!("{name}: {key} is only in French"));
        }
    }
    assert!(problems.is_empty(), "{}", problems.join("\n"));
}

#[test]
fn each_key_has_a_french_text_of_its_own() {
    let same: BTreeSet<(&str, &str)> = SAME_IN_BOTH.iter().copied().collect();
    let mut left = Vec::new();
    for name in domain_files() {
        let en = arms(&tables("en").join(&name));
        let fr = arms(&tables("fr").join(&name));
        for (key, english) in &en {
            let Some(french) = fr.get(key) else { continue };
            let worded = |arm: &Arm| {
                arm.literals
                    .iter()
                    .any(|l| l.chars().any(char::is_alphabetic))
            };
            if worded(english)
                && english.literals == french.literals
                && !same.contains(&(name.as_str(), key.as_str()))
            {
                left.push(format!("{name}: {key}"));
            }
        }
    }
    for (name, key) in SAME_IN_BOTH {
        let fr = arms(&tables("fr").join(name));
        let en = arms(&tables("en").join(name));
        assert!(
            fr.get(*key)
                .zip(en.get(*key))
                .is_some_and(|(f, e)| f.literals == e.literals),
            "{name}: {key} is listed as the same in both but is not, or does not exist"
        );
    }
    assert!(left.is_empty(), "left in English:\n{}", left.join("\n"));
}

#[test]
fn the_reader_sees_the_arms_it_should() {
    // A guard on the reader itself: a few keys known to carry values.
    let bars = arms(&tables("en").join("bars.rs"));
    let cut = &bars["B::CutTo"];
    assert_eq!(cut.fields, BTreeSet::from(["size".to_owned()]));
    assert_eq!(cut.placeholders, BTreeSet::from(["size".to_owned()]));
    assert!(bars.contains_key("B::Fonts"));
    let count = &bars["B::CharactersNotInFont"];
    assert_eq!(count.placeholders, BTreeSet::from(["count".to_owned()]));
}
