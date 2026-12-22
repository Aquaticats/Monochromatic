/**
 Unit coverage for the cast format and limit validation.
 */

import {
  readFile,
} from 'node:fs/promises';

import {
  describe,
  expect,
  it,
} from '@monochromatic-dev/test-harness-core/ts';

import {
  CastTooLargeError,
  MalformedCastError,
  MAX_CAST_BYTES,
  MAX_CAST_COLUMNS,
  MAX_CAST_EVENTS,
  MAX_CAST_ROWS,
  validateCastText,
} from '../dist/final/node/index.mjs';

/**
 A valid version 3 cast used as the base of most cases.
 */
const VALID_CAST = [
  JSON.stringify({
    version: 3,
    term: { cols: 80, rows: 24, },
  },),
  '[0.0,"o","hello"]',
  '[0.5,"i","a"]',
  '[0.6,"m",{"label":"checkpoint"}]',
  '[1.0,"r","40x10"]',
].join('\n',);

/**
 Real recording captured with asciinema 3.2.1, with only its command and env
 header fields cleaned; it ends with an exit event and no comment lines.
 */
const REAL_RECORDING_URL = new URL(
  'fixtures/real-recording-by-asciinema-3.2.1.cast',
  import.meta.url,
);

/**
 Valid version 2 cast and CRLF variant.
 */
const VALID_VERSION_2_CAST = [
  JSON.stringify({ version: 2, width: 80, height: 24, },),
  '[0.0,"o","legacy"]',
].join('\n',);

/**
 Calls validation and returns the caught value, or undefined when it passed.
 */
function caughtFrom(text: string,): unknown {
  try {
    validateCastText(text,);
  }
  catch (error) {
    return error;
  }
  return undefined;
}

/**
 Builds a version 3 cast header and event lines.
 */
function castWith(header: unknown, events: readonly string[] = [],): string {
  return [JSON.stringify(header,), ...events,].join('\n',);
}

/**
 A version 3 header with the given column and row counts.
 */
function headerWith(cols: number, rows: number,): unknown {
  return { version: 3, term: { cols, rows, }, };
}

await describe({
  name: validateCastText.name,
  children: [
    it({
      name: 'accepts a valid version 3 cast and reports its header and event count',
      fn: async () => {
        const cast = validateCastText(VALID_CAST,);
        expect(cast.cols,).toBe(80,);
        expect(cast.rows,).toBe(24,);
        expect(cast.eventCount,).toBe(4,);
        expect(cast.text,).toBe(VALID_CAST,);
      },
    },),
    it({
      name: 'accepts a valid version 2 cast',
      fn: async () => {
        const cast = validateCastText(VALID_VERSION_2_CAST,);
        expect(cast.cols,).toBe(80,);
        expect(cast.rows,).toBe(24,);
        expect(cast.eventCount,).toBe(1,);
      },
    },),
    it({
      name: 'accepts an exit event at the end of a cast',
      fn: async () => {
        const text = castWith(headerWith(80, 24,), ['[2.006,"x","0"]',],);
        const cast = validateCastText(text,);
        expect(cast.eventCount,).toBe(1,);
        expect(cast.text,).toBe(text,);
      },
    },),
    it({
      name: 'accepts an unknown event code and its arbitrary data',
      fn: async () => {
        const text = castWith(headerWith(80, 24,), [
          '[0.1,"z",{"anything":[1,2,3]}]',
        ],);
        const cast = validateCastText(text,);
        expect(cast.eventCount,).toBe(1,);
      },
    },),
    it({
      name: 'accepts comment lines after the header without counting them as events',
      fn: async () => {
        const text = [
          JSON.stringify(headerWith(80, 24,),),
          '# leading comment',
          '[0.0,"o","hello"]',
          '# middle comment',
          '[2.006,"x","0"]',
          '# trailing comment',
        ].join('\n',);
        const cast = validateCastText(text,);
        expect(cast.eventCount,).toBe(2,);
        expect(cast.text,).toBe(text,);
      },
    },),
    it({
      name: 'rejects a comment line as the first line',
      fn: async () => {
        const text = `# comment first\n${
          JSON.stringify(headerWith(80, 24,),)
        }\n[0.0,"o","hello"]`;
        const caught = caughtFrom(text,);
        expect(caught,).toBeInstanceOf(MalformedCastError,);
      },
    },),
    it({
      name: 'accepts the real asciinema 3.2.1 recording fixture',
      fn: async () => {
        const fixture = await readFile(REAL_RECORDING_URL, 'utf8',);
        const cast = validateCastText(fixture,);
        const eventLines = fixture.split('\n',)
          .slice(1,)
          .filter((line) => (line.length > 0) && (!line.startsWith('#',)),);
        expect(cast.cols,).toBe(100,);
        expect(cast.rows,).toBe(30,);
        expect(cast.eventCount,).toBe(eventLines.length,);
        expect(cast.text,).toBe(fixture,);
      },
    },),
    it({
      name: 'accepts comment lines at the event limit but still caps event lines',
      fn: async () => {
        const events = [
          '# leading comment',
          ...Array.from(
            { length: MAX_CAST_EVENTS, },
            function eventAt() {
              return '[0,"x","0"]';
            },
          ),
          '# trailing comment',
        ];
        const accepted = validateCastText(
          castWith(headerWith(80, 24,), events,),
        );
        expect(accepted.eventCount,).toBe(MAX_CAST_EVENTS,);
        const caught = caughtFrom(
          castWith(headerWith(80, 24,), [...events, '[0,"z","data"]',],),
        );
        expect(caught,).toBeInstanceOf(CastTooLargeError,);
        expect((caught as CastTooLargeError).detail,).toContain('events',);
      },
    },),
    it({
      name: 'accepts blank lines and trailing carriage returns',
      fn: async () => {
        const text = `${
          JSON.stringify(headerWith(80, 24,),)
        }\r\n\r\n[0.0,"o","hello"]\r\n`;
        const cast = validateCastText(text,);
        expect(cast.eventCount,).toBe(1,);
      },
    },),
    it({
      name: 'accepts dimensions and event count at their measured limits',
      fn: async () => {
        const events = Array.from(
          { length: MAX_CAST_EVENTS, },
          function eventAt() {
            return '[0,"o",""]';
          },
        );
        const text = castWith(headerWith(MAX_CAST_COLUMNS, MAX_CAST_ROWS,), events,);
        const cast = validateCastText(text,);
        expect(cast.cols,).toBe(MAX_CAST_COLUMNS,);
        expect(cast.rows,).toBe(MAX_CAST_ROWS,);
        expect(cast.eventCount,).toBe(MAX_CAST_EVENTS,);
      },
    },),
    it({
      name: 'rejects a file larger than the byte cap',
      fn: async () => {
        const text = `${VALID_CAST}${'x'.repeat(MAX_CAST_BYTES,)}`;
        const caught = caughtFrom(text,);
        expect(caught,).toBeInstanceOf(CastTooLargeError,);
        expect((caught as CastTooLargeError).detail,).toContain('byte limit',);
      },
    },),
    it({
      name: 'rejects columns over the cap',
      fn: async () => {
        const caught = caughtFrom(
          castWith(headerWith(MAX_CAST_COLUMNS + 1, 24,),),
        );
        expect(caught,).toBeInstanceOf(CastTooLargeError,);
        expect((caught as CastTooLargeError).detail,).toContain('columns',);
      },
    },),
    it({
      name: 'rejects rows over the cap',
      fn: async () => {
        const caught = caughtFrom(
          castWith(headerWith(80, MAX_CAST_ROWS + 1,),),
        );
        expect(caught,).toBeInstanceOf(CastTooLargeError,);
        expect((caught as CastTooLargeError).detail,).toContain('rows',);
      },
    },),
    it({
      name: 'rejects a resize event over the cap',
      fn: async () => {
        const caught = caughtFrom(castWith(headerWith(80, 24,), [
          `[0,"r","${MAX_CAST_COLUMNS + 1}x24"]`,
        ],),);
        expect(caught,).toBeInstanceOf(CastTooLargeError,);
        expect((caught as CastTooLargeError).detail,).toContain('resize event',);
      },
    },),
    it({
      name: 'rejects more events than the cap',
      fn: async () => {
        const events = Array.from(
          { length: MAX_CAST_EVENTS + 1, },
          function eventAt() {
            return '[0,"o",""]';
          },
        );
        const caught = caughtFrom(castWith(headerWith(80, 24,), events,),);
        expect(caught,).toBeInstanceOf(CastTooLargeError,);
        expect((caught as CastTooLargeError).detail,).toContain('events',);
      },
    },),
    ...([
      ['an empty file', ''],
      ['a header line with only a carriage return', '\r\n'],
      ['invalid JSON in the header', '{not json'],
      ['a header that is not an object', '[]'],
      ['an unsupported version', castWith({ version: 1, width: 80, height: 24, },)],
      ['a version 3 header without term', castWith({ version: 3, },)],
      ['a missing column count', castWith({ version: 3, term: { rows: 24, }, },)],
      ['a zero column count', castWith(headerWith(0, 24,),)],
      ['a negative row count', castWith(headerWith(80, -1,),)],
      ['a non-integer column count', castWith(headerWith(80.5, 24,),)],
      ['a string row count', castWith({ version: 3, term: { cols: 80, rows: '24', }, },)],
      ['a version 2 header without height', castWith({ version: 2, width: 80, },)],
      ['an event without three fields', castWith(headerWith(80, 24,), ['[0,"o"]',],)],
      ['an event that is not an array', castWith(headerWith(80, 24,), ['{}',],)],
      ['an event with invalid JSON', castWith(headerWith(80, 24,), ['[0,',],)],
      ['an event with a non-numeric time', castWith(headerWith(80, 24,), ['["0","o","hi"]',],)],
      ['an event with a negative time', castWith(headerWith(80, 24,), ['[-1,"o","hi"]',],)],
      ['an event with a non-text code', castWith(headerWith(80, 24,), ['[0,1,"hi"]',],)],
      ['an event with an empty code', castWith(headerWith(80, 24,), ['[0,"","hi"]',],)],
      ['an output event with non-text data', castWith(headerWith(80, 24,), ['[0,"o",1]',],)],
      ['an input event with non-text data', castWith(headerWith(80, 24,), ['[0,"i",1]',],)],
      ['a resize event with non-text data', castWith(headerWith(80, 24,), ['[0,"r",1]',],)],
      ['a resize event without an x separator', castWith(headerWith(80, 24,), ['[0,"r","8024"]',],)],
      ['a resize event with non-numeric sizes', castWith(headerWith(80, 24,), ['[0,"r","80xabc"]',],)],
      ['a resize event with too many parts', castWith(headerWith(80, 24,), ['[0,"r","80x24x1"]',],)],
    ] as const).map(function malformedCase([label, text,],) {
      return it({
        name: `rejects ${label}`,
        fn: async () => {
          const caught = caughtFrom(text,);
          expect(caught,).toBeInstanceOf(MalformedCastError,);
          expect((caught as MalformedCastError).detail.length,).toBeGreaterThan(0,);
        },
      },);
    },),
  ],
},);
