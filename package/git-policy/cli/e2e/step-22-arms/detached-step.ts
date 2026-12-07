/**
 One detached guest script whose answer the host reads from the guest's shared folder: start it, wait for its own
 `DONE=` line, pull its log into the run's folder, and refuse a status that is not zero.

 A guest build and a guest arm run for minutes, and the guest agent has lost the status of a long `exec`, so the work
 runs detached and says how it ended in its own log. The answer is read from the host side of the shared folder, which
 is a folder `mvm` mounts in the guest, so a busy agent does not hide a finished script.

 This driver's step file carries the guest-name check rather than the launcher, which is the shape it has always sent
 and why `nameCheck` is `step` here and `launcher` in the adoption driver: the check refuses, and writes the status line
 the host waits for before it exits, so a command that reached another machine's guest is reported at the host's next
 look rather than at the end of the script's bound.

 @example
 ```ts
 const pulled = await detachedStep({ chosen, script: 'id', log: 'guest-id.log', timeoutMilliseconds: 900_000, finishTimeoutMilliseconds: 1_020_000 });
 ```
 */

import {
  awaitDetachedGuestScript,
  type LastLine,
  type Pull,
  startDetachedGuestScript,
} from '../../bin/mvm-guest-detached-script.ts';
import type { GuestFacts, } from '../../bin/mvm-guest-guest-facts.ts';
import {
  discardSharedLog,
  lastLineWithText,
  pullSharedLog,
  sharedFile,
} from './host-shared-log.ts';

/**
 The last line of a detached script's log, read from the host's own side of the guest's shared folder.

 @param chosen - the run's guest and log folder

 @param home - the home the guest's machine store stands under

 @param file - the log's name inside the guest's shared folder

 @returns the log's last line with text in it, or empty text while the script still works

 @example
 ```ts
 await lastLineOfTheSharedFolder({ chosen, home: '/home/somebody', file: 'guest-crate-build.log' });
 ```
 */
async function lastLineOfTheSharedFolder({
  chosen,
  home,
  file,
}: {
  readonly chosen: GuestFacts;
  readonly home: string;
  readonly file: string;
},): Promise<string> {
  return await lastLineWithText({
    path: sharedFile({
      home,
      name: chosen.name,
      file,
    },),
  },);
}

/**
 The log as the guest left it, copied out of the host's own side of its shared folder into the run's folder.

 @param chosen - the run's guest and log folder

 @param home - the home the guest's machine store stands under

 @param file - the log's name inside the guest's shared folder

 @returns the log's whole text, as the guest left it

 @throws Error when the shared folder does not hold the file

 @example
 ```ts
 await pullFromTheSharedFolder({ chosen, home: '/home/somebody', file: 'adoption-arm.log', log: 'host-pull-arm.log' });
 ```
 */
async function pullFromTheSharedFolder({
  chosen,
  home,
  file,
}: {
  readonly chosen: GuestFacts;
  readonly home: string;
  readonly file: string;
  readonly log: string;
},): Promise<string> {
  return await pullSharedLog({
    home,
    name: chosen.name,
    file,
    logDir: chosen.logDir,
  },);
}

/**
 The two readers of one run's host side of the share, each carrying the home that run reads it under.

 @param home - the home the guest's machine store stands under

 @returns the reader of a log's last line, and the reader that brings a log onto this host

 @example
 ```ts
 const readers = readersOfOneRun({ home: '/home/somebody' });
 ```
 */
export function readersOfOneRun({ home, }: { readonly home: string },): {
  readonly lastLine: LastLine;
  readonly pull: Pull;
} {
  return {
    lastLine: async function lastLineFromTheShare(asked,): Promise<string> {
      return await lastLineOfTheSharedFolder({
        ...asked,
        home,
      },);
    },
    pull: async function pullFromTheShare(asked,): Promise<string> {
      return await pullFromTheSharedFolder({
        ...asked,
        home,
      },);
    },
  };
}

/**
 Start one detached guest script, wait for its own end, and pull its log.

 @param chosen - the run's guest and log folder

 @param home - the home the guest's machine store stands under, which the driver's own entry reads

 @param script - the shell script to run inside the guest

 @param log - the log's name inside the guest's shared folder

 @param timeoutMilliseconds - milliseconds the script may take inside the guest

 @param finishTimeoutMilliseconds - milliseconds the host waits for the script to end

 @returns the pulled log, written into the run's log folder

 @throws Error naming the status the script ended with, or the wait that ended

 @example
 ```ts
 const pulled = await detachedStep({ chosen, home: '/home/somebody', script: 'id', log: 'guest-id.log', timeoutMilliseconds: 900_000, finishTimeoutMilliseconds: 1_020_000 });
 ```
 */
export async function detachedStep({
  chosen,
  home,
  script,
  log,
  timeoutMilliseconds,
  finishTimeoutMilliseconds,
}: {
  readonly chosen: GuestFacts;
  readonly home: string;
  readonly script: string;
  readonly log: string;
  readonly timeoutMilliseconds: number;
  readonly finishTimeoutMilliseconds: number;
},): Promise<string> {
  // The log a previous attempt left still ends with its own status line, and the wait below reads a status line as the
  // end of the script it is waiting for, so the file goes before the new script is started.
  await discardSharedLog({
    home,
    name: chosen.name,
    file: log,
  },);
  await startDetachedGuestScript({
    chosen,
    script,
    log,
    timeoutMilliseconds,
    nameCheck: 'step',
  },);
  /**
   The two readers of this run, which carry the home of this run's own rather than an environment of this process's.
   */
  const readers = readersOfOneRun({ home, },);
  return await awaitDetachedGuestScript({
    chosen,
    log,
    finishTimeoutMilliseconds,
    lastLine: readers.lastLine,
    pull: readers.pull,
  },);
}
