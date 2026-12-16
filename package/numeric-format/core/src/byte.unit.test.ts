/**
 Tests for `formatBytes`.
 
 @module
 */

import {
  BYTES_PER_GIB,
  BYTES_PER_KIB,
  BYTES_PER_MIB,
} from '@monochromatic-dev/const-core/ts';
import {
  describe,
  it,
} from '@monochromatic-dev/test-harness-core/ts';

import {
  formatBytes,
  NonFiniteNumberError,
} from '@monochromatic-dev/numeric-format-core';

await describe({
  name: formatBytes.name,
  children: [
    //region B branch: sub-KiB raw bytes

    it({
      name: 'renders 0 bytes as 0 B',
      fn: async ({ expect, },) => {
        expect(formatBytes(0,),).toBe('0 B',);
      },
    },),

    it({
      name: 'renders sub-KiB byte counts as raw bytes',
      fn: async ({ expect, },) => {
        expect(formatBytes(422,),).toBe('422 B',);
        expect(formatBytes(511,),).toBe('511 B',);
        expect(formatBytes(1_023,),).toBe('1023 B',);
      },
    },),

    //endregion B branch: sub-KiB raw bytes

    //region Input validation and rounding

    it({
      name: 'clamps negative counts to zero',
      fn: async ({ expect, },) => {
        expect(formatBytes(-1,),).toBe('0 B',);
        expect(formatBytes(-BYTES_PER_KIB,),).toBe('0 B',);
      },
    },),

    it({
      name: 'rounds fractional counts to the nearest byte',
      fn: async ({ expect, },) => {
        expect(formatBytes(0.4,),).toBe('0 B',);
        expect(formatBytes(1.5,),).toBe('2 B',);
        expect(formatBytes(1_023.4,),).toBe('1023 B',);
        expect(formatBytes(1_023.999,),).toBe('1 KiB',);
      },
    },),

    it({
      name: 'throws NonFiniteNumberError for NaN and infinities',
      fn: async ({ expect, },) => {
        for (const value of [Number.NaN, Number.POSITIVE_INFINITY, Number.NEGATIVE_INFINITY,]) {
          let caught: unknown;
          try {
            formatBytes(value,);
          }
          catch (error) {
            caught = error;
          }
          expect(caught,).toBeInstanceOf(NonFiniteNumberError,);
          const invalid = caught as NonFiniteNumberError;
          expect(invalid.name,).toBe('NonFiniteNumberError',);
          expect(invalid.formatter,).toBe(formatBytes.name,);
          if (Number.isNaN(value,))
            expect(Number.isNaN(invalid.value,),).toBe(true,);
          else
            expect(invalid.value,).toBe(value,);
          expect(invalid.message,).toContain(`received ${String(value,)}`,);
        }
      },
    },),

    //endregion Input validation and rounding

    //region KiB branch: whole KiB

    it({
      name: 'renders KiB-scale counts as whole KiB',
      fn: async ({ expect, },) => {
        expect(formatBytes(1_024,),).toBe('1 KiB',);
        expect(formatBytes(2_048,),).toBe('2 KiB',);
        expect(formatBytes(524_288,),).toBe('512 KiB',);
      },
    },),

    it({
      name: 'promotes rounded KiB to MiB instead of showing 1024 KiB',
      fn: async ({ expect, },) => {
        expect(formatBytes(BYTES_PER_MIB - (BYTES_PER_KIB / 2) - 1,),).toBe('1023 KiB',);
        expect(formatBytes(BYTES_PER_MIB - (BYTES_PER_KIB / 2),),).toBe('1.0 MiB',);
        expect(formatBytes(BYTES_PER_MIB - 1,),).toBe('1.0 MiB',);
      },
    },),

    //endregion KiB branch: whole KiB

    //region MiB branch: one decimal

    it({
      name: 'renders 1 MiB at lower boundary with one decimal',
      fn: async ({ expect, },) => {
        expect(formatBytes(1_048_576,),).toBe('1.0 MiB',);
      },
    },),

    it({
      name: 'renders mid-range MiB with one decimal',
      fn: async ({ expect, },) => {
        expect(formatBytes(1_572_864,),).toBe('1.5 MiB',);
        expect(formatBytes(129_499_136,),).toBe('123.5 MiB',);
      },
    },),

    it({
      name: 'promotes rounded MiB to GiB instead of showing 1024.0 MiB',
      fn: async ({ expect, },) => {
        expect(formatBytes(BYTES_PER_GIB - 1,),).toBe('1.0 GiB',);
      },
    },),

    //endregion MiB branch: one decimal

    //region GiB branch: one decimal

    it({
      name: 'renders 1 GiB at lower boundary with one decimal',
      fn: async ({ expect, },) => {
        expect(formatBytes(1_073_741_824,),).toBe('1.0 GiB',);
      },
    },),

    it({
      name: 'renders mid-range GiB with one decimal',
      fn: async ({ expect, },) => {
        expect(formatBytes(2_684_354_560,),).toBe('2.5 GiB',);
      },
    },),
    //endregion GiB branch: one decimal
  ],
},);
