/**
 Controls for asking GitHub for the newest finished whole runs of `main` and reading their logs: one request lists the
 runs, and a cancelled job's missing log does not throw away the rest of a run's printed log.
 */

import {
  describe,
  expect,
  it,
} from '@monochromatic-dev/test-harness-core/ts';

import {
  jobLogTextOfRun,
  type MeasuredTimesGhRunner,
  newestWholeRuns,
} from '../dist/final/node/ci-push-checks-package-testing.mjs';

/**
 One finished scheduled run entry of the API's answer.

 @param id - the run's identifier

 @param conclusion - how the run ended

 @returns the entry

 @example
 ```ts
 runEntry(1, 'success');
 ```
 */
function runEntry(id: number, conclusion: string,): {
  readonly id: number;
  readonly conclusion: string;
  readonly created_at: string;
  readonly event: string;
} {
  return {
    id,
    conclusion,
    created_at: `2026-12-2${String(id % 10,)}T05:00:00Z`,
    event: 'schedule',
  };
}

await describe({
  name: newestWholeRuns.name,
  children: [
    it({
      name: 'asks GitHub once and keeps the three newest finished scheduled runs',
      fn: async () => {
        /**
         The requests the fake `gh` received.
         */
        const requests: (readonly string[])[] = [];
        /**
         A fake `gh` answering a list with a cancelled run first.
         */
        const runGh: MeasuredTimesGhRunner = async function answer(request,) {
          requests.push(request.args,);
          return {
            exitCode: 0,
            stdout: JSON.stringify({
              workflow_runs: [
                runEntry(1, 'cancelled',),
                runEntry(2, 'success',),
                runEntry(3, 'failure',),
                runEntry(4, 'success',),
                {
                  ...runEntry(5, 'success',),
                  event: 'push',
                },
                runEntry(6, 'success',),
              ],
            },),
            stderr: '',
          };
        };
        /**
         The runs the answer leaves.
         */
        const runs = await newestWholeRuns({
          runGh,
        },);
        expect(requests.length,).toBe(1,);
        expect(requests[0]?.[0],).toBe('api',);
        expect(requests[0]?.[3],).toContain('event=schedule',);
        expect(runs,).toStrictEqual([
          {
            id: 2,
            conclusion: 'success',
            createdAt: '2026-12-22T05:00:00Z',
          },
          {
            id: 3,
            conclusion: 'failure',
            createdAt: '2026-12-23T05:00:00Z',
          },
          {
            id: 4,
            conclusion: 'success',
            createdAt: '2026-12-24T05:00:00Z',
          },
        ],);
      },
    },),
    it({
      name: 'throws when the run list cannot be read',
      fn: async () => {
        /**
         A fake `gh` that failed.
         */
        const runGh: MeasuredTimesGhRunner = async function answer() {
          return {
            exitCode: 1,
            stdout: '',
            stderr: 'network down',
          };
        };
        /**
         The failure reading the list throws.
         */
        let failure: unknown;
        try {
          await newestWholeRuns({
            runGh,
          },);
        }
        catch (error) {
          failure = error;
        }
        expect(String(failure,),).toContain('network down',);
      },
    },),
  ],
},);

await describe({
  name: jobLogTextOfRun.name,
  children: [
    it({
      name: 'keeps the printed jobs when one cancelled job has no log',
      fn: async () => {
        /**
         A fake `gh` that exits 1 with the partial log on stdout.
         */
        const runGh: MeasuredTimesGhRunner = async function answer() {
          return {
            exitCode: 1,
            stdout: 'browser tests (1/1)\tUNKNOWN STEP\t2026-12-26T05:00:00Z package-time package/a/core 1000\n',
            stderr: 'log not found: 42\n',
          };
        };
        /**
         The log text kept.
         */
        const text = await jobLogTextOfRun({
          runGh,
          runId: 7,
        },);
        expect(text,).toContain('package-time package/a/core 1000',);
      },
    },),
    it({
      name: 'throws when the log could not be read at all',
      fn: async () => {
        /**
         A fake `gh` that failed with no output.
         */
        const runGh: MeasuredTimesGhRunner = async function answer() {
          return {
            exitCode: 1,
            stdout: '',
            stderr: 'not found',
          };
        };
        /**
         The failure reading the log throws.
         */
        let failure: unknown;
        try {
          await jobLogTextOfRun({
            runGh,
            runId: 7,
          },);
        }
        catch (error) {
          failure = error;
        }
        expect(String(failure,),).toContain('not found',);
      },
    },),
  ],
},);
