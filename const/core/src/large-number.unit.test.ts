/**
 Tests for the names of the powers of one thousand.

 @module
 */

import {
  describe,
  expect,
  it,
} from '@monochromatic-dev/test-harness-core/ts';

import {
  BILLION,
  MILLION,
  THOUSAND,
  TRILLION,
} from '../dist/final/neutral/index.mjs';

await describe({
  name: 'large-number',
  children: [
    it({
      name: 'are the short-scale powers of 1000',
      fn: async () => {
        expect(THOUSAND,).toBe(1_000,);
        expect(MILLION,).toBe(1_000_000,);
        expect(BILLION,).toBe(1_000_000_000,);
        expect(TRILLION,).toBe(1_000_000_000_000,);
      },
    },),
  ],
},);
