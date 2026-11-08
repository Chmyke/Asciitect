// Tests of changelog.mjs, run by verify.ps1 through `node --test scripts/changelog.test.mjs`.
import assert from 'node:assert/strict';
import test from 'node:test';
import { checkProject, notes, render, renderRust, validate } from './changelog.mjs';

const item = (en, fr = 'Texte.', tag = 'new') => ({ tag, en, fr });
const ENTRIES = [
  { version: '0.2.0', date: '2026-10-21', items: [item('Paste a / or a \\ here.'), item('A *star* fix.', 'Corrigé.', 'fix')] },
  { version: '0.1.1', date: '2026-10-18', quiet: true, items: [] },
  { version: '0.1.0', date: '2026-10-17', first: true, items: [{ en: 'Plain.', fr: 'Simple.' }] },
];
const RAW = `${JSON.stringify(ENTRIES, null, 2)}\n`;
const CARGO = '[workspace]\nmembers = []\n\n[workspace.package]\nversion = "0.2.0"\nedition = "2024"\n';

/** A copy of ENTRIES changed by `edit`, as file text. */
function raw(edit) {
  const entries = structuredClone(ENTRIES);
  edit(entries);
  return JSON.stringify(entries);
}

test('the sample is valid', () => {
  assert.deepEqual(validate(RAW), []);
});

test('file encoding: no BOM, no CR', () => {
  assert.match(validate(`﻿${RAW}`).join(), /BOM/);
  assert.match(validate(RAW.replace(/\n/g, '\r\n')).join(), /LF only/);
});

test('broken or misshapen JSON is refused', () => {
  assert.match(validate('[{').join(), /not valid JSON/);
  assert.match(validate('{}').join(), /must be an array/);
  assert.match(validate('[]').join(), /no entry/);
});

test('both languages are required and non-empty', () => {
  assert.match(validate(raw((e) => delete e[0].items[0].fr)).join(), /"fr" is missing/);
  assert.match(validate(raw((e) => (e[0].items[0].en = '  '))).join(), /"en" is missing or empty/);
});

test('versions are unique and newest first, dates follow', () => {
  assert.match(validate(raw((e) => (e[1].version = '0.2.0'))).join(), /appears twice/);
  assert.match(validate(raw((e) => e.reverse())).join(), /newest first/);
  assert.match(validate(raw((e) => (e[1].version = '0.10.0'))).join(), /newest first/);
  assert.match(validate(raw((e) => (e[1].date = '2026-10-22'))).join(), /dated after/);
  assert.match(validate(raw((e) => (e[0].version = '1.2'))).join(), /X\.Y\.Z/);
  assert.match(validate(raw((e) => (e[0].date = '2026-02-30'))).join(), /real YYYY-MM-DD/);
});

test('empty items only with quiet, quiet only with empty items', () => {
  assert.match(validate(raw((e) => delete e[1].quiet)).join(), /no item/);
  assert.match(validate(raw((e) => (e[0].quiet = true))).join(), /empty "items" only/);
});

test('first, tag and unknown keys', () => {
  assert.match(validate(raw((e) => (e[0].first = true))).join(), /oldest entry/);
  assert.match(validate(raw((e) => (e[2].first = false))).join(), /may only be true/);
  assert.match(validate(raw((e) => (e[0].items[0].tag = 'feature'))).join(), /"new" or "fix"/);
  assert.match(validate(raw((e) => (e[0].title = 'x'))).join(), /unknown key "title"/);
  assert.match(validate(raw((e) => (e[0].items[0].de = 'x'))).join(), /unknown key "de"/);
});

test('no long dash in visible text', () => {
  assert.match(validate(raw((e) => (e[0].items[0].en = 'Faster \u2014 really.'))).join(), /long dash/);
  assert.match(validate(raw((e) => (e[0].items[0].fr = 'Vite \u2013 vraiment.'))).join(), /long dash/);
  assert.deepEqual(validate(raw((e) => (e[0].items[0].en = 'Pages 1\u20133.'))), []);
});

test('render: headers, labels, lone slashes in code, other Markdown escaped', () => {
  assert.equal(
    render(ENTRIES),
    '# Changelog\n\n' +
      '## 0.2.0 · 2026-10-21\n\n' +
      '- **New** · Paste a `/` or a `\\` here.\n' +
      '- **Fixed** · A \\*star\\* fix.\n\n' +
      '## 0.1.1 · 2026-10-18\n\n' +
      '_No visible change._\n\n' +
      '## 0.1.0 · 2026-10-17\n\n' +
      '- Plain.\n',
  );
});

test('notes of one version', () => {
  assert.equal(notes(ENTRIES, '0.1.0'), '- Plain.\n');
  assert.equal(notes(ENTRIES, '9.9.9'), null);
});

test('project check: the Cargo version must be the newest entry, CHANGELOG.md up to date', () => {
  const md = render(ENTRIES);
  assert.deepEqual(checkProject({ raw: RAW, cargo: CARGO, md }), []);
  assert.match(checkProject({ raw: RAW, cargo: CARGO.replace('0.2.0', '0.3.0'), md }).join(), /has no entry/);
  assert.match(checkProject({ raw: RAW, cargo: CARGO.replace('0.2.0', '0.1.1'), md }).join(), /not the newest/);
  assert.match(checkProject({ raw: RAW, cargo: '[package]\nversion = "0.2.0"\n', md }).join(), /No \[workspace.package\]/);
  assert.match(checkProject({ raw: RAW, cargo: CARGO, md: `${md}\n` }).join(), /not up to date/);
  assert.match(checkProject({ raw: '[', cargo: CARGO, md }).join(), /not valid JSON/);
});

test('the release notes of the program escape their strings and follow the JSON', () => {
  const entries = [
    { version: '0.2.0', date: '2026-02-01', items: [{ tag: 'new', en: 'Say "hi" \\ there', fr: 'Dites « salut »' }] },
    { version: '0.1.0', date: '2026-01-01', quiet: true, items: [] },
  ];
  const rust = renderRust(entries);
  assert.ok(rust.includes('en: "Say \\"hi\\" \\\\ there",'));
  assert.ok(rust.includes('fr: "Dites « salut »",'));
  assert.ok(rust.includes('tag: Some(ReleaseTag::New),'));
  assert.ok(rust.includes('items: &[],'));
  const raw = JSON.stringify(entries);
  const cargo = '[workspace.package]\nversion = "0.2.0"\n';
  const md = render(entries);
  assert.deepEqual(checkProject({ raw, cargo, md, rust }), []);
  assert.match(checkProject({ raw, cargo, md, rust: `${rust}\n` }).join(), /release_notes\.rs is not up to date/);
});

