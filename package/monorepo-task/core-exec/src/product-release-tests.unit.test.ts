/**
 Holds the IDE and music player release workflows and the Rust tests action to the owner's decision of 2026-12-26: both
 releases run their own tests, nothing is attested, tagged, published or signed with the release key before the tests
 passed, and no job waits for or starts another run.

 The workflows and the action are parsed as the runner reads them. Where the action repeats a step of the push checks'
 `rust-tests` job, the expected value is read from that job, so the two cannot drift apart silently.

 @module
 */

import {
  describe,
  expect,
  it,
} from '@monochromatic-dev/test-harness-core/ts';
import { readFile, } from 'node:fs/promises';
import { join, } from 'node:path';
import { parse, } from 'yaml';

/**
 The repository root.
 */
const CHECKOUT = join(import.meta.dirname, '../../../..',);

/**
 The tests action both release workflows use.
 */
const TESTS_ACTION = './.github/actions/release-rust-tests';

/**
 The step program that names a product's crates.
 */
const SELECTION_PROGRAM = 'product-release-tests-packages.ts';

/**
 The step program the push checks run to prepare a Rust test leg.
 */
const PREPARE_PROGRAM = 'ci-push-checks-rust-tests-prepare-runner.ts';

/**
 The step program that installs the Ubuntu packages a Rust test leg needs.
 */
const LIBRARIES_PROGRAM = 'ci-push-checks-system-libraries-install.ts';

/**
 The step program that tests the selected crates.
 */
const TESTS_PROGRAM = 'ci-push-checks-rust-tests-changed.ts';

/**
 The Android host check step program.
 */
const ANDROID_CHECKS_PROGRAM = 'ci-push-checks-android-app-checks.ts';

/**
 One step of a workflow or composite action.
 */
type Step = {
  readonly uses?: string;
  readonly run?: string;
  readonly name?: string;
  readonly id?: string;
  readonly if?: string;
  readonly env?: Readonly<Record<string, string>>;
  readonly with?: Readonly<Record<string, unknown>>;
};

/**
 One job of a workflow.
 */
type Job = {
  readonly needs?: string | readonly string[];
  readonly if?: string;
  readonly permissions?: Readonly<Record<string, string>> | string;
  readonly steps?: readonly Step[];
  readonly 'timeout-minutes'?: number;
};

/**
 A workflow file.
 */
type Workflow = {
  readonly jobs?: Readonly<Record<string, Job>>;
};

/**
 A composite action file.
 */
type Action = {
  readonly runs?: {
    readonly steps?: readonly Step[];
  };
};

/**
 Reads and parses a workflow.

 @param name - its file name under `.github/workflows`

 @returns its text and jobs

 @example
 ```ts
 const release = await workflowOf('ide-release.yml');
 ```
 */
async function workflowOf(name: string,): Promise<{
  readonly text: string;
  readonly jobs: Readonly<Record<string, Job>>;
}> {
  /**
   The workflow's text.
   */
  const text = await readFile(
    join(
      CHECKOUT,
      '.github',
      'workflows',
      name,
    ),
    'utf8',
  );
  /**
   The parsed workflow.
   */
  const parsed = parse(text,) as Workflow;
  return {
    text,
    jobs: parsed.jobs ?? {},
  };
}

/**
 Reads and parses the tests action.

 @returns its text and steps

 @example
 ```ts
 const action = await testsAction();
 ```
 */
async function testsAction(): Promise<{
  readonly text: string;
  readonly steps: readonly Step[];
}> {
  /**
   The action's text.
   */
  const text = await readFile(
    join(
      CHECKOUT,
      '.github',
      'actions',
      'release-rust-tests',
      'action.yml',
    ),
    'utf8',
  );
  /**
   The parsed action.
   */
  const parsed = parse(text,) as Action;
  return {
    text,
    steps: parsed.runs?.steps ?? [],
  };
}

/**
 The jobs a job waits for.

 @param job - the job

 @returns each needed job

 @example
 ```ts
 needsOf({ needs: ['detect', 'tests'] }); // ['detect', 'tests']
 ```
 */
function needsOf(job: Job,): readonly string[] {
  if (job.needs === undefined) return [];
  return (typeof job.needs) === 'string' ? [job.needs,] : job.needs;
}

/**
 The steps of a job.

 @param job - the job

 @returns its steps, empty for none

 @example
 ```ts
 const steps = stepsOf(job);
 ```
 */
function stepsOf(job: Job,): readonly Step[] {
  return job.steps ?? [];
}

/**
 The index of the step of a job that runs a step program.

 @param job - the job

 @param program - the program's file name

 @returns its index, or -1 when the job runs no such step

 @example
 ```ts
 const at = stepRunning(job, 'ci-push-checks-rust-tests-changed.ts');
 ```
 */
function stepRunning(
  job: Job,
  program: string,
): number {
  return stepsOf(job,)
    .findIndex(function runsProgram(step: Step,): boolean {
      return (step.run ?? '')
        .includes(program,);
    },);
}

/**
 The index of the step of a job that uses an action.

 @param job - the job

 @param action - the action's `uses` value, or its prefix

 @returns its index, or -1 when the job uses no such action

 @example
 ```ts
 const at = stepUsing(job, './.github/actions/pants-setup');
 ```
 */
function stepUsing(
  job: Job,
  action: string,
): number {
  return stepsOf(job,)
    .findIndex(function usesAction(step: Step,): boolean {
      return (step.uses ?? '')
        .startsWith(action,);
    },);
}

/**
 The step of a job that runs a program.

 @param job - the job

 @param program - the program's file name

 @returns the step

 @throws {@link Error} when the job runs no such step

 @example
 ```ts
 const step = stepThatRuns(job, 'ci-push-checks-rust-tests-changed.ts');
 ```
 */
function stepThatRuns(
  job: Job,
  program: string,
): Step {
  /**
   The step's index.
   */
  const at = stepRunning(
    job,
    program,
  );
  if (at === (-1))
    throw new Error(`The job runs no step with ${program}.`,);
  return stepsOf(job,)[at] ?? {};
}

/**
 The step of a job that uses an action.

 @param job - the job

 @param action - the action's `uses` value, or its prefix

 @returns the step

 @throws {@link Error} when the job uses no such action

 @example
 ```ts
 const step = stepThatUses(job, './.github/actions/pants-setup');
 ```
 */
function stepThatUses(
  job: Job,
  action: string,
): Step {
  /**
   The step's index.
   */
  const at = stepUsing(
    job,
    action,
  );
  if (at === (-1))
    throw new Error(`The job uses no action ${action}.`,);
  return stepsOf(job,)[at] ?? {};
}

/**
 The workflows this test holds, with the product each tests job passes the action.
 */
const RELEASES: readonly (readonly [
  string,
  string,
])[] = [
  ['ide-release.yml', 'ide',],
  ['music-player-release.yml', 'music-player',],
];

/**
 The timeout a build-android job had before the Android host checks moved into it, in minutes (its comment named the
 longest of 9 successful runs: 21.6 minutes on 2026-12-24).
 */
const APK_BUILD_MINUTES_WITHOUT_CHECKS = 45;

/**
 The measured time of the Android host checks in run 51681402680 on 2026-12-24, in minutes.
 */
const MEASURED_ANDROID_CHECKS_MINUTES = 21;

await describe({
  name: 'the IDE and music player releases run their own tests',
  children: [
    ...RELEASES.map(function release([file, product,]: readonly [
      string,
      string,
    ]) {
      return describe({
        name: file,
        children: [
          it({
            name: 'runs its tests itself in a tests job beside the builds, and waits for no other run',
            fn: async function ownTests() {
              const { text, jobs, } = await workflowOf(file,);
              expect(Object.keys(jobs,),).toContain('tests',);
              expect(Object.keys(jobs,),).not.toContain('proof',);
              expect(text,).not.toContain('product-release-proof',);
              expect(text,).not.toContain('release-proof/',);
              expect(text,).not.toContain('actions: write',);
              expect(text,).not.toContain('WAIT_MINUTES',);
              expect(text,).not.toContain('gh workflow run',);
              expect(text,).not.toContain('gh run wait',);
              for (const job of Object.values(jobs,)) {
                expect(needsOf(job,),).not.toContain('proof',);
              }
              expect(Object.entries(jobs,)
                .filter(function writesRuns([, job,]: readonly [
                  string,
                  Job
                ],): boolean {
                  return ((typeof job.permissions) === 'object') && (job.permissions.actions === 'write');
                },)
                .map(function idOf([id,]: readonly [
                  string,
                  Job
                ],): string {
                  return id;
                },),).toStrictEqual([],);
              expect(Object.entries(jobs,)
                .filter(function writesContents([, job,]: readonly [
                  string,
                  Job
                ],): boolean {
                  return ((typeof job.permissions) === 'object') && (job.permissions.contents === 'write');
                },)
                .map(function idOf([id,]: readonly [
                  string,
                  Job
                ],): string {
                  return id;
                },),).toStrictEqual(['release'],);
              const tests = jobs.tests ?? {};
              expect(needsOf(tests,),).toContain('detect',);
              expect(tests.if,).toContain("needs.detect.outputs.should_build == 'true'",);
              expect(tests.permissions,).toStrictEqual({ contents: 'read', },);
              const steps = stepsOf(tests,);
              const checkout = steps.findIndex(function checksOut(step: Step,): boolean {
                return (step.uses ?? '')
                  .startsWith('actions/checkout@',);
              },);
              const action = stepUsing(tests, TESTS_ACTION,);
              expect(checkout,).toBeGreaterThanOrEqual(0,);
              expect(action,).toBeGreaterThan(checkout,);
              expect(steps[action]?.with?.product,).toBe(product,);
            },
          },),
        ],
      },);
    },),
    describe({
      name: 'the IDE release',
      children: [
        it({
          name: 'runs the tests beside its builds and needs them before attesting and publishing',
          fn: async function ideNeeds() {
            const { jobs, } = await workflowOf('ide-release.yml',);
            const tests = jobs.tests ?? {};
            const build = jobs.build ?? {};
            const checksums = jobs.checksums ?? {};
            const release = jobs.release ?? {};
            expect(needsOf(tests,),).toContain('detect',);
            expect(needsOf(tests,),).not.toContain('build',);
            expect(needsOf(build,),).toContain('detect',);
            expect(needsOf(build,),).not.toContain('tests',);
            for (const needed of ['detect', 'tests', 'build',])
              expect(needsOf(checksums,),).toContain(needed,);
            for (const needed of ['detect', 'tests', 'build', 'checksums',])
              expect(needsOf(release,),).toContain(needed,);
            expect(checksums.if,).toContain("needs.detect.outputs.should_build == 'true'",);
            expect(release.if,).toContain("needs.detect.outputs.should_build == 'true'",);
          },
        },),
      ],
    }),
    describe({
      name: 'the music player release',
      children: [
        it({
          name: 'needs the tests wherever it needed the proof, keeping its partial-run conditions',
          fn: async function playerNeeds() {
            const { jobs, } = await workflowOf('music-player-release.yml',);
            const tests = jobs.tests ?? {};
            const buildAndroid = jobs['build-android'] ?? {};
            const checksums = jobs.checksums ?? {};
            const release = jobs.release ?? {};
            expect(needsOf(tests,),).toContain('detect',);
            for (const needed of ['detect', 'tests',])
              expect(needsOf(buildAndroid,),).toContain(needed,);
            expect(buildAndroid.if,).toContain("needs.detect.outputs.should_build == 'true' && needs.detect.outputs.build_android == 'true'",);
            for (const needed of [
              'detect',
              'tests',
              'build-desktop',
              'build-flatpak',
              'build-android',
              'android-fresh-runner',
            ])
              expect(needsOf(checksums,),).toContain(needed,);
            expect(checksums.if,).toContain('!cancelled()',);
            expect(checksums.if,).toContain("needs.detect.outputs.should_build == 'true'",);
            expect(checksums.if,).toContain("needs.tests.result == 'success'",);
            for (const needed of [
              'detect',
              'tests',
              'checksums',
              'build-desktop',
              'build-flatpak',
            ])
              expect(needsOf(release,),).toContain(needed,);
            expect(release.if,).toContain('!cancelled() && !failure()',);
            expect(release.if,).toContain("needs.detect.outputs.should_build == 'true'",);
            expect(release.if,).toContain("needs.checksums.result == 'success'",);
            expect(release.if,).toContain("needs.detect.outputs.dry_run == 'true'",);
            expect(release.if,).toContain("needs.build-desktop.result == 'success' && needs.build-flatpak.result == 'success'",);
          },
        },),
        it({
          name: 'runs the Android host checks after the toolchain is on PATH and before the release key is read',
          fn: async function androidChecksBeforeKey() {
            const { jobs, } = await workflowOf('music-player-release.yml',);
            for (const id of ['build-android', 'android-fresh-runner',]) {
              /**
               The job's steps.
               */
              const job = jobs[id] ?? {};
              /**
               Where its check step, its PATH step, its SDK export and its release key restore stand.
               */
              const checks = stepRunning(
                job,
                ANDROID_CHECKS_PROGRAM,
              );
              const toolchainOnPath = stepsOf(job,)
                .findIndex(function putsOnPath(step: Step,): boolean {
                  return (step.run ?? '')
                    .includes('chromapm bin',);
                },);
              const sdk = stepRunning(
                job,
                'export-android-sdk',
              );
              const key = stepRunning(
                job,
                'restore-release-key',
              );
              expect(checks,).toBeGreaterThanOrEqual(0,);
              expect(toolchainOnPath,).toBeGreaterThanOrEqual(0,);
              expect(sdk,).toBeGreaterThanOrEqual(0,);
              expect(key,).toBeGreaterThanOrEqual(0,);
              expect(checks,).toBeGreaterThan(toolchainOnPath,);
              expect(checks,).toBeGreaterThan(sdk,);
              expect(checks,).toBeLessThan(key,);
              expect(stepsOf(job,)[checks]?.env?.SHARD,).toBeUndefined();
            }
            for (const id of ['build-android', 'android-fresh-runner',]) {
              expect(jobs[id]?.['timeout-minutes'],)
                .toBeGreaterThanOrEqual(APK_BUILD_MINUTES_WITHOUT_CHECKS + MEASURED_ANDROID_CHECKS_MINUTES,);
            }
          },
        },),
      ],
    }),
    describe({
      name: 'the release Rust tests action',
      children: [
        it({
          name: 'follows the push checks\' rust-tests steps in their order, with the same toolchain components and compositor cache, and saves no cache or record',
          fn: async function actionSteps() {
            const { steps, text, } = await testsAction();
            const pushChecks = await workflowOf('push-checks.yml',);
            const rustTests = pushChecks.jobs['rust-tests'] ?? {};
            const setup = stepThatUses(rustTests, './.github/actions/pants-setup',);
            const rustSetup = stepThatUses(rustTests, './.github/actions/rust-toolchain-setup',);
            const repoSetup = stepThatUses(rustTests, './.github/actions/repo-tools-setup',);
            const restore = stepThatUses(rustTests, 'actions/cache/restore@',);
            const selection = steps.findIndex(function selects(step: Step,): boolean {
              return (step.run ?? '')
                .includes(SELECTION_PROGRAM,);
            },);
            const prepare = steps.findIndex(function prepares(step: Step,): boolean {
              return (step.run ?? '')
                .includes(PREPARE_PROGRAM,);
            },);
            const libraries = steps.findIndex(function installs(step: Step,): boolean {
              return (step.run ?? '')
                .includes(LIBRARIES_PROGRAM,);
            },);
            const toolchain = steps.findIndex(function setsToolchain(step: Step,): boolean {
              return (step.uses ?? '')
                .startsWith('./.github/actions/rust-toolchain-setup',);
            },);
            const tools = steps.findIndex(function setsTools(step: Step,): boolean {
              return (step.uses ?? '')
                .startsWith('./.github/actions/repo-tools-setup',);
            },);
            const cache = steps.findIndex(function restores(step: Step,): boolean {
              return (step.uses ?? '')
                .startsWith('actions/cache/restore@',);
            },);
            const tests = steps.findIndex(function testsCrates(step: Step,): boolean {
              return (step.run ?? '')
                .includes(TESTS_PROGRAM,);
            },);
            const evidence = steps.findIndex(function uploads(step: Step,): boolean {
              const path = step.with?.path;
              return ((step.uses ?? '')
                .startsWith('actions/upload-artifact@',))
                && ((typeof path) === 'string') && (path === 'target/window-test-evidence/');
            },);
            expect([selection, prepare, libraries, toolchain, tools, cache, tests, evidence,],)
              .not
              .toContain(-1,);
            expect([
              selection,
              prepare,
              libraries,
              toolchain,
              tools,
              cache,
              tests,
              evidence,
            ],).toEqual([
              selection,
              prepare,
              libraries,
              toolchain,
              tools,
              cache,
              tests,
              evidence,
            ].toSorted(function byOrder(left: number, right: number,): number {
              return left - right;
            },),);
            expect(steps[selection]?.id,).toBeDefined();
            expect(steps[prepare]?.env?.PACKAGES,).toBe(`\${{ steps.${steps[selection]?.id ?? ''}.outputs.packages }}`,);
            expect(steps[tests]?.env?.PACKAGES,).toBe(`\${{ steps.${steps[selection]?.id ?? ''}.outputs.packages }}`,);
            expect(steps[tests]?.env?.SHARD,).toBeUndefined();
            expect(steps[toolchain]?.with?.components,).toBe(rustSetup.with?.components,);
            expect(steps[tools]?.with?.tools,).toBe(repoSetup.with?.tools,);
            expect(steps[cache]?.with?.path,).toBe(restore.with?.path,);
            expect(steps[cache]?.with?.key,).toBe(restore.with?.key,);
            expect(steps[evidence]?.if,).toContain('steps.rust-tests.outcome == \'failure\'',);
            expect(setup.with,).toBeUndefined();
            expect(text,).not.toContain('actions/cache/save',);
            expect(text,).not.toContain('ci-push-checks-job-gate.ts',);
            expect(steps.some(function isRecord(step: Step,): boolean {
              return (step.name ?? '')
                .startsWith('record ',);
            },),).toBe(false,);
          },
        },),
      ],
    }),
  ],
},);
