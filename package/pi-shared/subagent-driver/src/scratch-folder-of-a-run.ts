/**
 One run's scratch folder under `${HOME}/temp/agent`: the launcher makes it, names it to the run in the run's first prompt, and
 clears it once its run has ended, everything beside a `keep/` subfolder going while `keep/` stays whole.

 The owner on 2026-11-13: "So the launcher gives each run one scratch folder and deletes it when the run ends, except a `keep/`
 subfolder for its report, logs and measurements; a subagent's brief names one folder the same way and its starter deletes it on
 return;" (`doc/decision/owner-instructions-of-2026-11-13-after-the-restart-the-cap-of-four-and-the-scratch-rules.md`). `AGENTS.md`
 carries it as rule `1SF`. Until issue 6618 nothing removed one: 346 folders named `*-scratch` stood under `~/temp/agent` on
 2026-11-27, the oldest holding the build folders and checkouts of runs that ended days before, and the daily expiry of `~/temp` took
 `keep/` with the rest a day after a run's last write. Issue 6618 built the clearing half, and the making half followed: a folder
 that only a brief named was a folder the launcher cleared without ever having made it, so a brief that named it wrongly, or named
 none, left the run writing where the clearing never looked.

 The launcher clears it, not the command that removes finished worktrees: the launcher is the thing that started the run and it is
 still there when the unit ends, so the folder goes at the run's end rather than at the next sweep a coordinator runs by hand. The
 checks that command already makes are made here from the same evidence: a run whose unit still runs, whose own work still runs,
 or whose folder a process still works in keeps its folder whole.

 @module
 */

import {
  lstat,
  mkdir,
  readdir,
  rm,
  rmdir,
} from 'node:fs/promises';
import {
  basename,
  isAbsolute,
  join,
} from 'node:path';
import { caughtValueText, } from '@monochromatic-dev/caught-value-core/ts';
import type { ForeignBorrowed, } from '@monochromatic-dev/ownership-marker-foreign-borrowed/ts';
import { errorCodeOf, } from './error-code-of.ts';
import { folderSomeProcessWorksIn, } from './finished-worktrees.ts';
import { attemptsOfARun, } from './newest-finished-run-of-a-name.ts';
import { processesAtTheirFolders, } from './wake-a-run-whose-work-outlives-its-turn.ts';

//region The folder

/**
 The end of the name a run's scratch folder carries under the folder every run's scratch lives in: the brief of a run named `copy-route` names `${HOME}/temp/agent/copy-route-scratch`.
 */
export const SCRATCH_FOLDER_NAME_END = '-scratch';

/**
 The subfolder that stays when the run ends: its report, the logs and the measurements a reader of the report needs.
 */
export const KEPT_FOLDER_NAME = 'keep';

/**
 The parts of the folder every run's scratch lives in below the home directory, which rule `ATH` names as `${HOME}/temp/agent`.

 The caller joins them to the home directory it gives its run, so no path here is a username's: a test hands over a home of its own
 and no run reads the home of the account it runs under.
 */
export const AGENT_SCRATCH_FOLDER_PARTS: readonly string[] = [
  'temp',
  'agent',
];

/**
 The code the operating system gives a path that is not there.
 */
const MISSING_PATH_CODE = 'ENOENT';

/**
 Names the scratch folder one run's agent writes in, or says why no folder may be named.

 A name holding a path separator would put the folder outside the folder every run's scratch lives in, and a root that is not
 absolute names no place at all, so both are refused before any folder is read or deleted: an empty variable widens what gets
 deleted (`AGENTS.md` rule `RLW`).

 @param agentScratchFolder - the folder every run's scratch lives in, which is absolute

 @param runName - the run's name, which the folder's name starts with

 @returns the folder, or the refusal in words for a reader

 @example
 ```ts
 const named = scratchFolderOfARun({ agentScratchFolder: '/home/a/temp/agent', runName: 'copy-route', },);
 ```
 */
export function scratchFolderOfARun({
  agentScratchFolder,
  runName,
}: {
  readonly agentScratchFolder: string;
  readonly runName: string;
},): { readonly folder: string } | { readonly refusal: string } {
  if (!isAbsolute(agentScratchFolder,)) {
    return {
      refusal: `the folder every run's scratch lives in is not an absolute path, so no folder of a run may be named from it (${(agentScratchFolder === '') ? 'it is empty' : agentScratchFolder})`,
    };
  }
  if (runName === '') {
    return { refusal: 'the run has no name, so no scratch folder of its own may be named', };
  }
  if (runName.includes('/',) || runName.includes('\\',)) {
    return { refusal: `the run's name ${runName} holds a path separator, so it would name a folder outside ${agentScratchFolder}`, };
  }
  return { folder: join(
    agentScratchFolder,
    `${runName}${SCRATCH_FOLDER_NAME_END}`,
  ), };
}

/**
 A start that may not name a scratch folder for its run, which is a start that makes nothing.
 */
export class ScratchFolderNotNamedError extends Error {
  /**
   The name printed with the message.
   */
  override readonly name = 'ScratchFolderNotNamedError';

  /**
   What stopped the folder from being named, in the words a coordinator acts on.
   */
  readonly refusal: string;

  /**
   Builds the failure.

   @param refusal - what `scratchFolderOfARun` answered instead of a folder

   @example
   ```ts
   throw new ScratchFolderNotNamedError({ refusal: 'the run has no name, so no scratch folder of its own may be named', },);
   ```
   */
  constructor({ refusal, }: { readonly refusal: string },) {
    super(refusal,);
    this.refusal = refusal;
  }
}

/**
 Names the scratch folder one run's agent writes in, for a caller that cannot go on without it.

 The refusals are `scratchFolderOfARun`'s own, so a start that asks this after its checks passed answers the same sentence it would
 have refused the start with.

 @param agentScratchFolder - the folder every run's scratch lives in, which is absolute

 @param runName - the run's name, which the folder's name starts with

 @returns the folder

 @throws ScratchFolderNotNamedError when no folder may be named: a home that is not absolute, an empty name, or a name holding a
 path separator

 @example
 ```ts
 const folder = namedScratchFolderOfARun({ agentScratchFolder: '/home/a/temp/agent', runName: 'copy-route', },);
 ```
 */
export function namedScratchFolderOfARun({
  agentScratchFolder,
  runName,
}: {
  readonly agentScratchFolder: string;
  readonly runName: string;
},): string {
  /**
   The folder this run's agent writes in, or why none may be named.
   */
  const named = scratchFolderOfARun({
    agentScratchFolder,
    runName,
  },);
  if (!('folder' in named)) {
    throw new ScratchFolderNotNamedError({ refusal: named.refusal, },);
  }
  return named.folder;
}

/**
 What became of one run's scratch folder as its start made it, and the line the launcher prints about it.

 A folder that was already there is the run's own folder and is left as it is, which is what a resumed run and a run of a name whose
 earlier attempt left a `keep/` meet.
 */
export type ScratchFolderMade = {
  /**
   The folder the run writes in.
   */
  readonly folder: string;

  /**
   Whether this start made the folder or found it there.
   */
  readonly action: 'made' | 'already-there';

  /**
   The line that says what this start did with the folder.
   */
  readonly line: string;
};

/**
 A start whose run was given no folder it could write in.

 The launcher starts no unit when this is thrown, and it makes nothing else either: a run told a folder it cannot write in would write
 its build folders and checkouts where its launcher's clearing never looks.
 */
export class ScratchFolderNotMadeError extends Error {
  /**
   The name printed with the message.
   */
  override readonly name = 'ScratchFolderNotMadeError';

  /**
   The folder the run was to write in, named for a reader.
   */
  readonly folder: string;

  /**
   Builds the failure.

   @param folder - the folder the run was to write in

   @param reason - what is in the way, or what the operating system answered

   @param cause - the caught value, so a caller can read its `code` rather than parse the message

   @example
   ```ts
   throw new ScratchFolderNotMadeError({ folder: '/home/a/temp/agent/a-scratch', reason: 'it is a symbolic link, and a run writes through no link', },);
   ```
   */
  constructor({
    folder,
    reason,
    cause,
  }: {
    readonly folder: string;
    readonly reason: string;
    readonly cause?: unknown
  },) {
    super(
      `the scratch folder ${folder} for this run could not be made, so no run was started: ${reason}`,
      (cause === undefined) ? undefined : { cause, },
    );
    this.folder = folder;
  }
}

/**
 Makes the folder one run's scratch lives in, the way the launcher makes the run's own folder in the runs folder.

 The folder is made before the unit starts and named to the run in the run's first prompt, so the folder a run writes in is the folder
 its launcher clears. An entry already under the folder's name is left exactly as it is: a resumed run, and a run of a name whose
 earlier attempt left a `keep/`, each find the folder of that name there, and making it would replace nothing worth replacing.

 That entry is read without following anything first: a link under the folder's name is refused rather than written through, because
 the clearing never follows a link either, so a run writing through one writes where its folder is never cleared.

 The mode is whatever the umask gives, as the run folder's is: nothing private is written here by the launcher, and a run that wants
 a folder of its own mode makes it.

 @param agentScratchFolder - the folder every run's scratch lives in, which is absolute

 @param runName - the run's name, which names its scratch folder

 @returns the folder, whether this start made it, and the line that says so

 @throws ScratchFolderNotNamedError when no folder may be named: a home that is not absolute, an empty name, or a name holding a
 path separator

 @throws ScratchFolderNotMadeError when the folder cannot be made, or when what stands under its name is a link or is not a folder

 @example
 ```ts
 const made = await makeScratchFolderOfARun({ agentScratchFolder: '/home/a/temp/agent', runName: 'copy-route', },);
 ```
 */
export async function makeScratchFolderOfARun({
  agentScratchFolder,
  runName,
}: {
  readonly agentScratchFolder: string;
  readonly runName: string;
},): Promise<ScratchFolderMade> {
  /**
   The folder this run's agent writes in.
   */
  const folder = namedScratchFolderOfARun({
    agentScratchFolder,
    runName,
  },);
  try {
    // Read without following anything first, so a folder that is there is reported as one rather than made again: `mkdir` with
    // `recursive` answers nothing about whether it made the folder, and a run reading a line about a folder this start did not make
    // would be told the wrong thing.
    /**
     What stands under the folder's name, read without following it, when anything does.
     */
    const there = await lstat(folder,);
    if (there.isSymbolicLink()) {
      throw new ScratchFolderNotMadeError({
        folder,
        reason: 'it is a symbolic link, and this run writes through no link: the clearing that follows this run never follows one either',
      },);
    }
    if (!there.isDirectory()) {
      throw new ScratchFolderNotMadeError({
        folder,
        reason: 'the path is not a folder, so the run has nowhere of its own to write: what is there belongs to somebody else',
      },);
    }
    return {
      folder,
      action: 'already-there',
      line: `scratch folder: ${folder} was already there, and is left as it is`,
    };
  }
  catch (error) {
    if (error instanceof ScratchFolderNotMadeError) {
      throw error;
    }
    if (errorCodeOf(error,) !== MISSING_PATH_CODE) {
      throw new ScratchFolderNotMadeError({
        folder,
        // The caught value's own text, which for a failure of the operating system names the call and the path it was about.
        reason: caughtValueText(error,),
        cause: error,
      },);
    }
  }
  try {
    await mkdir(
      folder,
      { recursive: true, },
    );
  }
  catch (error) {
    throw new ScratchFolderNotMadeError({
      folder,
      reason: caughtValueText(error,),
      cause: error,
    },);
  }
  return {
    folder,
    action: 'made',
    line: `scratch folder: ${folder} was made, and the run reads its path in its first prompt`,
  };
}

//endregion The folder

//region Clearing it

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
     What the operating system answered for the entries it refused, in words a coordinator acts on.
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
function keptScratchFolderOf({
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

/**
 Words a count of removed entries with its noun, so a line never reads `1 entries`.

 @param count - how many entries were removed

 @returns the count and its noun

 @example
 ```ts
 const text = entriesTextOf({ count: 1 });
 ```
 */
function entriesTextOf({ count, }: { readonly count: number },): string {
  return (count === 1) ? '1 entry' : `${String(count,)} entries`;
}

/**
 Reads what was removed beside `keep/`, in words for a reader.

 @param count - how many entries were removed

 @returns the clause the line carries

 @example
 ```ts
 const clause = removedClauseOf({ count: 0 });
 ```
 */
function removedClauseOf({ count, }: { readonly count: number },): string {
  return (count === 0) ? 'nothing was removed' : `${entriesTextOf({ count, })} removed`;
}

/**
 Removes one run's scratch folder, all but its `keep/` subfolder.

 The folder is read without following anything: a link under its name is kept and never followed, and a path that is not a folder
 is kept too, so nothing outside the folder is ever removed. A symbolic link inside the folder is removed as the link it is, which
 `rm` does by reading the entry itself rather than what it names. That holds while nothing swaps the entry in the moment between the
 reading and the removal: Node has no call that removes an entry relative to an open folder (`unlinkat`), so an entry traded for a
 link in that window is followed, which is the same limit the folder a run's Pi writes into states.

 The folder itself goes when it holds no `keep/`: a run that left nothing worth keeping leaves no folder either, so the next run of
 that name makes one that holds only its own work.

 @param agentScratchFolder - the folder every run's scratch lives in, which is absolute

 @param runsFolder - folder the driver writes one run folder per run into

 @param runFolder - this run's own folder inside `runsFolder`, which is what says no newer attempt of the name took the folder over

 @param runName - the run's name, which names its scratch folder

 @param unitEnded - whether the manager answered that the run's unit is not running, so the run has ended

 @param ownWorkStillRuns - whether any of the run's own work still runs, which may write in the folder

 @param processFolder - the folder holding one entry per process, `/proc` on a Linux machine

 @returns what became of the folder, and the line that says so

 @example
 ```ts
 const outcome = await clearScratchFolderOfARun({ agentScratchFolder: '/home/a/temp/agent', runsFolder: '/runs', runFolder: '/runs/copy-route-1', runName: 'copy-route', unitEnded: true, ownWorkStillRuns: false, processFolder: '/proc', },);
 ```
 */
export async function clearScratchFolderOfARun({
  agentScratchFolder,
  runsFolder,
  runFolder,
  runName,
  unitEnded,
  ownWorkStillRuns,
  processFolder,
}: {
  readonly agentScratchFolder: string;
  readonly runsFolder: string;
  readonly runFolder: string;
  readonly runName: string;
  readonly unitEnded: boolean;
  readonly ownWorkStillRuns: boolean;
  readonly processFolder: string;
},): Promise<ScratchFolderOutcome> {
  /**
   The folder this run's agent wrote in, or why none may be named.
   */
  const named = scratchFolderOfARun({
    agentScratchFolder,
    runName,
  },);
  if (!('folder' in named)) {
    return {
      action: 'refused',
      line: `no scratch folder was looked for and nothing was deleted: ${named.refusal}`,
    };
  }
  /**
   The run's scratch folder.
   */
  const { folder, } = named;
  if (!unitEnded) {
    return keptScratchFolderOf({
      folder,
      reason: 'the launcher\'s wait for the run\'s unit gave up while the unit may still run',
    },);
  }
  if (ownWorkStillRuns) {
    return keptScratchFolderOf({
      folder,
      reason: 'the run\'s own work still runs, and it may write in there',
    },);
  }
  // One scratch folder serves every attempt of a name, so a newer attempt of this name is working in this one now: the folder of a
  // run that has ended is the newer run's, and clearing it would take a build folder from under the run that started after this
  // one. The runs folder answers which attempt is newest, because a resumed run and a fix run each take a folder number of their own.
  if (await newerAttemptOfTheNameIsThere({
    runsFolder,
    runFolder,
    runName,
  },)) {
    return keptScratchFolderOf({
      folder,
      reason: 'a newer run of the same name has started since this one ended, so the folder is that run\'s now',
    },);
  }
  try {
    /**
     What the folder's own name is, read without following anything.
     */
    const shown = await lstat(folder,);
    if (shown.isSymbolicLink()) {
      return keptScratchFolderOf({
        folder,
        reason: 'it is a symbolic link, and a link is never followed',
      },);
    }
    if (!shown.isDirectory()) {
      return keptScratchFolderOf({
        folder,
        reason: 'it is not a folder, so what it names is not this run\'s to remove',
      },);
    }
    /**
     The folder a process of this machine still works in, if one does.
     */
    const inUse = folderSomeProcessWorksIn({
      folders: [folder,],
      workingFolders: (await processesAtTheirFolders({ processFolder, },))
        .map(function folderOf(process,) {
          return process.folder;
        },),
    },);
    if (inUse.folder !== undefined) {
      return keptScratchFolderOf({
        folder,
        reason: 'a process still works in it, so a removal would take the folder of work the run left running',
      },);
    }
    return await clearBesideTheKeptFolder({ folder, },);
  }
  catch (error) {
    if (errorCodeOf(error,) === MISSING_PATH_CODE) {
      return {
        action: 'nothing-there',
        line: `no scratch folder is there (${folder}), and nothing was deleted`,
      };
    }
    // Anything else is the operating system's refusal to read or remove an entry, which the launcher says rather than ending the
    // launch on: the run ended the way its unit ended, and the folder is left as it is for the next end or a coordinator.
    return keptScratchFolderOf({
      folder,
      reason: `it could not be read or cleared: ${caughtValueText(error,)}`,
    },);
  }
}

/**
 Says whether a newer attempt of a run's name took the folder over, which is a run folder of that name numbered above this one.

 A scratch folder is named after the run's name alone, so every attempt of that name writes in the same one: a run that ended is not
 the owner of a folder a newer attempt of its name has since made its own.

 @param runsFolder - folder the driver writes one run folder per run into

 @param runFolder - this run's own folder

 @param runName - the run's name, which every attempt's folder starts with

 @returns whether a newer attempt of the name is there

 @example
 ```ts
 const taken = await newerAttemptOfTheNameIsThere({ runsFolder: '/runs', runFolder: '/runs/a-1', runName: 'a', });
 ```
 */
async function newerAttemptOfTheNameIsThere({
  runsFolder,
  runFolder,
  runName,
}: {
  readonly runsFolder: string;
  readonly runFolder: string;
  readonly runName: string;
},): Promise<boolean> {
  /**
   Every attempt of this run's name, newest first.
   */
  const attempts = await attemptsOfARun({
    runsFolder,
    runName,
  },);
  /**
   The newest attempt of the name the runs folder holds, when one is there.
   */
  const [newest,] = attempts;
  // A runs folder that holds no attempt of the name cannot say the folder is this run's, so the folder is kept.
  if (newest === undefined) {
    return true;
  }
  return newest.folder !== basename(runFolder,);
}

/**
 Removes every entry of a run's scratch folder beside `keep/`, then the folder itself when no `keep/` is there.

 The entries are removed all at once because they are disjoint paths: one entry's removal waits on nothing another's does.

 @param folder - the run's scratch folder, which is a folder and holds no link of its own under its name

 @returns what was removed, in the answer the launcher prints

 @example
 ```ts
 const outcome = await clearBesideTheKeptFolder({ folder: '/home/a/temp/agent/copy-route-scratch', },);
 ```
 */
async function clearBesideTheKeptFolder({
  folder,
}: {
  readonly folder: string;
},): Promise<ScratchFolderOutcome> {
  /**
   Every entry of the folder.
   */
  const entries = await readdir(folder,);
  /**
   The entries that go, which are every entry but the one named `keep`: a folder named `keepsake` is no `keep/`, and goes with the
   rest.
   */
  const going = entries.filter(function isNotTheKeptFolder(entry,) {
    return entry !== KEPT_FOLDER_NAME;
  },);
  /**
   What each removal answered, waited for whether it went or was refused: an answer that returns while an entry is still being
   removed would leave the launcher saying more than it knows.
   */
  const attempts = await Promise.allSettled(going.map(function removesOne(entry,) {
    return rm(
      join(
        folder,
        entry,
      ),
      {
        recursive: true,
        force: true,
      },
    );
  },),);
  /**
   The removals that went.
   */
  const went = attempts.filter(function wasRemoved(attempt: ForeignBorrowed<PromiseSettledResult<void>>,) {
    return attempt.status === 'fulfilled';
  },);
  /**
   How many entries went.
   */
  const removed = went.length;
  /**
   What the operating system answered for each entry it refused to remove, in words for a reader.
   */
  const refused = attempts.flatMap(function refusalOf(attempt: ForeignBorrowed<PromiseSettledResult<void>>,) {
    return (attempt.status === 'rejected') ? [caughtValueText(attempt.reason,)] : [];
  });
  if (refused.length > 0) {
    return {
      action: 'partly-cleared',
      removed,
      reason: `${entriesTextOf({ count: refused.length, })} could not be removed: ${refused[0] ?? ''}`,
      line: `the scratch folder ${folder} is cleared only in part: ${removedClauseOf({ count: removed, },)}, and ${
        entriesTextOf({ count: refused.length, })
      } could not be removed (${refused[0] ?? ''})`,
    };
  }
  if (entries.includes(KEPT_FOLDER_NAME,)) {
    return {
      action: 'cleared',
      removed,
      line: `the scratch folder ${folder} is cleared beside ${KEPT_FOLDER_NAME}/: ${removedClauseOf({ count: removed, },)}`,
    };
  }
  await rmdir(folder,);
  return {
    action: 'cleared',
    removed,
    line: `the scratch folder ${folder} held no ${KEPT_FOLDER_NAME}/, so it was removed: ${removedClauseOf({ count: removed, },)}`,
  };
}

//endregion Clearing it
