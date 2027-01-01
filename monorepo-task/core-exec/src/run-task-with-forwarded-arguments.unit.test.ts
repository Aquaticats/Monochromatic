/**
 Controls the translation of Pants run words into the task environment its body reads.

 @module
 */

import {
  describe,
  expect,
  it,
} from '@monochromatic-dev/test-harness-core/ts';

import {
  forwardedUsageEnvironment,
} from '../dist/final/node/ci-push-checks-testing.mjs';

await describe({
  name: '',
  children: [
    describe({
      name: forwardedUsageEnvironment.name,
      children: [
        it({
          name: 'sets flag values and defaults alongside the forwarded positional words',
          fn: async () => {
            const environment = forwardedUsageEnvironment({
              spec: {
                flags: [
                  { name: 'budget', kind: 'value', default: '60000', },
                  { name: 'write', kind: 'boolean', },
                ],
                positionals: [
                  { name: 'mode', variadic: false, required: true, },
                  { name: 'paths', variadic: true, required: false, },
                ],
              },
              words: ['--budget=3000', '--write', 'check', 'one path', 'second',],
              environment: { PATH: '/bin', usage_old: 'gone', },
            },);
            expect(environment,).toStrictEqual({
              PATH: '/bin',
              usage_budget: '3000',
              usage_write: 'true',
              usage_mode: 'check',
              usage_paths: "'one path' second",
              usage_paths_json: '["one path","second"]',
            },);
          },
        },),
        it({
          name: 'applies a positional default and refuses a missing required flag or argument',
          fn: async () => {
            expect(forwardedUsageEnvironment({
              spec: {
                flags: [],
                positionals: [{ name: 'host', variadic: false, required: false, default: 'nginx.org', },],
              },
              words: [],
              environment: {},
            },),).toStrictEqual({ usage_host: 'nginx.org', },);
            let caught: unknown;
            try {
              forwardedUsageEnvironment({
                spec: {
                  flags: [{ name: 'label', kind: 'value', required: true, },],
                  positionals: [],
                },
                words: [],
                environment: {},
              },);
            }
            catch (error) {
              caught = error;
            }
            expect(caught,).toBeInstanceOf(Error,);
            expect((caught as Error).message,).toContain('missing required flag --label',);
            let positionalError: unknown;
            try {
              forwardedUsageEnvironment({
                spec: {
                  flags: [],
                  positionals: [{ name: 'mode', variadic: false, required: true, },],
                },
                words: [],
                environment: {},
              },);
            }
            catch (error) {
              positionalError = error;
            }
            expect(positionalError,).toBeInstanceOf(Error,);
            expect((positionalError as Error).message,).toContain('missing required argument mode',);
          },
        },),
      ],
    },),
  ],
},);
