/**
 The steps of the Android job of `.github/workflows/music-player-release.yml` that read `chromapm.lock.json` or what
 `chromapm install` wrote from it: the native cache key parts, the Android SDK the toolchain installed, and the
 build-tools version the APK checks run.

 Imports only `node:` modules and sibling files that do, because a step runs before any workspace dependency is
 installed.

 @module
 */

import { createHash, } from 'node:crypto';

import {
  appendToRunnerFile,
  failWith,
  jsonAt,
  rawJsonText,
  readJsonFile,
} from './github-actions-step-support.ts';
import { validRustVersionPin, } from './music-player-release-action-support.ts';

//region The lock's rows

/**
 The lock file, at the repository root.
 */
const LOCK_PATH = 'chromapm.lock.json';

/**
 What `chromapm install` writes from the lock's `env` blocks, relative to the repository root.
 */
const ENV_DECLARATION_PATH = '.cache/chromapm.env.json';

/**
 Keys of the lock row that lists the Android SDK packages the app builds against.
 */
const ANDROID_PACKAGES_KEYS = [
  'tools',
  'android-sdk',
  'options',
  'androidPackages',
] as const;

/**
 The two names Gradle and cargo-ndk read the SDK from.
 */
const SDK_VARIABLES = [
  'ANDROID_HOME',
  'ANDROID_SDK_ROOT',
] as const;

/**
 How many characters of the packages' SHA-256 the cache key carries.
 */
const COMPONENTS_DIGEST_LENGTH = 16;

/**
 The prefix of the build-tools entry among the SDK packages.
 */
const BUILD_TOOLS_PREFIX = 'build-tools/';

/**
 The Android SDK packages the lock lists.

 @param lock - Parsed `chromapm.lock.json`

 @returns The package list, empty when the row is missing or is not a list of text

 @example
 ```ts
 const packages = androidPackagesOf(await readJsonFile('chromapm.lock.json',),);
 ```
 */
function androidPackagesOf(lock: unknown,): readonly string[] {
  /**
   What the row holds, of any JSON type.
   */
  const recorded: unknown = jsonAt({
    value: lock,
    keys: ANDROID_PACKAGES_KEYS,
  },);
  if (!Array.isArray(recorded,))
    return [];
  /**
   The entries, which are kept only when every one is text.
   */
  const entries: readonly unknown[] = recorded;
  return entries.every(function isText(entry: unknown,): entry is string {
    return ((typeof entry) === 'string');
  },)
    ? entries
    : [];
}

/**
 The part of the native cache key that changes exactly when an Android component does: the start of the SHA-256 of the
 package list, written as `jq --compact-output` writes it, line break included.

 @param packages - The SDK packages the lock lists

 @returns The digest's first characters in lowercase hexadecimal

 @example
 ```ts
 const key = androidComponentsDigest(['platforms/android-37.2',],);
 ```
 */
export function androidComponentsDigest(packages: readonly string[],): string {
  /**
   The digest of the list's JSON text.
   */
  const digest = createHash('sha256',)
    .update(`${JSON.stringify(packages,)}\n`,)
    .digest('hex',);
  return digest.slice(
    0,
    COMPONENTS_DIGEST_LENGTH,
  );
}

/**
 The build-tools version the lock's SDK packages name.

 @param lock - Parsed `chromapm.lock.json`

 @returns The version, such as `37.0.0`

 @throws {@link StepExitError} With status 1 when the row names no build-tools package, or more than one

 @example
 ```ts
 const version = buildToolsVersionOf(await readJsonFile('chromapm.lock.json',),);
 ```
 */
export function buildToolsVersionOf(lock: unknown,): string {
  /**
   The versions of every build-tools package of the list.
   */
  const versions = androidPackagesOf(lock,)
    .filter(function isBuildTools(entry: string,): boolean {
      return entry.startsWith(BUILD_TOOLS_PREFIX,);
    },)
    .map(function versionOf(entry: string,): string {
      return entry.slice(BUILD_TOOLS_PREFIX.length,);
    },);
  /**
   The only version, when there is exactly one.
   */
  const [version,] = versions;
  if ((version === undefined) || (version === '')
    || (versions.length !== 1)) {
    failWith({
      message: '::error::Could not read the build-tools package from chromapm.lock.json.',
      status: 1,
    },);
  }
  return version;
}

//endregion The lock's rows

//region The steps

/**
 The "Read the cache key parts" step: the pinned Rust version and the digest of the Android components, as the
 `toolchain` and `components` step outputs.

 A toolchain that is not a dated nightly or a numbered release is refused here, so the job never installs a floating
 channel.

 @throws {@link StepExitError} With status 1 when the lock names no usable Rust version or no Android components

 @example
 ```ts
 await writeCacheKeyParts();
 ```
 */
export async function writeCacheKeyParts(): Promise<void> {
  /**
   The parsed lock.
   */
  const lock = await readJsonFile(LOCK_PATH,);
  /**
   The Rust version the lock records, as `jq --raw-output` prints it.
   */
  const toolchain = rawJsonText(jsonAt({
    value: lock,
    keys: [
      'tools',
      'rust',
      'version',
    ],
  },),);
  if ((toolchain === '') || (toolchain === 'null')) {
    failWith({
      message: '::error::Could not read the Rust version from chromapm.lock.json.',
      status: 1,
    },);
  }
  if (!validRustVersionPin(toolchain,)) {
    failWith({
      message: `::error::Unexpected Rust version in chromapm.lock.json: '${toolchain}'`,
      status: 1,
    },);
  }
  /**
   The Android SDK packages the lock lists.
   */
  const packages = androidPackagesOf(lock,);
  if (packages.length === 0) {
    failWith({
      message: '::error::Could not read the Android components from chromapm.lock.json.',
      status: 1,
    },);
  }
  await appendToRunnerFile({
    variable: 'GITHUB_OUTPUT',
    text: `toolchain=${toolchain}\ncomponents=${androidComponentsDigest(packages,)}\n`,
  },);
}

/**
 The "Export the Android SDK the toolchain installed" step: hands `ANDROID_HOME` and `ANDROID_SDK_ROOT` of
 `.cache/chromapm.env.json` to the later steps of the job. Without it Gradle and cargo-ndk find the runner image's own
 SDK instead of the locked one.

 @throws {@link StepExitError} With status 1 when the declaration names no value for one of the two

 @example
 ```ts
 await exportAndroidSdk();
 ```
 */
export async function exportAndroidSdk(): Promise<void> {
  /**
   The parsed declaration.
   */
  const declaration = await readJsonFile(ENV_DECLARATION_PATH,);
  /**
   One `NAME=value` line per variable.
   */
  const lines = SDK_VARIABLES.map(function lineOf(name: typeof SDK_VARIABLES[number],): string {
    /**
     The value the declaration holds for the name.
     */
    const value: unknown = jsonAt({
      value: declaration,
      keys: [name,],
    },);
    if (((typeof value) !== 'string') || (value === '')) {
      failWith({
        message: `::error::${ENV_DECLARATION_PATH} names no ${name}. Run chromapm install --frozen-lockfile first.`,
        status: 1,
      },);
    }
    return `${name}=${value}\n`;
  },);
  await appendToRunnerFile({
    variable: 'GITHUB_ENV',
    text: lines.join('',),
  },);
}

//endregion The steps
