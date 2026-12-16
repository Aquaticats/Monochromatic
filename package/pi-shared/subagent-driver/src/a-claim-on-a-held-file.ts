/**
 The claim one pass takes on a held file before it starts that batch, and what a pass answers a claim it meets.

 A pass reads the queue, asks the gate and starts what it took, and two passes given one waiting folder read that queue at the same
 time: nothing between the listing and the rename of a started batch's file held a held file against another pass, so both passes
 took the same head and started one batch twice. The claim closes that window. It is one file per held file, made by the one call the
 file system lets name a path once, and it names the process that holds it, so a pass that meets a claim can tell a working holder
 from one that ended without finishing: a claim whose holder has gone is taken again, in one line that says so.

 The claim's name is dotted, in the waiting folder beside the held file, which is the name a pass skips when it reads the queue. It
 never moves the held file, so a pass killed while it holds a claim leaves the entry exactly where it was, and the pass that follows
 finds the claim, says its holder is gone and starts the batch. A claim this pass cannot read is not one it may take: two passes
 starting one entry is the harm the claim is for, and one entry waiting a pass longer is not.

 The claim's content is its holder's process number, one space, and the tick the kernel started that process at, which tells the
 holder from a later process the kernel gave the same number.

 The project's rule on concurrency decides the shape (`AGENTS.md`, rule `NLK`): no lock, one owner per item, and the file system's own
 one-name-once create is what gives one holder. Breaking a dead holder's claim is logged, which is the recorded adoption for the queue
 of runs (`doc/decision/cli-git-wrapper-owner-answers-2026-11-15-to-2026-11-16.md`).

 @module
 */

import {
  link,
  rm,
  writeFile,
} from 'node:fs/promises';
import { join, } from 'node:path';
import { errorCodeOf, } from './error-code-of.ts';
import { isDigitsOnly, } from './text-of-an-option.ts';
import { textOfAFile, } from './text-of-a-file.ts';

//region Constants

/**
 The character a claim's name begins with, which no pass reads as a held file.
 */
const DOTTED = '.';

/**
 What a claim's name ends with, after the held file's own name.
 */
const CLAIM_SUFFIX = '.claim';

/**
 The folder the kernel keeps its record of one process in.
 */
const PROCESS_FOLDER = '/proc';

/**
 The kernel's record of one process, whose second field is the program's name in parentheses and whose twenty-second is the tick the
 kernel started it at.
 */
const STAT_RECORD = 'stat';

/**
 The kernel's record of this process, which the claim names as its holder.
 */
const SELF_RECORD = join(
  PROCESS_FOLDER,
  'self',
  STAT_RECORD,
);

/**
 Where the tick a process started at sits among the fields of a `/proc/<pid>/stat` line that follow the program's name: `starttime`
 is field 22 of the line, which `proc(5)` numbers from the process number and the name, so it is the twentieth field after the name.
 */
const START_TICK_FIELD_AFTER_THE_NAME = 19;

/**
 What the name a claim's holder is written under before the claim is named begins with, which no pass reads.
 */
const WRITING_SUFFIX = '.writing.';

/**
 The code the file system gives a path another process has already made, which is the claim being somebody else's.
 */
const ALREADY_MADE_CODE = 'EEXIST';

//endregion Constants

//region What a claim holds

/**
 The process that holds a claim: its number, and the tick the kernel started it at, which tells it from a later process the kernel
 gave the same number.
 */
export type ClaimHolder = {
  /**
   The process number.
   */
  readonly pid: number;

  /**
   The tick the kernel started that process at.
   */
  readonly started: number;
};

/**
 A claim this pass holds, which it gives back when its start has returned however that start ended.
 */
export type HeldFileClaim = {
  /**
   The claim's file.
   */
  readonly path: string;

  /**
   Removes the claim.
   */
  [Symbol.asyncDispose]: () => Promise<void>;
};

/**
 What reading a claim's file said: the process it names, or why the file is no claim.
 */
export type ClaimHolderInFile =
  | {
    /**
     The process the claim names.
     */
    readonly read: ClaimHolder;
  }
    | {
    /**
     Why the file is no claim: the reading's own words.
     */
      readonly unreadable: string;
    };

/**
 What one pass's attempt to claim a held file came to.
 */
export type ClaimAttempt =
  | {
    /**
     The claim this pass made, or took again from a holder that had gone, and now holds.
     */
    readonly kind: 'taken';

    /**
     The claim.
     */
    readonly claim: HeldFileClaim;

    /**
     The process the claim named before this pass took it again, when it did.
     */
    readonly tookOverFrom?: ClaimHolder;
  }
    | {
    /**
     A claim another pass holds, whose entry this pass starts nothing for.
     */
      readonly kind: 'held';

    /**
     The process the claim names.
     */
      readonly holder: ClaimHolder;

    /**
     Why this pass could not check that process, when it could not.
     */
      readonly why?: string;
    }
    | {
    /**
     A claim this pass could not read, which is not a claim it may take.
     */
      readonly kind: 'unreadable';

    /**
     The claim's file.
     */
      readonly path: string;

    /**
     Why the file is no claim: the reading's own words.
     */
      readonly why: string;
    };

/**
 What reading one process's record under `/proc` said about whether it is still there.
 */
export type HolderLiveness =
  | {
    /**
     The process is the one the claim names.
     */
    readonly state: 'there';
  }
    | {
    /**
     No process of that number is there, or the number now names a later process.
     */
      readonly state: 'gone';
    }
    | {
    /**
     The record of that process could not be read, so this pass cannot tell.
     */
      readonly state: 'unknown';

    /**
     Why the record could not be read.
     */
      readonly why: string;
    };

/**
 How a pass asks whether the process a claim names is still there, which a test replaces.
 */
export type LivenessReader = (holder: ClaimHolder) => Promise<HolderLiveness>;

/**
 A claim this package could not make, read or give back.
 */
export class ClaimOfAHeldFileError extends Error {
  /**
   The name printed with the message.
   */
  override readonly name = 'ClaimOfAHeldFileError';
}

//endregion What a claim holds

//region Reading a process's record, and a claim's

/**
 The file one held file is claimed by: a dotted name in the waiting folder, which a pass reading the queue skips.

 @param folder - the waiting folder

 @param file - the held file's name in it

 @returns the claim's path

 @example
 ```ts
 const path = claimFileOfHeldFile({ folder: '/w', file: '98-a-round' },);
 ```
 */
export function claimFileOfHeldFile({
  folder,
  file,
}: {
  readonly folder: string;
  readonly file: string;
}): string {
  return join(
    folder,
    `${DOTTED}${file}${CLAIM_SUFFIX}`,
  );
}

/**
 Reads the tick a `/proc/<pid>/stat` line says the kernel started that process at.

 The program's name is in parentheses and may hold a space or a closing parenthesis of its own, so the fields begin after the last
 closing parenthesis, and `starttime` is the twentieth of them.

 @param stat - the record's whole line

 @returns the tick in the `started` field, or an object naming none when the line holds no such field

 @example
 ```ts
 const { started } = startTickInAProcessRecord({ stat: await readFile('/proc/self/stat', 'utf8') },);
 ```
 */
export function startTickInAProcessRecord({ stat, }: { readonly stat: string },): { readonly started?: number } {
  /**
   Where the program's name ends, which is the last closing parenthesis of the line.
   */
  const nameEnds = stat.lastIndexOf(')',);
  if (nameEnds === (-1)) {
    return {};
  }
  /**
   The tick the kernel started the process at, as the line writes it.
   */
  const written = stat.slice(nameEnds + 1,)
    .trim()
    .split(' ',)[START_TICK_FIELD_AFTER_THE_NAME];
  if ((written === undefined) || (!isDigitsOnly(written,))) {
    return {};
  }
  return { started: Number(written,), };
}

/**
 Reads whether the process a claim names is still there, by the tick the kernel started it at.

 A process whose record is not there has gone, and one whose start tick is another process's is a number the kernel gave twice. A
 record this account may not read is neither: the claim's holders are this account's own passes, so a record that cannot be read is
 a holder this pass cannot prove, and it takes no claim on that.

 @param pid - the process number the claim names

 @param started - the tick the claim says that process started at

 @returns whether it is still there, and why a record could not be read

 @example
 ```ts
 const answer = await aProcessIsThere({ pid: holder.pid, started: holder.started },);
 ```
 */
export async function aProcessIsThere({
  pid,
  started,
}: ClaimHolder,): Promise<HolderLiveness> {
  /**
   The kernel's record of that process.
   */
  const record = await textOfAFile({ path: join(
    PROCESS_FOLDER,
    String(pid,),
    STAT_RECORD,
  ), },);
  if (record.missing === true) {
    return { state: 'gone', };
  }
  if (record.text === undefined) {
    return {
      state: 'unknown',
      why: record.problem ?? 'its record could not be read',
    };
  }
  /**
   The tick the kernel started that process at.
   */
  const { started: recorded, } = startTickInAProcessRecord({ stat: record.text, },);
  if (recorded === undefined) {
    return {
      state: 'unknown',
      why: `the record of the process ${String(pid,)} holds no start tick`,
    };
  }
  return (recorded === started) ? { state: 'there', } : { state: 'gone', };
}

/**
 Reads the process a claim's file names, or the reason its content is no claim.

 @param path - the claim's file

 @returns the process the claim names, or why the file could not be read as one

 @example
 ```ts
 const read = await holderInAClaim({ path: '/w/.98-a.claim' },);
 ```
 */
export async function holderInAClaim({ path, }: { readonly path: string },): Promise<ClaimHolderInFile> {
  /**
   The claim's content.
   */
  const shown = await textOfAFile({ path, },);
  if (shown.text === undefined) {
    return {
      unreadable: (shown.missing === true)
        ? 'no claim of that name is there any more'
        : (shown.problem ?? 'its file could not be read'),
    };
  }
  /**
   The two numbers the claim's content is, as the file writes them.
   */
  const [pidShown, startedShown, ...extra] = shown.text
    .trim()
    .split(' ',);
  if (
    (pidShown === undefined)
      || (startedShown === undefined)
      || (extra.length > 0)
      || (!isDigitsOnly(pidShown,))
      || (!isDigitsOnly(startedShown,))
  ) {
    return { unreadable: 'its content names no process number and start tick', };
  }
  return {
    read: {
      pid: Number(pidShown,),
      started: Number(startedShown,),
    },
  };
}

//endregion Reading a process's record, and a claim's

//region Taking and giving back a claim

/**
 Reads this pass as a claim's holder: its process number, and the tick the kernel started it at.

 @returns this process as a holder

 @throws ClaimOfAHeldFileError when the kernel's record of this process holds no start tick

 @example
 ```ts
 const holder = await holderOfThisProcess();
 ```
 */
export async function holderOfThisProcess(): Promise<ClaimHolder> {
  /**
   The kernel's record of this process.
   */
  const stat = await textOfAFile({ path: SELF_RECORD, },);
  /**
   The tick the kernel started this process at.
   */
  const { started, } = startTickInAProcessRecord({ stat: stat.text ?? '', },);
  if (started === undefined) {
    throw new ClaimOfAHeldFileError(
      `the kernel's record of this process, ${SELF_RECORD}, holds no start tick, so this pass cannot say which process it is`,
    );
  }
  return {
    pid: process.pid,
    started,
  };
}

/**
 Makes this pass's claim, or says another process has already made it.

 The claim's name is a hard link to a file that already holds the holder, which is the one call the file system lets name a path only
 when nothing holds it: the name is whole the instant it exists, so a pass killed in that instant leaves no claim at all or one that
 names its holder, never one that names nobody and blocks every pass after it. Of two passes that make the name at the same instant,
one reads the file as its own and the other reads that name as taken.

 @param path - the claim's file

 @param holder - the process the claim names

 @returns whether this pass made it

 @throws ClaimOfAHeldFileError when the file system refused for any reason but a name already taken
 */
async function madeAClaim({
  path,
  holder,
}: {
  readonly path: string;
  readonly holder: ClaimHolder;
},): Promise<boolean> {
  /**
   The name this pass writes its holder under first, which no pass reads.
   */
  const writing = `${path}${WRITING_SUFFIX}${String(process.pid,)}`;
  await writeFile(
    writing,
    `${String(holder.pid,)} ${String(holder.started,)}\n`,
    'utf8',
  );
  /**
   Whether the file system gave this pass the claim's name.
   */
  const taken = await linkedOrRefused({
    writing,
    path,
  },);
  // The name this pass wrote first has no reader once the claim is made, and it is given back either way: a claim that was somebody
  // else's leaves this pass nothing to hold.
  await rm(
    writing,
    { force: true, },
  );
  return taken;
}

/**
 Names a claim by linking the file that already holds its holder, or says the name is taken.

 @param writing - the file that holds this pass's holder

 @param path - the claim's file

 @returns whether this pass made the name

 @throws ClaimOfAHeldFileError when the file system refused for any reason but a name already taken
 */
async function linkedOrRefused({
  writing,
  path,
}: {
  readonly writing: string;
  readonly path: string;
},): Promise<boolean> {
  try {
    await link(
      writing,
      path,
    );
    return true;
  }
  catch (error) {
    if (errorCodeOf(error,) === ALREADY_MADE_CODE) {
      return false;
    }
    throw new ClaimOfAHeldFileError(
      `the claim ${path} could not be made: ${String(error,)}`,
    );
  }
}

/**
 Claims one held file for this pass, or says why this pass starts nothing for it.

 @param folder - the waiting folder the held file is in

 @param file - the held file's name in it

 @param holder - this pass as a claim's holder

 @param theProcessIsThere - how a pass asks whether a process a claim names is still there

 @returns the claim this pass holds, the claim another pass holds, or why a claim could not be read

 @throws ClaimOfAHeldFileError when the claim could not be made for a reason other than a name already taken

 @example
 ```ts
 const attempt = await claimAHeldFile({ folder: '/w', file: '98-a', holder, theProcessIsThere: aProcessIsThere },);
 ```
 */
export async function claimAHeldFile({
  folder,
  file,
  holder,
  theProcessIsThere,
}: {
  readonly folder: string;
  readonly file: string;
  readonly holder: ClaimHolder;
  readonly theProcessIsThere: LivenessReader;
},): Promise<ClaimAttempt> {
  /**
   The claim's file.
   */
  const path = claimFileOfHeldFile({
    folder,
    file,
  },);
  /**
   The claim this pass holds, or nothing while it holds none.
   */
  const claim: HeldFileClaim = {
    path,
    [Symbol.asyncDispose]: async function giveTheClaimBack(): Promise<void> {
      await releaseTheClaim({ path, },);
    },
  };
  if (await madeAClaim({
    path,
    holder,
  },)) {
    return {
      kind: 'taken',
      claim,
    };
  }
  /**
   The process the claim names, which is one this pass now has to weigh.
   */
  const named = await holderInAClaim({ path, },);
  if ('unreadable' in named) {
    return {
      kind: 'unreadable',
      path,
      why: named.unreadable,
    };
  }
  /**
   Whether that process is still there.
   */
  const liveness = await theProcessIsThere(named.read,);
  if (liveness.state === 'unknown') {
    return {
      kind: 'held',
      holder: named.read,
      why: liveness.why,
    };
  }
  if (liveness.state === 'there') {
    return {
      kind: 'held',
      holder: named.read,
    };
  }
  // The holder has gone, so the claim is given back and made again: a pass killed between its claim and its start leaves exactly
  // that, and the entry it held is the one this pass now takes.
  await rm(
    path,
    { force: true, },
  );
  if (await madeAClaim({
    path,
    holder,
  },)) {
    return {
      kind: 'taken',
      claim,
      tookOverFrom: named.read,
    };
  }
  // Another pass's link named the claim first, so the entry is that pass's and this pass starts nothing for it. The file system's
  // one-name-once create decides between two links and nothing more: a pass that removed the dead claim and then linked is undone by a
  // pass whose own removal lands after that link, so the take-over above and below can leave both passes holding the entry, and the
  // pool gate then refuses the second start as already running.
  /**
   The process the claim names now.
   */
  const taken = await holderInAClaim({ path, },);
  if ('unreadable' in taken) {
    return {
      kind: 'unreadable',
      path,
      why: taken.unreadable,
    };
  }
  return {
    kind: 'held',
    holder: taken.read,
  };
}

/**
 Gives a claim back, which a pass does once its start has returned however that start ended.

 @param path - the claim's file

 @example
 ```ts
 await releaseTheClaim({ path: '/w/.98-a.claim' },);
 ```
 */
export async function releaseTheClaim({ path, }: { readonly path: string },): Promise<void> {
  await rm(
    path,
    { force: true, },
  );
}

//endregion Taking and giving back a claim

//region The lines a pass prints

/**
 Reads the line a pass prints when it takes again a claim whose holder has gone.

 @param file - the held file's name

 @param holder - the process the claim named before this pass took it

 @returns the line

 @example
 ```ts
 const line = claimTakenOverLineOf({ file: '98-a-round', holder: { pid: 12, started: 4_473 } },);
 ```
 */
export function claimTakenOverLineOf({
  file,
  holder,
}: {
  readonly file: string;
  readonly holder: ClaimHolder;
},): string {
  return `the claim on the held file ${file} named the process ${String(holder.pid,)}, which is gone, so this pass took it again`;
}

/**
 Reads the line a pass prints for a held file another pass is starting now.

 @param file - the held file's name

 @param holder - the process the claim names

 @returns the line

 @example
 ```ts
 const line = claimStillHeldLineOf({ file: '98-a-round', holder: { pid: 12, started: 4_473 } },);
 ```
 */
export function claimStillHeldLineOf({
  file,
  holder,
}: {
  readonly file: string;
  readonly holder: ClaimHolder;
},): string {
  return `the held file ${file} is claimed by the process ${String(holder.pid,)}, which is still running, so nothing is started for it this pass`;
}

/**
 Reads the line a pass prints for a held file whose claim names a process this pass could not look at.

 @param file - the held file's name

 @param holder - the process the claim names

 @param why - what the reading of that process answered

 @returns the line

 @example
 ```ts
 const line = claimHolderUnreadableLineOf({ file: '98-a-round', holder: { pid: 12, started: 4_473 }, why: 'EACCES' },);
 ```
 */
export function claimHolderUnreadableLineOf({
  file,
  holder,
  why,
}: {
  readonly file: string;
  readonly holder: ClaimHolder;
  readonly why: string;
},): string {
  return `the held file ${file} is claimed by the process ${String(holder.pid,)}, whose record could not be read (${why}), so nothing is started for it this pass: a claim whose holder cannot be checked is not one this pass may take`;
}

/**
 Reads the line a pass prints for a claim it could not read.

 @param file - the held file's name

 @param path - the claim's file

 @param why - why the file is no claim

 @returns the line

 @example
 ```ts
 const line = claimUnreadableLineOf({ file: '98-a-round', path: '/w/.98-a-round.claim', why: 'its content names no process number and start tick' },);
 ```
 */
export function claimUnreadableLineOf({
  file,
  path,
  why,
}: {
  readonly file: string;
  readonly path: string;
  readonly why: string;
},): string {
  return `the claim on the held file ${file} (${path}) could not be read (${why}), so nothing is started for it: a claim this pass cannot read is not one it may take`;
}

//endregion The lines a pass prints
