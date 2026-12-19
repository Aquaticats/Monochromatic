/**
 The status rule of the `cargo-shadow-suite` push check: the suite's own zero passes, its 69 for a run that left named
 tests out passes and is reported, and every other status fails the step.

 @module
 */

import {
  describe,
  expect,
  it,
} from '@monochromatic-dev/test-harness-core/ts';

import {
  acceptedCargoShadowSuiteStatus,
  CARGO_SHADOW_SUITE_TASK,
  runCargoShadowSuite,
} from '../dist/final/node/ci-push-checks-testing.mjs';

await describe({
  name: '',
  children: [
    describe({
      name: acceptedCargoShadowSuiteStatus.name,
      children: [
        it({
          name: 'accepts a run of every test and a degraded run that left named tests out with their reasons',
          fn: async () => {
            expect(acceptedCargoShadowSuiteStatus({ status: 0, },),).toBe(true,);
            expect(acceptedCargoShadowSuiteStatus({ status: 69, },),).toBe(true,);
          },
        },),
        it({
          name: 'refuses a failed test, a build failure and any other nonzero status',
          fn: async () => {
            for (const status of [1, 100, 101, 127,]) {
              expect(acceptedCargoShadowSuiteStatus({ status, },),).toBe(false,);
            }
          },
        },),
      ],
    },),
    describe({
      name: runCargoShadowSuite.name,
      children: [
        it({
          name: 'gives the injected runner the cargo-shadow test task request and returns its outcome',
          fn: async () => {
            const seen: string[] = [];
            const outcome = await runCargoShadowSuite({
              runProgram: async ({ file, args, },) => {
                seen.push(file, ...args,);
                return { status: 69, stdout: '', stderr: '', };
              },
              request: {
                file: 'pants',
                args: ['--no-pantsd', 'export-codegen', CARGO_SHADOW_SUITE_TASK,],
                cwd: '/checkout',
              },
            },);
            expect(seen,).toStrictEqual(['pants', '--no-pantsd', 'export-codegen', CARGO_SHADOW_SUITE_TASK,],);
            expect(outcome.status,).toBe(69,);
          },
        },),
      ],
    },),
  ],
},);
