import {
  describe,
  expect,
  it,
} from '@monochromatic-dev/test-harness-core/ts';

import {
  DEFAULT_DAYS_BACK,
  DaysBackArgumentError,
  parseDaysBack,
} from '../dist/final/node/index.mjs';

await describe({
  name: parseDaysBack.name,
  children: [
    it({
      name: 'defaults when the argument is omitted and parses positive numbers',
      fn: async function defaultsAndParses() {
        expect(parseDaysBack(),).toBe(DEFAULT_DAYS_BACK,);
        for (const raw of ['1', '7', '0.5',]) {
          expect(parseDaysBack(raw,),).toBe(Number(raw,),);
        }
      },
    },),
    it({
      name: 'rejects blank, non-numeric, non-finite and non-positive values naming the argument',
      fn: async function rejectsInvalid() {
        for (const raw of ['', '   ', 'abc', 'NaN', 'Infinity', '0', '-1',]) {
          let caught: unknown;
          try {
            parseDaysBack(raw,);
          }
          catch (error) {
            caught = error;
          }
          expect(caught,).toBeInstanceOf(DaysBackArgumentError,);
          const { message, } = caught as Error;
          expect(message,).toContain(JSON.stringify(raw,),);
          expect(message,).toContain('days-back',);
        }
      },
    },),
  ],
},);
