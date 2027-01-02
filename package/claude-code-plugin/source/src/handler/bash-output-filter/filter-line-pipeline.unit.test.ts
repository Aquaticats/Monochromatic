/**
 Tests for the line pipeline of the Bash output filter.

 They pin what `filterOutput` makes of a whole output: the dedup threshold, runs of empty lines,
 runs interrupted part-way, and the order the transforms run in.
 `filter-transforms.unit.test.ts` covers the single transforms.

 @module
 */

import {
  describe,
  expect,
  it,
} from '@monochromatic-dev/test-harness-core/ts';
import { join, } from 'node:path';

import {
  DEDUP_THRESHOLD,
  MAX_LINE_LENGTH,
  MAX_REPEATED_CHARS,
  PATH_PREFIX_ABSENT,
  pathCollapseContextOf,
} from './filter-patterns.ts';
import { filterOutput, } from './filter-line-pipeline.ts';

/**
 Path context of this test process, the folder and home the filter reads.
 */
const PATH_CONTEXT = await pathCollapseContextOf({
  cwd: process.cwd(),
  ...(process.env.HOME === undefined ? {} : { home: process.env.HOME, }),
},);

await describe({
  name: filterOutput.name,
  children: [
    it({
      name: 'returns the empty string for empty input',
      fn: async () => {
        expect(filterOutput({ input: '', context: PATH_CONTEXT }),).toBe('',);
      },
    },),
    it({
      name: 'keeps a run below the dedup threshold verbatim',
      fn: async () => {
        /**
         Line repeated one time fewer than the collapse threshold.
         */
        const repeated = Array.from(
          { length: DEDUP_THRESHOLD - 1, },
          function repeatLine(): string {
            return 'hello';
          },
        ).join('\n',);
        expect(filterOutput({ input: repeated, context: PATH_CONTEXT }),).toBe(repeated,);
      },
    },),
    it({
      name: 'collapses a run that reaches the dedup threshold',
      fn: async () => {
        /**
         Line repeated exactly the collapse threshold number of times.
         */
        const repeated = Array.from(
          { length: DEDUP_THRESHOLD, },
          function repeatLine(): string {
            return 'hello';
          },
        ).join('\n',);
        expect(filterOutput({ input: repeated, context: PATH_CONTEXT }),)
          .toBe(`hello (x${String(DEDUP_THRESHOLD,)} repeated lines)`,);
      },
    },),
    it({
      name: 'keeps a single occurrence of a line',
      fn: async () => {
        expect(filterOutput({ input: 'hello', context: PATH_CONTEXT }),).toBe('hello',);
      },
    },),
    it({
      name: 'collapses a run of empty lines past the threshold',
      fn: async () => {
        /**
         Blank run exactly at the collapse threshold.
         */
        const blankRun = '\n'.repeat(DEDUP_THRESHOLD - 1,);
        expect(filterOutput({ input: blankRun, context: PATH_CONTEXT }),)
          .toBe(` (x${String(DEDUP_THRESHOLD,)} repeated lines)`,);
      },
    },),
    it({
      name: 'keeps a run that is interrupted before the threshold',
      fn: async () => {
        expect(filterOutput({ input: 'a\na\nb\na\na', context: PATH_CONTEXT }),).toBe('a\na\nb\na\na',);
      },
    },),
    it({
      name: 'collapses two separate long runs independently',
      fn: async () => {
        /**
         Marker the pipeline emits for a collapsed run of `line`.
         */
        const marker = (line: string,): string => `${
          line
        } (x${String(DEDUP_THRESHOLD,)} repeated lines)`;
        /**
         Two runs of the threshold length, written as one input buffer.
         */
        const twoRuns = [
          ...Array.from(
            { length: DEDUP_THRESHOLD, },
            function firstRun(): string {
              return 'a';
            },
          ),
          ...Array.from(
            { length: DEDUP_THRESHOLD, },
            function secondRun(): string {
              return 'b';
            },
          ),
        ].join('\n',);
        expect(filterOutput({ input: twoRuns, context: PATH_CONTEXT }),)
          .toBe(`${marker('a',)}\n${marker('b',)}`,);
      },
    },),
    it({
      name: 'strips noise lines before deduplication',
      fn: async () => {
        /**
         Noise line the git-mode predicate claims, appearing as a run so a
         dedup-before-strip order would leave a marker behind.
         */
        const noiseRun = Array.from(
          { length: DEDUP_THRESHOLD, },
          function noiseLine(): string {
            return ' create mode 100644 foo.ts';
          },
        ).join('\n',);
        expect(filterOutput({ input: `${noiseRun}\nreal output`, context: PATH_CONTEXT }),)
          .toBe('real output',);
      },
    },),
    it({
      name: 'trims trailing whitespace before comparing lines',
      fn: async () => {
        expect(
          filterOutput({
            input: Array.from(
              { length: DEDUP_THRESHOLD, },
              function paddedLine(): string {
                return 'hello   ';
              },
            ).join('\n',),
            context: PATH_CONTEXT,
          },),
        ).toBe(`hello (x${String(DEDUP_THRESHOLD,)} repeated lines)`,);
      },
    },),
    it({
      name: 'truncates an over-long line through the pipeline',
      fn: async () => {
        /**
         Single output line one character over the truncation limit.
         */
        const overLong = 'x'.repeat(MAX_LINE_LENGTH + 1,);
        expect(filterOutput({ input: overLong, context: PATH_CONTEXT }),)
          .toBe(`${'x'.repeat(MAX_LINE_LENGTH,)}... [${String(MAX_LINE_LENGTH + 1,)} chars]`,);
      },
    },),
    it({
      name: 'collapses a line-initial working-directory path',
      fn: async () => {
        if (PATH_CONTEXT.cwdPrefix === PATH_PREFIX_ABSENT) {
          // Nothing to collapse here; the filter must then pass the line through.
          expect(filterOutput({ input: '/repo/src/index.ts', context: PATH_CONTEXT }),).toBe('/repo/src/index.ts',);
          return;
        }
        expect(filterOutput({ input: `${PATH_CONTEXT.cwdPrefix}src/index.ts`, context: PATH_CONTEXT }),).toBe('src/index.ts',);
      },
    },),
    it({
      name: 'collapses a line-initial home path',
      fn: async () => {
        if (PATH_CONTEXT.homePrefix === PATH_PREFIX_ABSENT) {
          expect(filterOutput({ input: '/elsewhere/notes.md', context: PATH_CONTEXT }),).toBe('/elsewhere/notes.md',);
          return;
        }
        expect(filterOutput({ input: `${PATH_CONTEXT.homePrefix}/notes.md`, context: PATH_CONTEXT }),).toBe('~/notes.md',);
      },
    },),
    it({
      name: 'collapses long character runs in a surviving line',
      fn: async () => {
        /**
         Run of a non-word character long enough for the character collapse.
         */
        const separator = '='.repeat(MAX_LINE_LENGTH,);
        expect(filterOutput({ input: separator, context: PATH_CONTEXT }),)
          .toBe(`${'='.repeat(MAX_REPEATED_CHARS,)} (x${String(MAX_LINE_LENGTH,)} repeated characters)`,);
      },
    },),
  ],
},);
