/**
 What a `run-commit` command asks the guest preparation for, inferred from the
 command line and the package folders it names.

 A repository with `chromapm.lock.json` gets the pinned toolchain only when
 the command can use one of its tools; a command that names a package in the
 repository gets the C compiler only when that package holds a `Cargo.toml`,
 and the workspace dependencies only when it holds a `package.json`, when one
 of its tasks runs a program of the workspace, or when the command names a
 JavaScript tool.

 @module
 */

import {
  dirname,
  join,
  resolve,
} from 'node:path';

import {
  packageNeedsAndroidNdk,
  packageNeedsAndroidSdk,
  pathExists,
} from './run-commit-package-needs.ts';
import { applyAddedNeeds, } from './run-commit-added-needs.ts';
import {
  needsWithoutToolchainOf,
  type RunCommitNeeds,
} from './run-commit-needs-shape.ts';
import {
  androidMarkerReasons,
  androidNdkMarkerReasons,
  isKnownNeedName,
  packageKindOf,
  reasonsOfWords,
  unknownNeedError,
  type MutableNeedReasons,
  type PackageKind,
} from './run-commit-need-reasons.ts';

export { RUN_COMMIT_NEED_NAMES, } from './run-commit-need-reasons.ts';
export type {
  RunCommitNeedName,
  RunCommitNeedReasons,
} from './run-commit-need-reasons.ts';
export type { RunCommitNeeds, } from './run-commit-needs-shape.ts';

//region Constants

/**
 The lock file that marks a repository this preparation serves.
 */
const TOOLCHAIN_LOCK_FILE_NAME = 'chromapm.lock.json';

/**
 Tool names whose commands need the Rust toolchain or a C compiler.
 */
const C_COMPILER_WORDS: readonly string[] = [
  'cargo',
  'cargo-nextest',
  'cc',
  'clippy',
  'gcc',
  'rustc',
  'rustfmt',
  'rustup',
];

/**
 Tool names whose commands need the workspace's JavaScript dependencies.
 */
const JAVASCRIPT_TOOL_WORDS: readonly string[] = [
  'npx',
  'npm',
  'node',
  'oxlint',
  'playwright',
  'pnpm',
  'rolldown',
  'tsrs',
];

/**
 Tool names that need the pinned toolchain even without a package manifest.
 */
const TOOLCHAIN_ONLY_WORDS: readonly string[] = [
  'monochromatic-lint',
  'pants',
  'podman',
];

/**
 Tool names whose commands need the Android SDK and a JDK.
 */
const ANDROID_TOOL_WORDS: readonly string[] = [
  'aapt',
  'aapt2',
  'adb',
  'android',
  'apkanalyzer',
  'apksigner',
  'avdmanager',
  'cargo-ndk',
  'd8',
  'dexdump',
  'emulator',
  'fastboot',
  'gradle',
  'gradlew',
  'ndk-build',
  'sdkmanager',
  'zipalign',
];

/**
 Tool names whose commands need the Android NDK.
 */
const ANDROID_NDK_TOOL_WORDS: readonly string[] = [
  'cargo-ndk',
  'ndk-build',
];

/**
 Words that select a repository task.
 */
const TASK_RUNNER_WORDS: readonly string[] = [
  'pants',
];

/**
 The package-task marker in a command line.
 */
const PACKAGE_MARKER = '//package/';

/**
 Sentinel saying no folder at or above the starting point holds the lock.
 */
export const NO_LOCK_ROOT: unique symbol = Symbol('NO_LOCK_ROOT: chromapm.lock.json is absent at this path and above',);

//endregion Constants

//region Shapes

//endregion Shapes

//region Reading

/**
 Walks one path and its ancestors for the toolchain lock.

 @param current - folder to inspect now

 @returns the folder holding the lock, or {@link NO_LOCK_ROOT}
 */
async function lockRootFrom(current: string,): Promise<string | typeof NO_LOCK_ROOT> {
  if (await pathExists(join(
    current,
    TOOLCHAIN_LOCK_FILE_NAME,
  ),))
    return current;
  /**
   The folder above this one.
   */
  const parent = dirname(current,);
  if (parent === current)
    return NO_LOCK_ROOT;
  return await lockRootFrom(parent,);
}

/**
 Finds the nearest folder at or above one path holding the toolchain lock.

 @param root - folder to start from

 @returns the folder holding the lock, or {@link NO_LOCK_ROOT} when none does before the filesystem root

 @example
 ```ts
 await lockRootOf({ root: '/work/package/a/b' });
 ```
 */
export async function lockRootOf({ root, }: { readonly root: string; },): Promise<string | typeof NO_LOCK_ROOT> {
  return await lockRootFrom(resolve(root,),);
}

/**
 Whether one character is kept in a command word.

 @param character - single character

 @returns whether it is part of a word

 @example
 ```ts
 isTokenCharacter('a'); // true
 ```
 */
function isTokenCharacter(character: string,): boolean {
  return ((character >= 'a') && (character <= 'z'))
    || ((character >= 'A') && (character <= 'Z'))
    || ((character >= '0') && (character <= '9'))
    || (character === '_')
    || (character === '-')
    || (character === '.')
    || (character === '/')
    || (character === ':');
}

/**
 Whether one character can stand inside a package path.

 @param character - single character

 @returns whether it is part of a package path

 @example
 ```ts
 isPackagePathCharacter('-'); // true
 ```
 */
function isPackagePathCharacter(character: string,): boolean {
  return isTokenCharacter(character,)
    || (character === '@');
}

/**
 Splits a command line into word tokens, dropping punctuation around them.

 @param text - command line joined with spaces

 @returns the word tokens

 @example
 ```ts
 wordTokensOf('pants --no-pantsd export-codegen //package/logger/core:build');
 ```
 */
function wordTokensOf(text: string,): readonly string[] {
  /**
   Segments split on whitespace.
   */
  const segments = text
    .split(' ',)
    .flatMap(function splitTab(segment: string,): string[] {
      return segment.split('\t',);
    },)
    .flatMap(function splitNewline(segment: string,): string[] {
      return segment.split('\n',);
    },);
  /**
   Kept words.
   */
  const words: string[] = [];
  for (const segment of segments) {
    /**
     The segment without surrounding punctuation.
     */
    const word = Array.from(segment,)
      .filter(isTokenCharacter,)
      .join('',);
    if (word.length > 0)
      words.push(word,);
  }
  return words;
}

/**
 Extracts the package folder paths a command line names.

 @param text - the command line joined with spaces

 @returns repository-relative package paths, in the order named

 @example
 ```ts
 packagePathsOf('pants --no-pantsd export-codegen //package/logger/core:build'); // ['package/logger/core']
 ```
 */
function packagePathsOf(text: string,): readonly string[] {
  /**
   Package paths found so far.
   */
  const paths: string[] = [];
  /**
   Command-line segments after each package marker.
   */
  const segments = text.split(PACKAGE_MARKER,);
  for (const segment of segments.slice(1,)) {
    /**
     Index of the first character outside a package path, or -1.
     */
    const end = Array.from(segment,)
      .findIndex(function stopsPath(character: string,): boolean {
        return !isPackagePathCharacter(character,);
      },);
    /**
     The package path before any task suffix or trailing punctuation.
     */
    const raw = (end === (-1)) ? segment : segment.slice(
      0,
      end,
    );
    /**
     Path below `package/` before the task suffix.
     */
    const [rest,] = raw.split(':',);
    if ((rest !== undefined) && (rest.length > 0)) {
      /**
       Repository-relative package path.
       */
      const path = `package/${rest}`;
      if (!paths.includes(path,))
        paths.push(path,);
    }
  }
  return paths;
}

/**
 Tells what one command line needs prepared, reading the package folders it
 names against the worktree root that holds the lock.

 @param addedNeeds - things named by `--needs`, each a known name or a package folder

 @param root - any folder inside the worktree

 @param words - the command line words after `--`

 @returns the lock root, what preparation the command needs and what asked for each thing

 @throws Error when `--needs` names something neither a known need nor a package folder of this repository

 @example
 ```ts
 await runCommitNeedsOf({ root: process.cwd(), words: ['pants', '--no-pantsd', 'export-codegen', '//package/logger/core:build'] });
 ```
 */
export async function runCommitNeedsOf({
  addedNeeds = [],
  root,
  words,
}: {
  readonly addedNeeds?: readonly string[];
  readonly root: string;
  readonly words: readonly string[];
},): Promise<RunCommitNeeds> {
  /**
   The folder holding the repository lock, when there is one.
   */
  const lockRoot = await lockRootOf({ root, },);
  if (lockRoot === NO_LOCK_ROOT) {
    for (const value of addedNeeds) {
      if (!isKnownNeedName(value,))
        throw unknownNeedError(value,);
    }
    return needsWithoutToolchainOf();
  }
  /**
   The command line as one text, for tool-name and package-path tests.
   */
  const text = words.join(' ',);
  /**
   The command line's word tokens.
   */
  const tokens = wordTokensOf(text,);
  /**
   The package folders the command names.
   */
  const packagePaths = packagePathsOf(text,);
  /**
   Whether each named package holds a Rust crate or a JavaScript manifest.
   */
  const packageKinds = await Promise.all(
    packagePaths.map(async function packageKind(
      path: string,
    ): Promise<PackageKind> {
      return await packageKindOf({
        lockRoot,
        path,
      },);
    },),
  );
  /**
   Whether each named package runs Gradle or Android work.
   */
  const packageAndroidNeeds = await Promise.all(
    packagePaths.map(async function packageAndroid(
      path: string,
    ): Promise<boolean> {
      return await packageNeedsAndroidSdk({
        packagePath: path,
        root: lockRoot,
      },);
    },),
  );
  /**
   Whether each named package builds native code with the Android NDK.
   */
  const packageAndroidNdkNeeds = await Promise.all(
    packagePaths.map(async function packageAndroidNdk(
      path: string,
    ): Promise<boolean> {
      return await packageNeedsAndroidNdk({
        packagePath: path,
        root: lockRoot,
      },);
    },),
  );
  /**
   Reasons collected for each thing the machine carries.
   */
  const reasons: MutableNeedReasons = {
    android: new Set(),
    androidNdk: new Set(),
    java: new Set(),
    npm: new Set(),
    pinnedTools: new Set(),
    qml: new Set(),
    rust: new Set(),
    windowsTarget: new Set(),
  };
  for (const [index, path,] of packagePaths.entries()) {
    /**
     Manifests the named package holds, when it was named.
     */
    const kind = packageKinds[index];
    if ((kind !== undefined) && kind.rust)
      reasons
        .rust
        .add(path,);
    if ((kind !== undefined) && kind.javascript)
      reasons
        .npm
        .add(path,);
    if (packageAndroidNeeds[index] === true)
      reasons
        .android
        .add(path,);
    if (packageAndroidNdkNeeds[index] === true) {
      reasons
        .android
        .add(path,);
      reasons
        .androidNdk
        .add(path,);
    }
  }
  for (const reason of reasonsOfWords({
    tokens,
    words: C_COMPILER_WORDS,
  },))
    reasons
      .rust
      .add(reason,);
  for (const reason of reasonsOfWords({
    tokens,
    words: JAVASCRIPT_TOOL_WORDS,
  },))
    reasons
      .npm
      .add(reason,);
  for (const reason of reasonsOfWords({
    tokens,
    words: ANDROID_TOOL_WORDS,
  },))
    reasons
      .android
      .add(reason,);
  for (const reason of reasonsOfWords({
    tokens,
    words: ANDROID_NDK_TOOL_WORDS,
  },)) {
    reasons
      .android
      .add(reason,);
    reasons
      .androidNdk
      .add(reason,);
  }
  for (const reason of reasonsOfWords({
    tokens,
    words: TOOLCHAIN_ONLY_WORDS,
  },))
    reasons
      .pinnedTools
      .add(reason,);
  for (const reason of androidMarkerReasons({
    text,
    tokens,
  },))
    reasons
      .android
      .add(reason,);
  for (const reason of androidNdkMarkerReasons({
    text,
    tokens,
  },)) {
    reasons
      .android
      .add(reason,);
    reasons
      .androidNdk
      .add(reason,);
  }
  if (packagePaths.length === 0) {
    for (const reason of reasonsOfWords({
      tokens,
      words: TASK_RUNNER_WORDS,
    },))
      reasons
        .npm
        .add(reason,);
  }
  await applyAddedNeeds({
    addedNeeds,
    lockRoot,
    reasons,
  },);
  /**
   The reasons read as lists, one per thing the machine carries.
   */
  const rustReasons = [...reasons.rust,];
  /**
   Reasons the workspace npm packages are needed.
   */
  const npmReasons = [...reasons.npm,];
  /**
   Reasons the Android SDK and Java are needed.
   */
  const androidReasons = [...reasons.android,];
  /**
   Reasons the Android NDK is needed.
   */
  const androidNdkReasons = [...reasons.androidNdk,];
  /**
   Reasons the repository pinned tools are needed.
   */
  const pinnedToolReasons = [...reasons.pinnedTools,];
  /**
   Reasons the JDK is needed.
   */
  const javaReasons = [...reasons.java,];
  /**
   Reasons the Windows Rust target and linker are needed.
   */
  const windowsTargetReasons = [...reasons.windowsTarget,];
  /**
   Reasons the Qt QML runtime is needed.
   */
  const qmlReasons = [...reasons.qml,];
  /**
   Whether a C compiler and its headers are needed.
   */
  const needsCCompiler = rustReasons.length > 0;
  /**
   Whether workspace dependencies are needed.
   */
  const needsWorkspace = npmReasons.length > 0;
  /**
   Whether the command needs the Android NDK.
   */
  const needsAndroidNdk = androidNdkReasons.length > 0;
  /**
   Whether the command needs the Android SDK and JDK.
   */
  const needsAndroidSdk = (androidReasons.length > 0) || needsAndroidNdk;
  /**
   Whether only the JDK is needed.
   */
  const needsJava = javaReasons.length > 0;
  /**
   Whether the Windows Rust target and linker are needed.
   */
  const needsWindowsTarget = windowsTargetReasons.length > 0;
  /**
   Whether the Qt QML runtime is needed.
   */
  const needsQmlRuntime = qmlReasons.length > 0;
  /**
   Whether any pinned toolchain is needed.
   */
  const needsToolchain = needsAndroidSdk
    || needsCCompiler
    || needsJava
    || needsQmlRuntime
    || needsWindowsTarget
    || needsWorkspace
    || (pinnedToolReasons.length > 0);
  return {
    lockRoot,
    needsAndroidNdk,
    needsAndroidSdk,
    needsCCompiler,
    needsJava,
    needsQmlRuntime,
    needsToolchain,
    needsWindowsTarget,
    needsWorkspace,
    reasons: {
      android: androidReasons,
      androidNdk: androidNdkReasons,
      java: javaReasons,
      npm: npmReasons,
      pinnedTools: pinnedToolReasons,
      qml: qmlReasons,
      rust: rustReasons,
      windowsTarget: windowsTargetReasons,
    },
  };
}

//endregion Reading
