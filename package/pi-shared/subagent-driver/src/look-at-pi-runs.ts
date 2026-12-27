/**
 One look at every Pi run going now: which are past a limit the finished runs set, and where each one stands.

 The look reads the runs folder and nothing else: the units it judges are handed to it, so a test decides which runs exist and
 how long each has been up.

 @module
 */

import { stat, } from 'node:fs/promises';
import { join, } from 'node:path';
import { busyFindingsOfUnit, } from './busy-program-findings.ts';
import type { BusyProcessBars, } from './busy-process-constants.ts';
import type { CheckedRuns, } from './checked-runs.ts';
import { errorCodeOf, } from './error-code-of.ts';
import {
  NO_FINDING,
  overdueLineOf,
  stuckLineOf,
  whereTextOf,
} from './lines-about-a-pi-run.ts';
import { MILLISECONDS_PER_MINUTE, } from './overdue-constants.ts';
import {
  type FinishedRunEvidence,
  evidenceFromRunsFolder,
} from './overdue-limits.ts';
import { evidenceFromFinishedRunsKept, } from './finished-run-evidence-kept-in-a-cache-file.ts';
import type { ProcessUnderARun, } from './processes-under-a-pi-run.ts';
import { latestRunFolderOf, } from './run-folder-of-a-unit.ts';
import type { RunningPiUnit, } from './running-pi-units.ts';
import {
  type OpenToolCall,
  toolCallTimesOfFeed,
} from './tool-call-times-of-a-feed.ts';

/**
 The code the operating system gave a missing path.
 */
const MISSING_PATH_CODE = 'ENOENT';

/**
 What a run's feed said at the moment of the look.
 */
type FeedState = {
  /**
   The calls the run has started and not ended.
   */
  readonly openCalls: readonly OpenToolCall[];

  /**
   How long the feed has been written to nothing.
   */
  readonly quietMilliseconds?: number;
};

/**
 What one look found.
 */
export type OverdueLook = {
  /**
   The lines to act on, one per finding. The command that makes the look prints these and nothing else, so every line answers a
   question the caller can do something about.
   */
  readonly lines: readonly string[];

  /**
   Whether any Pi run is going at all, which says whether a later look could find anything.
   */
  readonly anyRunning: boolean;

  /**
   When each finding was reported, to be kept until the next look.
   */
  readonly reported: CheckedRuns;

  /**
   What the finished runs said, so a look that found nothing can say what it compared against.
   */
  readonly evidence: FinishedRunEvidence;
};

/**
 What one look needs.
 */
export type OverdueLookRequest = {
  /**
   Folder the driver writes one run folder per run into.
   */
  readonly runsFolder: string;

  /**
   The Pi runs going now.
   */
  readonly units: readonly RunningPiUnit[];

  /**
   When each finding was reported before.
   */
  readonly checked: CheckedRuns;

  /**
   The time the look reads, as milliseconds since the epoch.
   */
  readonly now: number;

  /**
   How long a reported finding is left alone before it is reported again.
   */
  readonly recheckMilliseconds: number;

  /**
   A limit in minutes that replaces both computed limits, for a caller who wants every run older than it reported now. It also
   passes the recheck interval, because a person asking now is not a rotation to keep quiet.
   */
  readonly limitMinutes?: number;

  /**
   The process table the look reads for programs that spin, when the caller asks it to check them.
   */
  readonly processTable?: readonly ProcessUnderARun[];

  /**
   The folder holding the machine's process records, `/proc` here.
   */
  readonly processFolder?: string;

  /**
   The processor bars a program must pass before the look names it.
   */
  readonly busyBars?: BusyProcessBars;

  /**
   The masking a printed command line goes through, which keeps secrets out of the line.
   */
  readonly maskText?: (text: string) => string;
};

/**
 What looking at one unit found.
 */
type UnitLook = {
  readonly lines: readonly string[];
  readonly keys: readonly string[];
};

/**
 Reads what a run's feed says at the moment of the look.

 The quiet time is the feed's last write, read straight after the feed itself, so a run that has written nothing for a while is
 told apart from one whose call simply takes long.

 @param feedFile - the run's feed

 @param now - the time the look reads

 @returns the open calls and the quiet time, and no open call at all for a run that has written no feed yet

 @example
 ```ts
 const feed = await feedStateOf({ feedFile: '/runs/a-1/feed.jsonl', now: Date.now(), },);
 ```
 */
async function feedStateOf({
  feedFile,
  now,
}: {
  readonly feedFile: string;
  readonly now: number;
},): Promise<FeedState> {
  try {
    /**
     The run's calls.
     */
    const times = await toolCallTimesOfFeed({ feedFile, },);
    /**
     When the feed was last written.
     */
    const feed = await stat(feedFile,);
    return {
      openCalls: times.openCalls,
      quietMilliseconds: now - feed.mtimeMs,
    };
  }
  catch (error) {
    if (errorCodeOf(error,) === MISSING_PATH_CODE) {
      return { openCalls: [], };
    }
    throw error;
  }
}

/**
 Says whether a finding is due to be reported, which it is when it was never reported or its recheck interval has passed.

 @param checked - when each finding was reported before

 @param key - the finding's key

 @param now - the time the look reads

 @param recheckMilliseconds - how long a finding is left alone after it is reported

 @returns whether to report it again

 @example
 ```ts
 const due = isDue({ checked: {}, key: 'pi-a', now: 1_000, recheckMilliseconds: 60_000, },);
 ```
 */
function isDue({
  checked,
  key,
  now,
  recheckMilliseconds,
}: {
  readonly checked: CheckedRuns;
  readonly key: string;
  readonly now: number;
  readonly recheckMilliseconds: number;
},): boolean {
  /**
   When this finding was reported before.
   */
  const reportedAt = checked[key];
  if ((reportedAt === undefined) || (reportedAt > now)) {
    return true;
  }
  return (now - reportedAt) >= recheckMilliseconds;
}

/**
 Looks at one Pi run.

 @param unit - the run going now

 @param request - what the look needs

 @param evidence - what the finished runs said

 @returns the lines to act on and the keys they answer

 @example
 ```ts
 const found = await lookAtOneUnit({ unit, request, evidence, },);
 ```
 */
async function lookAtOneUnit({
  unit,
  request,
  evidence,
}: {
  readonly unit: RunningPiUnit;
  readonly request: OverdueLookRequest;
  readonly evidence: FinishedRunEvidence;
},): Promise<UnitLook> {
  /**
   The folder this run writes to.
   */
  const folder = await latestRunFolderOf({
    runsFolder: request.runsFolder,
    runName: unit.name,
  },);
  /**
   What the run's feed says, and nothing about a call for a run that has written none.
   */
  const feed: FeedState = ((typeof folder) === 'symbol')
    ? { openCalls: [], }
    : await feedStateOf({
      feedFile: join(
        folder,
        'feed.jsonl',
      ),
      now: request.now,
    },);
  /**
   A limit the caller set, in milliseconds, which replaces the one the finished runs give.
   */
  const forcedMilliseconds = (request.limitMinutes === undefined)
    ? undefined
    : request.limitMinutes * MILLISECONDS_PER_MINUTE;
  /**
   How long a run may last before it is reported.
   */
  const overdueMilliseconds = forcedMilliseconds ?? evidence.overdueMilliseconds;
  /**
   How long one call may stay open before it is reported.
   */
  const openCallMilliseconds = forcedMilliseconds ?? evidence.openCallMilliseconds;
  /**
   Where the run is, as every line about it ends.
   */
  const where = whereTextOf({
    folder,
    unit,
    runsFolder: request.runsFolder,
  },);
  /**
   The run's oldest open call, which is the one that decides whether the run is stuck.
   */
  const [oldestCall,] = feed.openCalls;
  /**
   Says whether a finding about this unit is past the recheck interval, which a caller's own limit always is.

   @param key - the finding's key

   @returns whether to report it again

   @example
   ```ts
   const due = isDueFor('pi-a.service',);
   ```
   */
  function isDueFor(key: string,): boolean {
    return (forcedMilliseconds !== undefined) || isDue({
      checked: request.checked,
      key,
      now: request.now,
      recheckMilliseconds: request.recheckMilliseconds,
    },);
  }

  /**
   The line about the open call, when there is one and it is past its limit and due.
   */
  const stuck = ((openCallMilliseconds === undefined) || (oldestCall === undefined)
    || (!isDueFor(`open-call:${unit.unitName}`,)))
    ? NO_FINDING
    : stuckLineOf({
      unit,
      openCall: oldestCall,
      limitMilliseconds: openCallMilliseconds,
      where,
      toolCalls: evidence.toolCalls,
    },);
  /**
   The line about the run itself, when it is past its limit and due.
   */
  const overdue = ((overdueMilliseconds === undefined) || (!isDueFor(unit.unitName,)))
    ? NO_FINDING
    : overdueLineOf({
      unit,
      limitMilliseconds: overdueMilliseconds,
      ...(feed.quietMilliseconds === undefined ? {} : { quietMilliseconds: feed.quietMilliseconds, }),
      ...(oldestCall === undefined ? {} : { openCall: oldestCall, }),
      where,
      finishedRuns: evidence.finishedRuns,
    },);
  /**
   The lines about programs under this run that are past the processor bars.
   */
  const busy = ((request.processTable === undefined) || (request.busyBars === undefined))
    ? {
      lines: [],
      keys: [],
    }
    : await busyFindingsOfUnit({
      unit,
      runsFolder: request.runsFolder,
      processTable: request.processTable,
      ...(request.processFolder === undefined ? {} : { processFolder: request.processFolder, }),
      busyBars: request.busyBars,
      ...(request.maskText === undefined ? {} : { maskText: request.maskText, }),
      where,
      isDueFor,
    },);
  return {
    lines: [
      stuck,
      overdue,
      ...busy.lines,
    ].filter(function isFound(line,): line is string {
      return (typeof line) !== 'symbol';
    },),
    keys: [
      ...((typeof stuck) === 'symbol' ? [] : [`open-call:${unit.unitName}`,]),
      ...((typeof overdue) === 'symbol' ? [] : [unit.unitName,]),
      ...busy.keys,
    ],
  };
}

/**
 Looks at every Pi run going now.

 @param runsFolder - folder the driver writes one run folder per run into

 @param units - the Pi runs going now

 @param checked - when each finding was reported before

 @param now - the time the look reads

 @param recheckMilliseconds - how long a reported finding is left alone

 @param limitMinutes - a limit that replaces both computed limits, for a caller who wants every run older than it reported now

 @param processTable - the process table the look reads for programs that spin

 @param processFolder - the folder holding the process records, `/proc` here

 @param busyBars - the processor bars a program must pass

 @param maskText - the masking a printed command line goes through

 @returns the lines to act on, and when each finding was reported

 @example
 ```ts
 const look = await lookAtPiRuns({ runsFolder: '/runs', units: [], checked: {}, now: Date.now(), recheckMilliseconds: 1_800_000, },);
 ```
 */
export async function lookAtPiRuns({
  runsFolder,
  units,
  checked,
  now,
  recheckMilliseconds,
  limitMinutes,
  processTable,
  processFolder,
  busyBars,
  maskText,
}: {
  readonly runsFolder: string;
  readonly units: readonly RunningPiUnit[];
  readonly checked: CheckedRuns;
  readonly now: number;
  readonly recheckMilliseconds: number;
  readonly limitMinutes?: number;
  readonly processTable?: readonly ProcessUnderARun[];
  readonly processFolder?: string;
  readonly busyBars?: BusyProcessBars;
  readonly maskText?: (text: string) => string;
},): Promise<OverdueLook> {
  /**
   What the finished runs say a run should have done by now.
   */
  const evidence = await evidenceFromFinishedRunsKept({
    runsFolder,
    compute: function computeTheEvidence(request: { readonly runsFolder: string }): Promise<FinishedRunEvidence> {
      return evidenceFromRunsFolder(request,);
    },
  },);
  /**
   What every run going now says.
   */
  const looks = await Promise.all(units.map(function lookAtUnit(unit,) {
    return lookAtOneUnit({
      unit,
      request: {
        runsFolder,
        units,
        checked,
        now,
        recheckMilliseconds,
        ...(limitMinutes === undefined ? {} : { limitMinutes, }),
        ...(processTable === undefined ? {} : { processTable, }),
        ...(processFolder === undefined ? {} : { processFolder, }),
        ...(busyBars === undefined ? {} : { busyBars, }),
        ...(maskText === undefined ? {} : { maskText, }),
      },
      evidence,
    },);
  },));
  /**
   When each finding was reported: this moment for the findings this look produced, and what it was before for the rest. A
   look asked to report again writes nothing, so a forced limit leaves the recheck interval as it was.
   */
  const reported: Record<string, number> = { ...checked, };
  if (limitMinutes === undefined) {
    for (const key of looks.flatMap(function keysOf(look,) {
      return look.keys;
    },)) {
      reported[key] = now;
    }
  }
  return {
    lines: looks.flatMap(function linesOf(look,) {
      return look.lines;
    },),
    anyRunning: units.length > 0,
    reported,
    evidence,
  };
}
