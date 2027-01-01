/**
 What a publish or release step asks crates.io: whether it holds one version of a crate, and, for a crate that builds on
 another of this repository, waiting until it does.

 The requests go through `curl`, the program the replaced shell steps used, so the runner's proxy and certificate
 settings apply as they did. Imports only `node:` modules and sibling files that do.

 @module
 */

import { setTimeout, } from 'node:timers/promises';

import { loadDownloadRetry, } from './load-download-retry.ts';
import {
  failWith,
  runProgram,
  say,
} from './github-actions-step-support.ts';

/**
 How crates.io asks automated clients to name themselves.
 */
export const USER_AGENT_HEADER = 'User-Agent: monochromatic-ci';

/**
 The sparse index of crates.io.
 */
const INDEX_BASE = 'https://index.crates.io';

/**
 The API of crates.io, which answers for one version of one crate.
 */
const API_BASE = 'https://crates.io/api/v1/crates';

/**
 How often the wait for a version asks the index: half an hour at {@link WAIT_PAUSE_MILLISECONDS} apart, the bound the
 Git wrapper's publish job had, which covers the other crate's own compile and upload.
 */
export const WAIT_ATTEMPTS = 60;

/**
 Time between two asks.
 */
export const WAIT_PAUSE_MILLISECONDS = 30_000;

/**
 Longest name the sparse index files by its length, and the length it files by its first letter.
 */
const SHORT_NAME_LENGTH = 3;

/**
 The index groups longer names by two successive pairs of leading characters.
 */
const FOLDER_WIDTH = 2;

/**
 The path of a crate inside the sparse index.

 @param crate - Crate name

 @returns The path below the index root

 @example
 ```ts
 indexPath('forbidden-strings',); // 'fo/rb/forbidden-strings'
 ```
 */
export function indexPath(crate: string,): string {
  /**
   The name as the index files it.
   */
  const name = crate.toLowerCase();
  if (name.length < SHORT_NAME_LENGTH)
    return `${String(name.length,)}/${name}`;
  if (name.length === SHORT_NAME_LENGTH)
    return `${String(SHORT_NAME_LENGTH,)}/${name.slice(
      0,
      1,
    )}/${name}`;
  return `${name.slice(
    0,
    FOLDER_WIDTH,
  )}/${name.slice(
    FOLDER_WIDTH,
    FOLDER_WIDTH + FOLDER_WIDTH,
  )}/${name}`;
}

/**
 The version a manifest requires of one dependency, from the line that names it: the value of its last `version` key,
 without the leading `=` of an exact requirement. The Rust catalog writes path dependencies as exact requirements
 (`version = "=0.5.0"`), and the index lists bare versions.

 @param manifest - Text of a `Cargo.toml`

 @param dependency - Crate name

 @returns The version, empty when no line that starts with the name carries one

 @example
 ```ts
 requiredVersion({ manifest: 'a = { version = "=1.0.0" }', dependency: 'a', },); // '1.0.0'
 ```
 */
export function requiredVersion(
  {
    manifest,
    dependency,
  }: {
    readonly manifest: string;
    readonly dependency: string;
  },
): string {
  /**
   What stands before the value.
   */
  const marker = 'version = "';
  for (const line of manifest.split('\n',)) {
    if (!line.startsWith(`${dependency} = `,))
      continue;
    /**
     Where the last `version` key of the line starts.
     */
    const at = line.lastIndexOf(marker,);
    if (at === (-1))
      continue;
    /**
     The text from the value on.
     */
    const rest = line.slice(at + marker.length,);
    /**
     The value up to its closing quote.
     */
    const value = rest.slice(
      0,
      Math.max(
        rest.indexOf('"',),
        0,
      ),
    );
    /**
     The version without the `=` of an exact requirement.
     */
    const version = value.startsWith('=',) ? value.slice(1,) : value;
    if (version !== '')
      return version;
  }
  return '';
}

/**
 Asks until something is listed, pausing between asks.

 @param attempts - How often to ask

 @param listed - One ask

 @param pause - Waits between two asks

 @param waiting - Told each unsuccessful ask, counted from one

 @returns True once it is listed, false when every ask said no

 @example
 ```ts
 await askUntilListed({ attempts: 2, listed: async () => true, pause: async () => {}, waiting: () => {}, },);
 ```
 */
export async function askUntilListed(
  {
    attempts,
    listed,
    pause,
    waiting,
  }: {
    readonly attempts: number;
    readonly listed: () => Promise<boolean>;
    readonly pause: () => Promise<void>;
    readonly waiting: (attempt: number,) => void;
  },
): Promise<boolean> {
  for (let attempt = 1; attempt <= attempts; attempt += 1) {
    // Each ask follows the pause after the one before it.
    // oxlint-disable-next-line eslint/no-await-in-loop -- a poll asks one time after another.
    if (await listed())
      return true;
    waiting(attempt,);
    // oxlint-disable-next-line eslint/no-await-in-loop -- a poll asks one time after another.
    await pause();
  }
  return false;
}

/**
 Whether crates.io's sparse index lists one version of a crate.

 @param crate - Crate name

 @param version - Version

 @returns True when the index answered and lists it

 @example
 ```ts
 await indexLists({ crate: 'forbidden-strings', version: '0.7.0', },);
 ```
 */
export async function indexLists(
  {
    crate,
    version,
  }: {
    readonly crate: string;
    readonly version: string;
  },
): Promise<boolean> {
  /**
   The shared download retry policy.
   */
  const { curlExistenceRetryFlags, } = await loadDownloadRetry();
  /**
   What the index answered.
   */
  const {
    status,
    stdout,
  } = await runProgram({
    file: 'curl',
    args: [
      '--silent',
      '--show-error',
      '--fail',
      ...curlExistenceRetryFlags(),
      '--header',
      USER_AGENT_HEADER,
      `${INDEX_BASE}/${indexPath(crate,)}`,
    ],
    cwd: process.cwd(),
    captureStdout: true,
  },);
  return (status === 0) && stdout.includes(`"vers":"${version}"`,);
}

/**
 Whether crates.io's API answers for one version of a crate.

 @param crate - Crate name

 @param version - Version

 @returns True when the request succeeded; false for an absent version and for a request that failed

 @example
 ```ts
 await apiHoldsVersion({ crate: 'forbidden-strings', version: '0.7.0', },);
 ```
 */
export async function apiHoldsVersion(
  {
    crate,
    version,
  }: {
    readonly crate: string;
    readonly version: string;
  },
): Promise<boolean> {
  /**
   The shared download retry policy.
   */
  const { curlExistenceRetryFlags, } = await loadDownloadRetry();
  /**
   How the request ended; its body and its error text are not wanted.
   */
  const answer = await runProgram({
    file: 'curl',
    args: [
      '--silent',
      '--show-error',
      '--fail',
      ...curlExistenceRetryFlags(),
      '--header',
      USER_AGENT_HEADER,
      `${API_BASE}/${crate}/${version}`,
    ],
    cwd: process.cwd(),
    captureStdout: true,
    discardStderr: true,
  },);
  return answer.status === 0;
}

/**
 Waits until crates.io's index lists the version a manifest requires of one dependency.

 Packaging replaces a path dependency with its version requirement, so the index must list that release before the crate
 can be packaged.

 @param manifest - Text of the crate's `Cargo.toml`

 @param dependency - Crate the manifest requires

 @param pauseMilliseconds - Time between two asks, {@link WAIT_PAUSE_MILLISECONDS} on a runner

 @throws {@link StepExitError} With status 1 when the manifest requires no version or the index never lists it

 @example
 ```ts
 await waitForDependency({ manifest, dependency: 'forbidden-strings', pauseMilliseconds: WAIT_PAUSE_MILLISECONDS, },);
 ```
 */
export async function waitForDependency(
  {
    manifest,
    dependency,
    pauseMilliseconds,
  }: {
    readonly manifest: string;
    readonly dependency: string;
    readonly pauseMilliseconds: number;
  },
): Promise<void> {
  /**
   The version the manifest requires.
   */
  const required = requiredVersion({
    manifest,
    dependency,
  },);
  if (required === '')
    failWith({
      message: `::error::No ${dependency} version requirement found in Cargo.toml.`,
      status: 1,
    },);
  /**
   Whether the version appeared within the bound.
   */
  const appeared = await askUntilListed({
    attempts: WAIT_ATTEMPTS,
    listed: async function listed() {
      return await indexLists({
        crate: dependency,
        version: required,
      },);
    },
    pause: async function pause() {
      await setTimeout(pauseMilliseconds,);
    },
    waiting: function waiting(attempt,) {
      say(`${dependency} ${required} is not in the crates.io index yet (attempt ${String(attempt,)} of ${String(WAIT_ATTEMPTS,)}).`,);
    },
  },);
  if (!appeared)
    failWith({
      message: `::error::${dependency} ${required} did not appear in the crates.io index.`,
      status: 1,
    },);
  say(`${dependency} ${required} is in the crates.io index.`,);
}
