/**
 Tests that a suite samples its wall-clock start before child dispatch begins.
 This file holds one test because the guard stubs the global `performance.now`;
 a sibling test in the same process would read the stub and pollute the order.
 
 @module
 */

import {
  describe,
  expect,
  it,
} from '@monochromatic-dev/test-harness-core';
import type { ItOptions, } from '@monochromatic-dev/test-harness-core';

await describe({
  // oxlint-disable-next-line no-restricted-syntax/prefer-describe-function-ref-name -- harness self-test; the function under test IS the local binding, so `describe.name` is circular
  name: 'describe duration',
  children: [
    it({
      name: 'samples suite duration before dispatching children',
      fn: async ({ sinon, },) => {
        const events: string[] = [];
        const realNow = performance.now.bind(performance,);
        const stub = sinon.stub(performance, 'now',);
        stub.callsFake(() => {
          events.push('now',);
          return realNow();
        },);
        const childOptions: ItOptions = {
          name: 'dispatch marker',
          fn: async () => {},
        };
        Object.defineProperty(childOptions, 'l', {
          configurable: true,
          get() {
            events.push('dispatch',);
            return undefined;
          },
        },);

        await describe({
          name: 'duration-probe-suite',
          concurrency: Number.POSITIVE_INFINITY,
          children: [it(childOptions,),],
        },);

        const startSample = events.indexOf('now',);
        const dispatch = events.indexOf('dispatch',);
        expect(startSample,).toBeGreaterThan(-1,);
        expect(dispatch,).toBeGreaterThan(-1,);
        expect(startSample,).toBeLessThan(dispatch,);
      },
    },),
  ],
},);
