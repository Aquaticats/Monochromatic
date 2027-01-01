import {
  describe,
  expect,
  it,
} from '@monochromatic-dev/test-harness-core/ts';

import { stripAnsi, } from '../dist/final/node/testing.mjs';

/** Iteration count for long-run equivalence cases; large enough to exercise the linear scan, fast to compare. */
const LONG_RUN = 100_000;

/** Sequence count for O(n^2)-sensitive accumulator cases; modest so the pre-refactor array-spread stays fast. */
const MANY_SEQUENCES = 5_000;

await describe({
  name: '',
  children: [
    describe({
      name: stripAnsi.name,
      children: [
        it({
          name: 'removes single color code',
          fn: async () => {
            expect(stripAnsi('\u001B[31merror\u001B[0m',),).toBe('error',);
          },
        },),
        it({
          name: 'removes multiple color codes',
          fn: async () => {
            expect(stripAnsi('\u001B[1;31mx\u001B[0m \u001B[33mwarning\u001B[0m',),)
              .toBe('x warning',);
          },
        },),
        it({
          name: 'returns plain text unchanged',
          fn: async () => {
            expect(stripAnsi('no colors here',),).toBe('no colors here',);
          },
        },),
        it({
          name: 'handles empty string',
          fn: async () => {
            expect(stripAnsi('',),).toBe('',);
          },
        },),
        it({
          name: 'returns all-whitespace input unchanged',
          fn: async () => {
            expect(stripAnsi('   ',),).toBe('   ',);
          },
        },),
        it({
          name: 'preserves a lone ESC not followed by [',
          fn: async () => {
            expect(stripAnsi('\u001BZ',),).toBe('\u001BZ',);
          },
        },),
        it({
          name: 'preserves an ESC[ sequence with no digits',
          fn: async () => {
            expect(stripAnsi('\u001B[m',),).toBe('\u001B[m',);
          },
        },),
        it({
          name: 'preserves an ESC[ sequence with an invalid terminator',
          fn: async () => {
            expect(stripAnsi('\u001B[31x',),).toBe('\u001B[31x',);
          },
        },),
        it({
          name: 'preserves a parameter run that does not start with a digit',
          fn: async () => {
            expect(stripAnsi('\u001B[1;xm',),).toBe('\u001B[1;xm',);
          },
        },),
        it({
          name: 'strips a multi-parameter sequence',
          fn: async () => {
            expect(stripAnsi('\u001B[1;31;42mtext\u001B[0m',),).toBe('text',);
          },
        },),
        it({
          name: 'leaves a long plain run unchanged',
          fn: async () => {
            const plain = 'a'.repeat(LONG_RUN,);
            expect(stripAnsi(plain,),).toBe(plain,);
          },
        },),
        it({
          name: 'strips a long digit-run sequence',
          fn: async () => {
            expect(stripAnsi(`\u001B[${'9'.repeat(LONG_RUN,)}mZ`,),).toBe('Z',);
          },
        },),
        it({
          name: 'preserves a long digit run with an invalid terminator',
          fn: async () => {
            const seq = `\u001B[${'9'.repeat(LONG_RUN,)}z`;
            expect(stripAnsi(seq,),).toBe(seq,);
          },
        },),
        it({
          name: 'strips many consecutive sequences',
          fn: async () => {
            expect(
              stripAnsi('\u001B[0m'.repeat(MANY_SEQUENCES,),),
            ).toBe('',);
          },
        },),
        it({
          name: 'strips many interleaved sequences preserving plain text',
          fn: async () => {
            expect(
              stripAnsi('a\u001B[31m'.repeat(MANY_SEQUENCES,),),
            )
              .toBe('a'.repeat(MANY_SEQUENCES,),);
          },
        },),
      ],
    },),
  ],
},);
