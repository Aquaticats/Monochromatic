/**
 Which rows of `chromapm.lock.json` the Android app's Rust build and Clippy cache keys read, the digest of those rows they
 hold, and which locked tools the two cached tasks start that the list leaves out.

 @module
 */

import { createHash, } from 'node:crypto';
import {
  readFileSync,
} from 'node:fs';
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
  return ((typeof value) === 'object') && (value !== null) && (!Array.isArray(value,));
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
  const lock: unknown = JSON.parse(lockText,);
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
   The row each program and environment variable belongs to.
   */
  const rowsOfBin = new Map<string, string>();
  const rowsOfEnv = new Map<string, string>();
  for (const [row, value,] of Object.entries(tools,)) {
    if (!isRecord(value,)) continue;
    const bins = value.bins;
    if (Array.isArray(bins,)) {
      for (const bin of bins) {
        if ((typeof bin) === 'string') rowsOfBin.set(bin, row,);
      }
    }
    const env = value.env;
    if (isRecord(env,)) {
      for (const name of Object.keys(env,)) rowsOfEnv.set(name, row,);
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
  const target = targets.get(name,);
  if (target === undefined) throw new Error(`${APP_BUILD_PATH} declares no ${name} target`,);
  const script = givenByBlock({ block: target.text, },).scripts[0];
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
 uncoveredRustToolRowsOf({ repositoryRoot: '/repo' }); // []
 ```
 */
export function uncoveredRustToolRowsOf({ repositoryRoot, }: { readonly repositoryRoot: string; },): readonly string[] {
  const lockText = readFileSync(
    join(
      repositoryRoot,
      LOCK_PATH,
    ),
    'utf8',
  );
  const tools = toolsOfLockText({ lockText, },);
  const {
    rowsOfBin,
    rowsOfEnv,
  } = lockRowMapsOf({ tools, },);
  const targets = targetsIn(readFileSync(
    join(
      repositoryRoot,
      APP_BUILD_PATH,
    ),
    'utf8',
  ),);
  /**
   The rows the cached tasks start.
   */
  const started = new Set<string>();
  for (const name of CACHED_TASK_NAMES) {
    const script = scriptOfTask({
      targets,
      name,
    },);
    for (const group of scriptGroupsOf({ script, },)) {
      for (const word of group) {
        const row = rowsOfBin.get(word,);
        if (row !== undefined) started.add(row,);
      }
    }
    for (const match of script.matchAll(CARGO_SUBCOMMAND,)) {
      const row = rowsOfBin.get(`cargo-${match.groups?.subcommand
        ?? ''}`,);
      if (row !== undefined) started.add(row,);
    }
    for (const match of script.matchAll(ENV_READ,)) {
      const row = rowsOfEnv.get(match.groups?.name
        ?? '',);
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
