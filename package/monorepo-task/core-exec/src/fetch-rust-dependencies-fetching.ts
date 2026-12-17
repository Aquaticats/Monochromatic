
import spawn, { SubprocessError, } from 'nano-spawn';
import { caughtValueText, } from '@monochromatic-dev/caught-value-core/ts';
import { homedir, } from 'node:os';
import {
  basename,
  dirname,
  join,
} from 'node:path';

import {
  fetchDecision,
  readCargoHome,
} from './fetch-rust-dependencies-judgment.ts';
import {
  NO_TEXT,
  textOf,
} from './fetch-rust-dependencies-markers.ts';

//region Constants

/**
 What `HOST_ONLY_FLAG` holds at this step.
 */
const HOST_ONLY_FLAG = '--host-only';
/**
 What `HOST_TUPLE` holds at this step.
 */
const HOST_TUPLE = 'host-tuple';
/**
 What `FETCHES_AT_ONCE` holds at this step.
 */
const FETCHES_AT_ONCE: number = 4;
/**
 What `FETCH_OK` holds at this step.
 */
const FETCH_OK: unique symbol = Symbol('FETCH_OK: the cargo fetch succeeded',);

//endregion Constants

/**
 What `value` holds at this step.

 @returns The result of this step.
 */
async function fetchDirectory({
  directory,
  targetFlags,
}: {
  readonly directory: string;
  readonly targetFlags: readonly string[];
},): Promise<string | typeof FETCH_OK> {
  try {
    await spawn(
      'cargo',
      [
        'fetch',
        '--locked',
        ...targetFlags,
        '--manifest-path',
        `${directory}/Cargo.toml`,
      ],
      {
        stdin: 'inherit',
        stdout: 'inherit',
        stderr: 'inherit',
      },
    );
    return FETCH_OK;
  }
  catch (error) {
    if ((error instanceof SubprocessError) && (error.exitCode !== undefined))
      return '';
    /**
     What `cause` holds at this step.
     */
    const cause = Error.isError(error,) ? error.cause : undefined;
    return `could not start cargo: ${caughtValueText(Error.isError(cause,) ? cause : error,)}`;
  }
}

/**
 What `value` holds at this step.

 @returns The result of this step.
 */
async function fetchSelected({
  directories,
  targetFlags,
}: {
  readonly directories: readonly string[];
  readonly targetFlags: readonly string[];
},): Promise<readonly string[]> {
  /**
   What `failures` holds at this step.
   */
  const failures: (string | typeof FETCH_OK)[] = directories.map(function noFailure() {
    return FETCH_OK;
  },);
  /**
   What `next` holds at this step.
   */
  const next = { index: 0, };
  /**
   What `value` holds at this step.
   */
  async function takeNext(): Promise<void> {
    /**
     What `anonymous` holds at this step.
     */
    const {index} = next;
    next.index += 1;
    /**
     What `directory` holds at this step.
     */
    const directory = directories[index];
    if (directory === undefined)
      return;
    failures[index] = await fetchDirectory({
      directory,
      targetFlags,
    },);
    await takeNext();
  }
  await Promise.all(Array.from(
    { length: Math.min(
      FETCHES_AT_ONCE,
      directories.length,
    ), },
    function startWorker() {
      return takeNext();
    },
  ),);
  /**
   What `failed` holds at this step.
   */
  const failed: string[] = [];
  for (const [index, directory] of directories.entries()) {
    /**
     What `failure` holds at this step.
     */
    const failure = failures[index];
    if ((failure === undefined) || (failure === FETCH_OK))
      continue;
    failed.push(failure === '' ? directory : `${directory} (${failure})`,);
  }
  return failed;
}

/**
 What `value` holds at this step.

 @param line - The line input.

 @returns The result of this step.
 */
function isTrackedLockFile(line: string,): boolean {
  return (line !== '') && (basename(line,) === 'Cargo.lock');
}

/**
 What `value` holds at this step.

 @returns The result of this step.
 */
async function trackedLockDirectories(): Promise<readonly string[]> {
  /**
   What `listing` holds at this step.
   */
  const listing = await spawn(
    'git',
    [
      'ls-files',
      '*Cargo.lock',
    ],
  );
  /**
   What `lockFiles` holds at this step.
   */
  const lockFiles = listing.stdout
    .split('\n',)
    .filter(isTrackedLockFile,);
  return lockFiles.map(function directoryOf(lockFile,) {
    return dirname(lockFile,);
  },);
}

/**
 What `value` holds at this step.

 @example
 ```ts
 const example = runFetchTask;
 ```
 */
export async function runFetchTask(
  request?: {
    readonly directories?: readonly string[];
    readonly hostOnly?: boolean;
  },
): Promise<void> {
  const fromCli = request === undefined;
  /**
   What `words` holds at this step.
   */
  const words = fromCli ? process.argv
    .slice(2,) : [];
  /**
   What `hostOnly` holds at this step.
   */
  const hostOnly = request?.hostOnly ?? words.includes(HOST_ONLY_FLAG,);
  /**
   What `requested` holds at this step.
   */
  const requested = fromCli ? words.filter(function isDirectoryWord(word,) {
    return word !== HOST_ONLY_FLAG;
  },) : request.directories;
  /**
   What `directories` holds at this step.
   */
  const directories = (requested === undefined) || (fromCli && (requested.length === 0))
    ? await trackedLockDirectories()
    : requested;
  if (directories.length === 0) {
    console.log('fetch:rust-dependencies: no lock files selected; nothing fetched',);
    return;
  }
  /**
   What `targetFlags` holds at this step.
   */
  const targetFlags = hostOnly ? [
    '--target',
    HOST_TUPLE,
  ] : [];
  /**
   What `cargoHome` holds at this step.
   */
  const cargoHome = process.env
    .CARGO_HOME
    ?? join(
      homedir(),
      '.cargo',
    );
  /**
   What `home` holds at this step.
   */
  const home = await readCargoHome(cargoHome,);
  /**
   What `decisions` holds at this step.
   */
  const decisions = await Promise.all(directories.map(async function judge(directory,) {
    /**
     What `lockText` holds at this step.
     */
    const lockText = await textOf(`${directory}/Cargo.lock`,);
    /**
     What `decision` holds at this step.
     */
    const decision = lockText === NO_TEXT
      ? {
        fetch: true,
        reason: 'its Cargo.lock was not readable',
      }
      : await fetchDecision({
        cargoHome,
        home,
        lockText,
      },);
    return {
      directory,
      decision,
    };
  },),);
  /**
   What `selected` holds at this step.
   */
  const selected: string[] = [];
  for (const {
    directory,
    decision,
  } of decisions) {
    if (!decision.fetch)
      continue;
    console.log(`fetch:rust-dependencies: ${directory}: fetching (${decision.reason})`,);
    selected.push(directory,);
  }
  /**
   What `skipped` holds at this step.
   */
  const skipped = directories.length - selected.length;
  /**
   What `failed` holds at this step.
   */
  const failed = await fetchSelected({
    directories: selected,
    targetFlags,
  },);
  console.log(
    `fetch:rust-dependencies: fetched ${String(selected.length - failed.length,)} lock files and left ${String(skipped,)} of ${String(directories.length,)} alone, Cargo package cache lock taken only for the fetched ones (cargo home ${cargoHome})`,
  );
  if (failed.length > 0)
    throw new Error(`cargo fetch --locked failed in: ${failed.join(', ',)}`,);
}
