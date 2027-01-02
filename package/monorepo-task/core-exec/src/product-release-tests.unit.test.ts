/**
 Holds the Browser Selector, IDE and music player release workflows and the Rust tests action to the owner's decision of
 2026-12-26: each release runs its own tests, nothing is attested, tagged, published or signed with the release key
 before the tests passed, and no job waits for or starts another run.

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
 The step program that runs the selected crates' speed tasks.
 */
const SPEED_TASKS_PROGRAM = 'product-release-speed-tasks.ts';

/**
 The Android host check step program.
 */
const ANDROID_CHECKS_PROGRAM = 'ci-push-checks-android-app-checks.ts';

/**
 The step program that installs the tools of one leg of the Android host checks.
 */
const ANDROID_TOOLCHAIN_PROGRAM = 'ci-push-checks-android-app-toolchain.ts';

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
  readonly 'runs-on'?: unknown;
  readonly env?: Readonly<Record<string, string>>;
  readonly uses?: string;
  readonly with?: Readonly<Record<string, unknown>>;
  readonly secrets?: Readonly<Record<string, string>>;
  readonly strategy?: {
    readonly 'fail-fast'?: boolean;
    readonly matrix?: {
      readonly include?: readonly Readonly<Record<string, unknown>>[];
    };
  };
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
  ['browser-selector-release.yml', 'browser-selector',],
  ['ide-release.yml', 'ide',],
  ['music-player-release.yml', 'music-player',],
];

await describe({
  name: 'the product releases run their own tests',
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
      name: 'the Browser Selector release',
      children: [
        it({
          name: 'tests and builds on named Ubuntu 24.04 x64 and arm64 runners in one run, with no approval job',
          fn: async function browserNeeds() {
            const { jobs, } = await workflowOf('browser-selector-release.yml',);
            expect(Object.keys(jobs,),).toEqual(['detect', 'tests', 'build', 'checksums', 'release',],);
            for (const id of ['tests', 'build',]) {
              const job = jobs[id] ?? {};
              expect(needsOf(job,),).toEqual(['detect',],);
              expect(job.if,).toContain("needs.detect.outputs.should_build == 'true'",);
              expect(job['runs-on'],).toBe(`\${{ matrix.runner }}`,);
              expect((job.strategy?.matrix?.include ?? [])
                .map(function entryOf(entry: Readonly<Record<string, unknown>>,): unknown {
                  return [entry.arch, entry.runner,];
                },),).toEqual([
                  ['x64', 'ubuntu-24.04',],
                  ['arm64', 'ubuntu-24.04-arm',],
                ],);
            }
            const checksums = jobs.checksums ?? {};
            const release = jobs.release ?? {};
            for (const needed of ['detect', 'tests', 'build',])
              expect(needsOf(checksums,),).toContain(needed,);
            for (const needed of ['detect', 'tests', 'build', 'checksums',])
              expect(needsOf(release,),).toContain(needed,);
          },
        },),
      ],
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
        it({
          name: 'rents the x64 tests and build through mvm, falls back to GitHub machines, and keeps arm64 on GitHub',
          fn: async function rentedX64() {
            const { jobs, } = await workflowOf('ide-release.yml',);
            const tests = jobs.tests ?? {};
            const build = jobs.build ?? {};
            for (const { job, x64Runner, } of [
              {
                job: tests,
                x64Runner: 'ubuntu-latest',
              },
              {
                job: build,
                x64Runner: 'ubuntu-24.04',
              },
            ]) {
              /**
               The expression that picks a leg's machine.
               */
              const runsOn = ((typeof job['runs-on']) === 'string') ? job['runs-on'] : '';
              expect(runsOn,).toBe(`\${{ matrix.runner }}`,);
              /**
               The matrix legs, each on GitHub's own machine.
               */
              const include = job.strategy?.matrix?.include ?? [];
              expect(include.map(function archOf(entry: Readonly<Record<string, unknown>>,): unknown {
                return entry.arch;
              },),).toEqual(['x64', 'arm64',],);
              expect(include.find(function isArch(entry: Readonly<Record<string, unknown>>,): boolean {
                return entry.arch === 'x64';
              },)?.runner,).toBe(x64Runner,);
              expect(include.find(function isArch(entry: Readonly<Record<string, unknown>>,): boolean {
                return entry.arch === 'arm64';
              },)?.runner,).toBe('ubuntu-24.04-arm',);
              expect(JSON.stringify(include,),).not.toContain('nscloud-',);
              expect(JSON.stringify(include,),).not.toContain('namespace-features',);
              expect(stepRunning(job, './.github/actions/namespace-machine-setup',),).toBe(-1,);
              expect(stepRunning(job, 'container-bounds-for-ci-runner.ts',),).toBeGreaterThanOrEqual(0,);
            }
            for (const { jobId, leg, } of [
              {
                jobId: 'tests-on-rented-machine',
                leg: 'tests',
              },
              {
                jobId: 'build-on-rented-machine',
                leg: 'build',
              },
            ]) {
              /**
               The job that asks the workflow of its own for a rented x64 leg.
               */
              const rented = jobs[jobId] ?? {};
              expect(rented.uses,).toBe('./.github/workflows/ide-release-x64-on-rented-machines.yml',);
              expect(needsOf(rented,),).toContain('detect',);
              expect(rented.permissions,).toStrictEqual({
                contents: 'read',
                'id-token': 'write',
              },);
              expect(rented.with?.leg,).toBe(leg,);
              if (leg === 'build')
                expect(rented.with?.version,).toBe(`\${{ needs.detect.outputs.version }}`,);
              expect(JSON.stringify(rented,),).toContain('secrets.GOOGLE_SIGN_IN_PROVIDER',);
            }
            for (const jobId of ['tests', 'build',])
              expect(needsOf(jobs[jobId] ?? {},),).toContain(`${jobId}-on-rented-machine`,);
            for (const jobId of ['checksums', 'release',]) {
              const needed = needsOf(jobs[jobId] ?? {},);
              expect(needed,).toContain('tests-on-rented-machine',);
              expect(needed,).toContain('build-on-rented-machine',);
            }
            /**
             The workflow of the x64 rented legs, which holds the Google sign-in by itself.
             */
            const rentedWorkflow = await workflowOf('ide-release-x64-on-rented-machines.yml',);
            expect(rentedWorkflow.text,).toContain('ide-release-x64-on-rented-machines.ts',);
            expect(rentedWorkflow.text,).not.toContain('stored-repository-v1-',);
            expect(rentedWorkflow.jobs?.leg?.env?.MACHINE_NAME?.startsWith('id-',),).toBe(true,);
            for (const id of ['detect', 'checksums', 'release',])
              expect(jobs[id]?.['runs-on'],).toBe('ubuntu-latest',);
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
            for (const needed of ['detect', 'tests', 'android-checks', 'desktop-e2e',])
              expect(needsOf(buildAndroid,),).toContain(needed,);
            expect(buildAndroid.if,).toContain("needs.detect.outputs.should_build == 'true' && needs.detect.outputs.build_android == 'true'",);
            for (const needed of [
              'detect',
              'tests',
              'android-checks',
              'desktop-e2e',
              'build-linux-x64',
              'build-desktop',
              'build-flatpak',
              'build-android',
              'android-fresh-runner',
            ])
              expect(needsOf(checksums,),).toContain(needed,);
            expect(checksums.if,).toContain('!cancelled()',);
            expect(checksums.if,).toContain("needs.detect.outputs.should_build == 'true'",);
            expect(checksums.if,).toContain("needs.tests.result == 'success'",);
            expect(checksums.if,).toContain("needs.android-checks.result == 'success'",);
            expect(checksums.if,).toContain("needs.desktop-e2e.result == 'success'",);
            for (const needed of [
              'detect',
              'tests',
              'android-checks',
              'desktop-e2e',
              'checksums',
              'build-linux-x64',
              'build-desktop',
              'build-flatpak',
            ])
              expect(needsOf(release,),).toContain(needed,);
            expect(release.if,).toContain('!cancelled() && !failure()',);
            expect(release.if,).toContain("needs.detect.outputs.should_build == 'true'",);
            expect(release.if,).toContain("needs.checksums.result == 'success'",);
            expect(release.if,).toContain("needs.detect.outputs.dry_run == 'true'",);
            expect(release.if,).toContain("needs.desktop-e2e.result == 'success'",);
            expect(release.if,).toContain("needs.build-desktop.result == 'success' && needs.build-flatpak.result == 'success'",);
          },
        },),
        it({
          name: 'runs its tests on x86_64 and ARM64 Linux, with the ARM64 leg on Ubuntu 26.04 for KDE Frameworks 6',
          fn: async function twoLegs() {
            const { jobs, } = await workflowOf('music-player-release.yml',);
            const tests = jobs.tests ?? {};
            /**
             The expression that picks the tests job's machine.
             */
            const runsOn = ((typeof tests['runs-on']) === 'string') ? tests['runs-on'] : '';
            expect((tests.strategy?.matrix?.include ?? [])
              .map(function archOf(entry: Readonly<Record<string, unknown>>,): unknown {
                return entry.arch;
              },),).toEqual(['x64', 'arm64',],);
            expect(tests.strategy?.['fail-fast'],).toBe(false,);
            expect(runsOn,).toContain("matrix.arch == 'arm64'",);
            expect(runsOn,).toContain("'ubuntu-26.04-arm'",);
            expect(runsOn,).toContain("'ubuntu-latest'",);
            expect(runsOn,).not.toContain("'ubuntu-24.04-arm'",);
          },
        },),
        it({
          name: 'gives the Android host checks a job of their own, with the legs, tools and downloads the push checks give them',
          fn: async function androidChecksOfTheirOwn() {
            const { jobs, } = await workflowOf('music-player-release.yml',);
            const checks = jobs['android-checks'] ?? {};
            const pushChecks = await workflowOf('push-checks.yml',);
            const model = pushChecks.jobs['music-player-android-app'] ?? {};
            expect(needsOf(checks,),).toEqual(['detect',],);
            expect(checks['timeout-minutes'],).toBe(model['timeout-minutes'],);
            for (const program of [ANDROID_TOOLCHAIN_PROGRAM, ANDROID_CHECKS_PROGRAM,]) {
              /**
               The step that runs the program, here and in the push checks.
               */
              const here = stepsOf(checks,)[stepRunning(checks, program,)];
              const there = stepsOf(model,)[stepRunning(model, program,)];
              expect(here?.run,).toBeDefined();
              expect(here?.run,).toBe(there?.run,);
              expect(here?.env,).toEqual(there?.env,);
            }
            const downloads = stepThatUses(checks, 'actions/cache/restore@',);
            expect(downloads.with,).toEqual(stepThatUses(model, 'actions/cache/restore@',).with,);
            // The build saves the Gradle downloads, and with those of the checks the entry would be too large.
            for (const id of ['build-android', 'android-fresh-runner',])
              expect(stepRunning(jobs[id] ?? {}, ANDROID_CHECKS_PROGRAM,),).toBe(-1,);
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
            const restore = stepsOf(rustTests,)
              .find(function isCompositorRestore(step: Step,): boolean {
                return ((step.uses ?? '').startsWith('actions/cache/restore@',))
                  && (step.with?.path === 'package/nested-wayland-session/cli/target/release/monochromatic-nested-wayland-session');
              },) ?? {};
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
            const speedTasks = steps.findIndex(function runsSpeedTasks(step: Step,): boolean {
              return (step.run ?? '')
                .includes(SPEED_TASKS_PROGRAM,);
            },);
            const evidence = steps.findIndex(function uploads(step: Step,): boolean {
              const path = step.with?.path;
              return ((step.uses ?? '')
                .startsWith('actions/upload-artifact@',))
                && ((typeof path) === 'string') && (path === 'target/window-test-evidence/');
            },);
            expect([selection, prepare, libraries, toolchain, tools, cache, tests, speedTasks, evidence,],)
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
              speedTasks,
              evidence,
            ],).toEqual([
              selection,
              prepare,
              libraries,
              toolchain,
              tools,
              cache,
              tests,
              speedTasks,
              evidence,
            ].toSorted(function byOrder(left: number, right: number,): number {
              return left - right;
            },),);
            expect(tests,).toBeLessThan(speedTasks,);
            expect(speedTasks,).toBeLessThan(evidence,);
            expect(steps[tests]?.if,).toContain("inputs.alpha != 'true'",);
            expect(steps[speedTasks]?.env?.PACKAGES,).toBe(`\${{ steps.${steps[selection]?.id ?? ''}.outputs.packages }}`,);
            expect(steps[speedTasks]?.if,).toBeUndefined();
            expect(steps[selection]?.id,).toBeDefined();
            expect(steps[prepare]?.env?.PACKAGES,).toBe(`\${{ steps.${steps[selection]?.id ?? ''}.outputs.packages }}`,);
            expect(steps[tests]?.env?.PACKAGES,).toBe(`\${{ steps.${steps[selection]?.id ?? ''}.outputs.packages }}`,);
            expect(steps[tests]?.env?.SHARD,).toBeUndefined();
            expect(steps[toolchain]?.with?.components,).toBe(rustSetup.with?.components,);
            expect(steps[tools]?.with?.tools,).toBe(repoSetup.with?.tools,);
            expect(steps[cache]?.with?.path,).toBe(restore.with?.path,);
            expect(steps[cache]?.with?.key,).toBe(restore.with?.key,);
            expect(steps[cache]?.with?.key,).toContain('runner.arch',);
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
