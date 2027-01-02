/**
 The names `--needs` accepts, what asked for each thing a `run-commit` machine
 carries, and whether one package folder holds a Rust crate or a JavaScript
 manifest.

 @module
 */

import { readFile, } from 'node:fs/promises';
import { join, } from 'node:path';

import {
  ANDROID_MARKERS,
  ANDROID_NDK_MARKERS,
  pathExists,
} from './run-commit-package-needs.ts';

//region Constants

/**
 Names `--needs` accepts for the things the recognition knows.
 */
export const RUN_COMMIT_NEED_NAMES = [
  'rust',
  'npm',
  'android',
  'android-ndk',
  'pinned-tools',
  'java',
  'windows-target',
  'qml',
  'desktop',
] as const;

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

//endregion Constants

//region Shapes

/**
 One name `--needs` accepts for a thing the recognition knows.
 */
export type RunCommitNeedName = (typeof RUN_COMMIT_NEED_NAMES)[number];

/**
 Whether one named package holds a Rust crate or a JavaScript manifest.
 */
export type PackageKind = {
  readonly javascript: boolean;
  readonly rust: boolean;
};

/**
 Why each thing the machine carries was asked for: the words of the command,
 the package folders it names, or the `--needs` values the caller added.
 */
export type RunCommitNeedReasons = {
  readonly android: readonly string[];
  readonly androidNdk: readonly string[];
  readonly desktop: readonly string[];
  readonly java: readonly string[];
  readonly npm: readonly string[];
  readonly pinnedTools: readonly string[];
  readonly qml: readonly string[];
  readonly rust: readonly string[];
  readonly windowsTarget: readonly string[];
};

/**
 The reasons collected for each thing, before they are read as lists.
 */
export type MutableNeedReasons = {
  readonly android: Set<string>;
  readonly androidNdk: Set<string>;
  readonly desktop: Set<string>;
  readonly java: Set<string>;
  readonly npm: Set<string>;
  readonly pinnedTools: Set<string>;
  readonly qml: Set<string>;
  readonly rust: Set<string>;
  readonly windowsTarget: Set<string>;
};

//endregion Shapes

/**
 The tokens that name one of the words, alone or as a path's program.

 @param tokens - command line tokens

 @param words - tool names to look for

 @returns the matching tokens, in command order

 @example
 ```ts
 reasonsOfWords({ tokens: ['/usr/bin/cargo', 'test'], words: ['cargo'] }); // ['/usr/bin/cargo']
 ```
 */
export function reasonsOfWords({
  tokens,
  words,
}: {
  readonly tokens: readonly string[];
  readonly words: readonly string[];
},): readonly string[] {
  /**
   Matching tokens found so far.
   */
  const reasons: string[] = [];
  for (const token of tokens) {
    /**
     Whether this token names one of the words.
     */
    const matches = words.some(function wordMatches(word: string,): boolean {
      return (token === word) || token.endsWith(`/${word}`,);
    },);
    if (matches && (!reasons.includes(token,)))
      reasons.push(token,);
  }
  return reasons;
}

/**
 Whether one text is a need name `--needs` knows.

 @param value - value given to `--needs`

 @returns whether it is one of {@link RUN_COMMIT_NEED_NAMES}

 @example
 ```ts
 isKnownNeedName('android'); // true
 ```
 */
export function isKnownNeedName(value: string,): boolean {
  return (RUN_COMMIT_NEED_NAMES as readonly string[]).includes(value,);
}

/**
 The refusal of a need name `--needs` does not know.

 @param value - value given to `--needs`

 @returns the error naming the value and the list of names

 @example
 ```ts
 unknownNeedError('not-a-need');
 ```
 */
export function unknownNeedError(value: string,): Error {
  return new Error(`mvm run-commit --needs does not know "${value}": name one of ${RUN_COMMIT_NEED_NAMES.join(', ')}, or a package folder such as package/music-player/android-app`,);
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
 Whether one package folder holds a Rust crate or a JavaScript manifest.

 @param lockRoot - worktree root holding the toolchain lock

 @param path - repository-relative package folder

 @returns which manifests the folder holds

 @example
 ```ts
 await packageKindOf({ lockRoot: '/work', path: 'package/logger/core' });
 ```
 */
export async function packageKindOf({
  lockRoot,
  path,
}: {
  readonly lockRoot: string;
  readonly path: string;
},): Promise<PackageKind> {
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
}

/**
 The tokens or marker text that asked for the Android SDK and Java.

 @param tokens - command line tokens

 @param text - the command line joined with spaces

 @returns the matching tokens, or the marker when none is a token

 @example
 ```ts
 androidMarkerReasons({ tokens: ['ANDROID_HOME'], text: 'ANDROID_HOME' }); // ['ANDROID_HOME']
 ```
 */
export function androidMarkerReasons({
  text,
  tokens,
}: {
  readonly text: string;
  readonly tokens: readonly string[];
},): readonly string[] {
  /**
   The first Android marker the text mentions, when any.
   */
  const mentionedMarker = ANDROID_MARKERS.find(function markerInText(marker: string,): boolean {
    return text.includes(marker,);
  },);
  if (mentionedMarker === undefined)
    return [];
  /**
   Tokens that mention one of the Android markers.
   */
  const markerReasons = tokens.filter(function tokenMentionsMarker(token: string,): boolean {
    return ANDROID_MARKERS.some(function markerInToken(marker: string,): boolean {
      return token.includes(marker,);
    },);
  },);
  return markerReasons.length === 0 ? [mentionedMarker,] : markerReasons;
}


/**
 The tokens or marker text that asked for the Android NDK.

 @param tokens - command line tokens

 @param text - the command line joined with spaces

 @returns the matching tokens, or the marker when none is a token

 @example
 ```ts
 androidNdkMarkerReasons({ tokens: ['ANDROID_NDK_HOME'], text: 'ANDROID_NDK_HOME' }); // ['ANDROID_NDK_HOME']
 ```
 */
export function androidNdkMarkerReasons({
  text,
  tokens,
}: {
  readonly text: string;
  readonly tokens: readonly string[];
},): readonly string[] {
  /**
   The first NDK marker the text mentions, when any.
   */
  const mentionedMarker = ANDROID_NDK_MARKERS.find(function markerInText(marker: string,): boolean {
    return text.includes(marker,);
  },);
  if (mentionedMarker === undefined)
    return [];
  /**
   Tokens that mention one of the NDK markers.
   */
  const markerReasons = tokens.filter(function tokenMentionsMarker(token: string,): boolean {
    return ANDROID_NDK_MARKERS.some(function markerInToken(marker: string,): boolean {
      return token.includes(marker,);
    },);
  },);
  return markerReasons.length === 0 ? [mentionedMarker,] : markerReasons;
}

/**
 Whether a person asked for the pinned tools by name, and did not only write a
 command that starts one of them. Only then our Git program is the `git` the
 command finds: a command that tests that program needs real Git.

 @param pinnedTools - reasons the pinned tools are needed

 @returns whether `--needs pinned-tools` is one of them

 @example
 ```ts
 pinnedToolsAskedForByName(['pants',]); // false
 ```
 */
export function pinnedToolsAskedForByName(pinnedTools: readonly string[],): boolean {
  return pinnedTools.includes('--needs pinned-tools',);
}
