/**
 Which rows of `chromapm.lock.json` the Android app's Rust build and Clippy cache keys read, the digest of those rows they
 hold, and which locked tools the two cached tasks start that the list leaves out.

 @module
 */

import { createHash, } from 'node:crypto';
import {
  readFile,
} from 'node:fs/promises';
import { join, } from 'node:path';

import {
  targetsIn,
  type BuildTarget,
} from './ci-push-checks-build-targets.ts';
import { toolRowsOf, } from './ci-push-checks-tool-lock-rows.ts';
import { scriptGroupsOf, } from './package-test-kinds-given.ts';
import { givenByBlock, } from './package-test-kinds-tasks.ts';

//region Constants

/**
 The lock rows the Android app's two cached Rust tasks depend on: the Rust toolchain that compiles and lints, the
 cargo-ndk that cross-compiles both ABIs, the CMake the bundled libopus builds through, and the Android SDK row that
 installs the NDK.
 */
export const ANDROID_APP_RUST_TOOL_LOCK_ROWS: readonly string[] = [
  'rust',
  'cargo:cargo-ndk',
  'cmake',
  'android-sdk',
];

/**
 The two tasks whose cache entries the rows are keyed for.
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

//endregion Constants

//region Reading the lock rows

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
 The rows of `chromapm.lock.json` the Android app's Rust build and Clippy cache keys read, as one text.

 @param lockText - the text of `chromapm.lock.json`

 @returns the rows as JSON text

 @throws {@link Error} When the text is no tool lock

 @example
 ```ts
 androidAppRustToolRowsTextOf({ lockText }); // '[{"version":"nightly-2026-12-27"},...]'
 ```
 */
function androidAppRustToolRowsTextOf({ lockText, }: { readonly lockText: string; },): string {
  /**
   The rows read out of the lock.
   */
  const rows = toolRowsOf({
    text: lockText,
    names: ANDROID_APP_RUST_TOOL_LOCK_ROWS,
  },);
  if (rows === '') {
    throw new Error('chromapm.lock.json is no tool lock, so the Android app Rust cache key cannot name its rows',);
  }
  return rows;
}

/**
 The SHA-256 digest of those rows, which the two cache keys hold beside `hashFiles` of the other inputs.

 @param lockText - the text of `chromapm.lock.json`

 @returns the lowercase hexadecimal digest

 @throws {@link Error} When the text is no tool lock

 @example
 ```ts
 androidAppRustToolRowsDigestOf({ lockText }).length; // 64
 ```
 */
export function androidAppRustToolRowsDigestOf({ lockText, }: { readonly lockText: string; },): string {
  return createHash('sha256',)
    .update(androidAppRustToolRowsTextOf({ lockText, },),)
    .digest('hex',);
}

//endregion Reading the lock rows

//region What the tasks start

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
export async function uncoveredRustToolRowsOf({ repositoryRoot, }: { readonly repositoryRoot: string; },): Promise<readonly string[]> {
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

//endregion What the tasks start
