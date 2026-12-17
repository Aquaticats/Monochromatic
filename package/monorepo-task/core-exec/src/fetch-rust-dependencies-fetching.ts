/**
 Runs the `fetch:rust-dependencies` work: judge each selected lock file against the Cargo home and start
 `cargo fetch --locked` only for the lock files that still need something.

 Every lock file is judged without Cargo's package-cache lock; cargo runs only for the selected ones, up to four at a
 time. Four at once was the widest overlap that helped in the measured warm runs (`README.md`, "Fetching locked Rust
 dependencies together"). Failures are collected against each directory's input position, so the reported list is in
 selection order even when fetches finish in another order.
 */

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
} from './fetch-rust-dependencies-lock-file.ts';

/**
 Word that narrows each fetch to the host platform's target.
 */
const HOST_ONLY_FLAG = '--host-only';
/**
 Cargo's own name for the target of the machine running the task.
 */
const HOST_TUPLE = 'host-tuple';
/**
 Widest fetch overlap that helped in the measured warm runs.
 */
const FETCHES_AT_ONCE: number = 4;
/**
 One fetch finished successfully; string values are failure reasons, empty for cargo's own failure.
 */
const FETCH_OK: unique symbol = Symbol('FETCH_OK: the cargo fetch succeeded',);

/**
 Runs one `cargo fetch --locked` for a directory, leaving cargo's own streams inherited.

 @param directory - directory whose `Cargo.toml` names the package to fetch

 @param targetFlags - `--target host-tuple` when the caller limited the fetch to this platform

 @returns the success marker, an empty text for a fetch cargo ran and failed, or the start error text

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
    if ((error instanceof SubprocessError) && (error.exitCode !== undefined)) return '';
    /**
     Underlying start error, when nano-spawn wrapped one instead of the thrown error itself.
     */
    const cause = Error.isError(error,) ? error.cause : undefined;
    return `could not start cargo: ${caughtValueText(Error.isError(cause,) ? cause : error,)}`;
  }
}

/**
 Runs up to four selected fetches at a time and reports the failed directories in selection order.

 @param directories - selected package directories, in the order they were judged

 @param targetFlags - target flags each cargo call carries

 @returns failure texts in selection order, each naming its directory

 */
async function fetchSelected({
  directories,
  targetFlags,
}: {
  readonly directories: readonly string[];
  readonly targetFlags: readonly string[];
},): Promise<readonly string[]> {
  /**
   One result slot per selected directory, so finishing order cannot reorder the report.
   */
  const failures: (string | typeof FETCH_OK)[] = directories.map(function noFailure() {
    return FETCH_OK;
  },);
  /**
   Shared cursor for the worker pool, which each worker advances as it takes the next directory.
   */
  const next = { index: 0, };
  /**
   Takes and runs the next selected directory until none are left.

   */
  async function takeNext(): Promise<void> {
    /**
     Directory index this worker claimed.
     */
    const { index, } = next;
    next.index += 1;
    /**
     Selected directory for this claim, absent once the list is exhausted.
     */
    const directory = directories[index];
    if (directory === undefined) return;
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
   Failed directories formatted for the task's final error.
   */
  const failed: string[] = [];
  for (const [index, directory,] of directories.entries()) {
    /**
     Outcome recorded for this directory's slot.
     */
    const failure = failures[index];
    if ((failure === undefined) || (failure === FETCH_OK)) continue;
    failed.push(failure === '' ? directory : `${directory} (${failure})`,);
  }
  return failed;
}

/**
 Tells whether one `git ls-files` line names a lock file, rather than a captured fixture whose name ends in `Cargo.lock`.

 @param line - one path from `git ls-files`

 @returns true for a non-empty path whose base name is exactly `Cargo.lock`

 */
function isTrackedLockFile(line: string,): boolean {
  return (line !== '') && (basename(line,) === 'Cargo.lock');
}

/**
 Finds every package directory holding a tracked `Cargo.lock` file.

 @returns directories in `git ls-files` order

 */
async function trackedLockDirectories(): Promise<readonly string[]> {
  /**
   `git ls-files` output listing tracked paths matching the lock-file glob.
   */
  const listing = await spawn(
    'git',
    [
      'ls-files',
      '*Cargo.lock',
    ],
  );
  return listing.stdout
    .split('\n',)
    .filter(isTrackedLockFile,)
    .map(function directoryOf(lockFile,) {
      return dirname(lockFile,);
    },);
}

/**
 Fetches the missing Rust dependencies of the selected lock directories, or of every tracked lock when none is named.

 Started as the `fetch:rust-dependencies` task, after-`--` words are package directories and `--host-only` narrows the
 target flags. Started by `lint-monochromatic-lint`, the caller passes its selected directories explicitly: an empty
 list selects nothing, and no list selects every tracked lock.

 @param request - explicit selection and host-only choice; omitted when read from the process arguments

 @internal
 */
export async function runFetchTask(
  request?: {
    readonly directories?: readonly string[];
    readonly hostOnly?: boolean;
  },
): Promise<void> {
  /**
   Whether this call came from the task command line rather than a caller's explicit selection.
   */
  const fromCli = request === undefined;
  /**
   Forwarded task words; empty for a caller that passes its selection directly.
   */
  const words = fromCli ? process.argv
    .slice(2,) : [];
  /**
   Requested directories: the caller's list, or the CLI words without the flag.
   */
  const requested = fromCli ? words.filter(function isDirectoryWord(word,) {
    return word !== HOST_ONLY_FLAG;
  },) : request.directories;
  /**
   Directories to judge: every tracked lock when the request names none.
   */
  const directories = (requested === undefined) || (fromCli && (requested.length === 0))
    ? await trackedLockDirectories()
    : requested;
  if (directories.length === 0) {
    console.log('fetch:rust-dependencies: no lock files selected; nothing fetched',);
    return;
  }
  /**
   Target flags added to every cargo call; host-only comes from the caller or the CLI flag.
   */
  const targetFlags = (request?.hostOnly ?? words.includes(HOST_ONLY_FLAG,)) ? [
    '--target',
    HOST_TUPLE,
  ] : [];
  /**
   Cargo home every marker read and fetch uses.
   */
  const cargoHome = process.env
    .CARGO_HOME
    ?? join(
      homedir(),
      '.cargo',
    );
  /**
   Shared Cargo-home facts and pass memos for every lock file.
   */
  const home = await readCargoHome(cargoHome,);
  /**
   Lock-file decisions in selection order, read together.
   */
  const decisions = await Promise.all(directories.map(async function judge(directory,) {
    /**
     Lock-file text, absent when unreadable.
     */
    const lockText = await textOf(`${directory}/Cargo.lock`,);
    /**
     Decision for this directory; an unreadable lock always fetches.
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
   Directories cargo must actually run for.
   */
  const selected: string[] = [];
  for (const {
    directory,
    decision,
  } of decisions) {
    if (!decision.fetch) continue;
    console.log(`fetch:rust-dependencies: ${directory}: fetching (${decision.reason})`,);
    selected.push(directory,);
  }
  /**
   How many lock files needed no cargo run.
   */
  const skipped = directories.length - selected.length;
  /**
   Failed fetch descriptions in selection order.
   */
  const failed = await fetchSelected({
    directories: selected,
    targetFlags,
  },);
  console.log(
    `fetch:rust-dependencies: fetched ${String(selected.length - failed.length,)} lock files and left ${String(skipped,)} of ${String(directories.length,)} alone, Cargo package cache lock taken only for the fetched ones (cargo home ${cargoHome})`,
  );
  if (failed.length > 0) throw new Error(`cargo fetch --locked failed in: ${failed.join(', ',)}`,);
}
