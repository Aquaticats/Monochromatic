/**
 Tests the AGENTS.md rule-tag and RLM length checker, its counting, its reserved-code lookup and its known violations.

 All fixtures are disposable under the test harness scratch root; pure cases pass document text directly.

 @module
 */

import {
  describe,
  expect,
  it,
} from '@monochromatic-dev/test-harness-core/ts';
import { scratchRoot, } from '@monochromatic-dev/test-harness-core/ts/scratch-root.ts';
import {
  mkdir,
  mkdtempDisposable,
  writeFile,
} from 'node:fs/promises';
import { join, } from 'node:path';

import {
  checkAgentsRules,
  collectRuleSources,
  countRuleBody,
  KNOWN_VIOLATIONS,
  reservedCodesOf,
  RULE_GRAPHEMES_LIMIT,
} from '../dist/final/node/agents-rules-check.mjs';
import { runLintAgentsRules, } from '../dist/final/node/lint-agents-rules.mjs';

/**
 Writes one fixture file, creating its folders first.

 @param root - fixture root

 @param path - repository-relative path to write

 @param text - file content
 */
async function writeFixtureFile({
  root,
  path,
  text,
}: {
  readonly root: string;
  readonly path: string;
  readonly text: string;
},): Promise<void> {
  await mkdir(join(root, path, '..',), { recursive: true, },);
  await writeFile(join(root, path,), text,);
}

await describe({
  name: '',
  children: [
    describe({
      name: countRuleBody.name,
      children: [
        it({
          name: 'counts grapheme clusters, not code units, up to the limit and fails one over it',
          fn: async () => {
            const grapheme = 'e\u0301';
            expect(grapheme.length,).toBe(2,);
            const atGraphemeLimit = countRuleBody({
              lines: ['TST:', grapheme.repeat(RULE_GRAPHEMES_LIMIT,),],
            },);
            expect(atGraphemeLimit.graphemes,).toBe(RULE_GRAPHEMES_LIMIT,);
            const overGrapheme = checkAgentsRules({
              files: [{ path: 'AGENTS.md', text: `TST:\n${grapheme.repeat(RULE_GRAPHEMES_LIMIT + 1,)}\n`, },],
            },);
            const graphemeViolation = overGrapheme.newViolations.find(function isGrapheme(violation,) {
              return violation.kind === 'over-grapheme-limit';
            },);
            expect(graphemeViolation?.message,).toContain(String(RULE_GRAPHEMES_LIMIT + 1,),);
            expect(graphemeViolation?.message,).toContain(String(RULE_GRAPHEMES_LIMIT,),);
          },
        },),
        it({
          name: 'passes a rule of one-letter words that fills the grapheme limit, and fails one cluster more',
          fn: async () => {
            // One-letter words with a space after each but the last, which has two letters to end on the limit.
            const body = `${'a '.repeat((RULE_GRAPHEMES_LIMIT / 2) - 1,)}aa`;
            const atLimit = checkAgentsRules({
              files: [{ path: 'AGENTS.md', text: `TST:\n${body}\n`, },],
            },);
            expect(atLimit.rules.map(function graphemesOf(rule,) {
              return rule.graphemes;
            },),).toEqual([RULE_GRAPHEMES_LIMIT,],);
            expect(atLimit.violations,).toEqual([],);
            const overLimit = checkAgentsRules({
              files: [{ path: 'AGENTS.md', text: `TST:\n${body}a\n`, },],
            },);
            expect(overLimit.violations.map(function kindOf(violation,) {
              return violation.kind;
            },),).toEqual(['over-grapheme-limit',],);
          },
        },),
        it({
          name: 'skips Markdown link destinations, keeps titles, and leaves code spans literal',
          fn: async () => {
            const short = countRuleBody({ lines: ['TST:', '[Link](x "Title")',], },);
            const longDestination = `https://example.com/${'path/'.repeat(80,)}end`;
            const nestedDestination = 'https://example.com/a_(b_(c))';
            for (const destination of [longDestination, nestedDestination, '<a path with spaces>',]) {
              const counted = countRuleBody({
                lines: ['TST:', `[Link](${destination} "Title")`,],
              },);
              expect(counted.graphemes,).toBe(short.graphemes,);
            }
            const longLiteral = countRuleBody({
              lines: ['TST:', `\`[Link](${'x'.repeat(300,)})\``,],
            },);
            expect(longLiteral.graphemes,).toBeGreaterThan(RULE_GRAPHEMES_LIMIT,);
            const codeResult = checkAgentsRules({
              files: [{
                path: 'AGENTS.md',
                text: `TST:\n\`[Link](${'x'.repeat(300,)})\`\n`,
              },],
            },);
            expect(codeResult.newViolations.some(function isOver(violation,) {
              return violation.kind === 'over-grapheme-limit';
            },),).toBe(true,);
          },
        },),
        it({
          name: 'skips indentation and reads CRLF as one line ending',
          fn: async () => {
            const plain = countRuleBody({ lines: ['TST:', 'one two', 'three',], },);
            const indented = countRuleBody({ lines: ['TST:', '    one two', '  three',], },);
            expect(indented,).toEqual(plain,);
            const lf = checkAgentsRules({ files: [{ path: 'AGENTS.md', text: 'TST:\none two\nthree\n', },], },);
            const crlf = checkAgentsRules({ files: [{ path: 'AGENTS.md', text: 'TST:\r\none two\r\nthree\r\n', },], },);
            expect(crlf.rules,).toEqual(lf.rules,);
          },
        },),
      ],
    },),
    describe({
      name: 'rule documentation checks',
      children: [
        it({
          name: 'reports a duplicate code and accepts a recorded known duplicate',
          fn: async () => {
            const files = [
              { path: 'AGENTS.md', text: 'TST:\nbody\n', },
              { path: '.agents/skills/a/SKILL.md', text: 'TST:\nbody\n', },
            ];
            const result = checkAgentsRules({ files, },);
            const duplicate = result.newViolations.find(function isDuplicate(violation,) {
              return (violation.kind === 'duplicate-code') && (violation.code === 'TST');
            },);
            expect(duplicate?.message,).toContain('TST',);
            expect(duplicate?.message,).toContain('AGENTS.md:1',);
            expect(duplicate?.message,).toContain('.agents/skills/a/SKILL.md:1',);
            const known = checkAgentsRules({
              files,
              known: [{
                kind: 'duplicate-code',
                code: 'TST',
                files: ['AGENTS.md', '.agents/skills/a/SKILL.md',],
              },],
            },);
            expect(known.newViolations,).toEqual([],);
            expect(known.knownViolations,).toHaveLength(1,);
            const thirdFile = checkAgentsRules({
              files: [...files, { path: '.agents/skills/b/SKILL.md', text: 'TST:\nbody\n', },],
              known: [{
                kind: 'duplicate-code',
                code: 'TST',
                files: ['AGENTS.md', '.agents/skills/a/SKILL.md',],
              },],
            },);
            expect(thirdFile.newViolations.some(function isDuplicate(violation,) {
              return violation.kind === 'duplicate-code';
            },),).toBe(true,);
          },
        },),
        it({
          name: 'reports malformed codes and ignores tags inside code fences and headings',
          fn: async () => {
            const malformed = checkAgentsRules({
              files: [{
                path: 'AGENTS.md',
                text: 'AB:\nbody\n\nABCD:\nbody\n\nTST:\nbody\n',
              },],
            },);
            const malformedCodes = malformed.newViolations
              .filter(function isMalformed(violation,) {
                return violation.kind === 'malformed-code';
              },)
              .map(function codeOf(violation,) {
                return violation.code;
              },);
            expect(malformedCodes.toSorted(),).toEqual(['AB', 'ABCD',],);
            const fenced = checkAgentsRules({
              files: [{
                path: 'AGENTS.md',
                text: '```text\nZZZ:\nbody\n```\n\n# YYY:\nheading\n\nTST:\nbody\n',
              },],
            },);
            expect(fenced.rules.map(function codeOf(rule,) {
              return rule.code;
            },),).toEqual(['TST',],);
            expect(fenced.newViolations,).toEqual([],);
            const continuation = checkAgentsRules({
              files: [{ path: 'AGENTS.md', text: 'TST:\nbody\nZZZ:\nmore\n', },],
            },);
            expect(continuation.newViolations.some(function isMalformed(violation,) {
              return (violation.kind === 'malformed-code') && (violation.code === 'ZZZ');
            },),).toBe(true,);
          },
        },),
        it({
          name: 'reports reserved and rejected codes from both appendix sections',
          fn: async () => {
            const appendix = [
              '==> ncd-reserved-shortcodes <==',
              '/^(?:(?:INI)|(?:PRO)):/',
              '',
              '==> ncd-reserved-shortcode-families <==',
              '/^(?:(?:PR)|(?:CA))[0-9]:/',
              '',
              '==> ncd-rejected-shortcodes <==',
              '/^(?:(?:ZZZ)):/',
            ].join('\n',);
            const reserved = reservedCodesOf({
              appendices: [{ path: 'forbidden-strings.append.txt', text: appendix, },],
            },);
            expect(reserved.shortcodes.has('INI',),).toBe(true,);
            expect(reserved.familyPrefixes.has('PR',),).toBe(true,);
            const result = checkAgentsRules({
              files: [{
                path: 'AGENTS.md',
                text: 'INI:\nbody\n\nPR1:\nbody\n\nZZZ:\nbody\n\nTST:\nbody\n',
              },],
              appendices: [{ path: 'forbidden-strings.append.txt', text: appendix, },],
            },);
            const reservedCodes = result.newViolations
              .filter(function isReserved(violation,) {
                return violation.kind === 'reserved-code';
              },)
              .map(function codeOf(violation,) {
                return violation.code;
              },)
              .toSorted();
            expect(reservedCodes,).toEqual(['INI', 'PR1', 'ZZZ',],);
          },
        },),
        it({
          name: 'collects AGENTS.md, skills, package READMEs and docs but not design or dependency folders',
          fn: async () => {
            await using directory = await mkdtempDisposable(join(scratchRoot(), 'agents-rules-',),);
            const root = directory.path;
            const files: readonly { readonly path: string; readonly text: string; }[] = [
              { path: 'AGENTS.md', text: 'TST:\nbody\n', },
              { path: '.agents/skills/a/SKILL.md', text: '---\nname: a\n---\n\nSKL:\nbody\n', },
              { path: 'package/x/y/README.md', text: 'PKG:\nbody\n', },
              { path: 'package/x/y/doc/guide.md', text: 'gui\n', },
              { path: 'package/x/y/design/handoff.md', text: 'DSG:\nbody\n', },
              { path: 'package/x/y/other.md', text: 'OTH:\nbody\n', },
              { path: 'package/x/y/node_modules/z/README.md', text: 'MOD:\nbody\n', },
              { path: 'forbidden-strings.append.txt', text: '==> ncd-reserved-shortcodes <==\n/^(?:(?:INI)):/\n', },
            ];
            await Promise.all(files.map(async function write(file,) {
              await writeFixtureFile({ root, path: file.path, text: file.text, },);
            },),);
            const sources = await collectRuleSources({ root, },);
            expect(sources.files.map(function pathOf(document,) {
              return document.path;
            },),).toEqual([
              'AGENTS.md',
              '.agents/skills/a/SKILL.md',
              'package/x/y/README.md',
              'package/x/y/doc/guide.md',
            ],);
            expect(sources.appendices.map(function pathOf(appendix,) {
              return appendix.path;
            },),).toEqual(['forbidden-strings.append.txt',],);
            expect(await runLintAgentsRules({ root, },),).toBe(0,);
          },
        },),
        it({
          name: 'runs the command with exit status 1 on a violation and lets none pass as known',
          fn: async () => {
            expect(KNOWN_VIOLATIONS,).toEqual([],);
            await using directory = await mkdtempDisposable(join(scratchRoot(), 'agents-rules-fail-',),);
            await writeFixtureFile({
              root: directory.path,
              path: 'AGENTS.md',
              text: `TST:\n${'a'.repeat(RULE_GRAPHEMES_LIMIT + 1,)}\n`,
            },);
            expect(await runLintAgentsRules({ root: directory.path, },),).toBe(1,);
          },
        },),
      ],
    },),
  ],
},);
