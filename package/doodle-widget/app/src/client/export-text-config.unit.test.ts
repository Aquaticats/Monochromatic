/**
 Unit tests for the percentage grammar that turns stored text positions into
 export fractions.

 Covers each accepted percentage shape (zero, fractional, half and full) and
 malformed and non-finite inputs that must be rejected instead of becoming NaN.

 @module
 */

import {
  describe,
  expect,
  it,
} from '@monochromatic-dev/test-harness-core/ts';

import {
  InvalidTextPositionError,
  parsePercentagePosition,
} from '../../dist/final/node/index.mjs';

//region Fixtures

/**
 Accepted stored positions and the fractions they must produce.
 */
const VALID_POSITIONS: readonly {
  readonly raw: string;
  readonly fraction: number;
}[] = [
  {
    raw: '0%',
    fraction: 0,
  },
  {
    raw: '12.5%',
    fraction: 0.125,
  },
  {
    raw: '50%',
    fraction: 0.5,
  },
  {
    raw: '100%',
    fraction: 1,
  },
  {
    raw: ' 25% ',
    fraction: 0.25,
  },
  {
    raw: '1e2%',
    fraction: 1,
  },
];

/**
 Stored positions that are malformed or not finite, each rejected by the parser.
 */
const INVALID_POSITIONS: readonly string[] = [
  '',
  '   ',
  '%',
  '50',
  '50%%',
  '50px',
  '50%junk',
  'not-a-percent',
  'NaN%',
  'Infinity%',
  '1e999%',
  '.%',
  '50.%',
  '--1%',
  '1e%',
];

//endregion Fixtures

/**
 Runs one call and returns the value it threw.

 @param call - operation expected to throw

 @returns the thrown value
 */
function caughtFrom(call: () => unknown,): unknown {
  try {
    call();
  }
  catch (error) {
    return error;
  }
  throw new Error('expected the call to throw',);
}

await describe({
  name: '',
  children: [
    describe({
      name: parsePercentagePosition.name,
      children: [
        ...VALID_POSITIONS.map(function buildValidCase({
          raw,
          fraction,
        }) {
          return it({
            name: `parses ${JSON.stringify(raw,)} as ${String(fraction,)}`,
            fn: async function parseValidPosition() {
              expect(parsePercentagePosition(raw,),).toBe(fraction,);
            },
          },);
        },),

        ...INVALID_POSITIONS.map(function buildInvalidCase(raw,) {
          return it({
            name: `rejects ${JSON.stringify(raw,)}`,
            fn: async function rejectInvalidPosition() {
              const caught = caughtFrom(() => parsePercentagePosition(raw,),);
              expect(caught,).toBeInstanceOf(InvalidTextPositionError,);
              expect((caught as InvalidTextPositionError).rawPosition,).toBe(raw,);
              expect((caught as Error).message,).toContain('not a finite percentage',);
            },
          },);
        },),
      ],
    },),
  ],
},);
