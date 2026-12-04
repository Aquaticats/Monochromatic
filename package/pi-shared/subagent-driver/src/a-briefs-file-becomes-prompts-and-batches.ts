/**
 What a file of briefs becomes: for each brief, the frame its prompt is written from, the branch its round works on, the prompt, the
 batch list of one entry that starts it, the order it is held at when it waits on nothing, and the line it gets.

 The frame follows the brief's kind. A `wrapper-rented` brief takes the frame of a round on a rented machine. Every `driver-host`
 brief takes the frame the caller names, and never a default: a read-only round and a round that changes a package are both on this
 workstation, and the brief's shape names neither, so a default here would hand a read-only round a frame that lets it write.

 No machine prefix is inserted: a wrapper round's prefix stands in the brief's own body, as the session writes it, and the command
 that picks a prefix is how the session chooses one.

 Nothing here writes or starts anything: what a brief becomes is read whole, so the command that reads it writes only a file it
 checked.

 @module
 */

import { join, } from 'node:path';
import type { BatchEntry, } from './batch-list.ts';
import { entryOfARound, } from './entry-of-a-rounds-batch-list.ts';
import {
  type RoundFrameName,
  RoundFrameError,
  promptFromFrame,
} from './frames-of-a-round.ts';
import { batchListNameOf, } from './name-of-a-batch-list.ts';
import type {
  Brief,
  BriefKind,
} from './values-a-brief-carries.ts';

/**
 The frame a `wrapper-rented` brief takes, which is the frame of a round that changes the Git wrapper's crate on a rented machine.
 */
export const WRAPPER_ROUND_FRAME: RoundFrameName = 'wrapper-round-on-a-rented-machine';

/**
 Reads the frame one kind of brief takes.

 @param kind - the brief's kind

 @param frameForADriverHost - the frame the caller named for the file's `driver-host` briefs

 @returns the frame the brief's prompt is written from

 @throws RoundFrameError when a `driver-host` brief is read and the caller named no frame

 @example
 ```ts
 const frame = frameOfAKind({ kind: 'wrapper-rented', });
 ```
 */
export function frameOfAKind({
  kind,
  frameForADriverHost,
}: {
  readonly kind: BriefKind;
  readonly frameForADriverHost?: RoundFrameName;
}): RoundFrameName {
  if (kind === 'wrapper-rented') {
    return WRAPPER_ROUND_FRAME;
  }
  if (frameForADriverHost === undefined) {
    throw new RoundFrameError(
      `a driver-host brief takes the frame the caller names, and no frame was named, so no prompt of it could be written: a read-only round and a round that changes a package are both on this workstation, and the brief's kind names neither.`,
    );
  }
  return frameForADriverHost;
}

/**
 A brief the session has already handled: nothing is written for it, and its line says so.
 */
export type HandledBrief = {
  /**
   The round's name.
   */
  readonly name: string;

  /**
   Whether the session has already handled this brief, which it has.
   */
  readonly handled: true;

  /**
   The line this brief gets.
   */
  readonly line: string;
};

/**
 A brief whose files are written: the prompt its run reads, the batch list of one entry that starts it, and the order it is held at
 when it waits on nothing.
 */
export type WrittenBrief = {
  /**
   The round's name.
   */
  readonly name: string;

  /**
   Whether the session has already handled this brief, which it has not.
   */
  readonly handled: false;

  /**
   The line this brief gets, which the command prints after it has written what the line names.
   */
  readonly line: string;

  /**
   The frame the prompt is written from.
   */
  readonly frame: RoundFrameName;

  /**
   The branch the round's work goes on.
   */
  readonly branch: string;

  /**
   The prompt's path under the runs folder.
   */
  readonly promptFile: string;

  /**
   The prompt the round reads.
   */
  readonly prompt: string;

  /**
   The batch list's path under the runs folder.
   */
  readonly batchFile: string;

  /**
   The one entry the batch list holds.
   */
  readonly entry: BatchEntry;

  /**
   The rounds this brief waits for, which are the rounds whose merges release it.
   */
  readonly waitsFor: readonly string[];

  /**
   The order the batch list is held at, which only a brief that waits on nothing takes.
   */
  readonly order?: number;
};

/**
 What one brief of a file becomes: the files written for it, or the line of a brief the session has already handled.
 */
export type PlannedBrief = HandledBrief | WrittenBrief;

/**
 What a whole file of briefs becomes: one planned brief per brief of the file, in its order, and the order the next held batch takes.
 */
export type PlanOfABriefsFile = {
  /**
   What each brief of the file becomes, in the file's order.
   */
  readonly briefs: readonly PlannedBrief[];

  /**
   The order the next held batch takes, which is the first order plus the briefs held before it.
   */
  readonly nextFreeOrder: number;
};

/**
 Reads what one brief becomes, when the session has not handled it yet.

 @param brief - the brief

 @param frame - the frame its prompt is written from

 @param order - the order its batch list is held at, or nothing when it waits for another round

 @param request - the folders and the day the prompt and the batch list are named from, and the provider and model the entry names

 @returns the prompt, the batch list's entry, the two paths and the line the brief gets

 @example
 ```ts
 const planned = writtenBriefOf({ brief, frame: 'read-only-round', request, });
 ```
 */
function writtenBriefOf({
  brief,
  frame,
  order,
  request,
}: {
  readonly brief: Brief;
  readonly frame: RoundFrameName;
  readonly order?: number;
  readonly request: {
    readonly runsFolder: string;
    readonly day: string;
    readonly provider: string;
    readonly model: string;
    readonly checkoutFolder: string;
    readonly home: string;
  };
}): PlannedBrief {
  /**
   The branch the round's work goes on, which is the brief's branch type and its name.
   */
  const branch = `${brief.branchType}/${brief.name}`;
  /**
   The prompt's path, which the batch entry names as well.
   */
  const promptFileName = `${brief.name}-prompt.md`;
  /**
   The prompt's path under the runs folder.
   */
  const promptFile = join(
    request.runsFolder,
    promptFileName,
  );
  /**
   The batch list's path, whose day is the day the command runs on and never a day typed into a name.
   */
  const batchFile = join(
    request.runsFolder,
    batchListNameOf({
      day: request.day,
      batch: brief.name,
    },),
  );
  return {
    name: brief.name,
    handled: false,
    frame,
    branch,
    promptFile,
    prompt: promptFromFrame({
      frame,
      title: brief.title,
      name: brief.name,
      branch,
      body: brief.body,
      report: brief.report,
      checkoutFolder: request.checkoutFolder,
      home: request.home,
    },),
    batchFile,
    entry: entryOfARound({
      name: brief.name,
      branch,
      prompt: promptFileName,
      provider: request.provider,
      model: request.model,
    },),
    ...((order === undefined) ? {} : { order, }),
    waitsFor: brief.waitsFor,
    line: (order === undefined)
      ? `${brief.name}: prompt ${promptFile}, batch list ${batchFile}, written and not held: it waits for ${brief.waitsFor
        .join(', ',)}`
      : `${brief.name}: prompt ${promptFile}, batch list ${batchFile}, held at order ${String(order,)} as ${String(order,)}-${brief.name}`,
  };
}

/**
 Reads how many briefs of a file before one place are held, which is the number of orders they have taken.

 @param briefs - the briefs of the file, in its order

 @param index - the place the count stops before

 @param alreadyHandled - the rounds whose briefs the session has already handled

 @returns how many of the briefs before that place are held

 @example
 ```ts
 const before = heldBefore({ briefs, index: 2, alreadyHandled: [], });
 ```
 */
function heldBefore({
  briefs,
  index,
  alreadyHandled,
}: {
  readonly briefs: readonly Brief[];
  readonly index: number;
  readonly alreadyHandled: readonly string[];
}): number {
  return briefs.slice(
    0,
    index,
  )
    .filter(function isHeld(brief,) {
      return (brief.waitsFor
        .length
        === 0) && (!alreadyHandled.includes(brief.name,));
    },)
    .length;
}

/**
 Reads what a whole file of briefs becomes.

 @param briefs - the briefs of the file, in its order, every one of which passed its checks

 @param firstOrder - the order the first brief that waits on nothing is held at

 @param frameForADriverHost - the frame the caller named for the file's `driver-host` briefs

 @param alreadyHandled - the rounds whose briefs the session has already written and held

 @param runsFolder - the folder the prompts and the batch lists are written in

 @param day - the day the command runs on, which the batch lists are named for

 @param provider - the provider the entries name, or empty text for the virtual writer's

 @param model - the model the entries name

 @param checkoutFolder - the repository's folder, which each prompt's worktree path is read from

 @param home - the account's home folder, which each prompt's scratch folder is read from

 @returns what each brief becomes, in the file's order, and the order the next held batch takes

 @throws RoundFrameError when a `driver-host` brief is read and the caller named no frame

 @example
 ```ts
 const plan = planOfABriefsFile({ briefs, firstOrder: 98, runsFolder: '/runs', day: '2026-12-02', ... });
 ```
 */
export function planOfABriefsFile({
  briefs,
  firstOrder,
  frameForADriverHost,
  alreadyHandled,
  runsFolder,
  day,
  provider = '',
  model = '',
  checkoutFolder,
  home,
}: {
  readonly briefs: readonly Brief[];
  readonly firstOrder: number;
  readonly frameForADriverHost?: RoundFrameName;
  readonly alreadyHandled: readonly string[];
  readonly runsFolder: string;
  readonly day: string;
  readonly provider?: string;
  readonly model?: string;
  readonly checkoutFolder: string;
  readonly home: string;
}): PlanOfABriefsFile {
  /**
   The folders and the day every brief's prompt and batch list are named from.
   */
  const request = {
    runsFolder,
    day,
    provider,
    model,
    checkoutFolder,
    home,
  };
  /**
   What each brief of the file becomes, in its order.
   */
  const planned = briefs.map(function plannedBrief(
    brief,
    index,
  ): PlannedBrief {
    if (alreadyHandled.includes(brief.name,)) {
      return {
        name: brief.name,
        handled: true,
        line: `${brief.name}: the session has already handled it, so nothing is written for it`,
      };
    }
    /**
     The order this brief takes, which only a brief that waits on nothing takes: the first order plus the briefs of the file that
     took one before it.
     */
    const order = (brief.waitsFor
      .length
      === 0) ? firstOrder + heldBefore({
        briefs,
        index,
        alreadyHandled,
      },) : undefined;
    return writtenBriefOf({
      brief,
      frame: frameOfAKind({
        kind: brief.kind,
        ...((frameForADriverHost === undefined) ? {} : { frameForADriverHost, }),
      },),
      ...((order === undefined) ? {} : { order, }),
      request,
    },);
  },);
  return {
    briefs: planned,
    nextFreeOrder: firstOrder + heldBefore({
      briefs,
      index: briefs.length,
      alreadyHandled,
    },),
  };
}
