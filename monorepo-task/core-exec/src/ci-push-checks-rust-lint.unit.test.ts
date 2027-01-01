/**
 Controls for the Rust lint check of the push checks: which crates the check chooser selects, which targets a crate's
 `BUILD` file declares, how the job judges what a task printed, and how the selected crates are spread over its shards.

 Every case gives the plan and the job their own ranges, files and stand-in programs, so no case needs a checkout, Pants
 or Cargo. The strings standing for what Pants, Clippy and rustfmt print are copied from real runs, named where they are
 defined.

 @module
 */

import {
  describe,
  expect,
  it,
} from '@monochromatic-dev/test-harness-core/ts';

import {
  CHECK_CATALOGUE,
  type ChangedPaths,
  type DependencyGraph,
  planOf,
  type PushCheck,
} from '../dist/final/node/ci-push-checks-testing.mjs';
import {
  crateLintTargetsOf,
  cratesAtOnceOf,
  decideRustLintCheck,
  findingsOfOutput,
  isRustLintCrateFolder,
  lintCrates,
  problemOfRun,
  runInBoundedPool,
  RUST_LINT_CHECK_ID,
  RUST_LINT_LEFT_OUT_CRATES,
  rustLintCratesOf,
  rustLintReachOf,
  rustLintShardCountOf,
  rustLintShardFoldersOf,
  summaryLinesOfLint,
  type OtherSystemLint,
  type RustJobPrerequisite,
} from '../dist/final/node/ci-push-checks-rust-lint-testing.mjs';
import { runStreamed, } from '../dist/final/node/ci-push-checks-package-testing.mjs';
import { ANDROID_APP_TASKS, } from '../dist/final/node/ci-push-checks-android-app-testing.mjs';

//region Fixtures

/**
 Bytes in one GiB, as the machines' memory is counted in these cases.
 */
const BYTES_PER_GIBIBYTE = 1_073_741_824;

/**
 Whole processors a hosted GitHub machine has.
 */
const HOSTED_RUNNER_PROCESSORS = 4;

/**
 Memory bytes a hosted GitHub machine has.
 */
const HOSTED_RUNNER_MEMORY_BYTES = 16 * BYTES_PER_GIBIBYTE;

/**
 Whole processors a Namespace machine of the trial has.
 */
const NAMESPACE_RUNNER_PROCESSORS = 16;

/**
 Memory bytes a Namespace machine of the trial has.
 */
const NAMESPACE_RUNNER_MEMORY_BYTES = 32 * BYTES_PER_GIBIBYTE;

/**
 Bound a task waits for the progress line and the release printed after it, in milliseconds.

 Reaching it means the pool never printed or released; no slow host makes a working program wait this long.
 */
const LAST_RESORT_BOUND_MILLISECONDS = 60_000;

/**
 The commit a record names.
 */
const RECORDED = 'a'.repeat(40,);

/**
 The commit the check chooser validates.
 */
const HEAD = 'f'.repeat(40,);

/**
 A library crate.
 */
const LIBRARY = 'package/a/core';

/**
 A crate that depends on {@link LIBRARY}.
 */
const PROGRAM = 'package/b/cli';

/**
 A crate nested below its package folder, as the Android app's bindings crate is.
 */
const NESTED = 'package/c/app/bindgen';

/**
 A fuzz sidecar, which the closure rule skips and Clippy does not.
 */
const SIDECAR = 'package/a/core.fuzz';

/**
 Every folder of the fixture that holds a crate, with a test's own crate and the one another check lints.
 */
const CARGO_FOLDERS: ReadonlySet<string> = new Set([
  LIBRARY,
  PROGRAM,
  NESTED,
  SIDECAR,
  'package/b/cli/tests/fixture-crate',
  ...Object.keys(RUST_LINT_LEFT_OUT_CRATES,),
],);

/**
 {@link PROGRAM} declares {@link LIBRARY}.
 */
const GRAPH: DependencyGraph = {
  folderOfName: new Map(),
  declares: new Map([
    [
      PROGRAM,
      [LIBRARY,],
    ],
  ],),
};

/**
 The tool lock with a Rust toolchain, a Zig and another tool.

 @param rust - the toolchain's version

 @param other - a tool no lint uses

 @returns the lock's text, a stand-in for `chromapm.lock.json`

 @example
 ```ts
 lockOf({ rust: 'nightly-2026-12-24', other: '1' });
 ```
 */
function lockOf({
  rust,
  other,
}: {
  readonly rust: string;
  readonly other: string;
},): string {
  return JSON.stringify({
    tools: {
      rust: { version: rust, },
      zig: { version: '0.0.0', },
      other: { version: other, },
    },
  },);
}

/**
 The plan's decision for a push to main whose record carries one state.

 @param paths - the paths changed since the recorded commit

 @param state - the recorded state token

 @param lockBefore - the tool lock at the recorded commit

 @param lockAfter - the tool lock at the head

 @returns the decision

 @example
 ```ts
 await decisionAfter({ paths: ['package/a/core/src/lib.rs'] });
 ```
 */
async function decisionAfter({
  paths,
  state = 'state=0',
  lockBefore = lockOf({
    rust: 'nightly-1',
    other: '1',
  },),
  lockAfter = lockOf({
    rust: 'nightly-1',
    other: '2',
  },),
  jobFiles,
}: {
  readonly paths: readonly string[];
  readonly state?: string;
  readonly lockBefore?: string;
  readonly lockAfter?: string;
  readonly jobFiles?: readonly string[];
},) {
  return await decideRustLintCheck({
    record: {
      kind: 'found',
      commit: RECORDED,
      state,
      observedAt: new Date('2026-12-24T00:00:00Z',),
    },
    kind: 'push-main',
    requestChanged: {
      start: '',
      paths: new Set(),
    },
    changedPathsFrom: async function changed(): Promise<ChangedPaths> {
      return {
        start: RECORDED,
        paths: new Set(paths,),
      };
    },
    graph: GRAPH,
    cargoFolders: CARGO_FOLDERS,
    headCommit: HEAD,
    textAt: async function textAt({ commit, }: { readonly commit: string; },): Promise<string> {
      return commit === HEAD ? lockAfter : lockBefore;
    },
    ...(jobFiles === undefined
      ? {}
      : {
        jobFilesFrom: async function jobFilesOfLint(): Promise<readonly string[]> {
          return jobFiles;
        },
      }),
  },);
}

/**
 Every crate the fixture's plan lints.
 */
const EVERY_CRATE = [
  LIBRARY,
  SIDECAR,
  PROGRAM,
  NESTED,
].join(' ',);

/**
 A `BUILD` target in the generated layout, a stand-in for a package's file.

 @param name - the target name

 @param runnable - what it runs

 @param args - its arguments

 @param dependencies - what it runs first

 @returns the target's text

 @example
 ```ts
 targetOf({ name: 'lint.clippy', runnable: 'cargo', args: ['clippy'] });
 ```
 */
function targetOf({
  name,
  runnable = 'cargo',
  args = [],
  dependencies = [],
}: {
  readonly name: string;
  readonly runnable?: string;
  readonly args?: readonly string[];
  readonly dependencies?: readonly string[];
},): string {
  /**
   A list's items, quoted as the generated layout writes them.
   */
  function quoted(items: readonly string[],): string {
    return items.map(function inQuotes(item: string,): string {
      return `"${item}"`;
    },)
      .join(', ',);
  }
  return [
    'adhoc_tool(',
    `    name="${name}",`,
    `    runnable="//:${runnable}",`,
    `    args=[${quoted(args,)}],`,
    `    execution_dependencies=[${quoted([':sources', ...dependencies,],)}],`,
    ')',
    '',
  ].join('\n',);
}

/**
 What a Pants task whose Clippy found an unused variable printed, cut to the lines that matter: from
 `pants --no-pantsd export-codegen //package/disposable-test-folders/core-rust:lint.clippy` on 2026-12-24 with a planted
 finding. Pants prints the program's output, then the failure with that output again.
 */
const CAPTURED_CLIPPY_FAILURE = [
  '18:53:35.27 [WARN]    Compiling proc-macro2 v1.0.107',
  '    Checking monochromatic-disposable-test-folders v0.1.0-alpha.1',
  'error: unused variable: `unused_capture_variable`',
  '  --> src/lib.rs:23:9',
  '   |',
  'error: could not compile `monochromatic-disposable-test-folders` (lib) due to 1 previous error',
  'warning: build failed, waiting for other jobs to finish...',
  '',
  "ProcessExecutionFailure: Process 'the `adhoc_tool` at package/disposable-test-folders/core-rust:lint.clippy' failed with exit code 101.",
  'stderr:',
  'error: unused variable: `unused_capture_variable`',
  '  --> src/lib.rs:23:9',
  'error: could not compile `monochromatic-disposable-test-folders` (lib test) due to 1 previous error',
].join('\n',);

/**
 A stand-in job: each task answers from a table, by default with a pass.

 @param folders - the crates

 @param buildTexts - each crate's `BUILD` text

 @param answers - a task to what it left

 @param fetchStatus - what fetching answers

 @param deadline - the moment after which no crate starts

 @param prerequisites - what crates need before their targets

 @param job - the job the stand-in run is in

 @param processors - whole processors the stand-in machine has

 @param totalMemoryBytes - memory bytes the stand-in machine has

 @returns the outcomes, the tasks run in order and the error lines

 @example
 ```ts
 await standInRun({ folders: ['package/a/core'], buildTexts });
 ```
 */
async function standInRun({
  folders,
  buildTexts,
  answers = new Map(),
  fetchStatus = 0,
  deadline = Number.POSITIVE_INFINITY,
  prerequisites = {},
  otherSystems = new Map(),
  cargoAnswers = new Map(),
  job = '',
  processors = HOSTED_RUNNER_PROCESSORS,
  totalMemoryBytes = HOSTED_RUNNER_MEMORY_BYTES,
}: {
  readonly folders: readonly string[];
  readonly buildTexts: ReadonlyMap<string, string>;
  readonly answers?: ReadonlyMap<string, { readonly status: number; readonly output: string; }>;
  readonly fetchStatus?: number;
  readonly deadline?: number;
  readonly prerequisites?: Readonly<Record<string, RustJobPrerequisite>>;
  readonly job?: string;
  readonly otherSystems?: ReadonlyMap<string, readonly OtherSystemLint[]>;
  readonly cargoAnswers?: ReadonlyMap<string, { readonly status: number; readonly output: string; }>;
  readonly processors?: number;
  readonly totalMemoryBytes?: number;
},) {
  /**
   The tasks run, in order.
   */
  const tasks: string[] = [];
  /**
   The limit each task was given.
   */
  const limits: number[] = [];
  /**
   The error lines printed.
   */
  const errors: string[] = [];
  /**
   The cargo runs, each as its crate and arguments.
   */
  const cargoRuns: string[] = [];
  /**
   The other lines printed.
   */
  const printed: string[] = [];
  /**
   What became of each crate.
   */
  const outcomes = await lintCrates({
    folders,
    cwd: '/checkout',
    deadline,
    processors,
    totalMemoryBytes,
    now: function moment(): number {
      return 1;
    },
    buildTextOf: async function buildTextOf({ folder, }: { readonly folder: string; },): Promise<string> {
      return buildTexts.get(folder,) ?? '';
    },
    fetch: async function fetch(): Promise<number> {
      return fetchStatus;
    },
    prerequisites,
    job,
    otherSystemLints: async function otherSystemLints({ folder, }: { readonly folder: string; },) {
      return otherSystems.get(folder,) ?? [];
    },
    runCargo: async function runCargo({
      folder,
      args,
    }: {
      readonly folder: string;
      readonly args: readonly string[];
    },) {
      cargoRuns.push(`${folder}: ${args.join(' ',)}`,);
      return cargoAnswers.get(folder,) ?? {
        status: 0,
        output: '',
      };
    },
    runTask: async function runTask({
      task,
      limitMilliseconds,
    }: {
      readonly task: string;
      readonly limitMilliseconds?: number;
    },) {
      tasks.push(task,);
      if (limitMilliseconds !== undefined) limits.push(limitMilliseconds,);
      return answers.get(task,) ?? {
        status: 0,
        output: '',
      };
    },
    print: function collectLine(line: string,): void {
      printed.push(line,);
    },
    printError: function collect(line: string,): void {
      errors.push(line,);
    },
  },);
  return {
    outcomes,
    tasks,
    limits,
    errors,
    cargoRuns,
    printed,
  };
}

/**
 Waits for one promise or for a timer, clearing the timer when the promise wins.

 @param waitFor - the promise to wait for

 @param milliseconds - how long the timer waits

 @returns nothing when either settles

 @example
 ```ts
 await waitAtMost({ waitFor: Promise.resolve(), milliseconds: 10 });
 ```
 */
async function waitAtMost({
  waitFor,
  milliseconds,
}: {
  readonly waitFor: Promise<void>;
  readonly milliseconds: number;
},): Promise<void> {
  const timedOut = Promise.withResolvers<void>();
  const timer = setTimeout(
    function timeOut(): void {
      timedOut.resolve();
    },
    milliseconds,
  );
  using _timerCleanup = {
    [Symbol.dispose](): void {
      clearTimeout(timer,);
    },
  };
  await Promise.race([waitFor, timedOut.promise,],);
}

/**
 The crate folder a Pants task address names.

 @param task - the task address

 @returns the crate folder

 @example
 ```ts
 crateOfTask('//package/a/core:lint:clippy'); // 'package/a/core'
 ```
 */
function crateOfTask(task: string,): string {
  return task.slice(
    '//'.length,
    task.indexOf(':', '//'.length,),
  );
}

/**
 A crate with a Clippy target and no format check.
 */
const CLIPPY_ONLY_CRATE = targetOf({
  name: 'lint.clippy',
  args: [
    'clippy',
    '--all-targets',
  ],
},);

/**
 A crate with a format check and a Clippy target.
 */
const FORMATTED_CRATE = targetOf({
  name: 'lint.clippy',
  args: [
    'clippy',
    '--all-targets',
  ],
},) + targetOf({
  name: 'format.rust.check',
  args: [
    'fmt',
    '--check',
  ],
},);

//endregion Fixtures

await describe({
  name: '',
  children: [
    describe({
      name: 'the crates the Rust lint check covers',
      children: [
        it({
          name: 'covers sidecars and nested crates, and leaves out a test\'s own crate and the one another check lints',
          fn: async () => {
            expect(rustLintCratesOf({ cargoFolders: CARGO_FOLDERS, },),).toStrictEqual(EVERY_CRATE.split(' ',),);
          },
        },),
        it({
          name: 'leaves to the Android app check only a crate whose lint.clippy that check runs',
          fn: async () => {
            expect(Object.keys(RUST_LINT_LEFT_OUT_CRATES,),).toStrictEqual(['package/music-player/android-app/rust',],);
            expect(isRustLintCrateFolder('package/music-player/android-app/rust',),).toBe(false,);
            expect(ANDROID_APP_TASKS.map(function taskOf(entry: { readonly task: string; },): string {
              return entry.task;
            },),).toContain('//package/music-player/android-app:lint:clippy',);
          },
        },),
        it({
          name: 'reaches dependents from a source, manifest or lock, only its crate from a setting, nothing from a page',
          fn: async () => {
            expect([
              'package/a/core/src/lib.rs',
              'package/a/core/Cargo.toml',
              'package/a/core/Cargo.lock',
            ].map(function reachOfSource(path: string,) {
              return rustLintReachOf(path,);
            },),).toStrictEqual([
              'crate-and-dependents',
              'crate-and-dependents',
              'crate-and-dependents',
            ],);
            expect([
              'package/a/core/BUILD',
              'package/a/core/clippy.toml',
              'package/a/core/ui/window.slint',
              'package/a/core/.cargo/config.toml',
            ].map(function reachOfSetting(path: string,) {
              return rustLintReachOf(path,);
            },),).toStrictEqual([
              'crate',
              'crate',
              'crate',
              'crate',
            ],);
            expect(rustLintReachOf('package/a/core/README.md',),).toBe('none',);
          },
        },),
      ],
    },),
    describe({
      name: 'what a push to main selects',
      children: [
        it({
          name: 'lints a changed crate and the crates that depend on it',
          fn: async () => {
            const decision = await decisionAfter({ paths: ['package/a/core/src/lib.rs',], },);
            expect(decision.packages,).toBe(`${LIBRARY} ${PROGRAM}`,);
          },
        },),
        it({
          name: 'lints only the crate whose BUILD file changed',
          fn: async () => {
            const decision = await decisionAfter({ paths: ['package/a/core/BUILD',], },);
            expect(decision.packages,).toBe(LIBRARY,);
          },
        },),
        it({
          name: 'starts nothing for a page, another check\'s program or a tool that lints nothing, and keeps the record',
          fn: async () => {
            const decision = await decisionAfter({
              paths: [
                'package/a/core/README.md',
                'package/monorepo-task/core-exec/src/ci-push-checks-oxlint-changed.ts',
                '.github/workflows/push-checks.yml',
                'chromapm.lock.json',
              ],
            },);
            expect(decision.run,).toBe(false,);
            expect(decision.record,).toBe('always',);
          },
        },),
        it({
          name: 'lints every crate when a setting every crate reads changed, and the sample when the job\'s own program changed',
          fn: async () => {
            for (const path of [
              '.cargo/config.toml',
              'clippy.toml',
              'rustfmt.toml',
              '.github/actions/rust-toolchain-setup/action.yml',
              'package/monorepo-task/core-exec/src/rust-ubuntu-packages.ts',
            ]) {
              // oxlint-disable-next-line eslint/no-await-in-loop -- one case at a time names the failing path.
              const decision = await decisionAfter({ paths: [path,], },);
              expect(decision.packages,).toBe(EVERY_CRATE,);
            }
            const jobProgram = 'package/monorepo-task/core-exec/src/ci-push-checks-rust-lint-job-run.ts';
            const sampled = await decisionAfter({
              paths: [jobProgram,],
              jobFiles: [jobProgram,],
            },);
            expect(sampled.run,).toBe(true,);
            expect(sampled.packages,).not.toBe(EVERY_CRATE,);
            expect(sampled.packages,).toContain(LIBRARY,);
            expect(sampled.reason,).toContain('a program that runs the Rust lint check changed');
            expect(sampled.reason,).toContain(jobProgram,);
            expect(sampled.reason,).toContain('; the sample adds ',);
          },
        },),
        it({
          name: 'lints every crate when the lock moves the Rust toolchain',
          fn: async () => {
            const decision = await decisionAfter({
              paths: ['chromapm.lock.json',],
              lockAfter: lockOf({
                rust: 'nightly-2',
                other: '1',
              },),
            },);
            expect(decision.packages,).toBe(EVERY_CRATE,);
          },
        },),
        it({
          name: 'lints a red crate again though nothing changed it, also one nested below its package',
          fn: async () => {
            const decision = await decisionAfter({
              paths: ['doc/note.md',],
              state: `state=1:${NESTED}`,
            },);
            expect(decision.packages,).toBe(NESTED,);
          },
        },),
        it({
          name: 'lets a red crate go once the tree holds no crate there, which would otherwise fail for ever',
          fn: async () => {
            const decision = await decisionAfter({
              paths: ['doc/note.md',],
              state: 'state=1:package/gone/core',
            },);
            expect(decision.run,).toBe(false,);
            expect(decision.packages,).toBe('',);
          },
        },),
        it({
          name: 'lints every crate when the record names a folder that is no crate of the check',
          fn: async () => {
            const decision = await decisionAfter({
              paths: ['doc/note.md',],
              state: 'state=1:package/music-player/android-app/rust',
            },);
            expect(decision.packages,).toBe(EVERY_CRATE,);
          },
        },),
        it({
          name: 'plans the check through the catalogue with one shard matrix for its crates',
          fn: async () => {
            const check = CHECK_CATALOGUE.find(function isRustLint(candidate: PushCheck,): boolean {
              return candidate.id === RUST_LINT_CHECK_ID;
            },);
            if (check === undefined) throw new Error('the catalogue holds no rust-lint check',);
            const [decision,] = await planOf({
              kind: 'push-main',
              headCommit: HEAD,
              baseCommit: '',
              dayStart: '',
              checks: [check,],
              graph: GRAPH,
              cargoFolders: CARGO_FOLDERS,
              recordOf: function recordOf() {
                return {
                  kind: 'absent',
                };
              },
              changedPathsFrom: async function changed() {
                return {
                  start: RECORDED,
                  paths: new Set(),
                };
              },
            },);
            expect(decision?.run,).toBe(true,);
            expect(decision?.packages,).toBe(EVERY_CRATE,);
            expect(decision?.matrix,).toBe('[{"shard":1,"shards":1}]',);
          },
        },),
      ],
    },),
    describe({
      name: 'the targets a crate declares',
      children: [
        it({
          name: 'takes lint.clippy, its Windows one, the format check and the compiler targets they name',
          fn: async () => {
            expect(crateLintTargetsOf({
              folder: LIBRARY,
              buildText: FORMATTED_CRATE + targetOf({
                name: 'lint.clippy.windows',
                args: [
                  'clippy',
                  '--target',
                  'x86_64-pc-windows-gnu',
                ],
              },),
            },),).toStrictEqual({
              clippyTasks: [
                '//package/a/core:lint:clippy',
                '//package/a/core:lint:clippy:windows',
              ],
              formatTask: '//package/a/core:format:rust:check',
              extraLintTasks: [],
              compilerTargets: ['x86_64-pc-windows-gnu',],
              clippyCommands: [
                [
                  'clippy',
                  '--all-targets',
                ],
                [
                  'clippy',
                  '--target',
                  'x86_64-pc-windows-gnu',
                ],
              ],
            },);
          },
        },),
        it({
          name: 'chooses the crate\'s extra lint tasks by what their targets run',
          fn: async () => {
            const targets = crateLintTargetsOf({
              folder: LIBRARY,
              buildText: FORMATTED_CRATE + targetOf({
                name: 'lint.fuzzing',
                args: ['check', '--features', 'fuzzing',],
              },) + targetOf({
                name: 'lint.slint',
                runnable: 'slint-viewer',
                args: ['--check', 'ui/app.slint',],
              },),
            },);
            expect(targets.extraLintTasks,).toStrictEqual([
              '//package/a/core:lint:fuzzing',
              '//package/a/core:lint:slint',
            ],);
            const allFeatures = crateLintTargetsOf({
              folder: LIBRARY,
              buildText: FORMATTED_CRATE + targetOf({
                name: 'lint.clippy',
                args: ['clippy', '--all-targets', '--all-features',],
              },) + targetOf({
                name: 'lint.fuzzing',
                args: ['check', '--features', 'fuzzing',],
              },),
            },);
            expect(allFeatures.extraLintTasks,).toStrictEqual([],);
          },
        },),
        it({
          name: 'takes lint.types where the steps it runs first run Clippy, and nothing where none does',
          fn: async () => {
            const withClippy = targetOf({
              name: '_lint.types_step_0',
              args: ['check',],
            },) + targetOf({
              name: '_lint.types_step_1',
              args: ['clippy',],
              dependencies: [':_lint.types_step_0',],
            },) + targetOf({
              name: 'lint.types',
              runnable: 'node',
              args: ['-e',],
              dependencies: [':_lint.types_step_1',],
            },);
            expect(crateLintTargetsOf({
              folder: LIBRARY,
              buildText: withClippy,
            },)
              .clippyTasks,).toStrictEqual(['//package/a/core:lint:types',],);
            expect(crateLintTargetsOf({
              folder: LIBRARY,
              buildText: targetOf({
                name: 'lint.types',
                runnable: 'node',
                args: ['-e',],
              },),
            },)
              .clippyTasks,).toStrictEqual([],);
          },
        },),
      ],
    },),
    describe({
      name: 'how the job judges a crate',
      children: [
        it({
          name: 'counts a finding Pants printed twice once',
          fn: async () => {
            expect(findingsOfOutput({ output: CAPTURED_CLIPPY_FAILURE, },),).toStrictEqual([
              'error: unused variable: `unused_capture_variable` --> src/lib.rs:23:9',
            ],);
          },
        },),
        it({
          name: 'takes a task that ended with a status or ran nothing for red, and a clean one for green',
          fn: async () => {
            expect(problemOfRun({ run: {
              status: 1,
              output: '',
            }, },),).toBe('ended with exit status 1',);
            expect(problemOfRun({ run: {
              status: 0,
              output: 'No codegen files/targets matched',
            }, },),).toBe('ran no target',);
            expect(problemOfRun({ run: {
              status: 0,
              output: '',
            }, },),).toBe('',);
          },
        },),
        it({
          name: 'runs the format check then Clippy, and passes a crate whose tasks pass',
          fn: async () => {
            const {
              outcomes,
              tasks,
              errors,
            } = await standInRun({
              folders: [LIBRARY,],
              buildTexts: new Map([[
                LIBRARY,
                FORMATTED_CRATE,
              ],],),
            },);
            expect(tasks,).toStrictEqual([
              '//package/a/core:format:rust:check',
              '//package/a/core:lint:clippy',
            ],);
            expect(outcomes[0]?.verdict,).toBe('passed',);
            expect(errors,).toStrictEqual([],);
          },
        },),
        it({
          name: 'runs what a crate needs before its targets, each task under the crate\'s own limit',
          fn: async () => {
            const {
              tasks,
              limits,
            } = await standInRun({
              folders: [LIBRARY,],
              buildTexts: new Map([[
                LIBRARY,
                FORMATTED_CRATE,
              ],],),
              prerequisites: {
                [LIBRARY]: {
                  tasks: ['//package/a/image:image',],
                  limitMilliseconds: 2,
                },
              },
            },);
            expect(tasks,).toStrictEqual([
              '//package/a/image:image',
              '//package/a/core:format:rust:check',
              '//package/a/core:lint:clippy',
            ],);
            expect(limits,).toStrictEqual([
              2,
              2,
              2,
            ],);
          },
        },),
        it({
          name: 'leaves out a container-only prerequisite in a host job, and keeps its limit',
          fn: async () => {
            const {
              tasks,
              limits,
            } = await standInRun({
              folders: [LIBRARY,],
              buildTexts: new Map([[
                LIBRARY,
                FORMATTED_CRATE,
              ],],),
              job: 'rust-lint',
              prerequisites: {
                [LIBRARY]: {
                  tasks: ['//package/a/image:image',],
                  limitMilliseconds: 2,
                  hostBuildJobs: ['rust-lint', 'rust-tests',],
                },
              },
            },);
            expect(tasks,).toStrictEqual([
              '//package/a/core:format:rust:check',
              '//package/a/core:lint:clippy',
            ],);
            expect(limits,).toStrictEqual([
              2,
              2,
            ],);
          },
        },),
        it({
          name: 'names a crate with a Clippy finding, keeps the finding and still lints the next crate',
          fn: async () => {
            const {
              outcomes,
              errors,
            } = await standInRun({
              folders: [
                LIBRARY,
                PROGRAM,
              ],
              buildTexts: new Map([
                [
                  LIBRARY,
                  FORMATTED_CRATE,
                ],
                [
                  PROGRAM,
                  FORMATTED_CRATE,
                ],
              ],),
              answers: new Map([[
                '//package/a/core:lint:clippy',
                {
                  status: 1,
                  output: CAPTURED_CLIPPY_FAILURE,
                },
              ],],),
            },);
            expect(outcomes.map(function verdictOf(outcome: { readonly verdict: string; },): string {
              return outcome.verdict;
            },),).toStrictEqual([
              'failed',
              'passed',
            ],);
            expect(errors,).toStrictEqual([
              '::error::package/a/core failed the Rust lint: //package/a/core:lint:clippy ended with exit status 1 (1 finding(s))',
            ],);
            // What the job's last step gives a person to run again.
            expect(outcomes[0]?.failedTasks,).toStrictEqual(['//package/a/core:lint:clippy',],);
            expect(summaryLinesOfLint({ outcomes, },).join('\n',),).toContain('1 of 2 crate(s) are red:',);
          },
        },),
        it({
          name: 'reads a crate with no Clippy target, or whose fetch fails, as red',
          fn: async () => {
            const noTarget = await standInRun({
              folders: [LIBRARY,],
              buildTexts: new Map(),
            },);
            expect(noTarget.outcomes[0]?.verdict,).toBe('failed',);
            expect(noTarget.outcomes[0]?.problems[0],).toContain('declares no lint.clippy target',);
            const noFetch = await standInRun({
              folders: [LIBRARY,],
              buildTexts: new Map([[
                LIBRARY,
                FORMATTED_CRATE,
              ],],),
              fetchStatus: 101,
            },);
            expect(noFetch.outcomes[0]?.verdict,).toBe('failed',);
            expect(noFetch.tasks,).toStrictEqual([],);
          },
        },),
        it({
          name: 'carries a crate the leg had no time to start as red',
          fn: async () => {
            const {
              outcomes,
              tasks,
            } = await standInRun({
              folders: [LIBRARY,],
              buildTexts: new Map(),
              deadline: 0,
            },);
            expect(outcomes[0]?.verdict,).toBe('not-looked-at',);
            expect(tasks,).toStrictEqual([],);
          },
        },),
      ],
    },),
    describe({
      name: 'running several crates at once',
      children: [
        it({
          name: 'takes as many crates at once as the machine\'s processors and memory hold, and one on a hosted GitHub machine',
          fn: async () => {
            expect(cratesAtOnceOf({
              processors: HOSTED_RUNNER_PROCESSORS,
              totalMemoryBytes: HOSTED_RUNNER_MEMORY_BYTES,
            },),).toBe(1,);
            expect(cratesAtOnceOf({
              processors: NAMESPACE_RUNNER_PROCESSORS,
              totalMemoryBytes: NAMESPACE_RUNNER_MEMORY_BYTES,
            },),).toBe(6,);
            expect(cratesAtOnceOf({
              processors: 1,
              totalMemoryBytes: 4 * BYTES_PER_GIBIBYTE,
            },),).toBe(1,);
          },
        },),
        it({
          name: 'takes no more crates on a machine twice as large, because each of them starts twice as much there',
          fn: async () => {
            expect(cratesAtOnceOf({
              processors: 2 * NAMESPACE_RUNNER_PROCESSORS,
              totalMemoryBytes: 2 * NAMESPACE_RUNNER_MEMORY_BYTES,
            },),).toBe(cratesAtOnceOf({
              processors: NAMESPACE_RUNNER_PROCESSORS,
              totalMemoryBytes: NAMESPACE_RUNNER_MEMORY_BYTES,
            },),);
          },
        },),
        it({
          name: `${runInBoundedPool.name} runs items together, keeps their order and stops after a failure`,
          fn: async () => {
            let active = 0;
            let mostActive = 0;
            const ordered = await runInBoundedPool({
              items: ['first', 'second',],
              atOnce: 2,
              run: async function runItem(item: string,): Promise<string> {
                active += 1;
                mostActive = Math.max(mostActive, active,);
                await new Promise<void>(function wait(resolve) {
                  setTimeout(resolve, item === 'first' ? 30 : 0,);
                },);
                active -= 1;
                return item;
              },
            },);
            expect(mostActive,).toBe(2,);
            expect(ordered,).toStrictEqual(['first', 'second',],);
            const ran: string[] = [];
            let caught: unknown;
            try {
              await runInBoundedPool({
                items: ['a', 'b', 'c',],
                atOnce: 1,
                run: async function failAtA(item: string,): Promise<string> {
                  ran.push(item,);
                  if (item === 'a') throw new Error('planted failure',);
                  return item;
                },
              },);
            }
            catch (error) {
              caught = error;
            }
            expect((caught as Error).message,).toBe('planted failure',);
            expect(ran,).toStrictEqual(['a',],);
            let badPool: unknown;
            try {
              await runInBoundedPool({
                items: ['a',],
                atOnce: 0,
                run: async function never(item: string,): Promise<string> {
                  return item;
                },
              },);
            }
            catch (error) {
              badPool = error;
            }
            expect(badPool,).toBeInstanceOf(Error,);
          },
        },),
        it({
          name: 'lints two crates at once on a Namespace machine and keeps each crate\'s targets in order',
          fn: async () => {
            let active = 0;
            let mostActive = 0;
            const bothStarted = Promise.withResolvers<void>();
            const sequences = new Map<string, string[]>();
            const outcomes = await lintCrates({
              folders: [LIBRARY, PROGRAM,],
              cwd: '/checkout',
              processors: NAMESPACE_RUNNER_PROCESSORS,
              totalMemoryBytes: NAMESPACE_RUNNER_MEMORY_BYTES,
              now: function moment(): number {
                return 1;
              },
              buildTextOf: async function buildTextOf(): Promise<string> {
                return FORMATTED_CRATE;
              },
              fetch: async function fetch(): Promise<number> {
                return 0;
              },
              otherSystemLints: async function otherSystemLints() {
                return [];
              },
              runCargo: async function runCargo() {
                return {
                  status: 0,
                  output: '',
                };
              },
              runTask: async function runTask({ task, }: { readonly task: string; },) {
                const folder = crateOfTask(task,);
                const sequence = sequences.get(folder,) ?? [];
                sequence.push(task,);
                sequences.set(folder, sequence,);
                active += 1;
                mostActive = Math.max(mostActive, active,);
                if (active === 2) bothStarted.resolve();
                await Promise.race([
                  bothStarted.promise,
                  new Promise<void>(function afterWait(resolve) {
                    setTimeout(resolve, 250,);
                  },),
                ],);
                active -= 1;
                return {
                  status: 0,
                  output: '',
                };
              },
              print: function ignore(): void {},
              printError: function ignore(): void {},
            },);
            expect(mostActive,).toBe(2,);
            expect(outcomes.map(function verdictOf(outcome: { readonly verdict: string; },): string {
              return outcome.verdict;
            },),).toStrictEqual(['passed', 'passed',],);
            expect(sequences.get(LIBRARY,),).toStrictEqual([
              '//package/a/core:format:rust:check',
              '//package/a/core:lint:clippy',
            ],);
            expect(sequences.get(PROGRAM,),).toStrictEqual([
              '//package/b/cli:format:rust:check',
              '//package/b/cli:lint:clippy',
            ],);
          },
        },),
        it({
          name: 'prints one crate\'s group when it is done, keeps two crates\' output apart and names the running ones while they work',
          fn: async () => {
            const printed: string[] = [];
            const releaseLibrary = Promise.withResolvers<void>();
            let programGroupStarted = false;
            let progressLine = '';
            let progressAt = 0;
            const startedAt = performance.now();
            const progressIntervalMilliseconds = 40;
            const progressSeen = Promise.withResolvers<void>();
            await lintCrates({
              folders: [LIBRARY, PROGRAM,],
              cwd: '/checkout',
              processors: NAMESPACE_RUNNER_PROCESSORS,
              totalMemoryBytes: NAMESPACE_RUNNER_MEMORY_BYTES,
              now: function moment(): number {
                return Date.now();
              },
              progressIntervalMilliseconds,
              buildTextOf: async function buildTextOf(): Promise<string> {
                return FORMATTED_CRATE;
              },
              fetch: async function fetch(): Promise<number> {
                return 0;
              },
              otherSystemLints: async function otherSystemLints() {
                return [];
              },
              runCargo: async function runCargo() {
                return {
                  status: 0,
                  output: '',
                };
              },
              runTask: async function runTask({
                task,
                write,
              }: {
                readonly task: string;
                readonly write?: (text: string,) => void;
              },) {
                const folder = crateOfTask(task,);
                write?.(`${folder} child output 1\n`,);
                const held = ((folder === LIBRARY) && (task === '//package/a/core:format:rust:check'))
                  ? releaseLibrary.promise
                  : progressSeen.promise;
                await waitAtMost({
                  waitFor: held,
                  milliseconds: LAST_RESORT_BOUND_MILLISECONDS,
                },);
                write?.(`${folder} child output 2\n`,);
                return {
                  status: 0,
                  output: '',
                };
              },
              print: function collect(line: string,): void {
                printed.push(line,);
                if ((line.startsWith('crates still running:',)) && (progressLine === '')) {
                  progressLine = line;
                  progressAt = performance.now();
                  progressSeen.resolve();
                }
                if (line.startsWith(`::group::${PROGRAM}:`,)) programGroupStarted = true;
                if ((line === '::endgroup::') && programGroupStarted) {
                  programGroupStarted = false;
                  releaseLibrary.resolve();
                }
              },
              printError: function ignore(): void {},
            },);
            expect(progressLine,).toContain(LIBRARY,);
            expect(progressLine,).toContain(PROGRAM,);
            expect(progressAt - startedAt,).toBeGreaterThanOrEqual(progressIntervalMilliseconds * 0.75,);
            const programHeaderAt = printed.findIndex(function isProgramGroup(line: string,): boolean {
              return line.startsWith(`::group::${PROGRAM}:`,);
            },);
            const libraryHeaderAt = printed.findIndex(function isLibraryGroup(line: string,): boolean {
              return line.startsWith(`::group::${LIBRARY}:`,);
            },);
            expect(programHeaderAt,).toBeGreaterThanOrEqual(0,);
            expect(libraryHeaderAt,).toBeGreaterThan(programHeaderAt,);
            const programEndAt = printed.indexOf('::endgroup::', programHeaderAt,);
            const libraryEndAt = printed.indexOf('::endgroup::', libraryHeaderAt,);
            const programGroup = printed.slice(programHeaderAt + 1, programEndAt,);
            const libraryGroup = printed.slice(libraryHeaderAt + 1, libraryEndAt,);
            expect(programGroup.filter(function isProgramLine(line: string,): boolean {
              return line.startsWith(`${PROGRAM} child output`,);
            },),).toHaveLength(4,);
            expect(programGroup.some(function isLibraryLine(line: string,): boolean {
              return line.includes(LIBRARY,);
            },),).toBe(false,);
            expect(libraryGroup.filter(function isLibraryLine(line: string,): boolean {
              return line.startsWith(`${LIBRARY} child output`,);
            },),).toHaveLength(4,);
            expect(libraryGroup.some(function isProgramLine(line: string,): boolean {
              return line.includes(PROGRAM,);
            },),).toBe(false,);
            /**
             What says no group is open.
             */
            const NO_GROUP: unique symbol = Symbol('between output group markers',);
            let inside: string | typeof NO_GROUP = NO_GROUP;
            for (const line of printed) {
              if (line.startsWith('::group::',)) {
                inside = line.includes(LIBRARY,) ? LIBRARY : PROGRAM;
                continue;
              }
              if (line === '::endgroup::') {
                inside = NO_GROUP;
                continue;
              }
              if (line.includes('child output',)) {
                expect(inside,).toBe(line.startsWith(LIBRARY,) ? LIBRARY : PROGRAM,);
              }
            }
          },
        },),
        it({
          name: 'stops a crate that hangs until its task limit and still lints the crate beside it',
          fn: async () => {
            const hangLimitMilliseconds = 100;
            const errors: string[] = [];
            const outcomes = await lintCrates({
              folders: [LIBRARY, PROGRAM,],
              cwd: '/checkout',
              processors: HOSTED_RUNNER_PROCESSORS,
              totalMemoryBytes: HOSTED_RUNNER_MEMORY_BYTES,
              now: function moment(): number {
                return 1;
              },
              buildTextOf: async function buildTextOf({ folder, }: { readonly folder: string; },): Promise<string> {
                return folder === LIBRARY ? CLIPPY_ONLY_CRATE : FORMATTED_CRATE;
              },
              fetch: async function fetch(): Promise<number> {
                return 0;
              },
              otherSystemLints: async function otherSystemLints() {
                return [];
              },
              prerequisites: {
                [LIBRARY]: {
                  tasks: [],
                  limitMilliseconds: hangLimitMilliseconds,
                },
              },
              runCargo: async function runCargo() {
                return {
                  status: 0,
                  output: '',
                };
              },
              runTask: async function runTask({
                task,
                limitMilliseconds,
                write,
              }: {
                readonly task: string;
                readonly limitMilliseconds?: number;
                readonly write?: (text: string,) => void;
              },) {
                if (crateOfTask(task,) === LIBRARY) {
                  return await runStreamed({
                    file: process.execPath,
                    args: ['--eval', 'setInterval(() => {}, 1000)'],
                    cwd: process.cwd(),
                    limitMilliseconds: limitMilliseconds ?? hangLimitMilliseconds,
                    ...(write === undefined ? {} : { write, }),
                  },);
                }
                return {
                  status: 0,
                  output: '',
                };
              },
              print: function ignore(): void {},
              printError: function collect(line: string,): void {
                errors.push(line,);
              },
            },);
            expect(outcomes.map(function verdictOf(outcome: { readonly verdict: string; },): string {
              return outcome.verdict;
            },),).toStrictEqual(['failed', 'passed',],);
            expect(outcomes[0]?.problems[0],).toContain(`was stopped after ${String(hangLimitMilliseconds / 1_000,)} seconds`,);
            expect(errors.join('\n',),).toContain('::error::package/a/core failed the Rust lint:',);
          },
        },),
        it({
          name: 'starts no crate after the deadline and carries the one that did not start as red with the same words',
          fn: async () => {
            const run: string[] = [];
            const errors: string[] = [];
            const startedAt = Date.now();
            const deadline = startedAt + 250;
            const outcomes = await lintCrates({
              folders: [LIBRARY, PROGRAM,],
              cwd: '/checkout',
              processors: 2,
              totalMemoryBytes: HOSTED_RUNNER_MEMORY_BYTES,
              deadline,
              now: function moment(): number {
                return Date.now();
              },
              buildTextOf: async function buildTextOf(): Promise<string> {
                return CLIPPY_ONLY_CRATE;
              },
              fetch: async function fetch(): Promise<number> {
                return 0;
              },
              otherSystemLints: async function otherSystemLints() {
                return [];
              },
              runCargo: async function runCargo() {
                return {
                  status: 0,
                  output: '',
                };
              },
              runTask: async function runTask({ task, }: { readonly task: string; },) {
                run.push(task,);
                await new Promise<void>(function waitPastDeadline(resolve) {
                  setTimeout(resolve, 350,);
                },);
                return {
                  status: 0,
                  output: '',
                };
              },
              print: function ignore(): void {},
              printError: function collect(line: string,): void {
                errors.push(line,);
              },
            },);
            expect(run,).toStrictEqual(['//package/a/core:lint:clippy',],);
            expect(outcomes.map(function verdictOf(outcome: { readonly verdict: string; },): string {
              return outcome.verdict;
            },),).toStrictEqual(['passed', 'not-looked-at',],);
            expect(outcomes[1]?.problems,).toStrictEqual(['was not looked at: the shard\'s time ran out before it started',],);
            expect(errors,).toStrictEqual([`::error::${PROGRAM} was not looked at: the shard's time ran out before it started`,],);
          },
        },),
      ],
    },),
    describe({
      name: 'the shards',
      children: [
        it({
          name: 'puts every crate in exactly one shard, never more shards than crates',
          fn: async () => {
            const packages = [
              'package/ide/app',
              'package/terminal/app',
              'package/music-player/desktop-app',
              LIBRARY,
              PROGRAM,
              NESTED,
              SIDECAR,
              'package/git-policy/cli',
            ].join(' ',);
            const total = rustLintShardCountOf({ packages, },);
            expect(total,).toBeGreaterThan(1,);
            const placed = Array.from(
              { length: total, },
              function partAt(_value: unknown, at: number,) {
                return rustLintShardFoldersOf({
                  packages,
                  shard: {
                    index: at + 1,
                    total,
                  },
                },);
              },
            )
              .flat();
            expect(placed.toSorted(),).toStrictEqual(packages.split(' ',)
              .toSorted(),);
            expect(rustLintShardCountOf({ packages: LIBRARY, },),).toBe(1,);
          },
        },),
      ],
    },),
  ],
},);
