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

import { readFile, } from 'node:fs/promises';
import {
  dirname,
  join,
  resolve,
} from 'node:path';

import {
  ANDROID_MARKERS,
  packageNeedsAndroidSdk,
  pathExists,
} from './run-commit-package-needs.ts';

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
 How a package's `BUILD` file names the programs that come from the workspace's JavaScript dependencies. A Rust package
 may have such tasks too: `package/zfs/request-to-openzfs-kernel-device` has no `package.json` and checks its TypeScript
 with `tsrs`, and on 2027-01-01 that task found no `tsrs` on a rented machine.
 */
const WORKSPACE_PROGRAM_TARGETS: readonly string[] = [
  '"//:oxlint"',
  '"//:playwright"',
  '"//:rolldown"',
  '"//:tsrs"',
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

/**
 Whether one named package holds a Rust crate or a JavaScript manifest.
 */
type PackageKind = {
  readonly javascript: boolean;
  readonly rust: boolean;
};

/**
 What one command needs prepared on its Beam machine.
 */
export type RunCommitNeeds = {
  /**
   The worktree root holding the lock file, absent when the command names no
   repository this preparation serves.
   */
  readonly lockRoot?: string;
  /**
   Whether the C compiler and its headers must be installed.
   */
  readonly needsCCompiler: boolean;
  /**
   Whether the workspace's dependency install must run.
   */
  readonly needsWorkspace: boolean;
  /**
   Whether the Android SDK and JDK must be installed.
   */
  readonly needsAndroidSdk: boolean;
  /**
   Whether any pinned toolchain is needed.
   */
  readonly needsToolchain: boolean;
};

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
 Whether one of a package's tasks runs a program of the workspace.

 @param packageFolder - absolute folder of the package

 @returns whether its `BUILD` file names one, false when it has no such file

 @example
 ```ts
 await hasTasksOfTheWorkspace('/work/package/zfs/request-to-openzfs-kernel-device'); // true
 ```
 */
async function hasTasksOfTheWorkspace(packageFolder: string,): Promise<boolean> {
  /**
   The file that describes the package's tasks.
   */
  const buildFile = join(
    packageFolder,
    'BUILD',
  );
  if (!(await pathExists(buildFile,)))
    return false;
  /**
   Its text.
   */
  const text = await readFile(
    buildFile,
    'utf8',
  );
  return WORKSPACE_PROGRAM_TARGETS.some(function namesProgram(target: string,): boolean {
    return text.includes(target,);
  },);
}

/**
 Whether any token names one of the words, alone or as a path's program.

 @param tokens - command line tokens

 @param words - tool names to look for

 @returns whether one is named

 @example
 ```ts
 namesAnyWord(['/usr/bin/cargo', 'test'], ['cargo']); // true
 ```
 */
function namesAnyWord({
  tokens,
  words,
}: {
  readonly tokens: readonly string[];
  readonly words: readonly string[];
},): boolean {
  return tokens.some(function tokenNamesWord(token: string,): boolean {
    return words.some(function wordMatches(word: string,): boolean {
      return (token === word) || token.endsWith(`/${word}`,);
    },);
  },);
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

 @param root - any folder inside the worktree

 @param words - the command line words after `--`

 @returns the lock root and what preparation the command needs

 @example
 ```ts
 await runCommitNeedsOf({ root: process.cwd(), words: ['pants', '--no-pantsd', 'export-codegen', '//package/logger/core:build'] });
 ```
 */
export async function runCommitNeedsOf({
  root,
  words,
}: {
  readonly root: string;
  readonly words: readonly string[];
},): Promise<RunCommitNeeds> {
  /**
   The folder holding the repository lock, when there is one.
   */
  const lockRoot = await lockRootOf({ root, },);
  if (lockRoot === NO_LOCK_ROOT) {
    return {
      needsAndroidSdk: false,
      needsCCompiler: false,
      needsToolchain: false,
      needsWorkspace: false,
    };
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
  const packageKinds = await Promise.all(packagePaths.map(async function packageKind(
    path: string,
  ): Promise<PackageKind> {
    return {
      javascript: (await pathExists(join(
        lockRoot,
        path,
        'package.json',
      ),))
        || (await hasTasksOfTheWorkspace(join(
          lockRoot,
          path,
        ),)),
      rust: await pathExists(join(
        lockRoot,
        path,
        'Cargo.toml',
      ),),
    };
  },),);
  /**
   Whether each named package runs Gradle or Android work.
   */
  const packageAndroidNeeds = await Promise.all(packagePaths.map(async function packageAndroid(
    path: string,
  ): Promise<boolean> {
    return await packageNeedsAndroidSdk({
      packagePath: path,
      root: lockRoot,
    },);
  },),);
  /**
   Whether a named package holds a Rust crate.
   */
  const rustPackage = packageKinds.some(function holdsCargo(kind,) {
    return kind.rust;
  },);
  /**
   Whether a named package holds a JavaScript manifest.
   */
  const javascriptPackage = packageKinds.some(function holdsPackageJson(kind,) {
    return kind.javascript;
  },);
  /**
   Whether the command names a repository task without naming a package.
   */
  const namesTaskRunner = (packagePaths.length === 0)
    && namesAnyWord({
      tokens,
      words: TASK_RUNNER_WORDS,
    },);
  /**
   Whether a C compiler and its headers are needed.
   */
  const needsCCompiler = rustPackage || namesAnyWord({
    tokens,
    words: C_COMPILER_WORDS,
  },);
  /**
   Whether workspace dependencies are needed.
   */
  const needsWorkspace = javascriptPackage
    || namesAnyWord({
      tokens,
      words: JAVASCRIPT_TOOL_WORDS,
    },)
    || namesTaskRunner;
  /**
   Whether the command needs the Android SDK and JDK.
   */
  const needsAndroidSdk = packageAndroidNeeds.some(Boolean,)
    || namesAnyWord({
      tokens,
      words: ANDROID_TOOL_WORDS,
    },)
    || ANDROID_MARKERS.some(function textMentionsAndroid(marker: string,): boolean {
      return text.includes(marker,);
    },);
  /**
   Whether any pinned toolchain is needed.
   */
  const needsToolchain = needsAndroidSdk
    || needsCCompiler
    || needsWorkspace
    || namesAnyWord({
      tokens,
      words: TOOLCHAIN_ONLY_WORDS,
    },);
  return {
    lockRoot,
    needsAndroidSdk,
    needsCCompiler,
    needsToolchain,
    needsWorkspace,
  };
}

//endregion Reading
