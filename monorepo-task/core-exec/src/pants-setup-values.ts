/**
 What `.github/actions/pants-setup` takes in and hands on: the checks a value passes before it becomes part of an address,
 a folder name, a step output or a line of `PATH`, and the runner platforms the action knows.

 `GITHUB_OUTPUT` and `GITHUB_PATH` are read line by line, so a value holding a line break would add an entry of its own.
 Imports only `node:` modules and sibling files that do, because the action runs before any dependency is installed.

 @module
 */

import {
  delimiter,
  isAbsolute,
} from 'node:path';

import {
  appendToRunnerFile,
  failWith,
  jsonAt,
  rawJsonTextOrEmpty,
  requiredEnvironment,
} from './github-actions-step-support.ts';

//region What the lock records

/**
 Where the versions and archives are recorded, relative to the checkout the step runs in.
 */
export const LOCK_PATH = 'chromapm.lock.json';

/**
 Text of one field of the lock.

 @param lock - Parsed `chromapm.lock.json`

 @param keys - Field names to follow from the top of the lock

 @returns The text, empty when a field on the way is missing

 @example
 ```ts
 const version = lockText({ lock, keys: ['tools', 'node', 'version',], },);
 ```
 */
export function lockText(
  {
    lock,
    keys,
  }: {
    readonly lock: unknown;
    readonly keys: readonly string[];
  },
): string {
  return rawJsonTextOrEmpty(jsonAt({
    value: lock,
    keys,
  },),);
}

//endregion What the lock records

//region The runner platforms

/**
 What one runner platform is called by each thing the action asks.
 */
export type RunnerPlatform = {
  /**
   Platform part of the names of the files a Node release publishes.
   */
  readonly nodeName: string;
  /**
   Platform id of the artifact rows in `chromapm.lock.json`; absent on Windows, which the lock records no archive for.
   */
  readonly lockPlatform?: string;
  /**
   Flags that make `pnpm install` fetch the native binaries of this platform alone.
   */
  readonly nativeFlags: readonly string[];
};

/**
 Runner platforms by `<runner.os>-<runner.arch>`. No Intel Mac: `doc/decision/no-intel-mac.md`.
 */
export const RUNNER_PLATFORMS: ReadonlyMap<string, RunnerPlatform> = new Map([
  [
    'Linux-X64',
    {
      nodeName: 'linux-x64',
      lockPlatform: 'linux-x64',
      nativeFlags: [
        '--os=linux',
        '--cpu=x64',
        '--libc=glibc',
      ],
    },
  ],
  [
    'Linux-ARM64',
    {
      nodeName: 'linux-arm64',
      lockPlatform: 'linux-arm64',
      nativeFlags: [
        '--os=linux',
        '--cpu=arm64',
        '--libc=glibc',
      ],
    },
  ],
  [
    'macOS-ARM64',
    {
      nodeName: 'darwin-arm64',
      lockPlatform: 'macos-arm64',
      nativeFlags: [
        '--os=darwin',
        '--cpu=arm64',
      ],
    },
  ],
  [
    'Windows-X64',
    {
      nodeName: 'win-x64',
      nativeFlags: [
        '--os=win32',
        '--cpu=x64',
      ],
    },
  ],
  [
    'Windows-ARM64',
    {
      nodeName: 'win-arm64',
      nativeFlags: [
        '--os=win32',
        '--cpu=arm64',
      ],
    },
  ],
],);

/**
 The names of a runner platform, and the end of the step for one the action does not know.

 @param name - `<runner.os>-<runner.arch>`, as the action passes it

 @returns Its names

 @throws {@link StepExitError} With status 1 for a platform that is not in {@link RUNNER_PLATFORMS}

 @example
 ```ts
 const platform = runnerPlatform('Linux-X64',);
 ```
 */
export function runnerPlatform(name: string,): RunnerPlatform {
  /**
   The platform of that name.
   */
  const platform = RUNNER_PLATFORMS.get(name,);
  if (platform === undefined)
    failWith({
      message: `::error::pants-setup: unsupported runner ${name}. The action sets up ${[...RUNNER_PLATFORMS.keys(),].join(', ',)}.`,
      status: 1,
    },);
  return platform;
}

//endregion The runner platforms

//region Versions

/**
 Characters of a number.
 */
const DIGITS = '0123456789';

/**
 Characters a version's words are made of besides digits.
 */
const LETTERS = 'abcdefghijklmnopqrstuvwxyzABCDEFGHIJKLMNOPQRSTUVWXYZ';

/**
 How many numbers an exact version has: major, minor and patch.
 */
const VERSION_NUMBERS = 3;

/**
 Whether a text is not empty and holds only the allowed characters.

 @param text - Text to look through

 @param allowed - Characters it may hold

 @returns True when every character is allowed and there is at least one

 @example
 ```ts
 const number = isMadeOf({ text: '26', allowed: DIGITS, },); // true
 ```
 */
function isMadeOf(
  {
    text,
    allowed,
  }: {
    readonly text: string;
    readonly allowed: string;
  },
): boolean {
  if (text === '')
    return false;
  for (const character of text) {
    if (!allowed.includes(character,))
      return false;
  }
  return true;
}

/**
 Takes a version that names one release, such as `26.15.1` or `27.0.0-rc.1`, and ends the step on anything else.

 @param version - Text from an input or the lock

 @param what - What holds the version, for the message

 @returns The same text

 @throws {@link StepExitError} With status 1 when the text is not an exact version

 @example
 ```ts
 const version = exactVersion({ version: '26.15.1', what: 'The Node version', },);
 ```
 */
export function exactVersion(
  {
    version,
    what,
  }: {
    readonly version: string;
    readonly what: string;
  },
): string {
  /**
   Where a prerelease part starts, or -1.
   */
  const dash = version.indexOf('-',);
  /**
   The version without a prerelease part.
   */
  const core = dash === (-1) ? version : version.slice(
    0,
    dash,
  );
  /**
   Its numbers.
   */
  const numbers = core.split('.',);
  /**
   Whether each of them is one.
   */
  const numeric = numbers.every(function isNumber(number: string,) {
    return isMadeOf({
      text: number,
      allowed: DIGITS,
    },);
  },);
  /**
   Whether the prerelease part is spelled as one; a version without one has nothing to misspell.
   */
  const prerelease = dash === (-1) ? true : isMadeOf({
    text: version.slice(dash + 1,),
    allowed: `${DIGITS}${LETTERS}.-`,
  },);
  /**
   Whether all of it is spelled as a version.
   */
  const spelled = (numbers.length === VERSION_NUMBERS)
    && numeric
    && prerelease;
  if (!spelled)
    failWith({
      message: `::error::pants-setup: ${what} is ${JSON.stringify(version,)}, which does not name one release. Write major.minor.patch, such as 26.15.1.`,
      status: 1,
    },);
  return version;
}

/**
 Takes what may follow `pnpm@` when npm installs it from the registry: a version, a part of one, or a tag, with an
 optional leading `^` or `~`. A path, an address or a second word is refused.

 @param version - Text from the input or the lock

 @returns The same text

 @throws {@link StepExitError} With status 1 when the text is anything else

 @example
 ```ts
 const version = registryVersion('12.30.1',);
 ```
 */
export function registryVersion(version: string,): string {
  /**
   The text after a range mark.
   */
  const rest = (version.startsWith('^',) || version.startsWith('~',)) ? version.slice(1,) : version;
  /**
   Whether it starts as a version or a tag does.
   */
  const starts = isMadeOf({
    text: rest.slice(
      0,
      1,
    ),
    allowed: `${DIGITS}${LETTERS}`,
  },);
  /**
   Whether every later character belongs to a version or a tag.
   */
  const goesOn = (rest.length <= 1) || isMadeOf({
    text: rest.slice(1,),
    allowed: `${DIGITS}${LETTERS}._+-`,
  },);
  if (!(starts && goesOn))
    failWith({
      message: `::error::pants-setup: the pnpm version is ${JSON.stringify(version,)}, which is not a version or a tag of the npm registry. Write one such as 12.30.1.`,
      status: 1,
    },);
  return version;
}

//endregion Versions

//region PATH

/**
 Takes one absolute folder on one line, and ends the step on anything else.

 @param folder - Folder as a program or a runner variable gave it

 @returns The same folder

 @throws {@link StepExitError} With status 1 when the text is empty, relative or more than one line

 @example
 ```ts
 const folder = oneFolder('/usr/local',);
 ```
 */
export function oneFolder(folder: string,): string {
  /**
   Whether the text is one line.
   */
  const oneLine = !(folder.includes('\n',) || folder.includes('\r',));
  if (!(oneLine && isAbsolute(folder,)))
    failWith({
      message: `::error::pants-setup: ${JSON.stringify(folder,)} is not one absolute folder, so nothing was put there or on PATH.`,
      status: 1,
    },);
  return folder;
}

/**
 Puts folders on the `PATH` of the steps that follow, through `GITHUB_PATH`, one line each. The last one is searched
 first.

 @param folders - Absolute folders, in the order to add them

 @throws {@link StepExitError} With status 1 when a folder is not one absolute path on one line

 @example
 ```ts
 await addToPath(['/home/runner/work/_temp/pants-2.34.0',],);
 ```
 */
export async function addToPath(folders: readonly string[],): Promise<void> {
  for (const folder of folders)
    oneFolder(folder,);
  await appendToRunnerFile({
    variable: 'GITHUB_PATH',
    text: folders.map(function asLine(folder: string,) {
      return `${folder}\n`;
    },)
      .join('',),
  },);
}

/**
 The environment addition that makes a program find one folder's programs before any other.

 @param folder - Folder to search first

 @returns `PATH` with the folder in front

 @example
 ```ts
 await runProgramOrEnd({ file, args: ['--version',], cwd: process.cwd(), env: withPathFirst(bin,), },);
 ```
 */
export function withPathFirst(folder: string,): Readonly<Record<string, string>> {
  return { PATH: `${folder}${delimiter}${requiredEnvironment('PATH',)}`, };
}

//endregion PATH
