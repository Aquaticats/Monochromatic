/**
 Launching one music-folder-cache app session and reading what it did from its screen state, log, cache files and
 system-call trace.

 @packageDocumentation
 */

/* oxlint-disable eslint/no-magic-numbers -- Fixed byte widths and format offsets come from the appended-record format, beside the named header constants. */
/* oxlint-disable unicorn/consistent-function-scoping -- The helper reads the enclosing step state and is used only there. */




import { readFile, } from 'node:fs/promises';
import { join, } from 'node:path';

import { wait, } from '@monochromatic-dev/async-time-core/ts';

import {
  anyState,
  chordKeys,
  focusIs,
} from './actions.ts';
import { runCommand, } from './command.ts';
import {
  type RunContext,
  startContextSession,
} from './context.ts';
import {
  CheckFailureError,
  expect,
} from './errors.ts';
import { pathExists, } from './files.ts';
import { WIDE_WINDOW, } from './layout.ts';
import { CACHE_FOLDER_NAME, } from './library-snapshot.ts';
import {
  type CachedCacheFile,
  type CachedFact,
  type CachedLevel,
  latestFilesByInstallation,
  levelOfFact,
  liveFactsOf,
  readCacheFolder,
} from './music-folder-cache-files.ts';
import { numbersBelow, } from './numbers-below.ts';
import {
  pollUntil,
  pollUntilDeadline,
} from './poll.ts';
import { press, } from './press.ts';
import type { Session, } from './session.ts';
import {
  SESSION_READY_MS,
  STATE_TIMEOUT_MS,
} from './timing.ts';

/**
 Scratch home and XDG folders of one device.
 */
export type DeviceFolders = {
  readonly home: string;
  readonly xdg: string;
};

/**
 One hidden cache folder's chosen files and the live facts of its newest device file.
 */
export type CacheFolderContents = {
  readonly cacheFolder: string;
  readonly files: readonly CachedCacheFile[];
  readonly installations: ReadonlyMap<string, {
    readonly facts?: CachedCacheFile;
    readonly listening?: CachedCacheFile;
  }>;
};

/**
 How long one key that may change nothing waits for a state line.
 */
const TOLERANT_STEP_MS = 400;

/**
 Largest track list the session walks when reading row titles.
 */
const MAX_LISTED_TRACKS = 64;

/**
 Pause between two reads of the trace or the log while waiting, in milliseconds.
 */
const PROBE_POLL_MS = 100;

/**
 How long a start's measurement sweep may take, in milliseconds.
 */
export const SWEEP_TIMEOUT_MS = 45_000;

/**
 How long a start may take to notice it is showing its folder.
 */
const READY_TIMEOUT_MS = SESSION_READY_MS;

/**
 Builds one device's scratch home and XDG folders, never the real ones.
 
 @param base - scratch directory of this run
 
 @param name - short device name such as `a` or `b`
 
 @returns the two folder paths
 
 @example
 ```ts
 const device = deviceFolders({ base: '/work/run', name: 'a', },);
 ```
 */
export function deviceFolders(
  {
    base,
    name,
  }: {
    readonly base: string;
    readonly name: string;
  },
): DeviceFolders {
  return {
    home: join(
      base,
      `cache-device-${name}-home`,
    ),
    xdg: join(
      base,
      `cache-device-${name}-xdg`,
    ),
  };
}

/**
 Starts one app session with its own device folders and the private notification service the nested compositor
 records on its private bus.
 
 @param context - the run's context
 
 @param library - music folder the app opens
 
 @param label - unique session label, which names its unit and log
 
 @param device - scratch home and XDG folders of the device
 
 @param appPrefix - optional command words before the app binary, such as `strace`
 
 @returns the running session with its app process looked up
 
 @throws CheckFailureError when the session cannot start or never shows its folder
 
 @example
 ```ts
 await using session = await startCacheSession({ context, library, label: 'cache-a-1', device, },);
 ```
 */
export async function startCacheSession(
  {
    context,
    library,
    label,
    device,
    appPrefix,
  }: {
    readonly appPrefix?: readonly string[];
    readonly context: RunContext;
    readonly device: DeviceFolders;
    readonly label: string;
    readonly library: string;
  },
): Promise<Session> {
  /**
   The running session; leaving the caller's scope stops it.
   */
  const session = await startContextSession({
    context,
    options: {
      ...WIDE_WINDOW,
      scheme: 'dark',
      accent: '3B82F6',
      library,
      label,
      xdg: device.xdg,
      home: device.home,
      compositorArgs: [
        '--notifications',
        'freedesktop',
      ],
      ...appPrefix === undefined ? {} : { appPrefix, },
    },
  },);
  await session.waitState({
    predicate: function hasFolder(state,): boolean {
      return state.folder !== '';
    },
    what: `the player page of ${label}`,
    timeoutMs: READY_TIMEOUT_MS,
  },);
  await session.findAppPid();
  return session;
}

/**
 Builds the path of a library's hidden cache folder.
 
 @param library - library folder
 
 @returns the hidden folder inside it
 
 @example
 ```ts
 cacheFolderOf('/work/library'); // '/work/library/.monochromatic-music-player'
 ```
 */
export function cacheFolderOf(library: string,): string {
  return join(
    library,
    CACHE_FOLDER_NAME,
  );
}

/**
 Reads a hidden folder's cache files and groups them by installation.
 
 @param library - library folder holding the hidden folder
 
 @returns every exact-form file and the chosen files of each installation
 
 @example
 ```ts
 const contents = await readCacheFolderContents(library);
 ```
 */
export async function readCacheFolderContents(library: string,): Promise<CacheFolderContents> {
  /**
   Hidden folder of this library.
   */
  const cacheFolder = cacheFolderOf(library,);
  /**
   Exact-form cache files read from it.
   */
  const files = await readCacheFolder(cacheFolder,);
  return {
    cacheFolder,
    files,
    installations: latestFilesByInstallation(files,),
  };
}

/**
 Looks up the one device's chosen facts file, failing when the hidden folder holds a different number.
 
 @param contents - read of the hidden folder
 
 @param expectedInstallation - installation number expected, or undefined when any single one is accepted
 
 @returns the installation number and its live facts
 
 @throws CheckFailureError when the folder holds no file or more than one installation
 
 @example
 ```ts
 const device = deviceFactsOf(contents, undefined);
 ```
 */
export function deviceFactsOf(
  {
    contents,
    expectedInstallation,
  }: {
    readonly contents: CacheFolderContents;
    readonly expectedInstallation?: string;
  },
): {
  readonly facts: ReadonlyMap<string, CachedFact>;
  readonly factsFile?: CachedCacheFile;
  readonly installation: string;
} {
  /**
   Installation numbers that have a facts file.
   */
  const withFacts = [...contents.installations
    .entries(),]
    .filter(function hasFacts([, slot,],): boolean {
      return slot.facts !== undefined;
    },);
  if (expectedInstallation === undefined)
    expect({
      condition: withFacts.length === 1,
      message: `the hidden folder holds ${withFacts.length} devices' facts files, expected one`,
    },);
  /**
   Chosen installation number.
   */
  const installation = expectedInstallation ?? withFacts[0]?.[0]
    ?? '';
  /**
   Facts file of that installation.
   */
  const factsFile = contents.installations
    .get(installation,)
    ?.facts;
  expect({
    condition: factsFile !== undefined,
    message: `the hidden folder has no facts file for installation ${installation || '(none)'}`,
  },);
  return {
    installation,
    facts: liveFactsOf(factsFile,),
    ...factsFile === undefined ? {} : { factsFile, },
  };
}

/**
 Builds the levels map of expected track paths, failing with the clear phrase `levels-not-in-facts-file-yet` when
 the facts file holds no measured level yet.
 
 @param facts - live facts of the device
 
 @param expectedPaths - relative paths every one of which needs a level
 
 @param where - which step and file this read belongs to, for the failure text
 
 @returns each expected path's stored level
 
 @throws CheckFailureError mentioning `levels-not-in-facts-file-yet` when any expected track has no level
 
 @example
 ```ts
 requireLevelsInFacts({ facts, expectedPaths, where: 'step 1 facts file', });
 ```
 */
export function requireLevelsInFacts(
  {
    facts,
    expectedPaths,
    where,
  }: {
    readonly expectedPaths: readonly string[];
    readonly facts: ReadonlyMap<string, CachedFact>;
    readonly where: string;
  },
): ReadonlyMap<string, CachedLevel> {
  /**
   Relative paths that have no measured level in the facts file yet.
   */
  const missing = expectedPaths.filter(function lacksLevel(path,): boolean {
    /**
     Last fact record of this path.
     */
    const fact = facts.get(path,);
    return (fact === undefined) || (levelOfFact(fact,) === undefined);
  },);
  if (missing.length > 0)
    throw new CheckFailureError(
      `levels-not-in-facts-file-yet: ${where} has no measured level for ${String(missing.length,)} of ${
        String(expectedPaths.length,)
      } tracks (${missing.join(', ',)}); measured levels are still to come in the measured-levels task`,
    );
  /**
   Stored level of each expected path.
   */
  const levels = new Map<string, CachedLevel>();
  for (const path of expectedPaths) {
    /**
     Fact and level of this path, both present because the missing check passed.
     */
    const fact = facts.get(path,);
    /**
     Measured level of the fact.
     */
    const level = fact === undefined ? undefined : levelOfFact(fact,);
    if (level !== undefined)
      levels.set(
        path,
        level,
      );
  }
  return levels;
}

/**
 Counts the lines of a session's log that contain a text.
 
 @param session - running session
 
 @param text - text a line must contain
 
 @returns how many lines contain it
 
 @example
 ```ts
 await countLogLines({ session, text: 'measured; upsert queued', });
 ```
 */
export async function countLogLines(
  {
    session,
    text,
  }: {
    readonly session: Session;
    readonly text: string;
  },
): Promise<number> {
  return (await session.lines())
    .filter(function contains(line,): boolean {
      return line.includes(text,);
    },)
    .length;
}

/**
 Waits until the log has gained a number of lines with a text.
 
 @param session - running session
 
 @param text - text a line must contain
 
 @param atLeast - total number of lines with the text wanted
 
 @param timeoutMs - how long to wait, in milliseconds
 
 @returns whether the count was reached in time
 
 @example
 ```ts
 await waitForLogLines({ session, text: 'warming sweep finished', atLeast: 1, timeoutMs: 30_000, });
 ```
 */
export async function waitForLogLines(
  {
    session,
    text,
    atLeast,
    timeoutMs,
  }: {
    readonly atLeast: number;
    readonly session: Session;
    readonly text: string;
    readonly timeoutMs: number;
  },
): Promise<boolean> {
  return await pollUntilDeadline({
    timeoutMs,
    intervalMs: PROBE_POLL_MS,
    check: async function reached(): Promise<boolean> {
      return (await countLogLines({
        session,
        text,
      },)) >= atLeast;
    },
  },);
}

/**
 Kills one session's whole transient unit with SIGKILL, ending the app while it measures.
 
 @param unit - unit name without the `.service` suffix
 
 @param pid - app process id to wait for after the signal
 
 @returns whether the app process was gone within the bound
 
 @throws CheckFailureError when the manager refuses the kill
 
 @example
 ```ts
 await killUnit({ unit: session.unit, pid: session.appPid(), });
 ```
 */
export async function killUnit(
  {
    unit,
    pid,
  }: {
    readonly pid: string;
    readonly unit: string;
  },
): Promise<boolean> {
  /**
   Result of `systemctl --user kill`.
   */
  const killed = await runCommand({
    command: 'systemctl',
    args: [
      '--user',
      'kill',
      '--signal=SIGKILL',
      `${unit}.service`,
    ],
  },);
  expect({
    condition: killed.status === 0,
    message: `systemctl --user kill refused ${unit}.service: ${killed.stderr}`,
  },);
  if (pid === '')
    return true;
  await wait(50,);
  return !(await pathExists(`/proc/${pid}`,));
}

/**
 Waits for the process of a killed unit to leave `/proc`, bounded for a SIGKILL.
 
 @param pid - app process id
 
 @param attempts - how many times to look
 
 @returns whether the process is gone
 
 @example
 ```ts
 await waitForPidGone({ pid, attempts: 40, });
 ```
 */
export async function waitForPidGone(
  {
    pid,
    attempts,
  }: {
    readonly attempts: number;
    readonly pid: string;
  },
): Promise<boolean> {
  if (pid === '')
    return true;
  return await pollUntil({
    attempts,
    intervalMs: 100,
    order: 'wait-then-check',
    check: async function gone(): Promise<boolean> {
      return !(await pathExists(`/proc/${pid}`,));
    },
  },);
}

/**
 The pause used by checks between two looks at a file or log.
 */
export const PROBE_SETTLE_MS: number = STATE_TIMEOUT_MS;

export {
  measuredTrackCount,
  visibleTrackTitles,
  openedMusicFiles,
  waitForMusicOpen,
  folderWriteReport,
} from './music-folder-cache-probes-log.ts';
