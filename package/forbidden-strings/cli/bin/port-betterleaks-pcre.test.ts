// Checks the PCRE-to-resharp conversion against the two regular expressions and meta escape it
// replaced.
// What: the named-group rewrite, the lazy-quantifier rewrite, their overlap with each other and
// with the resharp-only meta escape, over the issue edge cases, every regex of the vendored
// betterleaks configuration, and every three-token combination of the grammar's own pieces.
// Why: the converter changes every rule compiled into the scanner, so a scan that answers
// differently from the removed patterns would silently change the built-in baseline.
import assert from 'node:assert/strict';
import { readFile } from 'node:fs/promises';
import { test } from 'node:test';

import { pcreToResharp } from './port-betterleaks-pcre.ts';
import { parseRules } from './port-betterleaks-parse.ts';
import { RELAXATIONS } from '../src/port-betterleaks-relaxations.ts';

/**
 Escape resharp-only meta characters with the removed walker's own algorithm, kept as the
 reference answer.
 @param pattern - pattern after the two removed rewrite passes
 @returns escaped pattern the previous converter produced
 */
function previousEscapeResharpOnlyMeta({
  pattern,
}: {
  readonly pattern: string;
}): string {
  let out = '';
  let i = 0;
  let inClass = false;
  let classBodyStart = -1;
  const META: ReadonlySet<string> = new Set([
    '~',
    '_',
    '&',
  ],);
  while (i < pattern.length) {
    const c = pattern.charAt(i,);
    if ((c === '\\') && ((i + 1) < pattern.length)) {
      out += pattern.slice(
        i,
        i + 2,
      );
      i += 2;
      continue;
    }
    if (!inClass) {
      if (c === '[') {
        inClass = true;
        out += c;
        i += 1;
        if (pattern.charAt(i,) === '^') {
          out += pattern.charAt(i,);
          i += 1;
        }
        classBodyStart = i;
        continue;
      }
      if (META.has(c,)) {
        out += `\\${c}`;
        i += 1;
        continue;
      }
      out += c;
      i += 1;
      continue;
    }
    if ((c === ']') && (i !== classBodyStart)) {
      inClass = false;
      out += c;
      i += 1;
      continue;
    }
    out += c;
    i += 1;
  }
  return out;
}

/**
 Convert a pattern with the removed regular expressions, kept as the reference answer.
 @param pattern - one upstream rule body
 @returns the answer the removed implementation gave
 */
function previousPcreToResharp({
  pattern,
}: {
  readonly pattern: string;
}): string {
  let out = pattern;
  // oxlint-disable-next-line no-restricted-syntax/no-regex -- keeps the removed implementation's answer as the reference the scan is compared with.
  out = out.replaceAll(
    /\(\?P<[A-Za-z_][A-Za-z0-9_]*>/gu,
    '(?:',
  );
  // oxlint-disable-next-line no-restricted-syntax/no-regex -- keeps the removed implementation's answer as the reference the scan is compared with.
  out = out.replaceAll(
    /(?<quantifier>[*+?}])\?/gu,
    '$<quantifier>',
  );
  return previousEscapeResharpOnlyMeta({ pattern: out, },);
}

/**
 Assert that the scan and the removed implementation answer one pattern alike.
 @param pattern - pattern to convert both ways
 */
function assertSameAnswers({
  pattern,
}: {
  readonly pattern: string;
}): void {
  assert.equal(
    pcreToResharp({ pattern, },),
    previousPcreToResharp({ pattern, },),
    `pattern ${JSON.stringify(pattern,)}`,
  );
}

// The edge cases the two issues name, plus the overlapping and escaped forms the grammar admits.
const EDGE_CASES = [
  '',
  'plain',
  '(?P<name>ghp_[A-Za-z0-9]{36})',
  '(?P<a>(?P<b>x))',
  '(?P<_>x)',
  '(?P<a1>x)',
  '(?P<A_b9>x)',
  '(?P<1name>x)',
  '(?P<>x)',
  '(?P<a-b>x)',
  '(?P<name',
  '(?P<name>x',
  '(?P<(?P<inner>x)',
  '(?<angle>x)',
  '(?P=name)',
  '(?P>name)',
  '[(?P<a>]',
  '\\(?P<name>x)',
  '(?P<name>x)(?P<other>y)',
  '(?P<ab\u00E9>x)',
  '(?P<ab>x)\u{1F600}',
  'a*?',
  'a+?',
  'a??',
  'a{2}?',
  'a{2,}?',
  'a{2,3}?',
  '(?:x)',
  '(?=x)',
  '(?!x)',
  '(?<=x)',
  '(?<!x)',
  '(?i)x',
  '(?i)?',
  '???',
  '????',
  '??a',
  '*??',
  '**?',
  '*?+',
  '+?*?',
  '}?',
  '}}?',
  '{2,3}??',
  '[abc]?',
  '[?]?',
  '\\*?',
  '\\??',
  '\\}?',
  '\\(?P<name>?',
  'a*b?c+?d??e{1,2}?f??',
  '~_&',
  '[~_&]',
  '[\\]]',
  '[]~]',
  '[^~]',
  '(?P<a_b>~_&)',
  '(?P<x_y>~&_)',
  '(?P<name>*?+??{2}?)',
  '(?P<a>>?',
  '(?P<a>?',
] as const;

void test('the scan answers the removed patterns for the edge cases the issues name', () => {
  for (const pattern of EDGE_CASES) assertSameAnswers({ pattern, },);
},);

// Every token the two removed patterns and the meta escape distinguish.
const TOKENS = [
  '(?P<',
  '>',
  'a',
  '_',
  '1',
  '-',
  '?',
  '*',
  '+',
  '}',
  '\\',
  '[',
  ']',
  '~',
  '&',
  '(',
  ':',
  '^',
] as const;

void test('the scan answers the removed patterns for every three-token combination', () => {
  for (const first of TOKENS) {
    for (const second of TOKENS) {
      for (const third of TOKENS) {
        assertSameAnswers({ pattern: `${first}${second}${third}`, },);
      }
    }
  }
},);

void test('the scan answers the removed patterns for every regex in the vendored configuration', async () => {
  const toml = await readFile(
    new URL('../data/betterleaks-default-config.toml', import.meta.url,),
    'utf8',
  );
  const rules = parseRules({ toml, },);
  for (const rule of rules) {
    assertSameAnswers({ pattern: rule.regex, },);
    const transform = RELAXATIONS.get(rule.id,)
      ?.transform;
    if (transform !== undefined) {
      assertSameAnswers({
        pattern: transform(rule.regex,),
      },);
    }
  }
},);
