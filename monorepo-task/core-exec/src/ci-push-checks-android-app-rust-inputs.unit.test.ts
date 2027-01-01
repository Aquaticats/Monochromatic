/**
 Keeps the `hashFiles` patterns of the Android app's Rust build and Clippy caches true: every crate the app's Cargo
 manifest reaches through `path` entries, every file of those crates, and every file their sources name with `#[path]`,
 `include!`, `include_str!` or `include_bytes!` outside them.

 @module
 */

import {
  describe,
  expect,
  it,
} from '@monochromatic-dev/test-harness-core/ts';
import { readFileSync, } from 'node:fs';
import {
  mkdir,
  readFile,
  writeFile,
} from 'node:fs/promises';
import {
  dirname,
  join,
} from 'node:path';
import { fileURLToPath, } from 'node:url';

import {
  ANDROID_APP_RUST_INPUTS_WORKFLOW_PATH,
  ANDROID_APP_RUST_TOOL_LOCK_ROWS,
  androidAppRustToolRowsDigestOf,
  isCovered,
  rustInputPatternsOf,
  uncoveredRustInputsOf,
} from '../dist/final/node/ci-push-checks-android-app-testing.mjs';
import {
  givenByBlock,
  scriptGroupsOf,
  targetsIn,
  type BuildTarget,
} from '../dist/final/node/ci-push-checks-package-testing.mjs';
import { createStepFixture, } from './github-actions-step-fixture.ts';
import {
  callsOf,
  runStepProgram,
  writeRecorder,
} from './recording-stand-in-programs-fixture.ts';

/**
 The repository root, which a test file does not run from.
 */
const REPOSITORY_ROOT = fileURLToPath(new URL('../../../../', import.meta.url,),);

/**
 The files a build leaves behind, which the cache patterns must not cover.
 */
const BUILD_OUTPUTS: readonly string[] = [
  'package/music-player/android-app/app/build/android-app-rust-part-build.native.txt',
  'package/music-player/android-app/app/src/main/jniLibs/arm64-v8a/libmusicplayer_native.so',
  'package/music-player/android-app/rust/target/release/libmusicplayer_native.so',
];

/**
 Writes one file of a planted checkout.

 @param checkout - the planted checkout's folder

 @param path - the file's repository-relative path

 @param text - the file's text

 @example
 ```ts
 await plant({ checkout: '/checkout', path: 'a/b.txt', text: 'x' });
 ```
 */
async function plant({
  checkout,
  path,
  text,
}: {
  readonly checkout: string;
  readonly path: string;
  readonly text: string;
},): Promise<void> {
  /**
   Where the file goes.
   */
  const file = join(
    checkout,
    path,
  );
  await mkdir(
    dirname(file,),
    { recursive: true, },
  );
  await writeFile(
    file,
    text,
  );
}

/**
 The two tasks whose cache entries the lock rows are keyed for.
 */
const CACHED_TASK_NAMES: readonly string[] = [
  'build.native',
  'lint.clippy',
];

/**
 The app package's `BUILD` file, relative to the repository root.
 */
const APP_BUILD_PATH = 'package/music-player/android-app/BUILD';

/**
 The tool lock, relative to the repository root.
 */
const LOCK_PATH = 'chromapm.lock.json';

/* oxlint-disable no-restricted-syntax/no-regex -- why regex: one fixed Cargo call form in an inline task script, linear over the script; input-bound: the script's length; backtracking-safety: anchored alternatives share no first character. */
/**
 The Cargo subcommand a task script passes to `cargo`, whose row is named `cargo-<subcommand>`.
 */
const CARGO_SUBCOMMAND = /(?:execFileSync|execFile|spawnSync|spawn)\(\s*['"]cargo['"]\s*,\s*\[\s*['"](?<subcommand>[^'"]+)['"]/gu;
/* oxlint-enable no-restricted-syntax/no-regex */

/* oxlint-disable no-restricted-syntax/no-regex -- why regex: one fixed environment variable read in an inline task script, linear over the script; input-bound: the script's length; backtracking-safety: one lookahead-free character class repeated once. */
/**
 The environment variables a task script reads off `process.env`.
 */
const ENV_READ = /process\.env\.(?<name>[A-Za-z_][A-Za-z0-9_]*)/gu;
/* oxlint-enable no-restricted-syntax/no-regex */

/**
 Whether a parsed JSON value is a plain object.

 @param value - the parsed value to narrow

 @returns whether the value is a record

 @example
 ```ts
 isRecord({}); // true
 ```
 */
function isRecord(value: unknown,): value is Readonly<Record<string, unknown>> {
  return ((typeof value) === 'object')
    && (value !== null)
    && (!Array.isArray(value,));
}

/**
 The tool rows of a lock text.

 @param lockText - the text of `chromapm.lock.json`

 @returns the lock's tools object

 @throws {@link Error} When the text holds no tools object

 @example
 ```ts
 toolsOfLockText({ lockText: '{"tools":{"rust":{}}}' }); // { rust: {} }
 ```
 */
function toolsOfLockText({ lockText, }: { readonly lockText: string; },): Readonly<Record<string, unknown>> {
  /**
   The parsed lock.
   */
  const lock: unknown = JSON.parse(lockText,);
  /**
   The lock's tools object, when it has one.
   */
  const tools = isRecord(lock,) ? lock.tools : undefined;
  if (!isRecord(tools,)) throw new Error('chromapm.lock.json holds no tools object',);
  return tools;
}

/**
 The lock row of each program and environment variable the lock's rows name.

 @param tools - the lock's tools object

 @returns each program's row and each environment variable's row

 @example
 ```ts
 lockRowMapsOf({ tools: { rust: { bins: ['cargo'] } } }).rowsOfBin.get('cargo'); // 'rust'
 ```
 */
function lockRowMapsOf({ tools, }: { readonly tools: Readonly<Record<string, unknown>>; },): {
  readonly rowsOfBin: ReadonlyMap<string, string>;
  readonly rowsOfEnv: ReadonlyMap<string, string>;
} {
  /**
   The row each program belongs to.
   */
  const rowsOfBin = new Map<string, string>();
  /**
   The row each environment variable belongs to.
   */
  const rowsOfEnv = new Map<string, string>();
  for (const [row, value,] of Object.entries(tools,)) {
    if (!isRecord(value,)) continue;
    /**
     The programs the row installs.
     */
    const { bins, } = value;
    if (Array.isArray(bins,)) {
      for (const bin of bins) {
        if ((typeof bin) === 'string') {
          rowsOfBin.set(
            bin,
            row,
          );
        }
      }
    }
    /**
     The environment variables the row declares.
     */
    const { env, } = value;
    if (isRecord(env,)) {
      for (const name of Object.keys(env,)) {
        rowsOfEnv.set(
          name,
          row,
        );
      }
    }
  }
  return {
    rowsOfBin,
    rowsOfEnv,
  };
}

/**
 The inline script of one cached task.

 @param targets - the app package's `BUILD` targets

 @param name - the task's target name

 @returns the inline script

 @throws {@link Error} When the target is absent or runs no inline script

 @example
 ```ts
 scriptOfTask({ targets, name: 'build.native' });
 ```
 */
function scriptOfTask({
  targets,
  name,
}: {
  readonly targets: ReadonlyMap<string, BuildTarget>;
  readonly name: string;
},): string {
  /**
   The target the name names.
   */
  const target = targets.get(name,);
  if (target === undefined) throw new Error(`${APP_BUILD_PATH} declares no ${name} target`,);
  /**
   What the target is given.
   */
  const given = givenByBlock({ block: target.text, },);
  /**
   The target's inline scripts.
   */
  const { scripts, } = given;
  /**
   The target's first script.
   */
  const [script,] = scripts;
  if (script === undefined) throw new Error(`${APP_BUILD_PATH}'s ${name} target runs no inline script`,);
  return script;
}

/**
 The lock rows the two cached tasks start a program or read an environment variable of, which the key's row list does not
 read.

 @param repositoryRoot - the repository to read the app's `BUILD` and the tool lock from

 @returns each started task's row absent from the key's list, sorted

 @throws {@link Error} When the lock is no tool lock or a cached task is absent from the app's `BUILD`

 @example
 ```ts
 await uncoveredRustToolRowsOf({ repositoryRoot: '/repo' }); // []
 ```
 */
async function uncoveredRustToolRowsOf({ repositoryRoot, }: { readonly repositoryRoot: string; },): Promise<readonly string[]> {
  /**
   The tool lock and the app's `BUILD` read together.
   */
  const [lockText, buildText,] = await Promise.all([
    readFile(
      join(
        repositoryRoot,
        LOCK_PATH,
      ),
      'utf8',
    ),
    readFile(
      join(
        repositoryRoot,
        APP_BUILD_PATH,
      ),
      'utf8',
    ),
  ],);
  /**
   The lock's tools object.
   */
  const tools = toolsOfLockText({ lockText, },);
  /**
   The row of each program and environment variable.
   */
  const {
    rowsOfBin,
    rowsOfEnv,
  } = lockRowMapsOf({ tools, },);
  /**
   The app package's targets.
   */
  const targets = targetsIn(buildText,);
  /**
   The rows the cached tasks start.
   */
  const started = new Set<string>();
  for (const taskName of CACHED_TASK_NAMES) {
    /**
     The task's inline script.
     */
    const script = scriptOfTask({
      targets,
      name: taskName,
    },);
    for (const group of scriptGroupsOf({ script, },)) {
      for (const word of group) {
        /**
         The row whose programs include the word.
         */
        const row = rowsOfBin.get(word,);
        if (row !== undefined) started.add(row,);
      }
    }
    for (const match of script.matchAll(CARGO_SUBCOMMAND,)) {
      /**
       The match's named groups.
       */
      const { groups, } = match;
      /**
       The Cargo subcommand the script starts.
       */
      const subcommand = groups === undefined ? '' : (groups.subcommand ?? '');
      /**
       The row of the Cargo subcommand the script starts.
       */
      const row = rowsOfBin.get(`cargo-${subcommand}`,);
      if (row !== undefined) started.add(row,);
    }
    for (const match of script.matchAll(ENV_READ,)) {
      /**
       The match's named groups.
       */
      const { groups, } = match;
      /**
       The environment variable the script reads.
       */
      const variableName = groups === undefined ? '' : (groups.name ?? '');
      /**
       The row whose environment declares the variable the script reads.
       */
      const row = rowsOfEnv.get(variableName,);
      if (row !== undefined) started.add(row,);
    }
  }
  return [...started,]
    .filter(function isUnread(row: string,): boolean {
      return !ANDROID_APP_RUST_TOOL_LOCK_ROWS.includes(row,);
    },)
    .toSorted();
}

await describe({
  name: '',
  children: [
    describe({
      name: 'the Android app Rust cache patterns',
      children: [
        it({
          name: 'cover every crate the app reaches by path, every file of those crates and every file they name outside them, and the other files the tasks read',
          fn: async () => {
            /**
             What the workflow patterns leave uncovered.
             */
            const uncovered = uncoveredRustInputsOf({ repositoryRoot: REPOSITORY_ROOT, },);
            expect(uncovered.uncoveredCrates,).toStrictEqual([],);
            expect(uncovered.uncoveredFiles,).toStrictEqual([],);
            expect(uncovered.uncoveredOtherFiles,).toStrictEqual([],);
          },
        },),
        it({
          name: 'leave build outputs out and name both restore keys with hashFiles',
          fn: async () => {
            /**
             The workflow patterns.
             */
            const patterns = rustInputPatternsOf({ repositoryRoot: REPOSITORY_ROOT, },);
            /**
             The build outputs some pattern covers.
             */
            const coveredOutputs = BUILD_OUTPUTS.filter(function isCoveredOutput(path: string,): boolean {
              return isCovered({
                path,
                patterns,
              },);
            },);
            expect(coveredOutputs,).toStrictEqual([],);
            /**
             The workflow text.
             */
            const workflow = readFileSync(
              join(
                REPOSITORY_ROOT,
                ANDROID_APP_RUST_INPUTS_WORKFLOW_PATH,
              ),
              'utf8',
            );
            expect(patterns,).not.toContain('chromapm.lock.json',);
            for (const role of [
              'build',
              'clippy',
            ]) {
              expect(workflow,).toContain(`key: music-player-android-rust-v1-${role}-\${{ runner.os }}-\${{ runner.arch }}-\${{ steps.android-rust-key.outputs.tool-rows }}-\${{ hashFiles(env.ANDROID_APP_RUST_INPUTS) }}`,);
            }
          },
        },),
        it({
          name: 'reads the lock rows of every locked tool the two cached tasks start',
          fn: async () => {
            expect(await uncoveredRustToolRowsOf({ repositoryRoot: REPOSITORY_ROOT, },),).toStrictEqual([],);
          },
        },),
        it({
          name: 'keeps its digest when another tool row changes and moves it when a row the tasks use changes',
          fn: async () => {
            /**
             The real lock's text.
             */
            const lockText = readFileSync(
              join(
                REPOSITORY_ROOT,
                'chromapm.lock.json',
              ),
              'utf8',
            );
            const lock = JSON.parse(lockText,) as {
              readonly tools: Readonly<Record<string, {
                readonly version: string;
                readonly [key: string]: unknown;
              }>>;
            };
            /**
             The lock with one row's version changed.

             @param row - the lock row to change

             @returns the lock text
             */
            function withChangedRow({ row, }: { readonly row: string; },): string {
              const current = lock.tools[row];
              if (current === undefined) throw new Error(`chromapm.lock.json has no ${row} row`,);
              return JSON.stringify({
                ...lock,
                tools: {
                  ...lock.tools,
                  [row]: {
                    ...current,
                    version: `${current.version}-changed`,
                  },
                },
              },);
            }
            /**
             The digest of the real lock's rows.
             */
            const ndk = '30.0.1';
            const digest = androidAppRustToolRowsDigestOf({ lockText, ndk, },);
            expect(androidAppRustToolRowsDigestOf({ lockText: withChangedRow({ row: 'asciinema', },), ndk, },),).toBe(digest,);
            expect(androidAppRustToolRowsDigestOf({ lockText: withChangedRow({ row: 'rust', },), ndk, },),).not.toBe(digest,);
            // A library linked with one NDK must not come back on a machine with another.
            expect(androidAppRustToolRowsDigestOf({ lockText, ndk: '31.0.1', },),).not.toBe(digest,);
          },
        },),
        it({
          name: 'fails with the row of a locked tool one of the two tasks starts that the key does not read',
          fn: async () => {
            await using fixture = await createStepFixture();
            /**
             The planted tasks' script, which starts the locked cargo-nextest and reads a locked tool's variable.
             */
            const script = 'const { execFileSync } = await import("node:child_process");\nexecFileSync("cargo", ["nextest", "run"]);\nprocess.env.CUSTOM_HOME;\n';
            /**
             The planted app BUILD, with both cached tasks.
             */
            const buildText = [
              'adhoc_tool(',
              '    name="build.native",',
              '    runnable="//:node",',
              `    args=["--input-type=module-typescript", "-e", ${JSON.stringify(script,)}],`,
              ')',
              'adhoc_tool(',
              '    name="lint.clippy",',
              '    runnable="//:node",',
              '    args=["--input-type=module-typescript", "-e", "",],',
              ')',
            ].join('\n',);
            await plant({
              checkout: fixture.checkout,
              path: 'package/music-player/android-app/BUILD',
              text: buildText,
            },);
            await plant({
              checkout: fixture.checkout,
              path: 'chromapm.lock.json',
              text: JSON.stringify({
                tools: {
                  rust: {
                    bins: ['cargo', 'rustc',],
                    env: {},
                  },
                  'cargo:cargo-ndk': {
                    bins: ['cargo-ndk',],
                    env: {},
                  },
                  cmake: {
                    bins: ['cmake',],
                    env: {},
                  },
                  'android-sdk': {
                    bins: ['adb',],
                    env: { ANDROID_HOME: 'sdk', },
                  },
                  'cargo:cargo-nextest': {
                    bins: ['cargo-nextest',],
                    env: {},
                  },
                  'custom-sdk': {
                    bins: [],
                    env: { CUSTOM_HOME: 'sdk', },
                  },
                },
              },),
            },);
            expect(await uncoveredRustToolRowsOf({ repositoryRoot: fixture.checkout, },),).toStrictEqual([
              'cargo:cargo-nextest',
              'custom-sdk',
            ],);
          },
        },),
        it({
          name: 'prints the tool-row digest into GITHUB_OUTPUT',
          fn: async () => {
            await using fixture = await createStepFixture();
            /**
             The real lock's text.
             */
            const lockText = readFileSync(
              join(
                REPOSITORY_ROOT,
                'chromapm.lock.json',
              ),
              'utf8',
            );
            await plant({
              checkout: fixture.checkout,
              path: 'chromapm.lock.json',
              text: lockText,
            },);
            /**
             The step's run.
             */
            const run = await runStepProgram({
              fixture,
              program: 'ci-push-checks-android-app-rust-key.ts',
            },);
            expect(run.status,).toBe(0,);
            /**
             The digest of the real lock's rows.
             */
            const digest = androidAppRustToolRowsDigestOf({ lockText, ndk: '', },);
            expect(run.stdout,).toContain(`Android app Rust tool lock rows digest: ${digest}`,);
            expect(run.githubOutput,).toBe(`tool-rows=${digest}\n`,);
          },
        },),
        it({
          name: 'ends the Android checks red before any task starts, naming each planted missing crate and file and where the list stands',
          fn: async () => {
            await using fixture = await createStepFixture();
            await writeRecorder({
              fixture,
              name: 'pants',
            },);
            /**
             The planted checkout's files.
             */
            const planted: readonly (readonly [
              string,
              string,
            ])[] = [
              [
                ANDROID_APP_RUST_INPUTS_WORKFLOW_PATH,
                `jobs:
  music-player-android-app:
    env:
      ANDROID_APP_RUST_INPUTS: |-
        .cargo/config.toml
        chromapm.lock.json
        clippy.toml
        package/music-player/android-app/BUILD
        package/music-player/android-app/rust/**
        package/music-player/paired-text/**
        !**/target/**
`,
              ],
              [
                'package/music-player/android-app/rust/Cargo.toml',
                `[dependencies]
paired-text = { path = "../../paired-text" }
audio-file-facts = { path = "../../../audio-file-facts/core-rust" }
`,
              ],
              [
                'package/music-player/android-app/rust/src/lib.rs',
                '',
              ],
              [
                'package/music-player/paired-text/Cargo.toml',
                '[package]\nname = "paired-text"\n',
              ],
              [
                'package/music-player/paired-text/src/lib.rs',
                'const OUTSIDE: &str = include_str!("../../outside.txt");\n',
              ],
              [
                'package/music-player/outside.txt',
                '',
              ],
              [
                'package/audio-file-facts/core-rust/Cargo.toml',
                '[package]\nname = "monochromatic-audio-file-facts"\n',
              ],
              [
                'package/audio-file-facts/core-rust/src/lib.rs',
                '',
              ],
            ];
            await Promise.all(planted.map(async function plantOne([path, text,]: readonly [
              string,
              string,
            ],): Promise<void> {
              return await plant({
                checkout: fixture.checkout,
                path,
                text,
              },);
            },),);
            /**
             The check step's run.
             */
            const run = await runStepProgram({
              fixture,
              program: 'ci-push-checks-android-app-checks.ts',
            },);
            expect(run.status,).toBe(1,);
            expect(run.stdout,).toBe('',);
            /**
             The step's error lines, without the empty tail.
             */
            const errors = run.stderr.split('\n',)
              .filter(function isLine(line: string,): boolean {
                return line !== '';
              },);
            expect(errors,).toStrictEqual([
              '::error::ANDROID_APP_RUST_INPUTS in .github/workflows/push-checks.yml does not cover package/audio-file-facts/core-rust',
              '::error::ANDROID_APP_RUST_INPUTS in .github/workflows/push-checks.yml does not cover package/music-player/outside.txt',
              '::error::ANDROID_APP_RUST_INPUTS in .github/workflows/push-checks.yml holds 7 patterns and misses 2 paths; add them to it.',
            ],);
            expect(await callsOf({
              fixture,
              name: 'pants',
            },),).toStrictEqual([],);
          },
        },),
      ],
    },),
  ],
},);
