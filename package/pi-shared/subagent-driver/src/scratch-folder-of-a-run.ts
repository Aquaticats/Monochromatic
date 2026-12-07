/**
 One run's scratch folder under `${HOME}/temp/agent`: what it is named, and clearing it once its run has ended, everything beside a
 `keep/` subfolder going while `keep/` stays whole. `./making-the-scratch-folder-of-a-run.ts` makes the folder this module names.

 The owner on 2026-11-13: "So the launcher gives each run one scratch folder and deletes it when the run ends, except a `keep/`
 subfolder for its report, logs and measurements; a subagent's brief names one folder the same way and its starter deletes it on
 return;" (`doc/decision/owner-instructions-of-2026-11-13-after-the-restart-the-cap-of-four-and-the-scratch-rules.md`). `AGENTS.md`
 carries it as rule `1SF`. Until issue 6618 nothing removed one: 346 folders named `*-scratch` stood under `~/temp/agent` on
 2026-11-27, the oldest holding the build folders and checkouts of runs that ended days before, and the daily expiry of `~/temp` took
 `keep/` with the rest a day after a run's last write. Issue 6618 built the clearing half, and the making half followed: a folder that
 only a brief named was a folder the launcher cleared without ever having made it, so a brief that named it wrongly, or named none,
 left the run writing where the clearing never looked.

 The launcher clears it, not the command that removes finished worktrees: the launcher is the thing that started the run and it is
 still there when the unit ends, so the folder goes at the run's end rather than at the next sweep a coordinator runs by hand. The
 checks that command already makes are made here from the same evidence: a run whose unit still runs, whose own work still runs,
 or whose folder a process still works in keeps its folder whole.

 A file the run's `keep/report.md` names by its path relative to the scratch folder is moved into `keep/` at that path before anything
 beside it goes, and the line says each file it kept that way: the report is the record a reader of the run acts on, so the evidence it
 cites is worth more than the folder it sits in. On 2026-12-07 a run's report cited two check logs under `logs/`, the clearing took the
 folder with the rest, and its merge owner held the round for want of a check log the report promised
 (`./the-paths-a-runs-report-names.ts`).

 An entry the operating system will not remove is tried once more after the owner bits of the folders inside it are given back: a
 container build was seen to leave a folder of mode `0o100`, which no removal can list, so the folder it left could be removed
 neither by this launcher nor by a person's `rm -r` (issue 6331).

 @module
 */

import type { Stats, } from 'node:fs';
import {
  lstat,
  readdir,
  rmdir,
} from 'node:fs/promises';
import {
  basename,
  isAbsolute,
  join,
} from 'node:path';
import { caughtValueText, } from '@monochromatic-dev/caught-value-core/ts';
import {
  type AnEntryThatStayed,
  removeAnEntry,
} from './an-entry-the-operating-system-refused-to-remove.ts';
import { errorCodeOf, } from './error-code-of.ts';
import { giveBackOwnerBitsOf, } from './giving-back-the-owner-bits-of-a-refused-folder.ts';
import {
  detailOfTheLine,
  entriesOrTheAnswer,
  entriesTextOf,
  keptClauseOf,
  removedClauseOf,
} from './words-of-a-cleared-scratch-folder.ts';
import {
  type FilesTheReportNames,
  keepTheFilesTheReportNames,
} from './the-paths-a-runs-report-names.ts';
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
 The code the operating system gives a path that is not there, which both halves of a run's scratch folder read: one to clear a folder
 that is gone, and the making beside it to make one that is not there yet.
 */
export const MISSING_PATH_CODE = 'ENOENT';

/**
 What a folder that keeps no `keep/` answers about a report: a folder with no kept folder holds no report to read, so nothing is
 named and nothing is kept.
 */
const NO_FILES_KEPT: FilesTheReportNames = {
  kept: 0,
  sentences: [],
};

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

 @param accountUid - the account's own number, which decides whose modes may be given back; the launcher states none, so this reads the account it runs as

 @returns what became of the folder, and the line that says so

 @example
 ```ts
 const outcome = await clearScratchFolderOfARun({ agentScratchFolder: '/home/a/temp/agent', runsFolder: '/runs', runFolder: '/runs/copy-route-1', runName: 'copy-route', unitEnded: true, ownWorkStillRuns: false, processFolder: '/proc', accountUid: 1000, },);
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
  accountUid = process.geteuid?.() ?? 0,
}: {
  readonly agentScratchFolder: string;
  readonly runsFolder: string;
  readonly runFolder: string;
  readonly runName: string;
  readonly unitEnded: boolean;
  readonly ownWorkStillRuns: boolean;
  readonly processFolder: string;
  readonly accountUid?: number;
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
    return await clearBesideTheKeptFolder({
      folder,
      shown,
      accountUid,
    },);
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

 The files the run's report names are moved into `keep/` first, so what it cites stands there when the folder no longer holds the entry
 it stood in. The entries are removed all at once because they are disjoint paths: one entry's removal waits on nothing another's does. An entry
 the operating system refuses is tried once more after the owner bits of the folders inside it are given back, so a folder of mode
 `0o100` that a container build left goes instead of standing in the way of every later removal. The folder's own mode is given back
 the same bits first, so a folder the run left of mode `0o500` or `0o000` is cleared as well, and a person standing over what stays can
 remove it with `rm -r` and no `chmod` of their own.

 @param folder - the run's scratch folder, which is a folder and holds no link of its own under its name

 @param shown - what `lstat` read of the folder, which says what its own mode carries and which filesystem it is on

 @param accountUid - the account's own number, which decides whose modes may be given back

 @returns what was removed, in the answer the launcher prints

 @example
 ```ts
 const outcome = await clearBesideTheKeptFolder({ folder: '/home/a/temp/agent/copy-route-scratch', shown, accountUid: 1000 },);
 ```
 */
async function clearBesideTheKeptFolder({
  folder,
  shown,
  accountUid,
}: {
  readonly folder: string;
  readonly shown: Stats;
  readonly accountUid: number;
},): Promise<ScratchFolderOutcome> {
  /**
   What became of the folder's own mode, which is given back before anything inside it is read: a folder the run left of mode
   `0o500` or `0o000` is one neither this launcher nor a person can list.
   */
  const ownMode = await giveBackOwnerBitsOf({
    folder,
    shown,
    device: shown.dev,
    accountUid,
  },);
  /**
   Why the folder's own mode stands as it is, when it does.
   */
  const ownModeStands = (ownMode.kind === 'stands') ? ownMode.stands : '';
  /**
   Every entry of the folder, or the sentence saying why the folder could not be read.
   */
  const listed = await entriesOrTheAnswer({
    folder,
    ownModeStands,
  },);
  if ('answered' in listed) {
    return keptScratchFolderOf({
      folder,
      reason: listed.answered,
    },);
  }
  /**
   Every entry of the folder.
   */
  const { entries, } = listed;
  /**
   Whether the folder keeps its `keep/`, which is read before anything beside it is removed and not after.
   */
  const keepsItsKeptFolder = entries.includes(KEPT_FOLDER_NAME,);
  /**
   The files the run's report names, moved into `keep/` before anything beside it goes: the report is the one record a reader of the
   run acts on, so the evidence it cites is worth more than the entry it sits in.
   */
  const reported = keepsItsKeptFolder
    ? await keepTheFilesTheReportNames({
      folder,
      entries,
      keptFolder: join(
        folder,
        KEPT_FOLDER_NAME,
      ),
    },)
    : NO_FILES_KEPT;
  /**
   The entries that go, which is every entry but the one named `keep`: a folder named `keepsake` is no `keep/`, and goes with the rest.
   */
  const going = entries.filter(function isNotTheKeptFolder(entry,) {
    return entry !== KEPT_FOLDER_NAME;
  },);
  /**
   What the removal of each entry came to, waited for whether it went or was refused: an answer that returns while an entry is still
   being removed would leave the launcher saying more than it knows.
   */
  const removals = await Promise.all(going.map(function removalOf(entry,) {
    return removeAnEntry({
      entry,
      path: join(
        folder,
        entry,
      ),
      device: shown.dev,
      accountUid,
    },);
  },));
  /**
   How many entries went, which is what the line counts.
   */
  const removed = removals
    .filter(function went(removal,) {
      return removal.went;
    },)
    .length;
  /**
   Every entry that stayed.
   */
  const stayed = removals.flatMap(function thatStayed(removal,) {
    return removal.went ? [] : [removal,];
  },);
  /**
   What the line carries after its count: the folder's own mode when it stands, what was tried of each entry, and what became of
   every path the run's report names.
   */
  const detail = detailOfTheLine({
    ownModeStands,
    removals,
    reportSentences: reported.sentences,
  },);
  if (stayed.length > 0) {
    return {
      action: 'partly-cleared',
      removed,
      stayed,
      reason: `${entriesTextOf({ count: stayed.length, })} could not be removed`,
      line: `the scratch folder ${folder} is still there and cleared only in part: ${removedClauseOf({ count: removed, },)}${keptClauseOf({ count: reported.kept, },)}, and ${entriesTextOf({ count: stayed.length, })} stayed${detail}`,
    };
  }
  if (keepsItsKeptFolder) {
    return {
      action: 'cleared',
      removed,
      line: `the scratch folder ${folder} is cleared beside ${KEPT_FOLDER_NAME}/: ${removedClauseOf({ count: removed, },)}${keptClauseOf({ count: reported.kept, },)}${detail}`,
    };
  }
  try {
    await rmdir(folder,);
  }
  catch (error) {
    // Every entry went and the folder itself would not: the folder's own name is still there for a person to remove, and the line
    // says so rather than claiming the folder went.
    return {
      action: 'partly-cleared',
      removed,
      stayed: [],
      reason: 'the folder itself could not be removed after its entries went',
      line: `the scratch folder ${folder} is still there: ${removedClauseOf({ count: removed, },)}, and the folder itself could not be removed (${caughtValueText(error,)})${detail}`,
    };
  }
  return {
    action: 'cleared',
    removed,
    line: `the scratch folder ${folder} held no ${KEPT_FOLDER_NAME}/, so it was removed: ${removedClauseOf({ count: removed, },)}${detail}`,
  };
}

//endregion Clearing it
