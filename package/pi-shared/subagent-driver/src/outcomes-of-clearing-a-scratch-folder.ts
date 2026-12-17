/**
 What became of one run's scratch folder, as the line the launcher prints about it: each answer the launcher acts on, and
 the line that says why a folder stays as it is.

 @module
 */

import type { AnEntryThatStayed, } from './an-entry-the-operating-system-refused-to-remove.ts';

/**
 What became of one run's scratch folder, as the line the launcher prints about it.

 Every answer the launcher acts on is one of these rather than an error: a run whose folder cannot be cleared still ended the way
 its unit ended, and a coordinator reading the launcher's output is told what happened and why.
 */
export type ScratchFolderOutcome =
  | {
    /**
     Everything beside `keep/` was removed.
     */
    readonly action: 'cleared';

    /**
     How many entries beside the folder's own name went.
     */
    readonly removed: number;

    /**
     The line that says what was removed.
     */
    readonly line: string;
  }
    | {
    /**
     Some entries went and the operating system refused the rest, so the folder holds what could not be removed.
     */
      readonly action: 'partly-cleared';

    /**
     How many entries beside the folder's own name went.
     */
      readonly removed: number;

    /**
     Every entry that stayed, with what was tried of it and the operating system's own answers.
     */
      readonly stayed: readonly AnEntryThatStayed[];

    /**
     Which entries stayed, in words a coordinator acts on.
     */
      readonly reason: string;

    /**
     The line that says what went and what stayed.
     */
      readonly line: string;
    }
    | {
    /**
     Nothing was removed, and the folder stays as it is.
     */
      readonly action: 'kept';

    /**
     Why the folder stays, in words a coordinator acts on.
     */
      readonly reason: string;

    /**
     The line that says why, naming the folder.
     */
      readonly line: string;
    }
    | {
    /**
     The run left no scratch folder, which is no failure: a run whose brief names one that it never wrote in leaves nothing.
     */
      readonly action: 'nothing-there';

    /**
     The line that says so, naming the folder that was looked for.
     */
      readonly line: string;
    }
    | {
    /**
     Nothing was read and nothing was deleted, because no folder could be named from what the caller gave.
     */
      readonly action: 'refused';

    /**
     The line that says why, and that nothing was deleted.
     */
      readonly line: string;
    };

/**
 The line and reason of a folder that stays as it is.

 @param folder - the run's scratch folder

 @param reason - why it stays

 @returns the answer the caller prints

 @example
 ```ts
 const answer = keptScratchFolderOf({ folder: '/home/a/temp/agent/copy-route-scratch', reason: 'a process still works in it', },);
 ```
 */
export function keptScratchFolderOf({
  folder,
  reason,
}: {
  readonly folder: string;
  readonly reason: string;
},): ScratchFolderOutcome {
  return {
    action: 'kept',
    reason,
    line: `the scratch folder ${folder} is kept: ${reason}`,
  };
}
