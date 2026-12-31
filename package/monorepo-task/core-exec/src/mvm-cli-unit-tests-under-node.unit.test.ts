/**
 The nightly check that runs the mvm unit tests with every TypeScript stand-in under Node: what its wrapper refuses
 when no test file ran, when a stand-in chose Bun after all, and when no test file recorded a runtime.

 @module
 */

import {
  describe,
  expect,
  it,
} from '@monochromatic-dev/test-harness-core/ts';

import {
  nodeStandInRunProblem,
  TEST_FILE_STARTED_LINE,
} from '../dist/final/node/ci-push-checks-testing.mjs';

/**
 One discovery output that says one test file started.
 */
const ONE_FILE_RAN = `${TEST_FILE_STARTED_LINE}src/a.unit.test.ts\n`;

await describe({
  name: 'the mvm unit tests under Node check',
  children: [
    it({
      name: 'refuses a run that started no test file',
      fn: async () => {
        const problem = nodeStandInRunProblem({
          output: '',
          runtimes: [],
        },);
        expect(problem,).toContain('no test file ran',);
      },
    },),
    it({
      name: 'refuses a run whose stand-in chose Bun after all, naming its path',
      fn: async () => {
        const problem = nodeStandInRunProblem({
          output: ONE_FILE_RAN,
          runtimes: ['/usr/local/bin/bun',],
        },);
        expect(problem,).toContain('/usr/local/bin/bun',);
      },
    },),
    it({
      name: 'refuses a run whose test files recorded no stand-in runtime',
      fn: async () => {
        const problem = nodeStandInRunProblem({
          output: ONE_FILE_RAN,
          runtimes: [],
        },);
        expect(problem,).toContain('stand-in runtime',);
      },
    },),
    it({
      name: 'passes a run whose test file chose Node',
      fn: async () => {
        const problem = nodeStandInRunProblem({
          output: ONE_FILE_RAN,
          runtimes: ['/usr/bin/node',],
        },);
        expect(problem,).toBe('',);
      },
    },),
  ],
},);
