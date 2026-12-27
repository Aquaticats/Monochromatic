/**
 The base's making record on the Mac: a host note written before anything of a
 base stands, cleaned by the creator that needs the base when its writer died,
 waited for while another process on this computer still makes it, and never
 judged dead when another computer wrote it.

 @module
 */

import { caughtValueText, } from '@monochromatic-dev/caught-value-core/ts';
import { setTimeout as delay, } from 'node:timers/promises';

import { computerMark, } from '../computer-mark.ts';
import {
  holdWaitMs,
  holderIsAliveHere,
  readHostNotes,
  readHostText,
  removeHostNote,
  type HostNote,
} from '../hosts/index.ts';
import { utmBaseFolder, } from './config.ts';
import { endUtmMachine, } from './utm-end.ts';
import { runMacScript, } from './utm-base-host-script.ts';
import { utmList, } from './utm-list.ts';
import {
  posixQuote,
  runUtmctl,
} from './utmctl.ts';

//region Constants

/**
 Name of the host note that records a base build on the Mac.
 */
export const BASE_NOTE_NAME = 'base';

/**
 Name of the base's finished record inside its folder.
 */
export const BASE_RECORD_FILE = 'base.json';

/**
 Name every kept UTM base bundle carries in UTM's list.
 */
export const UTM_BASE_DISPLAY_NAME = 'mvm-base';

/**
 Pause between looks at a live base build's note, in milliseconds.
 */
const BASE_MAKING_POLL_MS = 1_000;

//endregion Constants

//region Types

/**
 What the base record on the Mac holds.
 */
export type UtmBaseRecord = {
  readonly state: 'ready';
  readonly uuid: string;
  readonly folder: string;
  readonly bundle: string;
  readonly imageSha256: string;
  readonly efiSourceSha256: string;
  readonly qemuImgSourceSha256: string;
  readonly recipeDigest: string;
  readonly madeAt: string;
};

/**
 Sentinel returned when no finished base record stands.
 */
export const NO_READY_BASE: unique symbol = Symbol('returned when no finished base record stands');

/**
 Answer of settling what earlier base work left on the Mac.
 */
export type BaseSettlement =
  | {
    readonly kind: 'ready';
    readonly record: UtmBaseRecord;
  }
    | {
      readonly kind: 'build';
    };

/**
 What ending one base build attempt proved.
 */
export type BaseEndOutcome =
  | { readonly gone: true; }
    | {
      readonly gone: false;
      readonly left: string;
    };

/**
 Whether a parsed value is a base record written by a finished base build.

 @param value - parsed value

 @returns whether it is a base record
 */
function isUtmBaseRecord(value: unknown,): value is UtmBaseRecord {
  if (((typeof value) !== 'object') || (value === null))
    return false;
  return ('state' in value) && (value.state === 'ready')
    && ('bundle' in value)
    && ((typeof value.bundle) === 'string')
    && ('uuid' in value)
    && ((typeof value.uuid) === 'string')
    && ('recipeDigest' in value)
    && ((typeof value.recipeDigest) === 'string')
    && ('madeAt' in value)
    && ((typeof value.madeAt) === 'string');
}

//endregion Types

//region Reading

/**
 Whether a path is a folder on the Mac.

 @param alias - SSH alias of the Mac

 @param path - path to check

 @returns whether it stands there
 */
async function pathStands({
  alias,
  path,
}: {
  readonly alias: string;
  readonly path: string;
},): Promise<boolean> {
  return (await runMacScript({
    alias,
    script: `if [ -e ${posixQuote(path,)} ]; then printf YES; else printf NO; fi`,
  },)).trim()
    === 'YES';
}

/**
 Reads the finished base record, answering the absent sentinel when it is
 missing, damaged or its bundle is gone.

 @param alias - SSH alias of the Mac

 @param folder - base folder on the Mac

 @param bundle - base bundle path

 @returns the record, or {@link NO_READY_BASE} when no finished base stands
 */
export async function readReadyBaseRecord({
  alias,
  bundle,
  folder,
}: {
  readonly alias: string;
  readonly bundle: string;
  readonly folder: string;
},): Promise<UtmBaseRecord | typeof NO_READY_BASE> {
  /**
   Record text on the Mac.
   */
  const text = await readHostText({
    alias,
    os: 'macos',
    path: `${folder}/${BASE_RECORD_FILE}`,
  },);
  if (text.trim() === '')
    return NO_READY_BASE;
  /**
   Parsed record value, absent when the text is damaged.
   */
  const parsed: unknown = (function parse(): unknown {
    try {
      return JSON.parse(text,);
    }
    catch (error: unknown) {
      // A half-written record is no finished base; its maker record still names what to clean.
      if (!Error.isError(error,))
        throw error;
      return NO_READY_BASE;
    }
  })();
  if (!isUtmBaseRecord(parsed,))
    return NO_READY_BASE;
  if (!await pathStands({
    alias,
    path: bundle,
  },))
    return NO_READY_BASE;
  return parsed;
}

//endregion Reading

//region Rows

/**
 Removes every UTM list row named as the base, so a replaced or damaged base
 leaves no row that stops UTM from registering its replacement.

 @param alias - SSH alias of the Mac

 @throws Error when UTM's list or delete refuses
 */
export async function deleteBaseRows({ alias, }: { readonly alias: string; },): Promise<void> {
  /**
   Rows UTM lists.
   */
  const rows = await utmList({ alias, },);
  for (const row of rows) {
    if (row.name !== UTM_BASE_DISPLAY_NAME)
      continue;
    // UTM's delete refuses a row whose bundle folder was removed, so stand the folder back up first.
    // oxlint-disable-next-line no-await-in-loop -- one stale base row deleted at a time
    await runMacScript({
      alias,
      script: `mkdir -p ${posixQuote(`${utmBaseFolder()}/base/mvm-base.utm`,)}`,
    },);
    // oxlint-disable-next-line no-await-in-loop -- one stale base row deleted at a time
    const deleted = await runUtmctl({
      alias,
      args: [
        'delete',
        row.uuid,
      ],
    },);
    if (deleted.status !== 0) {
      throw new Error(`deleting the stale base row ${row.uuid} in UTM failed: ${deleted.stderr
        .trim() || deleted.stdout
        .trim() || 'no output'}`,);
    }
  }
}

//endregion Rows

//region Maker identity

/**
 Whether a note's writer still lives on this computer, judged by process number
 and start time when the note carries one.

 @param note - host note to judge

 @param computer - this computer's mark

 @returns whether the writing process still stands here
 */
async function noteWriterIsAliveHere({
  computer,
  note,
}: {
  readonly computer: string;
  readonly note: HostNote;
},): Promise<boolean> {
  if (note.computer !== computer)
    return true;
  return await holderIsAliveHere({
    computer,
    record: {
      attempt: note.attempt,
      computer: note.computer,
      createdAt: Number.isFinite(Date.parse(note.createdAt,),)
        ? Date.parse(note.createdAt,)
        : 0,
      pid: note.pid,
      processStart: note.processStart ?? '',
    },
  },);
}

/**
 Refuses to judge another computer's build dead, naming whose build it is.

 @param alias - SSH alias of the Mac

 @param note - note another computer wrote

 @returns error naming the building process, computer and time

 @throws Error always
 */
function anotherComputerBuild({
  alias,
  note,
}: {
  readonly alias: string;
  readonly note: HostNote;
},): Error {
  return new Error(`the base on host ${alias} is being built by process ${String(note.pid,)} on computer ${note.computer} since ${note.createdAt}; this computer does not judge another computer's build dead and leaves it alone`,);
}

//endregion Maker identity

//region Waiting and ending

/**
 Waits for a live builder on this computer until it finishes or its note leaves,
 never ending it; refuses after the wait bound naming whose build holds the base.

 @param alias - SSH alias of the Mac

 @param computer - this computer's mark

 @param folder - base folder on the Mac

 @param note - the living builder's note

 @throws Error when the wait ends or the note changes computer
 */
async function waitForLiveBuilder({
  alias,
  computer,
  folder,
  note,
}: {
  readonly alias: string;
  readonly computer: string;
  readonly folder: string;
  readonly note: HostNote;
},): Promise<void> {
  /**
   Longest this wait lasts.
   */
  const waitMs = holdWaitMs();
  /**
   When this wait began.
   */
  const startedAt = Date.now();
  while ((Date.now() - startedAt) < waitMs) {
    // oxlint-disable-next-line no-await-in-loop -- wait between looks at the living builder
    await delay(Math.min(
      BASE_MAKING_POLL_MS,
      waitMs - (Date.now() - startedAt),
    ),);
    /**
     Notes standing after the wait step.
     */
    // oxlint-disable-next-line no-await-in-loop -- one read per wait step
    const notes = await readHostNotes({
      alias,
      os: 'macos',
    },);
    /**
     The same build's note, when it still stands.
     */
    const current = notes.find(function sameBuild(entry,) {
      return (entry.attempt === note.attempt) && (entry.folder === folder);
    },);
    if (current === undefined)
      return;
    if (current.computer !== computer)
      throw anotherComputerBuild({
        alias,
        note: current,
      },);
    // oxlint-disable-next-line no-await-in-loop -- judge liveness of the note just read
    if (!await noteWriterIsAliveHere({
      computer,
      note: current,
    },))
      return;
  }
  throw new Error(`the base on host ${alias} is still being built by process ${String(note.pid,)} on computer ${note.computer} since ${note.createdAt}; waited ${String(waitMs,)} ms and did not end it`,);
}

/**
 Ends one base build's machine by its recorded UUID, removes its folder and its
 note, and reports what is left when anything remains.

 @param alias - SSH alias of the Mac

 @param note - base note whose identity is ended

 @returns proof nothing remains, or what is left

 @example
 ```ts
 const outcome = await endBaseBuild({ alias: 'm1', note });
 ```
 */
export async function endBaseBuild({
  alias,
  note,
}: {
  readonly alias: string;
  readonly note: HostNote;
},): Promise<BaseEndOutcome> {
  try {
    /**
     What ending the note's machine and folder proved.
     */
    const outcome = await endUtmMachine({
      alias,
      note,
      os: 'macos',
    },);
    if (!outcome.gone) {
      return {
        gone: false,
        left: outcome.left,
      };
    }
    await removeHostNote({
      alias,
      attempt: note.attempt,
      name: note.name,
      os: 'macos',
    },);
    return { gone: true, };
  }
  catch (error: unknown) {
    return {
      gone: false,
      left: caughtValueText(error,),
    };
  }
}

//endregion Waiting and ending

//region Settling earlier work

/**
 Sentinel returned when a live builder was waited for and the record must be
 judged again.
 */
const SETTLE_AGAIN: unique symbol = Symbol('returned when the base record must be read again after a builder finished');

/**
 One settling pass over the base record on the Mac.

 @param alias - SSH alias of the Mac

 @param bundle - base bundle path

 @param computer - this computer's mark

 @param folder - base folder on the Mac

 @returns the finished base, that a new build may start, or that a live
 builder finished and the record must be read again
 */
async function settleBaseOnce({
  alias,
  bundle,
  computer,
  folder,
}: {
  readonly alias: string;
  readonly bundle: string;
  readonly computer: string;
  readonly folder: string;
},): Promise<BaseSettlement | typeof SETTLE_AGAIN> {
  /**
   Notes standing on the Mac.
   */
  const notes = await readHostNotes({
    alias,
    os: 'macos',
  },);
  /**
   The base's own making note, when one stands.
   */
  const baseNote = notes.find(function baseFolder(entry,) {
    return entry.folder === folder;
  },);
  if (baseNote !== undefined) {
    if (baseNote.computer !== computer)
      throw anotherComputerBuild({
        alias,
        note: baseNote,
      },);
    if (await noteWriterIsAliveHere({
      computer,
      note: baseNote,
    },)) {
      await waitForLiveBuilder({
        alias,
        computer,
        folder,
        note: baseNote,
      },);
      return SETTLE_AGAIN;
    }
    /**
     What ending the dead build proved.
     */
    const outcome = await endBaseBuild({
      alias,
      note: baseNote,
    },);
    if (!outcome.gone) {
      throw new Error(`the unfinished base record on host ${alias} for machine ${baseNote.machineId ?? 'unrecorded'} could not be ended: ${outcome.left}; the base record stays`,);
    }
    return { kind: 'build', };
  }
  /**
   Finished base record, when one stands.
   */
  const ready = await readReadyBaseRecord({
    alias,
    bundle,
    folder,
  },);
  if (ready !== NO_READY_BASE)
    return {
      kind: 'ready',
      record: ready,
    };
  // No note stands; remove a leftover folder of an earlier failed or damaged build before making anew.
  await deleteBaseRows({ alias, },);
  await runMacScript({
    alias,
    script: `rm -rf -- ${posixQuote(folder,)}`,
  },);
  return { kind: 'build', };
}

/**
 Settles what earlier base work left on the Mac: returns a finished base whose
 making record is gone, waits for a living builder here, refuses another
 computer's build, or ends a dead build's machine and folder and removes its
 record so a fresh build can run.

 @param alias - SSH alias of the Mac

 @param bundle - base bundle path

 @param folder - base folder on the Mac

 @returns the finished base, or that a new build may start

 @throws Error when another computer's build stands, a live build outlasts the
 wait, or a dead build's remains cannot be proved gone

 @example
 ```ts
 const settled = await settleBaseRecord({ alias: 'm1', bundle, folder });
 ```
 */
export async function settleBaseRecord({
  alias,
  bundle,
  folder,
}: {
  readonly alias: string;
  readonly bundle: string;
  readonly folder: string;
},): Promise<BaseSettlement> {
  /**
   This computer's mark.
   */
  const computer = await computerMark();
  /**
   One pass over the record.
   */
  const settled = await settleBaseOnce({
    alias,
    bundle,
    computer,
    folder,
  },);
  if (settled !== SETTLE_AGAIN)
    return settled;
  return await settleBaseRecord({
    alias,
    bundle,
    folder,
  },);
}

//endregion Settling earlier work
