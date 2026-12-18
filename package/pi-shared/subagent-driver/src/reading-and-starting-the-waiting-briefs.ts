/**
 Starts a waiting brief's launcher without waiting for it, and reads the machine's agents, file cache target and queue, for the
 command that fills places under a level.

 @module
 */

import {
  readFile,
} from 'node:fs/promises';
import { join, } from 'node:path';
import { roundsNamedInUnitListingOf, } from './a-batch-started-in-turn.ts';
import {
  LAUNCHER_SECONDS,
  startOneHeldBatch,
} from './a-pass-of-held-batches.ts';
import { MILLISECONDS_PER_SECOND, } from './driver-constants.ts';
import {
  START_SECONDS,
  cacheTargetGibOf,
  queueLinesOf,
} from './filling-each-place-of-a-waiting-queue.ts';
import {
  type CommandOutput,
  runCommandWithChildProcess,
} from './run-command.ts';

/**
 The words `systemctl` is given for the agents running now.
 */
const AGENT_UNITS_WORDS: readonly string[] = [
  '--user',
  '--no-ask-password',
  'list-units',
  '--no-legend',
  '--plain',
  '--state=active,activating',
  'pi-*.service',
];

/**
 One start going now, and how the loop learns that it has ended.
 */
export type GoingStart = {
  /**
   The queued folder line the start is for.
   */
  readonly folder: string;

  /**
   The brief's name, which the printed line and the log file use.
   */
  readonly name: string;

  /**
   When the start began, on the wall clock.
   */
  readonly startedAt: number;

  /**
   Whether the launcher has ended, read without waiting.
   */
  readonly done: { value: boolean };

  /**
   What the launcher ended with.
   */
  readonly promise: Promise<CommandOutput>;
};

/**
 Reads the log file's path for one brief.

 @param folder - the state folder

 @param name - the brief's name

 @returns the path the launcher's output is kept at

 @example
 ```ts
 const file = logFileOf({ folder: '/state', name: 'a' },);
 ```
 */
export function logFileOf({
  folder,
  name,
}: {
  readonly folder: string;
  readonly name: string;
},): string {
  return join(
    folder,
    `start-of-${name}.log`,
  );
}

/**
 Reads the agents running now from systemd's unit listing.

 @returns the names of the `pi-*` units that are active or activating

 @example
 ```ts
 const agents = await agentsNow();
 ```
 */
export async function agentsNow(): Promise<ReadonlySet<string>> {
  /**
   What `systemctl` printed.
   */
  const listed = await runCommandWithChildProcess({
    command: 'systemctl',
    words: AGENT_UNITS_WORDS,
  },);
  return new Set(roundsNamedInUnitListingOf({ listing: listed.stdout, },),);
}

/**
 Reads how large ZFS wants its file cache to be now, in GiB.

 @param arcstatsFile - the file cache file

 @returns the cache target in GiB

 @example
 ```ts
 const room = await cacheTargetNow({ arcstatsFile: '/proc/spl/kstat/zfs/arcstats' },);
 ```
 */
export async function cacheTargetNow({ arcstatsFile, }: { readonly arcstatsFile: string },): Promise<number> {
  return cacheTargetGibOf({
    text: await readFile(
      arcstatsFile,
      'utf8',
    ),
  },);
}

/**
 Reads the queue's lines now.

 @param queueFile - the queue file

 @returns the waiting briefs' folders, in order

 @example
 ```ts
 const lines = await queueLines({ queueFile: '/state/queue.txt' },);
 ```
 */
export async function queueLines({ queueFile, }: { readonly queueFile: string },): Promise<readonly string[]> {
  return queueLinesOf({
    text: await readFile(
      queueFile,
      'utf8',
    ),
  },);
}

/**
 Starts one waiting brief's launcher without waiting for it, so the loop can start another brief while it runs.

 @param folderLine - the queued folder line

 @param name - the brief's name

 @param launcher - the launcher file

 @param launcherCommand - the program that runs the launcher

 @param wordsBeforeLauncher - words the program takes before the launcher's path

 @param childEnvironment - the environment the launcher gets

 @returns the start, with the promise of what its launcher ended with

 @example
 ```ts
 const started = startWaitingBrief({ folderLine: '/w/a', name: 'a', launcher: '/l.ts', launcherCommand: process.execPath, wordsBeforeLauncher: [], childEnvironment: {}, },);
 ```
 */
export function startWaitingBrief({
  folderLine,
  name,
  launcher,
  launcherCommand,
  wordsBeforeLauncher,
  childEnvironment,
}: {
  readonly folderLine: string;
  readonly name: string;
  readonly launcher: string;
  readonly launcherCommand: string;
  readonly wordsBeforeLauncher: readonly string[];
  readonly childEnvironment: Readonly<Record<string, string>>;
},): GoingStart {
  /**
   When the start began.
   */
  const startedAt = Date.now();
  /**
   Whether the launcher has ended.
   */
  const done = { value: false, };
  /**
   Runs the launcher and marks it ended.

   @returns what the launcher ended with

   @example
   ```ts
   const output = await startAndMark();
   ```
   */
  async function startAndMark(): Promise<CommandOutput> {
    /**
     What the launcher ended with.
     */
    const output = await startOneHeldBatch({
      command: launcherCommand,
      launcher,
      wordsBeforeLauncher,
      words: [
        folderLine,
        String(START_SECONDS,),
      ],
      folder: process.cwd(),
      environment: childEnvironment,
      timeoutMilliseconds: LAUNCHER_SECONDS * MILLISECONDS_PER_SECOND,
      run: runCommandWithChildProcess,
    },);
    done.value = true;
    return output;
  }
  /**
   The promise of the launcher's ending.
   */
  const promise = startAndMark();
  return {
    folder: folderLine,
    name,
    startedAt,
    done,
    promise,
  };
}
