/**
 One detached guest script whose answer the host reads from the guest's shared folder: start it, wait for its own
 `DONE=` line, pull its log into the run's folder, and refuse a status that is not zero.

 A guest build and a guest arm run for minutes, and the guest agent has lost the status of a long `exec`, so the work
 runs detached and says how it ended in its own log. The answer is read the way the run's backend allows: from the host
 side of the shared folder, which is a folder `mvm` mounts in the guest, so a busy agent does not hide a finished script,
 or by asking the guest for the log inside the folder the backend made there.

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
  type Discard,
  discardGuestLog,
  type LastLine,
  type Pull,
  lastLineFromTheGuest,
  pullGuestLog,
  startDetachedGuestScript,
} from '../../bin/mvm-guest-detached-script.ts';
import {
  type GuestBackend,
  guestBackend,
} from '../../bin/mvm-guest-backend.ts';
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
 The three readers of one run's log, chosen by the backend that run drives and each carrying the home a mounted share
 is read under.

 A backend that mounts the shared folder in the guest keeps it on this host's own file system, so a finished script's log
 is read here without an agent answer and a guest whose agent is busy still hands its log over
 (`doc/troubleshooting/mvm-push-writes-the-shared-folder-not-the-guest-path.md`). A backend that makes that folder inside
 the guest keeps it there, so its log's last line is asked of the guest, its log is copied out with `mvm`'s own copy, and
 a previous attempt's log is taken away inside the guest, which is what the three readers of
 `bin/mvm-guest-detached-script.ts` do.

 @param home - the home the guest's machine store stands under, which only a mounted share is read under

 @param backend - the backend this run drives, whose `makesTheSharedFolder` is the one fact that decides

 @returns the reader of a log's last line, the reader that brings a log onto this host, and the reader that takes a
   previous attempt's log away

 @example
 ```ts
 const readers = readersOfOneRun({ home: '/home/somebody', backend: guestBackend() });
 ```
 */
export function readersOfOneRun({
  home,
  backend,
}: {
  readonly home: string;
  readonly backend: GuestBackend;
},): {
  readonly lastLine: LastLine;
  readonly pull: Pull;
  readonly discard: Discard;
} {
  // A backend that makes the folder keeps it inside the guest, so there is nothing on this host to read: the three
  // readers that ask the guest are the waiter's own defaults, handed this run's backend so they ask the one this run
  // drives.
  if (backend.makesTheSharedFolder !== undefined) {
    return {
      lastLine: async function lastLineByAskingTheGuest(asked,): Promise<string> {
        return await lastLineFromTheGuest({
          ...asked,
          backend,
        },);
      },
      pull: async function pullByAskingTheGuest(asked,): Promise<string> {
        return await pullGuestLog({
          ...asked,
          backend,
        },);
      },
      discard: async function discardByAskingTheGuest(asked,): Promise<void> {
        await discardGuestLog({
          ...asked,
          backend,
        },);
      },
    };
  }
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
    discard: async function discardFromTheShare(asked,): Promise<void> {
      /**
       The guest whose share the log was written in.
       */
      const { name } = asked.chosen;
      await discardSharedLog({
        home,
        name,
        file: asked.file,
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
  /**
   The three readers of this run: the guest's own for a backend that keeps the shared folder inside it, and the share's
   for a backend that mounts it, both carrying the home of this run's own rather than an environment of this process's.
   */
  const readers = readersOfOneRun({
    home,
    backend: guestBackend(),
  },);
  // The log a previous attempt left still ends with its own status line, and the wait for a script reads a status line as
  // the end of the script it is waiting for, so the file goes where this backend keeps it before the script is started.
  await readers.discard({
    chosen,
    file: log,
  },);
  await startDetachedGuestScript({
    chosen,
    script,
    log,
    timeoutMilliseconds,
    nameCheck: 'step',
  },);
  return await awaitDetachedGuestScript({
    chosen,
    log,
    finishTimeoutMilliseconds,
    lastLine: readers.lastLine,
    pull: readers.pull,
    discard: readers.discard,
  },);
}
