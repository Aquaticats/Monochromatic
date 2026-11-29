// Finds every quotation this page makes of a record of this repository in that record.
//
// Two kinds of quotation are checked, both with whitespace collapsed on both sides:
//  - a blockquote paragraph, which is what the page uses for a record's own lines;
//  - a double-quoted span of at least 40 characters, which is how the page quotes a sentence inside its own prose.
// Blockquote markers themselves are stripped from both the page and the records, because a record's line is quoted
// with one marker in the page and may already carry one of its own.
//
// Run: node check-quotes-against-records.ts <page> <record>...
// It prints, per quotation, the record it was found in as an offset, and every quotation it could not find.

import { readFileSync } from 'node:fs';

const [, , pagePath, ...recordPaths] = process.argv;
const page = readFileSync(pagePath, 'utf8');

/** Whitespace collapsed to one space, and blockquote markers removed: the form both sides are compared in. */
function collapse(text) {
  const withoutMarkers = text
    .split('\n')
    .map((line) => line.replace(/^(\s*>\s?)+/, ''))
    .join('\n');
  return withoutMarkers.replace(/\s+/g, ' ').trim();
}

const records = recordPaths.map((path) => ({ path, text: collapse(readFileSync(path, 'utf8')) }));

const quotations = [];
const lines = page.split('\n');
for (let index = 0; index < lines.length; index += 1) {
  if (!/^\s*>/.test(lines[index])) continue;
  const block = [];
  while (index < lines.length && /^\s*>/.test(lines[index])) {
    block.push(lines[index]);
    index += 1;
  }
  const text = collapse(block.join('\n'));
  if (text.length >= 40) quotations.push({ kind: 'blockquote', line: index - block.length + 1, text });
  index -= 1;
}
for (const match of page.matchAll(/"([^"\n]{40,})"/g)) {
  const text = collapse(match[1]);
  const line = page.slice(0, match.index).split('\n').length;
  quotations.push({ kind: 'inline', line, text });
}

// A quotation the page shortened with " ... " is checked piece by piece, and every piece must be found:
// a shortened quotation is still a claim that each of its parts stands in the record.
let found = 0;
const failures = [];
for (const quotation of quotations) {
  const pieces = quotation.text.split(/\s*\.\.\.\s*/).filter((piece) => piece.length >= 20);
  const missing = pieces.filter((piece) => !records.some((record) => record.text.includes(piece)));
  if (missing.length > 0) {
    failures.push({ ...quotation, missing });
  } else {
    found += 1;
  }
}

console.log(`# page: ${pagePath}`);
console.log(`# records: ${records.length}`);
for (const record of records) console.log(`  ${record.path}`);
console.log(`# quotations checked: ${quotations.length} (blockquotes: ${quotations.filter((one) => one.kind === 'blockquote').length})`);
console.log(`# found in a record: ${found}`);
console.log(`# not found: ${failures.length}`);
for (const failure of failures) {
  console.log(
    `  [${failure.kind} at page line ${failure.line}] ${JSON.stringify((failure.missing ?? [failure.text]).slice(0, 160))}`,
  );
}
