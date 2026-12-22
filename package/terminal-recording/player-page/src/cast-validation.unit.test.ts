/**
 Unit coverage for the cast format and limit validation.
 */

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
      ['an event with an unknown code', castWith(headerWith(80, 24,), ['[0,"x","hi"]',],)],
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
