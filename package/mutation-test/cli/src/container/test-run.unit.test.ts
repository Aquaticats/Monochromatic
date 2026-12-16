import {
  mkdtemp,
  rm,
  writeFile,
} from 'node:fs/promises';
import { join, } from 'node:path';

import { scratchRoot, } from '@monochromatic-dev/test-harness-core/ts/scratch-root.ts';
import {
  describe,
  expect,
  it,
} from '@monochromatic-dev/test-harness-core/ts';

import {
  runTests,
  verdictOfTestRun,
} from '../../dist/final/node/index.mjs';

//region Fixture

/**
 Creates a throwaway directory under the test scratch root and removes it on disposal.
 
 @returns Existing directory usable as a working directory.
 
 @example
 ```ts
 await using fixture = await scratchDirectory();
 ```
 */
async function scratchDirectory(): Promise<{
  readonly path: string;
  readonly [Symbol.asyncDispose]: () => Promise<void>;
}> {
  const path = await mkdtemp(join(
    scratchRoot(),
    'mutation-test-run-',
  ),);
  return {
    path,
    async [Symbol.asyncDispose](): Promise<void> {
      await rm(
        path,
        {
          force: true,
          recursive: true,
        },
      );
    },
  };
}

/**
 Timeout used for the short fixture test processes.
 */
const FIXTURE_TIMEOUT_MS = 5_000;

/**
 How long one fixture test file sleeps before exiting successfully, chosen so
 the single file fits comfortably inside one per-mutant budget.
 */
const FIXTURE_FILE_SLEEP_MS = 2_000;

/**
 Per-mutant timeout that fits one sleeping fixture file but not two, so a
 budget renewed per file lets both pass while an aggregate budget times out.
 */
const FIXTURE_AGGREGATE_BUDGET_MS = 3_000;

/**
 Stand-in spawn diagnostic; test-run.ts formats the real one after `spawn error: `
 and the runTests cases above exercise that boundary.
 */
const STAND_IN_SPAWN_DETAIL = 'spawn error: stand-in spawn detail';

//endregion Fixture

await describe({
  name: '',
  children: [
    describe({
      name: runTests.name,
      children: [
        it({
          name: 'reports spawnError when the child process cannot start',
          fn: async () => {
            await using fixture = await scratchDirectory();
            /**
             Working directory whose absence makes Node fail to spawn.
             */
            const missingDirectory = join(
              fixture.path,
              'absent',
            );
            /**
             Outcome for the unstartable test file.
             */
            const outcome = await runTests({
              cwd: missingDirectory,
              tests: ['subject.unit.test.mjs',],
              timeoutMs: FIXTURE_TIMEOUT_MS,
            },);
            expect(outcome.kind,).toBe('spawnError',);
            expect(outcome.detail,).toContain('spawn error:',);
          },
        },),
        it({
          name: 'spends one per-mutant timeout across all selected test files',
          fn: async () => {
            await using fixture = await scratchDirectory();
            /**
             Test file that succeeds slowly, so two files exceed one budget.
             */
            const slowTest = 'slow.unit.test.mjs';
            await writeFile(
              join(
                fixture.path,
                slowTest,
              ),
              `setTimeout(() => {}, ${String(FIXTURE_FILE_SLEEP_MS)});\n`,
              'utf8',
            );
            /**
             Outcome for two slow files under one per-mutant timeout.
             */
            const outcome = await runTests({
              cwd: fixture.path,
              tests: [slowTest, slowTest,],
              timeoutMs: FIXTURE_AGGREGATE_BUDGET_MS,
            },);
            expect(outcome.kind,).toBe('timeout',);
          },
          timeout: FIXTURE_AGGREGATE_BUDGET_MS * 3,
        },),
        it({
          name: 'reports failed when a started test exits nonzero',
          fn: async () => {
            await using fixture = await scratchDirectory();
            /**
             Test file whose process starts and then exits nonzero.
             */
            const failingTest = 'failing.unit.test.mjs';
            await writeFile(
              join(
                fixture.path,
                failingTest,
              ),
              'process.exit(1);\n',
              'utf8',
            );
            /**
             Outcome for a test file Node started and that failed.
             */
            const outcome = await runTests({
              cwd: fixture.path,
              tests: [failingTest,],
              timeoutMs: FIXTURE_TIMEOUT_MS,
            },);
            expect(outcome.kind,).toBe('failed',);
            expect(outcome.detail,).toContain('exited with 1',);
          },
        },),
      ],
    },),
    describe({
      name: verdictOfTestRun.name,
      children: [
        it({
          name: 'classifies started test runs as survived, timeout, or killed',
          fn: async () => {
            expect(verdictOfTestRun({
              kind: 'passed',
              durationMs: 1,
              detail: '',
            },),).toBe('survived',);
            expect(verdictOfTestRun({
              kind: 'timeout',
              durationMs: 1,
              detail: '',
            },),).toBe('timeout',);
            expect(verdictOfTestRun({
              kind: 'failed',
              durationMs: 1,
              detail: 'test exited with 1',
            },),).toBe('killed',);
          },
        },),
        it({
          name: 'throws the spawn diagnostic instead of crediting a kill',
          fn: async () => {
            let caught: unknown;
            try {
              verdictOfTestRun({
                kind: 'spawnError',
                durationMs: 1,
                detail: STAND_IN_SPAWN_DETAIL,
              },);
            }
            catch (error) {
              caught = error;
            }
            expect(caught,).toBeInstanceOf(Error,);
            expect((caught as Error).message,).toContain('test could not start:',);
            expect((caught as Error).message,).toContain(STAND_IN_SPAWN_DETAIL,);
          },
        },),
      ],
    },),
  ],
},);
