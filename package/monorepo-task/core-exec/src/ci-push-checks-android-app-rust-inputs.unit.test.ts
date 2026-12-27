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
  writeFile,
} from 'node:fs/promises';
import {
  dirname,
  join,
} from 'node:path';
import { fileURLToPath, } from 'node:url';

import {
  ANDROID_APP_RUST_INPUTS_WORKFLOW_PATH,
  androidAppRustToolRowsDigestOf,
  isCovered,
  rustInputPatternsOf,
  uncoveredRustInputsOf,
  uncoveredRustToolRowsOf,
} from '../dist/final/node/ci-push-checks-android-app-testing.mjs';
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
            const digest = androidAppRustToolRowsDigestOf({ lockText, },);
            expect(androidAppRustToolRowsDigestOf({ lockText: withChangedRow({ row: 'asciinema', },), },),).toBe(digest,);
            expect(androidAppRustToolRowsDigestOf({ lockText: withChangedRow({ row: 'rust', },), },),).not.toBe(digest,);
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
            const digest = androidAppRustToolRowsDigestOf({ lockText, },);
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
