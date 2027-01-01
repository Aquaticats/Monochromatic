/* oxlint-disable test-import/require-eventual-artifact -- The IDE's TypeScript scripts ship as source that Node strips at run time; the package builds a Rust executable and no JavaScript artifact for these tests to import. */
// The character classes the inspection scripts' scans share, checked against the pattern classes they replace.
import assert from 'node:assert/strict';
import { test } from 'node:test';
import { isAsciiDigit, isDecimalNumberCharacter, isLineTerminator, isLowercaseHexadecimalDigit, isWhitespace, isWordCharacter } from './scan-characters.ts';

const digits = '0123456789';

void test('accepts the ten ASCII digits', () => {
  for (const digit of digits) assert.equal(isAsciiDigit(digit), true, digit);
});

void test('rejects the characters beside the digits in the code unit table', () => {
  const below = String.fromCodePoint(('0'.codePointAt(0) ?? Number.NaN) - 1);
  const above = String.fromCodePoint(('9'.codePointAt(0) ?? Number.NaN) + 1);
  for (const character of [below, above, '\u0000', 'a', 'A', '_', ' ']) assert.equal(isAsciiDigit(character), false, character);
});

void test('rejects digits of other scripts and text longer than one character', () => {
  for (const text of ['\u0667', '\uFF10', '7 ', '', '77']) assert.equal(isAsciiDigit(text), false, text);
});

void test('accepts the four line terminators', () => {
  for (const terminator of ['\n', '\r', '\u2028', '\u2029']) assert.equal(isLineTerminator(terminator), true, JSON.stringify(terminator));
});

void test('rejects whitespace and characters that are not line terminators', () => {
  // A vertical tab and a form feed are whitespace a pattern line start does not reach, and so are the next-line and
  // no-break space characters.
  for (const character of [' ', '\t', '\u000B', '\f', '\u0085', '\u00A0', 'a', '', '\r\n']) {
    assert.equal(isLineTerminator(character), false, JSON.stringify(character));
  }
});

void test('accepts the digits and the decimal point of a printed number', () => {
  for (const character of digits) assert.equal(isDecimalNumberCharacter(character), true, character);
  assert.equal(isDecimalNumberCharacter('.'), true);
});

void test('rejects the characters a printed number never holds', () => {
  for (const character of [',', '+', '-', 'e', 'E', ' ', '', '..']) assert.equal(isDecimalNumberCharacter(character), false, character);
});

void test('accepts every code unit whitespace names', () => {
  const printing = Array.from({ length: (0x20_0A - 0x20_00) + 1 }, (_, offset) => String.fromCodePoint(0x20_00 + offset));
  const named = ['\u0009', '\u000B', '\u000C', '\u0020', '\u00A0', '\u1680', '\u202F', '\u205F', '\u3000', '\uFEFF', ...printing];
  for (const character of named) assert.equal(isWhitespace(character), true, JSON.stringify(character));
  // The line terminators are whitespace as well, and they are checked on their own above.
  for (const terminator of ['\n', '\r', '\u2028', '\u2029']) assert.equal(isWhitespace(terminator), true, JSON.stringify(terminator));
});

void test('rejects the characters beside whitespace in the code unit table', () => {
  const beside = [0x1F_FF, 0x20_0B, 0x20_10, 0x20_2E, 0x20_30, 0x20_5E, 0x20_60, 0x2F_FF, 0x30_01, 0xFE_FF - 1, 0xFE_FF + 1];
  for (const code of beside) assert.equal(isWhitespace(String.fromCodePoint(code)), false, `code unit ${  code}`);
  for (const character of ['a', '0', '\u0085', '\u180E', '', '  ']) assert.equal(isWhitespace(character), false, JSON.stringify(character));
});

void test('accepts the letters, digits and underscore a word character names', () => {
  const named = ['a', 'z', 'A', 'Z', '_', ...Array.from(digits)];
  for (const character of named) assert.equal(isWordCharacter(character), true, character);
});

void test('rejects the characters beside the word characters in the code unit table', () => {
  const beside = ['`', '{', '@', '[', '^', ']', '-', '.', ' ', '\u00E9', '', 'ab'];
  for (const character of beside) assert.equal(isWordCharacter(character), false, JSON.stringify(character));
});

void test('accepts the digits and the lowercase letters a hexadecimal print holds', () => {
  for (const character of [...Array.from(digits), 'a', 'f', 'c']) assert.equal(isLowercaseHexadecimalDigit(character), true, character);
});

void test('rejects an uppercase hexadecimal letter, a letter past f, and anything else', () => {
  for (const character of ['A', 'F', 'g', 'G', 'x', '-', ' ', '', 'ff']) assert.equal(isLowercaseHexadecimalDigit(character), false, JSON.stringify(character));
});
/* oxlint-enable test-import/require-eventual-artifact */
