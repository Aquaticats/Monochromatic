/* oxlint-disable test-import/require-eventual-artifact -- The IDE's TypeScript scripts ship as source that Node strips at run time; the package builds a Rust executable and no JavaScript artifact for these tests to import. */
// Checks of the crate list reader behind the `crate-licenses` bundle check.
// What: each expected value is what the string expression each scan replaced returned for the same text.
// Why: the check compares a printed listing against the crate list the build embedded, so a misread item reports
// either a missing license text or a crate that has one.
import assert from 'node:assert/strict';
import { test } from 'node:test';
import { whitespaceSeparatedTokens, withoutUsedByPrefix } from './crate-license-listing.ts';

void test('removes the label a crate list starts with', () => {
  assert.equal(withoutUsedByPrefix('Used by: serde 1.0.219'), 'serde 1.0.219');
});

void test('leaves a crate list that carries no label alone', () => {
  assert.equal(withoutUsedByPrefix('serde 1.0.219'), 'serde 1.0.219');
  assert.equal(withoutUsedByPrefix('         syn 2.0.87\nUsed by: serde 1.0.219'), '         syn 2.0.87\nUsed by: serde 1.0.219');
  assert.equal(withoutUsedByPrefix('Used by: Used by: serde 1.0.219'), 'Used by: serde 1.0.219');
  assert.equal(withoutUsedByPrefix('Used by:'), 'Used by:');
  assert.equal(withoutUsedByPrefix(''), '');
});

void test('reads the words of a wrapped crate list', () => {
  assert.deepEqual(
    whitespaceSeparatedTokens('serde 1.0.219  syn 2.0.87\n         toml 0.8.19'),
    ['serde', '1.0.219', 'syn', '2.0.87', 'toml', '0.8.19']
  );
});

void test('reads a run of separators as one and drops the empty words it leaves', () => {
  assert.deepEqual(whitespaceSeparatedTokens('  a \t\n b  '), ['a', 'b']);
  assert.deepEqual(whitespaceSeparatedTokens(''), []);
  assert.deepEqual(whitespaceSeparatedTokens('   '), []);
  assert.deepEqual(whitespaceSeparatedTokens('\n\n'), []);
});

void test('splits on every character the pattern reached', () => {
  for (const separator of ['\t', '\n', '\v', '\f', '\r', '\u00A0', '\u1680', '\u2000', '\u200A', '\u2028', '\u2029', '\u202F', '\u205F', '\u3000', '\uFEFF']) {
    assert.deepEqual(whitespaceSeparatedTokens(`a${  separator  }b`), ['a', 'b'], `the separator ${  JSON.stringify(separator)}`);
  }
});

void test('keeps a space-shaped character the pattern never reached inside its word', () => {
  assert.deepEqual(whitespaceSeparatedTokens('a\u200Bb'), ['a\u200Bb']);
  assert.deepEqual(whitespaceSeparatedTokens('a\u180Eb'), ['a\u180Eb']);
});

void test('keeps the punctuation a crate version carries', () => {
  assert.deepEqual(whitespaceSeparatedTokens('leaf 1.0.0-beta.1+build'), ['leaf', '1.0.0-beta.1+build']);
});
/* oxlint-enable test-import/require-eventual-artifact */
