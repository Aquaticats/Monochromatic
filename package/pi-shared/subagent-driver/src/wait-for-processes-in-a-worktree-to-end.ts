/**
 Waits, bounded, until no process still works inside one checks worktree, so a landing removes the worktree after its own checks and
 the wrapper's queued Cargo repair have left it.

 A landing of 2026-12-20 removed its checks worktree while a cargo process from the wrapper's queued repair still worked in it, and
 the wrapper's removal refused and named that process as the holder; the process was gone a few minutes later.

 @module
 */

import {
  pid,
} from 'node:process';
import { setTimeout as wait, } from 'node:timers/promises';
import { POLL_MILLISECONDS, } from './driver-constants.ts';
import {
  type ProcessAtAFolder,
  processesAtTheirFolders,
} from './processes-in-a-runs-folders.ts';

/**
 The process folder this machine keeps its process records in.
 */
const PROCESS_FOLDER = '/proc';

/**
 How long a process that still works in the checks worktree is waited for, in milliseconds.

 The landing that left its checks worktree behind on 2026-12-20 named a cargo process of the wrapper's queued Cargo repair as its
 holder, and that process was gone a few minutes later; five minutes lets such a job finish rather than turning the landing red
 while it is still cleaning.
 */
export const WORKTREE_PROCESS_EXIT_WAIT_MILLISECONDS = 300_000;

/**
 A process was still working in the checks worktree when this wait gave up.
 */
export class ProcessesStillWorkingInWorktreeError extends Error {
  /**
   The name printed with the message.
   */
  override readonly name = 'ProcessesStillWorkingInWorktreeError';
}

/**
 Waits, bounded, until no process has its working folder inside one worktree.

 @param worktree - the worktree root

 @param processFolder - the process folder, `/proc` by default

 @param timeoutMilliseconds - the bound on waiting

 @throws ProcessesStillWorkingInWorktreeError when a process still works there at the bound

 @example
 ```ts
 await waitForProcessesInWorktreeToEnd({ worktree: '/repo/.claude/worktrees/landing-checks-a', });
 ```
 */
export async function waitForProcessesInWorktreeToEnd({
  worktree,
  processFolder = PROCESS_FOLDER,
  timeoutMilliseconds = WORKTREE_PROCESS_EXIT_WAIT_MILLISECONDS,
}: {
  readonly worktree: string;
  readonly processFolder?: string;
  readonly timeoutMilliseconds?: number;
},): Promise<void> {
  /**
   When the wait gives up.
   */
  const deadline = Date.now() + timeoutMilliseconds;
  /* oxlint-disable eslint/no-await-in-loop -- the process folder is read again after a short pause until no process works in
     the worktree or the bound passes. See doc/lint/sequential-awaits.md. */
  for (;;) {
    /**
     The processes whose working folder lies in the worktree.
     */
    const holders = (await processesAtTheirFolders({
      processFolder,
    },)).filter(function worksInTheWorktree(entry: ProcessAtAFolder,): boolean {
      /**
       The folder the process works in.
       */
      const { folder, } = entry;
      return (entry.pid !== pid)
        && ((folder === worktree) || folder.startsWith(`${worktree}/`,));
    },);
    if (holders.length === 0) {
      return;
    }
    if (Date.now() >= deadline) {
      throw new ProcessesStillWorkingInWorktreeError(
        `processes still work in the checks worktree ${worktree} after ${String(timeoutMilliseconds,)} ms: ${holders.map(function shown(entry: ProcessAtAFolder,): string {
          return `${String(entry.pid,)} ${entry.command}`;
        },)
          .join(', ',)}`,
      );
    }
    await wait(POLL_MILLISECONDS,);
  }
  /* oxlint-enable eslint/no-await-in-loop */
}
