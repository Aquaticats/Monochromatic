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
  CWD_PREFIX,
  DEDUP_THRESHOLD,
  HOME_DIR,
  MAX_LINE_LENGTH,
  MAX_REPEATED_CHARS,
  PATH_PREFIX_ABSENT,
} from './filter-patterns.ts';
import { filterOutput, } from './filter-line-pipeline.ts';

await describe({
  name: filterOutput.name,
  children: [
    it({
      name: 'returns the empty string for empty input',
      fn: async () => {
        expect(filterOutput('',),).toBe('',);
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
        expect(filterOutput(repeated,),).toBe(repeated,);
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
        expect(filterOutput(repeated,),)
          .toBe(`hello (x${String(DEDUP_THRESHOLD,)} repeated lines)`,);
      },
    },),
    it({
      name: 'keeps a single occurrence of a line',
      fn: async () => {
        expect(filterOutput('hello',),).toBe('hello',);
      },
    },),
    it({
      name: 'collapses a run of empty lines past the threshold',
      fn: async () => {
        /**
         Blank run exactly at the collapse threshold.
         */
        const blankRun = '\n'.repeat(DEDUP_THRESHOLD - 1,);
        expect(filterOutput(blankRun,),)
          .toBe(` (x${String(DEDUP_THRESHOLD,)} repeated lines)`,);
      },
    },),
    it({
      name: 'keeps a run that is interrupted before the threshold',
      fn: async () => {
        expect(filterOutput('a\na\nb\na\na',),).toBe('a\na\nb\na\na',);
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
        expect(filterOutput(twoRuns,),)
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
        expect(filterOutput(`${noiseRun}\nreal output`,),)
          .toBe('real output',);
      },
    },),
    it({
      name: 'trims trailing whitespace before comparing lines',
      fn: async () => {
        expect(
          filterOutput(
            Array.from(
              { length: DEDUP_THRESHOLD, },
              function paddedLine(): string {
                return 'hello   ';
              },
            ).join('\n',),
          ),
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
        expect(filterOutput(overLong,),)
          .toBe(`${'x'.repeat(MAX_LINE_LENGTH,)}... [${String(MAX_LINE_LENGTH + 1,)} chars]`,);
      },
    },),
    it({
      name: 'collapses a line-initial working-directory path',
      fn: async () => {
        if (CWD_PREFIX === PATH_PREFIX_ABSENT) {
          // Nothing to collapse here; the filter must then pass the line through.
          expect(filterOutput('/repo/src/index.ts',),).toBe('/repo/src/index.ts',);
          return;
        }
        expect(filterOutput(`${CWD_PREFIX}src/index.ts`,),).toBe('src/index.ts',);
      },
    },),
    it({
      name: 'collapses a line-initial home path',
      fn: async () => {
        if (HOME_DIR === PATH_PREFIX_ABSENT) {
          expect(filterOutput('/elsewhere/notes.md',),).toBe('/elsewhere/notes.md',);
          return;
        }
        expect(filterOutput(`${HOME_DIR}/notes.md`,),).toBe('~/notes.md',);
      },
    },),
    it({
      name: 'collapses long character runs in a surviving line',
      fn: async () => {
        /**
         Run of a non-word character long enough for the character collapse.
         */
        const separator = '='.repeat(MAX_LINE_LENGTH,);
        expect(filterOutput(separator,),)
          .toBe(`${'='.repeat(MAX_REPEATED_CHARS,)} (x${String(MAX_LINE_LENGTH,)} repeated characters)`,);
      },
    },),
  ],
},);
