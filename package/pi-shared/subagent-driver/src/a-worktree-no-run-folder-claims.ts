/**
 What a pass does about a worktree at a run's name that no run folder claims: the decision it reads from the record of a first
 sighting, the records it forgets, the removal it asks git for once the bound the owner set has run out, and the lines it prints.

 `remove-finished-worktrees` removes a worktree only when it can tie it to a finished run, and a worktree whose start was lost
 between the launcher's `git worktree add` and its run folder has no run folder of that name at all: no summary says its run
 ended, so `decideWorktree` skipped it for ever, and the worktree held both its disk and the run's name. The owner's direction of
 2026-11-15 to 2026-11-18 was "Remove after a bound", and on 2026-12-02 the owner chose the bound: twenty-four hours from the pass
 that first saw it
 (`doc/decision/owner-answers-of-2026-11-29-the-zram-rule-mvm-backends-the-old-nvme-and-memory-tests.md`,
 "Issue 6425: a worktree no run claims is removed 24 hours after it is first seen").

 The removal goes through `git worktree remove --force`, which is what the driver's own clearing of a worktree a killed add left
 already runs: a start killed while git filled its worktree leaves a checkout that never finished, and git refuses to remove that
 without being forced. Every branch is kept either way. What a pass makes of a folder git does not list as a worktree at all is
 `README.md`'s to say: it is no worktree of git's, so nothing here reads it.

 @module
 */

import {
  type SightingRecord,
  dropSighting,
  readSighting,
  sightingNamesIn,
  sightingRecordPathOf,
  writeSighting,
} from './a-record-of-a-first-sighting.ts';
import { UNCLAIMED_WORKTREE_BOUND_MILLISECONDS, } from './driver-constants.ts';
import {
  folderSomeProcessWorksIn,
  runNameOfWorktree,
  runWorktreesIn,
  worktreesIn,
} from './finished-worktrees.ts';
import {
  attemptsOfARun,
  entriesOrNothingIn,
} from './newest-finished-run-of-a-name.ts';
import { runCommandWithChildProcess, } from './run-command.ts';
import {
  lineOfDroppedSighting,
  lineOfSightingDecision,
} from './the-lines-about-a-worktree-no-run-folder-claims.ts';

//region The decision a pass reads

/**
 What a pass decided about one worktree at a run's name, and what it did when it removed one.
 */
export type SightingOutcome =
  | {
    /**
     A pass saw the worktree for the first time, so it wrote the record the bound counts from.
     */
    readonly action: 'first-sighting';

    /**
     The instant that pass read from the clock.
     */
    readonly firstSeenAtMilliseconds: number;
  }
    | {
    /**
     The bound has not run out since the first sighting, so the worktree is left for a later pass.
     */
      readonly action: 'keep-before-bound';

    /**
     The instant of the first sighting.
     */
      readonly firstSeenAtMilliseconds: number;
    }
    | {
    /**
     The bound has run out, but a process works in the worktree, so it is left for a later pass rather than removed under that
     process.
     */
      readonly action: 'keep-while-in-use';

    /**
     The instant of the first sighting.
     */
      readonly firstSeenAtMilliseconds: number;

    /**
     The folder a process works in, which is inside the worktree.
     */
      readonly folder: string;
    }
    | {
    /**
     The record of the first sighting cannot be read, so the worktree is kept: a bound counted from a time nobody can read is no
     bound.
     */
      readonly action: 'keep-unreadable-record';

    /**
     Why the record could not be read.
     */
      readonly problem: string;
    }
    | {
    /**
     The bound has run out and nothing works in the worktree, so it is to be removed.
     */
      readonly action: 'remove';

    /**
     The instant of the first sighting.
     */
      readonly firstSeenAtMilliseconds: number;
    }
    | {
    /**
     A pass asked git to remove the worktree, and this is what git answered.
     */
      readonly action: 'removed';

    /**
     The instant of the first sighting.
     */
      readonly firstSeenAtMilliseconds: number;

    /**
     How git's removal ended.
     */
      readonly status: number;

    /**
     What git said last about it.
     */
      readonly complaint: string;
    };

/**
 What a pass decided about one worktree at a run's name.
 */
export type SightingDecision =
  | {
    /**
     A run folder of that name claims the worktree, so no record is written for it and its removal is the conditions of a
     finished run's to decide.
     */
    readonly action: 'claimed';
  }
    | SightingOutcome;

/**
 Reads what a pass does about one worktree at a run's name from the record of its first sighting.

 A worktree a run folder claims is no sighting at all: the launcher makes that folder right after the worktree, so a worktree the
 runs folder names no attempt of is one whose start never reached its run folder. Of those, one a pass has never seen is recorded
 at the instant the pass reads now; one seen before the bound has run out is kept; one seen at or after it is removed unless a
 process still works in it, which is left for a later pass; and one whose record cannot be read is kept and said so.

 @param claimed - whether the runs folder holds a folder naming an attempt of this worktree's name

 @param record - what the record of this name's first sighting said

 @param now - the instant this pass reads from the clock

 @param boundMilliseconds - how long a pass waits from the first sighting before it removes the worktree

 @param inUseFolder - the folder a process works in inside the worktree, or empty text when none does

 @returns what the pass does about the worktree

 @example
 ```ts
 const decision = decideSighting({ claimed: false, record: { absent: true, }, now: Date.now(), boundMilliseconds: 86_400_000, inUseFolder: '', },);
 ```
 */
export function decideSighting({
  claimed,
  record,
  now,
  boundMilliseconds,
  inUseFolder,
}: {
  readonly claimed: boolean;
  readonly record: SightingRecord;
  readonly now: number;
  readonly boundMilliseconds: number;
  readonly inUseFolder: string;
},): SightingDecision {
  if (claimed) {
    return { action: 'claimed', };
  }
  return decideUnclaimedSighting({
    record,
    now,
    boundMilliseconds,
    inUseFolder,
  },);
}

/**
 Reads what a pass does about one worktree at a run's name that no run folder claims, from the record of its first sighting.

 @param record - what the record of this name's first sighting said

 @param now - the instant this pass reads from the clock

 @param boundMilliseconds - how long a pass waits from the first sighting before it removes the worktree

 @param inUseFolder - the folder a process works in inside the worktree, or empty text when none does

 @returns what the pass does about the worktree

 @example
 ```ts
 const decision = decideUnclaimedSighting({ record: { absent: true, }, now: Date.now(), boundMilliseconds: UNCLAIMED_WORKTREE_BOUND_MILLISECONDS, inUseFolder: '', },);
 ```
 */
export function decideUnclaimedSighting({
  record,
  now,
  boundMilliseconds,
  inUseFolder,
}: {
  readonly record: SightingRecord;
  readonly now: number;
  readonly boundMilliseconds: number;
  readonly inUseFolder: string;
},): SightingOutcome {
  if ('problem' in record) {
    return {
      action: 'keep-unreadable-record',
      problem: record.problem,
    };
  }
  if ('absent' in record) {
    return {
      action: 'first-sighting',
      firstSeenAtMilliseconds: now,
    };
  }
  /**
   The instant a pass first saw the worktree.
   */
  const { firstSeenAtMilliseconds, } = record;
  if ((now - firstSeenAtMilliseconds) < boundMilliseconds) {
    return {
      action: 'keep-before-bound',
      firstSeenAtMilliseconds,
    };
  }
  if (inUseFolder !== '') {
    return {
      action: 'keep-while-in-use',
      firstSeenAtMilliseconds,
      folder: inUseFolder,
    };
  }
  return {
    action: 'remove',
    firstSeenAtMilliseconds,
  };
}

/**
 A record a pass drops, and which of the two reasons drops it.
 */
export type SightingToDrop = {
  /**
   The run name the record was written for.
   */
  readonly runName: string;

  /**
   Why the record goes: a run folder claims that name now, or its worktree is gone.
   */
  readonly because: 'claimed' | 'gone';
};

/**
 Reads the records a pass drops: the record of a name a run folder claims now, because the worktree is a run's own again, and the
 record of a name no worktree carries any more, because its worktree was removed while no pass was reading it.

 @param names - the run names the folder of records holds

 @param seenNames - the run names of every run worktree the pass read from git's listing

 @param claimedNames - the run names of the worktrees a run folder claims

 @returns the records to drop, in the order the folder listed them

 @example
 ```ts
 const dropped = sightingsToDrop({ names: ['a-run'], seenNames: ['a-run'], claimedNames: ['a-run'], },);
 ```
 */
export function sightingsToDrop({
  names,
  seenNames,
  claimedNames,
}: {
  readonly names: readonly string[];
  readonly seenNames: readonly string[];
  readonly claimedNames: readonly string[];
},): readonly SightingToDrop[] {
  /**
   The names a run folder claims, which no record belongs to any more.
   */
  const claimed = new Set(claimedNames,);
  /**
   The names a worktree of the listing still carries.
   */
  const seen = new Set(seenNames,);
  return names.flatMap(function reasonOf(runName,): readonly SightingToDrop[] {
    if (claimed.has(runName,)) {
      return [{
        runName,
        because: 'claimed',
      },];
    }
    if (!seen.has(runName,)) {
      return [{
        runName,
        because: 'gone',
      },];
    }
    return [];
  },);
}

//endregion The decision a pass reads

//region A pass over one worktree

/**
 What a pass did about one worktree at a run's name, and what it prints about it.
 */
export type SightingOfOneWorktree = {
  /**
   Whether a run folder of that name claims the worktree, in which case this pass wrote no record for it and removed nothing: the
   conditions a finished run's removal reads decide it.
   */
  readonly claimed: boolean;

  /**
   The lines this pass prints about the worktree.
   */
  readonly lines: readonly string[];

  /**
   Whether this pass removed the worktree.
   */
  readonly removed: boolean;
};

/**
 Reads the answer for a worktree a pass leaves standing, which is the decision itself and nothing removed.

 @param runName - the run name the worktree is named for

 @param decision - what the pass decided about it

 @returns the answer, with the line the pass prints

 @example
 ```ts
 const standing = leftStanding({ runName: 'a-run', decision: { action: 'keep-before-bound', firstSeenAtMilliseconds: 1_700_000_000_000, }, },);
 ```
 */
function leftStanding({
  runName,
  decision,
}: {
  readonly runName: string;
  readonly decision: SightingOutcome;
},): SightingOfOneWorktree {
  return {
    claimed: false,
    lines: [lineOfSightingDecision({
      runName,
      decision,
    },),],
    removed: false,
  };
}

/**
 Reads the folder a process works in inside one worktree, or empty text when none does.

 @param worktree - the worktree's path

 @param workingFolders - the folder every process of the machine works in

 @returns the folder a process works in, or empty text

 @example
 ```ts
 const inUse = inUseOf({ worktree: '/repo/.claude/worktrees/pi-a-run', workingFolders: [], },);
 ```
 */
function inUseOf({
  worktree,
  workingFolders,
}: {
  readonly worktree: string;
  readonly workingFolders: readonly string[];
},): string {
  /**
   The folder a process works in inside the worktree, when one does.
   */
  const inUse = folderSomeProcessWorksIn({
    folders: [worktree,],
    workingFolders,
  },);
  return inUse.folder ?? '';
}

/**
 Reads, writes and, once the bound the owner set has run out, removes one worktree at a run's name that no run folder claims.

 @param runName - the run name the worktree and its record are named for

 @param worktree - the worktree's path

 @param claimed - whether the runs folder holds a folder naming an attempt of that name

 @param now - the instant this pass reads from the clock

 @param sightingsFolder - the folder the records of first sightings live in

 @param workingFolders - the folder every process of the machine works in

 @param apply - whether the pass may remove anything, or only list what it would do

 @param checkoutFolder - the checkout git answers about the worktree from

 @returns what the pass did about the worktree, and the line it prints about it

 @throws the error writing the record gave, which leaves the worktree with no record of its first sighting

 @example
 ```ts
 const sighting = await sightingOf({ runName: 'a-run', worktree: '/repo/.claude/worktrees/pi-a-run', claimed: false, now: Date.now(), sightingsFolder: '/repo/.claude/unclaimed-worktree-sightings', workingFolders: [], apply: true, checkoutFolder: '/repo', },);
 ```
 */
export async function sightingOf({
  runName,
  worktree,
  claimed,
  now,
  sightingsFolder,
  workingFolders,
  apply,
  checkoutFolder,
}: {
  readonly runName: string;
  readonly worktree: string;
  readonly claimed: boolean;
  readonly now: number;
  readonly sightingsFolder: string;
  readonly workingFolders: readonly string[];
  readonly apply: boolean;
  readonly checkoutFolder: string;
},): Promise<SightingOfOneWorktree> {
  if (claimed) {
    return {
      claimed: true,
      lines: [],
      removed: false,
    };
  }
  /**
   What this pass reads from the record of the worktree's first sighting.
   */
  const decision = decideUnclaimedSighting({
    record: await readSighting({
      file: sightingRecordPathOf({
        sightingsFolder,
        runName,
      },),
    },),
    now,
    boundMilliseconds: UNCLAIMED_WORKTREE_BOUND_MILLISECONDS,
    inUseFolder: inUseOf({
      worktree,
      workingFolders,
    },),
  },);
  if (decision.action === 'first-sighting') {
    await writeSighting({
      sightingsFolder,
      runName,
      firstSeenAtMilliseconds: decision.firstSeenAtMilliseconds,
    },);
  }
  if (decision.action !== 'remove') {
    return leftStanding({
      runName,
      decision,
    },);
  }
  if (!apply) {
    return leftStanding({
      runName,
      decision,
    },);
  }
  /**
   What git answered about removing the worktree.
   */
  const removal = await runCommandWithChildProcess({
    command: 'git',
    words: [
      'worktree',
      'remove',
      // Forced, and only for a worktree no run folder claims: a start that lost its worktree left a checkout that never
      // finished, which git's own removal refuses as work it will not delete. No branch is removed either way.
      '--force',
      worktree,
    ],
    folder: checkoutFolder,
  },);
  if (removal.status === 0) {
    await dropSighting({
      sightingsFolder,
      runName,
    },);
  }
  return {
    claimed: false,
    lines: [lineOfSightingDecision({
      runName,
      decision: {
        action: 'removed',
        firstSeenAtMilliseconds: decision.firstSeenAtMilliseconds,
        status: removal.status,
        complaint: removal.stderr
          .trim()
          .split('\n',)
          .at(-1,)
          ?? '',
      },
    },),],
    removed: removal.status === 0,
  };
}

//endregion A pass over one worktree

//region The records a pass forgets

/**
 Drops the records of first sightings that no longer belong to anything, and answers the line to print about each: the record of
 a name a run folder claims now, and the record of a name whose worktree is gone.

 @param sightingsFolder - the folder the records of first sightings live in

 @param runsFolder - folder the driver writes one run folder per run into

 @param worktreesShown - what `git worktree list --porcelain` printed for the checkout

 @param worktreeFolder - the folder the launcher makes run worktrees under

 @returns the lines to print, one per record dropped

 @throws the error removing a record gave, other than a record that was already gone

 @example
 ```ts
 const lines = await dropStaleSightings({ sightingsFolder: '/repo/.claude/unclaimed-worktree-sightings', runsFolder: '/runs', worktreesShown: '', worktreeFolder: '/repo/.claude/worktrees', },);
 ```
 */
export async function dropStaleSightings({
  sightingsFolder,
  runsFolder,
  worktreesShown,
  worktreeFolder,
}: {
  readonly sightingsFolder: string;
  readonly runsFolder: string;
  readonly worktreesShown: string;
  readonly worktreeFolder: string;
},): Promise<readonly string[]> {
  /**
   The names of every run worktree the pass read, which is every name a record may still be kept for.
   */
  const seenNames = runWorktreesIn({
    worktrees: worktreesIn({ shown: worktreesShown, },),
    worktreeFolder,
  },)
    .map(function nameOf(worktree,) {
      return runNameOfWorktree({
        worktree,
        worktreeFolder,
      },);
    },);
  /**
   The names the folder of records holds.
   */
  const names = sightingNamesIn({ entries: await entriesOrNothingIn(sightingsFolder,), },);
  /**
   The names a run folder claims, which no record of a first sighting belongs to.
   */
  const claimedNames = await Promise.all(names.map(async function claimedWhenARunFolderNamesIt(runName,) {
    return ((await attemptsOfARun({
      runsFolder,
      runName,
    },)).length > 0)
      ? runName
      : '';
  },));
  /**
   The records this pass drops, and why each goes.
   */
  const dropped = sightingsToDrop({
    names,
    seenNames,
    claimedNames: claimedNames.filter(function isAName(name,) {
      return name !== '';
    },),
  },);
  await Promise.all(dropped.map(async function drop(record,) {
    await dropSighting({
      sightingsFolder,
      runName: record.runName,
    },);
  },));
  return dropped.map(function lineOf(record,) {
    return lineOfDroppedSighting({ dropped: record, },);
  },);
}

//endregion The records a pass forgets
