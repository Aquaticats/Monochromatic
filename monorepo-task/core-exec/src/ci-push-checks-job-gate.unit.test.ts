/**
 The last step of each job with a check: which checks it names, the commands it prints beside them, and the status it
 ends the job with.

 The `steps` context is written here in the shape the runner hands over with `toJSON(steps)`: each step with an id,
 with its `outcome`, its `conclusion` and its `outputs`. A check step carries `continue-on-error`, so a failed one
 reads `outcome: failure` beside `conclusion: success`. The programs run as the workflow runs them, the checked-in source
 on the runner's own Node; the one stand-in is the Pants launcher a task-list step calls.

 @module
 */

import {
  describe,
  expect,
  it,
} from '@monochromatic-dev/test-harness-core/ts';
import { spawnSync, } from 'node:child_process';
import {
  chmod,
  mkdir,
  mkdtemp,
  readFile,
  rm,
  writeFile,
} from 'node:fs/promises';
import { join, } from 'node:path';
import { fileURLToPath, } from 'node:url';
import { scratchRoot, } from '@monochromatic-dev/test-harness-core/ts/scratch-root.ts';

import {
  annotationLineOf,
  commandLineOfTask,
  failedChecksOf,
  stepResultsOf,
  type FailedCheck,
} from '../dist/final/node/ci-push-checks-testing.mjs';

//region The programs and the context they read

/**
 The repository root, where every program of the workflow runs.
 */
const REPOSITORY_ROOT = fileURLToPath(new URL('../../../../', import.meta.url,),);

/**
 The gate program, run as the workflow starts it.
 */
const GATE_PROGRAM = join(import.meta.dirname, 'ci-push-checks-job-gate.ts',);

/**
 The task-list program, run as the workflow starts it.
 */
const TASK_LIST_PROGRAM = join(import.meta.dirname, 'ci-push-checks-check-tasks.ts',);

/**
 A commit a plan answer names as the start of a check's range.
 */
const SINCE = 'c'.repeat(40,);

/**
 One step as `toJSON(steps)` holds it.

 @param options - what the step's work ended as, and what it published

 @returns the step's entry

 @example
 ```ts
 stepOf({ outcome: 'failure' });
 ```
 */
function stepOf({
  outcome,
  outputs = {},
}: {
  readonly outcome: string;
  readonly outputs?: Readonly<Record<string, string>>;
},): Readonly<Record<string, unknown>> {
  return {
    outputs,
    outcome,
    // `continue-on-error` makes a failed step conclude as a success.
    conclusion: outcome === 'failure' ? 'success' : outcome,
  };
}

/**
 The checks a job's gate names for one steps context.

 @param options - the job, the plan's selected ids, and the context

 @returns each check that did not pass

 @example
 ```ts
 failedOf({ job: 'quick', checksRun: 'lint', steps: { lint: stepOf({ outcome: 'failure' }) } });
 ```
 */
function failedOf({
  job,
  checksRun,
  steps,
  checksElsewhere = '',
}: {
  readonly job: string;
  readonly checksRun: string;
  readonly steps: Readonly<Record<string, unknown>>;
  readonly checksElsewhere?: string;
},): readonly FailedCheck[] {
  return failedChecksOf({
    job,
    checksRun,
    checksElsewhere,
    steps: stepResultsOf({ text: JSON.stringify(steps, undefined, 2,), },),
  },);
}

/**
 The ids of some failed checks.
 */
function idsOf(failed: readonly FailedCheck[],): readonly string[] {
  return failed.map(function idOf(check: FailedCheck,): string {
    return check.id;
  },);
}

/**
 A fixture folder of its own, with a stand-in `pants` that fails one target and a file for a step's outputs.
 */
type Fixture = AsyncDisposable & {
  /**
   The environment a program of the fixture runs with.
   */
  readonly environment: Readonly<Record<string, string>>;
  /**
   The file a step's outputs are appended to.
   */
  readonly outputs: string;
};

/**
 The stand-in for the repository's `pants`, and a stand-in only: it fails the one target the fixture names.
 */
const STAND_IN_PANTS = `#!/usr/bin/env node
process.exit(process.argv.at(-1) === process.env.STAND_IN_FAILING_TARGET ? 1 : 0);
`;

/**
 Creates one fixture.

 @param failing - the Pants target the stand-in fails

 @returns the fixture; declare it with `await using`

 @example
 ```ts
 await using fixture = await createFixture({ failing: '//package/logger/core:build' });
 ```
 */
async function createFixture({ failing, }: { readonly failing: string; },): Promise<Fixture> {
  /**
   The fixture's own folder, under the harness scratch root and never the system temporary directory.
   */
  const folder = await mkdtemp(join(scratchRoot(), 'ci-push-checks-job-gate-',),);
  await chmod(folder, 0o700,);
  /**
   The folder the stand-in lives in, which goes first on `PATH`.
   */
  const standIn = join(folder, 'stand-in',);
  await mkdir(standIn, { mode: 0o700, },);
  await writeFile(join(standIn, 'pants',), STAND_IN_PANTS,);
  await chmod(join(standIn, 'pants',), 0o755,);
  await mkdir(join(folder, 'home',),);
  /**
   The file a step's outputs are appended to.
   */
  const outputs = join(folder, 'outputs',);
  await writeFile(outputs, '',);
  return {
    outputs,
    environment: {
      PATH: `${standIn}:${process.env.PATH ?? '/usr/bin:/bin'}`,
      HOME: join(folder, 'home',),
      GITHUB_OUTPUT: outputs,
      STAND_IN_FAILING_TARGET: failing,
    },
    async [Symbol.asyncDispose](): Promise<void> {
      await rm(folder, { recursive: true, force: true, },);
    },
  };
}

/**
 One run of a program of the workflow at the repository root.

 @param options - the program and the environment of its step

 @returns its status and both streams

 @example
 ```ts
 runStepProgram({ program: GATE_PROGRAM, environment: {} });
 ```
 */
function runStepProgram({
  program,
  environment,
}: {
  readonly program: string;
  readonly environment: Readonly<Record<string, string>>;
},): {
  readonly status: number;
  readonly stdout: string;
  readonly stderr: string;
} {
  /**
   What the step answered.
   */
  const done = spawnSync(
    process.execPath,
    [program,],
    {
      cwd: REPOSITORY_ROOT,
      encoding: 'utf8',
      env: environment,
    },
  );
  return {
    status: done.status ?? (-1),
    stdout: done.stdout,
    stderr: done.stderr,
  };
}

//endregion The programs and the context they read

await describe({
  name: '',
  children: [
    //region Which checks the step names
    describe({
      name: failedChecksOf.name,
      children: [
        it({
          name: 'names a check whose step failed while the runner concludes it a success, and no check that passed or was not selected',
          fn: async () => {
            /**
             The quick job's steps: two selected checks, one of them failed, and one check the plan left out.
             */
            const failed = failedOf({
              job: 'quick',
              checksRun: 'lint committed-file-drift logger-fuzz',
              steps: {
                plan: stepOf({ outcome: 'success', outputs: { 'check-lint-since': SINCE, }, },),
                lint: stepOf({ outcome: 'failure', },),
                'committed-file-drift': stepOf({ outcome: 'success', },),
                'toolchain-lock-drift': stepOf({ outcome: 'skipped', },),
              },
            },);
            expect(idsOf(failed,),).toStrictEqual(['lint',],);
            expect(failed[0]?.commands,).toStrictEqual([
              `SINCE=${SINCE} node package/monorepo-task/core-exec/src/ci-push-checks-lint-changed.ts`,
            ],);
          },
        },),
        it({
          name: 'names a task the heavy job\'s loop reported as failed, with that task\'s command alone',
          fn: async () => {
            const failed = failedOf({
              job: 'heavy-linux',
              checksRun: 'build-p-map unit-p-map',
              steps: {
                tasks: stepOf({
                  outcome: 'failure',
                  outputs: {
                    'build-p-map-outcome': 'success',
                    'unit-p-map-outcome': 'failure',
                  },
                },),
              },
            },);
            expect(idsOf(failed,),).toStrictEqual(['unit-p-map',],);
            expect(failed[0]?.commands,).toStrictEqual([
              'pants --no-pantsd export-codegen //package/upstream-fork/p-map:test.unit',
            ],);
          },
        },),
        it({
          name: 'names a selected check that reported nothing, as when a setup step failed before the loop started',
          fn: async () => {
            const failed = failedOf({
              job: 'heavy-linux',
              checksRun: 'lint build-p-map logger-fuzz',
              steps: {
                tasks: stepOf({ outcome: 'skipped', },),
                'logger-fuzz': stepOf({ outcome: 'skipped', },),
              },
            },);
            expect(idsOf(failed,),).toStrictEqual(['build-p-map', 'logger-fuzz',],);
            expect(failed.map(function outcomeOfCheck(check: FailedCheck,): string {
              return check.outcome;
            },),).toStrictEqual(['', 'skipped',],);
          },
        },),
        it({
          name: 'names a check whose step ran and failed even when the plan\'s answer did not reach the step',
          fn: async () => {
            /**
             The checks named when the plan's answer is empty.
             */
            const failed = failedOf({
              job: 'oxlint-packages',
              checksRun: '',
              steps: { 'oxlint-packages': stepOf({ outcome: 'failure', },), },
            },);
            expect(idsOf(failed,),).toStrictEqual(['oxlint-packages',],);
          },
        },),
        it({
          name: 'excuses a skipped check another machine of the job runs, and neither one that failed nor one that is not named',
          fn: async () => {
            /**
             The ids named on one machine of the Android job, by what the linter's step ended as and what runs elsewhere.
             */
            const named = ({ outcome, checksElsewhere, }: { readonly outcome: string; readonly checksElsewhere: string; },): readonly string[] =>
              idsOf(failedOf({
                job: 'music-player-android-app',
                checksRun: 'linter-kotlin music-player-android-app',
                checksElsewhere,
                steps: {
                  'linter-kotlin': stepOf({ outcome, },),
                  'music-player-android-app': stepOf({ outcome: 'success', },),
                },
              },),);
            expect(named({ outcome: 'skipped', checksElsewhere: 'linter-kotlin', },),).toStrictEqual([],);
            expect(named({ outcome: 'failure', checksElsewhere: 'linter-kotlin', },),).toStrictEqual(['linter-kotlin',],);
            expect(named({ outcome: 'skipped', checksElsewhere: '', },),).toStrictEqual(['linter-kotlin',],);
            expect(named({ outcome: 'skipped', checksElsewhere: 'music-player-android-app', },),).toStrictEqual(['linter-kotlin',],);
          },
        },),
        it({
          name: 'refuses a job the catalogue names no check for, and a steps value that holds no steps',
          fn: async () => {
            expect(function unknownJob(): void {
              failedOf({ job: 'status', checksRun: '', steps: {}, },);
            },).toThrow('no check for the job status',);
            expect(function noObject(): void {
              stepResultsOf({ text: '[]', },);
            },).toThrow('no object of steps',);
            expect(function noJson(): void {
              stepResultsOf({ text: '', },);
            },).toThrow();
            expect(function noStep(): void {
              stepResultsOf({ text: '{"lint":"failure"}', },);
            },).toThrow('under lint',);
          },
        },),
      ],
    },),
    //endregion Which checks the step names
    //region What the step prints
    describe({
      name: annotationLineOf.name,
      children: [
        it({
          name: 'writes one workflow command whose line breaks and percent signs cannot end it',
          fn: async () => {
            /**
             The line for a check whose command holds the two things a workflow command reads.
             */
            const line = annotationLineOf({
              check: {
                id: 'lint',
                title: 'lint the changed files',
                outcome: 'failure',
                commands: ['first 100% command', 'second\ncommand',],
              },
            },);
            expect(line,).toBe(
              '::error title=Check lint did not pass::lint (lint the changed files) did not pass: its step ended "failure".%0ARun it again at the repository root with:%0Afirst 100%25 command%0Asecond%0Acommand',
            );
          },
        },),
        it({
          name: 'points to the check\'s own step when no command is written down',
          fn: async () => {
            const line = annotationLineOf({
              check: {
                id: 'new-check',
                title: 'a check added later',
                outcome: '',
                commands: [],
              },
            },);
            expect(line,).toContain('it reported no outcome',);
            expect(line,).toContain('the step "new-check" in .github/workflows/push-checks.yml',);
          },
        },),
      ],
    },),
    describe({
      name: commandLineOfTask.name,
      children: [
        it({
          name: 'writes a runnable target\'s forwarded words behind the separator, and a build target\'s flags as variables',
          fn: async () => {
            // `core.fuzz:fuzz` is a `run_shell_command` target, which `export-codegen` would not run.
            expect(commandLineOfTask({ words: ['//package/logger/core.fuzz:fuzz', '--', '--budget', '3000',], },),).toBe(
              'pants --no-pantsd run //package/logger/core.fuzz:fuzz -- --budget 3000',
            );
            expect(commandLineOfTask({ words: ['//package/logger/core:build', '--', '--budget', '3000',], },),).toBe(
              'usage_budget=3000 pants --no-pantsd export-codegen //package/logger/core:build',
            );
          },
        },),
        it({
          name: 'quotes a word a shell would otherwise read as more than one word or as a command',
          fn: async () => {
            expect(commandLineOfTask({ words: ['//package/logger/core:build', '--', '--name=a;b\'$(c)',], },),).toBe(
              String.raw`usage_name=a\;b\'\$\(c\) pants --no-pantsd export-codegen //package/logger/core:build`,
            );
          },
        },),
      ],
    },),
    //endregion What the step prints
    //region The programs the workflow runs
    describe({
      name: 'the programs as the workflow runs them',
      children: [
        it({
          name: 'ends the job red with the failed check named, and green when every check it ran passed',
          fn: async () => {
            await using fixture = await createFixture({ failing: '', },);
            const red = runStepProgram({
              program: GATE_PROGRAM,
              environment: {
                ...fixture.environment,
                GITHUB_JOB: 'quick',
                CHECKS_RUN: 'lint committed-file-drift',
                STEPS: JSON.stringify({
                  lint: stepOf({ outcome: 'failure', },),
                  'committed-file-drift': stepOf({ outcome: 'success', },),
                },),
              },
            },);
            expect(red.status,).toBe(1,);
            // The annotation and the summary line share one stream, so the log keeps their order.
            expect(red.stdout.startsWith('::error title=Check lint did not pass::',),).toBe(true,);
            expect(red.stdout,).not.toContain('committed-file-drift',);
            expect(red.stdout.trimEnd().endsWith('Failed in the job "quick": lint',),).toBe(true,);
            const green = runStepProgram({
              program: GATE_PROGRAM,
              environment: {
                ...fixture.environment,
                GITHUB_JOB: 'quick',
                CHECKS_RUN: 'lint',
                STEPS: JSON.stringify({ lint: stepOf({ outcome: 'success', },), },),
              },
            },);
            expect(green.status,).toBe(0,);
            expect(green.stdout,).toContain('Every check the job "quick" ran passed.',);
            expect(green.stderr,).toBe('',);
          },
        },),
        it({
          name: 'ends red when the step was handed no steps, so a miswired step cannot pass a job',
          fn: async () => {
            await using fixture = await createFixture({ failing: '', },);
            expect(runStepProgram({
              program: GATE_PROGRAM,
              environment: {
                ...fixture.environment,
                GITHUB_JOB: 'quick',
                CHECKS_RUN: 'lint',
              },
            },).status,).toBe(1,);
          },
        },),
        it({
          name: 'carries the commands of the failed tasks alone from a task-list step to the job\'s last step',
          fn: async () => {
            await using fixture = await createFixture({ failing: '//package/logger/core:test.burst-capacity', },);
            const list = runStepProgram({
              program: TASK_LIST_PROGRAM,
              environment: {
                ...fixture.environment,
                TASKS: '//package/logger/core:build\n//package/logger/core:test:burst-capacity\n',
              },
            },);
            expect(list.status,).toBe(1,);
            /**
             The step's one output line, as the runner reads it.
             */
            const line = (await readFile(fixture.outputs, 'utf8',)).trim();
            expect(line.startsWith('repeat=',),).toBe(true,);
            const gate = runStepProgram({
              program: GATE_PROGRAM,
              environment: {
                ...fixture.environment,
                GITHUB_JOB: 'heavy-linux',
                CHECKS_RUN: 'logger-fuzz',
                STEPS: JSON.stringify({
                  'logger-fuzz': stepOf({ outcome: 'failure', outputs: { repeat: line.slice('repeat='.length,), }, },),
                },),
              },
            },);
            expect(gate.status,).toBe(1,);
            expect(gate.stdout,).toContain('%0Apants --no-pantsd export-codegen //package/logger/core:test.burst-capacity',);
            expect(gate.stdout,).not.toContain('//package/logger/core:build',);
          },
        },),
      ],
    },),
    //endregion The programs the workflow runs
  ],
},);
