/**
 The printed words of one branch check: nextest's summary in the Python list spelling the scratch script printed, the
 failure list, the red sentence, and the filtered landing summary.
 */
import {
  describe,
  expect,
  it,
} from '@monochromatic-dev/test-harness-core/ts';

import {
  errorExcerptOf,
  landingSummaryOf,
  pythonListReprOf,
  redMessageOf,
  stepLineOf,
  timeTextOf,
} from './native-rented-branch-lines.ts';

/**
 A nextest summary line, copied from
 `doc/the-three-service-pruned-controls-stage-a-removal-the-landing-really-meets-2026-12-08.md:381`.
 */
const SUMMARY_LINE
  = '     Summary [  24.057s] 290 tests run: 290 passed, 12356 skipped';

/**
 A summary sentence as the scratch script's summary extraction took it, from `Summary` to its line's end.
 */
const SUMMARY_SENTENCE = SUMMARY_LINE.trimStart();

await describe({
  name: 'native-rented-branch printed lines',
  children: [
    it({
      name: 'writes the local clock time as hours, minutes and seconds',
      fn: async () => {
        expect(timeTextOf({ date: new Date(2_026, 0, 1, 9, 5, 7), },),).toBe('09:05:07',);
      },
    },),
    it({
      name: 'writes Python string and list representations',
      fn: async () => {
        expect(pythonListReprOf({ items: [], },),).toBe('[]',);
        expect(pythonListReprOf({ items: [
          'a',
          'b',
        ], },),).toBe('[\'a\', \'b\']',);
        expect(pythonListReprOf({ items: ['it\'s',], },),).toBe('["it\'s"]',);
      },
    },),
    it({
      name: 'writes a green check line with the scratch script spacing and no summary',
      fn: async () => {
        expect(stepLineOf({
          time: '09:05:07',
          machine: 'r1',
          what: 'check',
          filterWords: [],
          status: 0,
          seconds: 12,
          summaryLines: [],
          failed: [],
          newFailed: [],
        },),).toBe('09:05:07 r1 check | exit 0 after 12 s |   []',);
      },
    },),
    it({
      name: 'keeps an empty filter word as its own empty field and shows the summary list',
      fn: async () => {
        expect(stepLineOf({
          time: '09:05:07',
          machine: 'r2',
          what: 'test',
          filterWords: ['',],
          status: 0,
          seconds: 5,
          summaryLines: [SUMMARY_SENTENCE,],
          failed: [],
          newFailed: [],
        },),).toBe(`09:05:07 r2 test  | exit 0 after 5 s | ['${SUMMARY_SENTENCE}']  []`,);
      },
    },),
    it({
      name: 'names the known failure count and prints the new failed names',
      fn: async () => {
        /**
         The line one failing test step printed.
         */
        const line = stepLineOf({
          time: '09:05:07',
          machine: 'r2',
          what: 'test:binary',
          filterWords: ['a::',],
          status: 100,
          seconds: 9,
          summaryLines: [SUMMARY_SENTENCE,],
          failed: [
            'a::x',
            'a::y',
          ],
          newFailed: ['a::y',],
        },);
        expect(line,).toContain('after 9 s |',);
        expect(line,).toContain('failed and known: 1',);
        expect(line,).toContain('[\'a::y\']',);
        expect(line,).toContain('r2 test:binary a:: | exit 100',);
      },
    },),
    it({
      name: 'prints the red sentence with Python tuple literals',
      fn: async () => {
        expect(redMessageOf({ red: [
          { what: 'check', words: [], },
          { what: 'test', words: ['',], },
        ], },),).toBe('NOT LANDED, red at Beam: [(\'check\',), (\'test\', \'\')]',);
      },
    },),
    it({
      name: 'keeps error and refusal lines cut to the scratch width and last part',
      fn: async () => {
        expect(errorExcerptOf({ text: '' },),).toBe('',);
        /**
         A line of 300 A characters after the error word.
         */
        const longLine = `error: ${'A'.repeat(300,)}`;
        /**
         The excerpt of that line.
         */
        const excerpt = errorExcerptOf({ text: `${longLine}\nordinary line\nrefusal here\n` },);
        expect(excerpt,).toContain('error: ',);
        expect(excerpt,).toContain('refusal here',);
        expect(excerpt,).not.toContain('ordinary line',);
        expect(errorExcerptOf({ text: `${longLine}\n` },).length,).toBe(260,);
        /**
         Many error lines, more than the excerpt keeps.
         */
        const many = Array.from({ length: 12, },).map(function line(_, index: number,): string {
          return `error: ${String(index,)}${'B'.repeat(180,)}`;
        },)
          .join('\n',);
        expect(errorExcerptOf({ text: many, },).length,).toBe(1_500,);
      },
    },),
    it({
      name: 'filters a landing log to exit, verdict and error lines and keeps its tail',
      fn: async () => {
        /**
         A landing command's output holding a kept line, an ordinary line and a verdict.
         */
        const text = 'bundles exit 0 \nordinary line\nRED one check\nLANDED fix/topic\n';
        expect(landingSummaryOf({ text, },),).toBe('bundles exit 0 \nRED one check\nLANDED fix/topic\n',);
        /**
         A kept line longer than the printed width.
         */
        const long = `LANDED ${'C'.repeat(400,)}\n`;
        expect(landingSummaryOf({ text: long, },).length,).toBe(330,);
        /**
         Many kept lines, more than the summary keeps.
         */
        const many = Array.from({ length: 30, },).map(function line(_, index: number,): string {
          return `${String(index,)} exit 0 ${'D'.repeat(200,)}\n`;
        },)
          .join('',);
        expect(landingSummaryOf({ text: many, },).length,).toBe(2_600,);
      },
    },),
  ],
},);
