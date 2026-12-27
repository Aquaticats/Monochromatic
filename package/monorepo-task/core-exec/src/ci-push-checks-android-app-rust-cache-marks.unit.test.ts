/**
 Keeps the Rust build and Clippy cache marks of the Android app's tasks on GitHub Actions alone: without
 `GITHUB_ACTIONS=true` neither task reads nor writes a mark, so a person's computer always runs Cargo.

 Runs each task's own body from `package/music-player/android-app/BUILD` twice in a throwaway folder with a stand-in
 `cargo` that records its calls and writes the two libraries for `build.native`.

 @module
 */

import {
  existsSync,
  readFileSync,
} from 'node:fs';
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
  describe,
  expect,
  it,
} from '@monochromatic-dev/test-harness-core/ts';

import {
  targetsIn,
  type BuildTarget,
} from '../dist/final/node/ci-push-checks-package-testing.mjs';
import { createStepFixture, } from './github-actions-step-fixture.ts';
import { callsOf, writeRecorder, } from './recording-stand-in-programs-fixture.ts';

/**
 The repository root, which a test file does not run from.
 */
const REPOSITORY_ROOT = fileURLToPath(new URL('../../../../', import.meta.url,),);

/**
 The app's folder, relative to the repository root.
 */
const APP_FOLDER = 'package/music-player/android-app';

/**
 The app's `BUILD`, relative to the repository root.
 */
const BUILD_PATH = `${APP_FOLDER}/BUILD`;

/**
 A stand-in NDK version folder, whose name is not a real NDK release.
 */
const NDK_VERSION = '29.0.0';

/**
 The file the NDK scan looks for inside the version folder.
 */
const NDK_TOOLCHAIN_FILE = join(
  'ndk',
  NDK_VERSION,
  'build',
  'cmake',
  'android.toolchain.cmake',
);

/**
 How many times each case runs a task's body.
 */
const RUNS = 2;

/**
 How many Cargo calls a cached task makes across both runs.
 */
const CARGO_CALLS_WHEN_CACHED = 1;

/**
 One task whose mark skips it on a GitHub Actions runner.
 */
type CachedTask = {
  /**
   The target's name in the app's `BUILD`.
   */
  readonly name: string;
  /**
   The task's address, as the cached line prints it.
   */
  readonly address: string;
  /**
   The mark's path, relative to the checkout root.
   */
  readonly markerFile: string;
};

/**
 Both tasks that keep a mark.
 */
const CACHED_TASKS: readonly CachedTask[] = [
  {
    name: 'build.native',
    address: '//package/music-player/android-app:build.native',
    markerFile: `${APP_FOLDER}/app/build/android-app-rust-part-build.native.txt`,
  },
  {
    name: 'lint.clippy',
    address: '//package/music-player/android-app:lint.clippy',
    markerFile: `${APP_FOLDER}/app/build/android-app-rust-part-lint.clippy.txt`,
  },
];

/**
 The targets of the app's `BUILD`.

 @returns each target by its name
 */
function targetsOfBuild(): ReadonlyMap<string, BuildTarget> {
  return targetsIn(readFileSync(
    join(
      REPOSITORY_ROOT,
      BUILD_PATH,
    ),
    'utf8',
  ),);
}

/**
 The variables one target passes through from the host environment.

 @param block - the target's own text

 @returns each variable name in its `extra_env_vars` list
 */
function extraEnvVarsOf(block: string,): readonly string[] {
  /**
   The target's lines.
   */
  const lines = block.split('\n',);
  /**
   Where the list opens.
   */
  const openedAt = lines.findIndex(function isKey(line: string,): boolean {
    return line.trim()
      === 'extra_env_vars=[';
  },);
  if (openedAt === (-1)) return [];
  /**
   The variable names read.
   */
  const names: string[] = [];
  for (const line of lines.slice(openedAt + 1,)) {
    /**
     The line without its indentation.
     */
    const trimmed = line.trim();
    if (trimmed === '],') break;
    if (!trimmed.startsWith('"',)) continue;
    names.push(trimmed.slice(
      1,
      trimmed.lastIndexOf('"',),
    ),);
  }
  return names;
}

/**
 The script a target's `-e` argument carries.

 @param block - the target's own text

 @returns the decoded script

 @throws {@link Error} When the target has no `-e` script line
 */
function scriptOf(block: string,): string {
  /**
   The target's lines.
   */
  const lines = block.split('\n',);
  /**
   Where `-e` stands.
   */
  const index = lines.findIndex(function isE(line: string,): boolean {
    return line.trim()
      === '"-e",';
  },);
  if (index === (-1)) {
    throw new Error('the target declares no -e script',);
  }
  /**
   The raw JSON string line, without its trailing comma.
   */
  const trimmed = (lines[index + 1] ?? '')
    .trim();
  const raw = trimmed.endsWith(',')
    ? trimmed.slice(0, -1)
    : trimmed;
  /**
   The decoded script.
   */
  const script: unknown = JSON.parse(raw,);
  if ((typeof script) !== 'string') {
    throw new Error('the -e script is not a string',);
  }
  return script;
}

/**
 What one task's body left after two runs.
 */
type TwiceRun = {
  /**
   Each Cargo call's arguments, in order.
   */
  readonly cargoCalls: readonly unknown[];
  /**
   What the second run printed to standard output.
   */
  readonly secondStdout: string;
  /**
   Whether the mark exists in the checkout.
   */
  readonly markerExists: boolean;
};

/**
 Runs one task's own body twice in a throwaway checkout with a stand-in `cargo`.

 @param task - the task to run

 @param githubActions - the `GITHUB_ACTIONS` value to pass, or undefined to leave it unset

 @returns the Cargo calls, the second run's output and whether the mark was written

 @throws {@link Error} When the app's `BUILD` declares no such target

 @example
 ```ts
 await runTaskTwice({ task: CACHED_TASKS[0] });
 ```
 */
async function runTaskTwice({
  task,
  githubActions,
}: {
  readonly task: CachedTask;
  readonly githubActions?: string;
},): Promise<TwiceRun> {
  /**
   The target's declaration.
   */
  const target = targetsOfBuild()
    .get(task.name,);
  if (target === undefined) {
    throw new Error(`${BUILD_PATH} declares no target named ${task.name}`,);
  }
  await using fixture = await createStepFixture();
  await writeRecorder({
    fixture,
    name: 'cargo',
    body: `
const outputIndex = args.indexOf('-o');
if (args.includes('build') && outputIndex !== -1) {
  for (const abi of ['arm64-v8a', 'x86_64']) {
    const folder = path.join(args[outputIndex + 1], abi);
    fs.mkdirSync(folder, { recursive: true });
    fs.writeFileSync(path.join(folder, 'libmusicplayer_native.so'), 'stand-in library');
  }
}
`,
  },);
  /**
   The folder the task's body runs in, which its `../app` paths are relative to.
   */
  const rustFolder = join(
    fixture.checkout,
    APP_FOLDER,
    'rust',
  );
  await mkdir(
    rustFolder,
    { recursive: true, },
  );
  /**
   A stand-in Android SDK holding one NDK.
   */
  const androidHome = join(
    fixture.root,
    'android-sdk',
  );
  /**
   The NDK toolchain file the task's NDK scan looks for.
   */
  const toolchainFile = join(
    androidHome,
    NDK_TOOLCHAIN_FILE,
  );
  await mkdir(
    dirname(toolchainFile,),
    { recursive: true, },
  );
  await writeFile(
    toolchainFile,
    '',
  );
  /**
   The environment the task's body sees.
   */
  const env = {
    ANDROID_HOME: androidHome,
    ...(githubActions === undefined ? {} : { GITHUB_ACTIONS: githubActions, }),
  };
  /**
   The command Pants runs for this target.
   */
  const command = [
    process.execPath,
    '--input-type=module-typescript',
    '-e',
    scriptOf(target.text,),
  ];
  /**
   What each run printed to standard output, in order.
   */
  const stdouts: string[] = [];
  for (let run = 0; run < RUNS; run += 1) {
    // oxlint-disable-next-line eslint/no-await-in-loop -- the second run must see what the first left.
    const output = await fixture.run({
      command,
      cwd: rustFolder,
      env,
    },);
    if (output.status !== 0) {
      throw new Error(`${task.name} exited ${String(output.status,)}: ${output.stderr}`,);
    }
    stdouts.push(output.stdout,);
  }
  return {
    cargoCalls: await callsOf({
      fixture,
      name: 'cargo',
    },),
    secondStdout: stdouts.at(-1,) ?? '',
    markerExists: existsSync(join(
      fixture.checkout,
      task.markerFile,
    ),),
  };
}

await describe({
  name: 'the Android app Rust cache marks',
  children: [
    it({
      name: 'pass GITHUB_ACTIONS to both tasks through extra_env_vars',
      fn: async () => {
        /**
         The app's targets.
         */
        const targets = targetsOfBuild();
        for (const task of CACHED_TASKS) {
          /**
           The task's declaration.
           */
          const target = targets.get(task.name,);
          if (target === undefined) {
            throw new Error(`${BUILD_PATH} declares no target named ${task.name}`,);
          }
          expect(extraEnvVarsOf(target.text),).toContain('GITHUB_ACTIONS',);
        }
      },
    },),
    it({
      name: 'call cargo again on the second run of both tasks when GITHUB_ACTIONS is unset',
      fn: async () => {
        /**
         What both tasks left after two runs.
         */
        const runs = await Promise.all(CACHED_TASKS.map(async function runOne(task: CachedTask,): Promise<TwiceRun> {
          return await runTaskTwice({ task, },);
        },),);
        for (const run of runs) {
          expect(run.cargoCalls.length,).toBe(RUNS,);
          expect(run.secondStdout,).not.toContain('RUST PART CACHED',);
          expect(run.markerExists,).toBe(false,);
        }
      },
    },),
    it({
      name: 'print RUST PART CACHED and call cargo once on the second run of both tasks when GITHUB_ACTIONS is true',
      fn: async () => {
        /**
         What both tasks left after two runs.
         */
        const runs = await Promise.all(CACHED_TASKS.map(async function runOne(task: CachedTask,) {
          return {
            task,
            run: await runTaskTwice({
              task,
              githubActions: 'true',
            },),
          };
        },),);
        for (const { task, run, } of runs) {
          expect(run.cargoCalls.length,).toBe(CARGO_CALLS_WHEN_CACHED,);
          expect(run.secondStdout,).toContain(`RUST PART CACHED: ${task.address}`,);
          expect(run.markerExists,).toBe(true,);
        }
      },
    },),
  ],
},);
