// The user-facing changelog: changelog.json (EN + FR, newest first) is the single source;
// CHANGELOG.md (English) and the release notes the program shows (Help, What's new, both
// languages) are generated from it.
//   node scripts/changelog.mjs check            validate the JSON, the Cargo version and both generated files
//   node scripts/changelog.mjs write            regenerate CHANGELOG.md and the program's release notes
//   node scripts/changelog.mjs notes <version>  print the English release notes of a version
// `check` runs in verify.ps1, and build-site.ps1 refuses to publish when it fails.
import fs from 'node:fs';
import path from 'node:path';
import { fileURLToPath, pathToFileURL } from 'node:url';

const ROOT = path.resolve(path.dirname(fileURLToPath(import.meta.url)), '..');
const JSON_FILE = path.join(ROOT, 'changelog.json');
const MD_FILE = path.join(ROOT, 'CHANGELOG.md');
const CARGO_FILE = path.join(ROOT, 'Cargo.toml');
const RUST_FILE = path.join(ROOT, 'crates', 'asciitect_text', 'src', 'release_notes.rs');

const ENTRY_KEYS = new Set(['version', 'date', 'first', 'quiet', 'items']);
const ITEM_KEYS = new Set(['tag', 'en', 'fr']);
const TAG_LABELS = { new: 'New', fix: 'Fixed' };
// Mickael's rule for visible text: no long dash.
const LONG_DASH = /\u2014|\s\u2013\s/; // dash-ok: the rule itself

/** [major, minor, patch] of "X.Y.Z", or null. */
function parseVersion(text) {
  const m = /^(0|[1-9]\d*)\.(0|[1-9]\d*)\.(0|[1-9]\d*)$/.exec(text);
  return m ? m.slice(1).map(Number) : null;
}

function compareVersions(a, b) {
  for (let i = 0; i < 3; i++) if (a[i] !== b[i]) return a[i] - b[i];
  return 0;
}

function isRealDate(text) {
  if (!/^\d{4}-\d{2}-\d{2}$/.test(text)) return false;
  const d = new Date(`${text}T00:00:00Z`);
  return !Number.isNaN(d.getTime()) && d.toISOString().slice(0, 10) === text;
}

/** Every problem of the raw file text, as messages; an empty list means valid. */
export function validate(raw) {
  const errors = [];
  if (raw.charCodeAt(0) === 0xfeff) errors.push('changelog.json starts with a BOM.');
  if (raw.includes('\r')) errors.push('changelog.json has CR line endings; LF only.');
  let entries;
  try {
    entries = JSON.parse(raw.replace(/^﻿/, ''));
  } catch (e) {
    return [...errors, `changelog.json is not valid JSON: ${e.message}`];
  }
  if (!Array.isArray(entries)) return [...errors, 'changelog.json must be an array.'];
  if (entries.length === 0) errors.push('changelog.json has no entry.');

  let previous = null;
  entries.forEach((entry, index) => {
    const where = `entry ${index + 1}`;
    if (entry === null || typeof entry !== 'object' || Array.isArray(entry)) {
      errors.push(`${where} is not an object.`);
      return;
    }
    const name = typeof entry.version === 'string' ? entry.version : where;
    for (const key of Object.keys(entry)) {
      if (!ENTRY_KEYS.has(key)) errors.push(`${name}: unknown key "${key}".`);
    }
    const version = typeof entry.version === 'string' ? parseVersion(entry.version) : null;
    if (!version) errors.push(`${where}: "version" must be X.Y.Z.`);
    if (typeof entry.date !== 'string' || !isRealDate(entry.date)) {
      errors.push(`${name}: "date" must be a real YYYY-MM-DD date.`);
    }
    if ('first' in entry && entry.first !== true) errors.push(`${name}: "first" may only be true.`);
    if ('first' in entry && index !== entries.length - 1) {
      errors.push(`${name}: only the oldest entry may be "first".`);
    }
    if ('quiet' in entry && entry.quiet !== true) errors.push(`${name}: "quiet" may only be true.`);
    if (!Array.isArray(entry.items)) {
      errors.push(`${name}: "items" must be an array.`);
    } else {
      if (entry.items.length === 0 && entry.quiet !== true) {
        errors.push(`${name}: no item; a release with nothing visible says "quiet": true.`);
      }
      if (entry.items.length > 0 && entry.quiet === true) {
        errors.push(`${name}: "quiet" goes with an empty "items" only.`);
      }
      entry.items.forEach((item, i) => {
        const at = `${name}, item ${i + 1}`;
        if (item === null || typeof item !== 'object' || Array.isArray(item)) {
          errors.push(`${at} is not an object.`);
          return;
        }
        for (const key of Object.keys(item)) {
          if (!ITEM_KEYS.has(key)) errors.push(`${at}: unknown key "${key}".`);
        }
        if ('tag' in item && !(item.tag in TAG_LABELS)) errors.push(`${at}: "tag" must be "new" or "fix".`);
        for (const lang of ['en', 'fr']) {
          const text = item[lang];
          if (typeof text !== 'string' || text.trim() === '') {
            errors.push(`${at}: "${lang}" is missing or empty.`);
          } else if (LONG_DASH.test(text)) {
            errors.push(`${at}: "${lang}" has a long dash; use a comma, a colon or brackets.`);
          }
        }
      });
    }
    if (version && previous) {
      const order = compareVersions(previous.version, version);
      if (order === 0) errors.push(`${name} appears twice.`);
      else if (order < 0) errors.push(`${name} is above an older version: newest first.`);
      if (typeof entry.date === 'string' && entry.date > previous.date) {
        errors.push(`${name} is dated after the newer ${previous.name}.`);
      }
    }
    if (version) previous = { version, date: entry.date, name };
  });
  return errors;
}

/** Markdown text of an item: a lone / or \ becomes code, other Markdown characters are escaped. */
function markdown(text) {
  return text
    .split(/((?<=^|\s)[\\/](?=$|[\s.,;:!?)]))/)
    .map((part, i) => (i % 2 === 1 ? `\`${part}\`` : part.replace(/[\\`*_[\]<>]/g, '\\$&')))
    .join('');
}

function itemLines(entry) {
  if (entry.items.length === 0) return ['_No visible change._'];
  return entry.items.map((item) => {
    const label = item.tag ? `**${TAG_LABELS[item.tag]}** · ` : '';
    return `- ${label}${markdown(item.en)}`;
  });
}

/** CHANGELOG.md from valid entries. */
export function render(entries) {
  const sections = entries.map((entry) => [`## ${entry.version} · ${entry.date}`, '', ...itemLines(entry)].join('\n'));
  return `# Changelog\n\n${sections.join('\n\n')}\n`;
}

/** A Rust string literal of `text`: quotes, backslashes and control characters escaped. */
function rustString(text) {
  const escaped = text
    .replace(/[\\"]/g, '\\$&')
    .replace(/[\u0000-\u001f\u007f]/g, (c) => `\\u{${c.charCodeAt(0).toString(16)}}`);
  return `"${escaped}"`;
}

const RUST_TAGS = { new: 'Some(ReleaseTag::New)', fix: 'Some(ReleaseTag::Fixed)' };

/** The release notes of the program (crates/asciitect_text/src/release_notes.rs) from valid entries. */
export function renderRust(entries) {
  const lines = [
    '//! Generated by scripts/changelog.mjs from changelog.json: do not edit, run',
    '//! `node scripts/changelog.mjs write`.',
    '',
    'use crate::release::{Release, ReleaseItem, ReleaseTag};',
    '',
    '/// Every release, newest first. Kept as written: `cargo fmt` must not make it differ from',
    '/// what `check` compares it to.',
    '#[rustfmt::skip]',
    'pub(crate) const RELEASES: &[Release] = &[',
  ];
  for (const entry of entries) {
    lines.push('    Release {');
    lines.push(`        version: ${rustString(entry.version)},`);
    lines.push(`        date: ${rustString(entry.date)},`);
    if (entry.items.length === 0) {
      lines.push('        items: &[],');
    } else {
      lines.push('        items: &[');
      for (const item of entry.items) {
        lines.push('            ReleaseItem {');
        lines.push(`                tag: ${item.tag ? RUST_TAGS[item.tag] : 'None'},`);
        lines.push(`                en: ${rustString(item.en)},`);
        lines.push(`                fr: ${rustString(item.fr)},`);
        lines.push('            },');
      }
      lines.push('        ],');
    }
    lines.push('    },');
  }
  lines.push('];');
  return `${lines.join('\n')}\n`;
}

/** The English release notes of one version, or null when it has no entry. */
export function notes(entries, version) {
  const entry = entries.find((e) => e.version === version);
  return entry ? `${itemLines(entry).join('\n')}\n` : null;
}

/** Problems of the project as a whole: the JSON, the Cargo version and the generated file. */
export function checkProject({ raw, cargo, md, rust }) {
  const errors = validate(raw);
  if (errors.length > 0) return errors;
  const entries = JSON.parse(raw);
  const version = /^\[workspace\.package\][^[]*?^version = "([^"]+)"/m.exec(cargo)?.[1];
  if (!version) {
    errors.push('No [workspace.package] version found in Cargo.toml.');
  } else if (!entries.some((e) => e.version === version)) {
    errors.push(`Version ${version} (Cargo.toml) has no entry in changelog.json: write it before shipping.`);
  } else if (entries[0].version !== version) {
    errors.push(`Version ${version} (Cargo.toml) is not the newest entry of changelog.json (${entries[0].version}).`);
  }
  if (md !== render(entries)) {
    errors.push('CHANGELOG.md is not up to date with changelog.json: run "node scripts/changelog.mjs write".');
  }
  if (rust !== undefined && rust !== renderRust(entries)) {
    errors.push('release_notes.rs is not up to date with changelog.json: run "node scripts/changelog.mjs write".');
  }
  return errors;
}

function readOrEmpty(file) {
  return fs.existsSync(file) ? fs.readFileSync(file, 'utf8') : '';
}

function main([command, arg]) {
  const raw = readOrEmpty(JSON_FILE);
  if (command === 'check') {
    const errors = checkProject({ raw, cargo: readOrEmpty(CARGO_FILE), md: readOrEmpty(MD_FILE), rust: readOrEmpty(RUST_FILE) });
    for (const e of errors) console.error(`changelog: ${e}`);
    return errors.length === 0 ? 0 : 1;
  }
  if (command === 'write' || command === 'notes') {
    const errors = validate(raw);
    if (errors.length > 0) {
      for (const e of errors) console.error(`changelog: ${e}`);
      return 1;
    }
    const entries = JSON.parse(raw);
    if (command === 'write') {
      fs.writeFileSync(MD_FILE, render(entries));
      fs.writeFileSync(RUST_FILE, renderRust(entries));
      return 0;
    }
    const text = notes(entries, arg);
    if (text === null) {
      console.error(`changelog: no entry for version ${arg}.`);
      return 1;
    }
    process.stdout.write(text);
    return 0;
  }
  console.error('Usage: node scripts/changelog.mjs check | write | notes <version>');
  return 2;
}

if (import.meta.url === pathToFileURL(process.argv[1]).href) process.exitCode = main(process.argv.slice(2));
