/**
 One maker at a time per host: a host is held while a machine is made on it, so
 two agents who ask together do not both get the last memory.

 The hold is a file in `mvm`'s own folder on the host. It is written under
 another name and then moved into place without replacing an existing file, so
 a reader never sees a half-written hold. A process that dies while holding
 leaves the file; the next maker reads that its process is gone and replaces it.

 @module
 */

import { randomUUID, } from 'node:crypto';

import { wait, } from '@monochromatic-dev/async-time-core/ts';

import { computerMark, } from '../computer-mark.ts';
import type { HostOs, } from './config.ts';
import {
  createHostFileExclusively,
  hostHoldPath,
  readHostText,
  removeHostFileIfMatches,
} from './host-files.ts';
import {
  holderIsAliveHere,
  holdRecordOf,
  NO_HOLDER,
  processStartOf,
  type DAMAGED_HOLD,
  type HoldRecord,
} from './host-hold-holder.ts';

//region Constants

/**
 Milliseconds between tries while another maker holds the host: one second is
 enough for a hold that lives for a whole machine's making.
 */
const HOLD_POLL_MS = 1_000;

/**
 Longest a second maker waits for the host before refusing, unless
 `MVM_HOST_HOLD_WAIT_MS` says otherwise.
 */
const DEFAULT_HOLD_WAIT_MS = 120_000;

/**
 Environment variable naming the milliseconds a second maker waits for a held
 host.
 */
export const HOST_HOLD_WAIT_ENV = 'MVM_HOST_HOLD_WAIT_MS';

//endregion Constants

//region Holder identity
// Holder records and liveness live in host-hold-holder.ts.
//endregion Holder identity

//region Wait

/**
 How long a second maker waits for a held host.

 @returns milliseconds

 @throws Error when the environment names no whole number above zero

 @example
 ```ts
 const ms = holdWaitMs(); // 120000 when nothing named another bound
 ```
 */
export function holdWaitMs(): number {
  /**
   Value the environment names, empty text when unset.
   */
  const value = process.env[HOST_HOLD_WAIT_ENV] ?? '';
  if (value === '')
    return DEFAULT_HOLD_WAIT_MS;
  /**
   The number the value names.
   */
  const ms = Number(value,);
  if ((!Number.isInteger(ms,)) || (ms <= 0)) {
    throw new Error(`${HOST_HOLD_WAIT_ENV} must be a whole number of milliseconds above zero`,);
  }
  return ms;
}

//endregion Wait

//region Taking and releasing

/**
 What one hold attempt found.
 */
/**
 What one hold attempt found when it took the hold.
 */
type HoldAttemptHeld = {
  readonly held: true;
  readonly text: string;
};

/**
 What one hold attempt found when another holder or no holder stood.
 */
type HoldAttemptBusy = {
  readonly held: false;
  readonly holder: HoldRecord | typeof DAMAGED_HOLD | typeof NO_HOLDER;
};

/**
 What one hold attempt found.
 */
type HoldAttempt = HoldAttemptHeld | HoldAttemptBusy;

/**
 Describes the standing holder and where its file lies.

 @param alias - SSH alias of the host

 @param os - host operating system

 @param holder - standing holder record, damaged marker, or absent

 @returns refusal sentence naming holder, computer, time and path

 @example
 ```ts
 holdRefusal({ alias: 'a-host', holder, os: 'macos' });
 ```
 */
function holdRefusal({
  alias,
  holder,
  os,
}: {
  readonly alias: string;
  readonly holder: HoldRecord | typeof DAMAGED_HOLD | typeof NO_HOLDER;
  readonly os: HostOs;
},): string {
  /**
   Path of the hold file.
   */
  const path = hostHoldPath(os,);
  if (((typeof holder) === 'symbol')) {
    return `host ${alias} is held by another maker; wait for that maker to finish, or stop it; hold file ${path}`;
  }
  return `host ${alias} is held by another maker: process ${String(holder.pid,)} on computer ${holder.computer} since ${new Date(holder.createdAt,).toISOString()} (attempt ${holder.attempt}); wait for that maker to finish, or stop it; hold file ${path}`;
}

/**
 Tries to take the host's hold once. A hold file whose holder is dead, or
 damaged by an older writer, is reclaimed.

 @param alias - SSH alias of the host

 @param os - host operating system

 @param computer - this computer's mark

 @returns held, or busy with the standing holder

 @example
 ```ts
 await tryHoldOnce({ alias: 'a-host', computer: 'c', os: 'macos' });
 ```
 */
async function tryHoldOnce({
  alias,
  computer,
  os,
}: {
  readonly alias: string;
  readonly computer: string;
  readonly os: HostOs;
},): Promise<HoldAttempt> {
  /**
   Path of this host's hold file.
   */
  const path = hostHoldPath(os,);
  /**
   This holder's record.
   */
  const record: HoldRecord = {
    attempt: randomUUID(),
    computer,
    createdAt: Date.now(),
    pid: process.pid,
    processStart: await processStartOf(process.pid,),
  };
  /**
   Text this holder would write.
   */
  const text = JSON.stringify(record,);
  if (await createHostFileExclusively({
    alias,
    os,
    path,
    text,
  },))
    return {
      held: true,
      text,
    };
  /**
   Text of the standing hold file.
   */
  const existing = await readHostText({
    alias,
    os,
    path,
  },);
  /**
   Standing holder, or the damaged marker.
   */
  const holder = holdRecordOf(existing,);
  if (((typeof holder) === 'symbol') || (!await holderIsAliveHere({
    computer,
    record: holder,
  },))) {
    await removeHostFileIfMatches({
      alias,
      os,
      path,
      text: existing,
    },);
    // Nobody holds the host now, so this look takes it: on a slow host the wait can be over before another look.
    if (await createHostFileExclusively({
      alias,
      os,
      path,
      text,
    },))
      return {
        held: true,
        text,
      };
    // Another maker was quicker; the next look reads which.
    return {
      held: false,
      holder: NO_HOLDER,
    };
  }
  return {
    held: false,
    holder,
  };
}

/**
 Waits the next poll turn if the previous try did not hold and time remains,
 then tries once more.

 @param alias - SSH alias of the host

 @param computer - this computer's mark

 @param next - previous try's answer

 @param os - host operating system

 @param startedAt - when the wait began

 @param waitMs - longest wait

 @returns the next try's answer

 @example
 ```ts
 await nextHoldAttempt({ alias: 'a-host', computer: 'c', next: first, os: 'macos', startedAt: 0, waitMs: 1000 });
 ```
 */
async function nextHoldAttempt({
  alias,
  computer,
  next,
  os,
  startedAt,
  waitMs,
}: {
  readonly alias: string;
  readonly computer: string;
  readonly next: Promise<HoldAttempt>;
  readonly os: HostOs;
  readonly startedAt: number;
  readonly waitMs: number;
},): Promise<HoldAttempt> {
  /**
   Previous try's answer.
   */
  const attempt = await next;
  if (attempt.held)
    return attempt;
  /**
   Remaining wait after the looks already taken.
   */
  const remaining = waitMs - (Date.now() - startedAt);
  if (remaining <= 0)
    return attempt;
  await wait(Math.min(
    HOLD_POLL_MS,
    remaining,
  ),);
  return await tryHoldOnce({
    alias,
    computer,
    os,
  },);
}

/**
 Waits for the host's hold in one loop and takes it, or refuses after the wait
 bound naming the holder and the hold file.

 @param alias - SSH alias of the host

 @param computer - this computer's mark

 @param os - host operating system

 @param waitMs - longest wait

 @returns the holder text written on the host

 @throws Error when another live maker keeps the host past the wait

 @example
 ```ts
 const text = await waitForHold({ alias: 'a-host', computer: 'c', os: 'macos', waitMs: 1000 });
 ```
 */
async function waitForHold({
  alias,
  computer,
  os,
  waitMs,
}: {
  readonly alias: string;
  readonly computer: string;
  readonly os: HostOs;
  readonly waitMs: number;
},): Promise<string> {
  /**
   When this wait began.
   */
  const startedAt = Date.now();
  /**
   How many one-second looks fit in the wait, with the first look taken now.
   */
  const turns = Math.max(
    1,
    Math.ceil(waitMs / HOLD_POLL_MS,),
  );
  /**
   First try.
   */
  const first = await tryHoldOnce({
    alias,
    computer,
    os,
  },);
  /**
   Last try after at most one look per second, iterated in order without
   recursion.
   */
  const turnsList = Array.from(
    { length: turns, },
    function turn(
      _,
      index,
    ) {
      return index;
    },
  );
  /**
   Last try after the looks, or the first try when none was needed.
   */
  const last = await turnsList.reduce(
    async function advance(previous,) {
      return await nextHoldAttempt({
        alias,
        computer,
        next: previous,
        os,
        startedAt,
        waitMs,
      },);
    },
    Promise.resolve(first,),
  );
  if (last.held)
    return last.text;
  throw new Error(holdRefusal({
    alias,
    holder: last.holder,
    os,
  },),);
}

/**
 Takes the host's hold, waiting for another maker to release it.

 @param alias - SSH alias of the host

 @param os - host operating system

 @param waitMs - longest wait for another maker

 @throws Error when another live maker keeps the host past the wait

 @example
 ```ts
 await acquireHostHold({ alias: 'a-host', os: 'macos' });
 ```
 */
export async function acquireHostHold({
  alias,
  os,
  waitMs = holdWaitMs(),
}: {
  readonly alias: string;
  readonly os: HostOs;
  readonly waitMs?: number;
},): Promise<void> {
  await waitForHold({
    alias,
    computer: await computerMark(),
    os,
    waitMs,
  },);
}

/**
 Releases the host's hold when this process took it.

 @param alias - SSH alias of the host

 @param os - host operating system

 @example
 ```ts
 await releaseHostHold({ alias: 'a-host', os: 'macos' });
 ```
 */
export async function releaseHostHold({
  alias,
  os,
}: {
  readonly alias: string;
  readonly os: HostOs;
},): Promise<void> {
  /**
   Path of this host's hold file.
   */
  const path = hostHoldPath(os,);
  /**
   Text of the standing hold file.
   */
  const existing = await readHostText({
    alias,
    os,
    path,
  },);
  if (existing === '')
    return;
  /**
   Standing holder, or the damaged marker.
   */
  const holder = holdRecordOf(existing,);
  /**
   This computer's mark.
   */
  const computer = await computerMark();
  if (((typeof holder) === 'symbol') || (holder.computer !== computer)
    || (holder.pid !== process.pid)) {
    return;
  }
  await removeHostFileIfMatches({
    alias,
    os,
    path,
    text: existing,
  },);
}

/**
 Runs work while holding the host, releasing the hold afterwards.

 @param alias - SSH alias of the host

 @param os - host operating system

 @param fn - work that makes a machine on the host

 @returns what the work answered

 @example
 ```ts
 const made = await withHostHold({ alias: 'a-host', fn: async () => makeIt(), os: 'macos' });
 ```
 */
export async function withHostHold<T>({
  alias,
  fn,
  os,
  waitMs,
}: {
  readonly alias: string;
  readonly fn: () => Promise<T>;
  readonly os: HostOs;
  readonly waitMs?: number;
},): Promise<T> {
  await acquireHostHold({
    alias,
    os,
    ...(waitMs === undefined ? {} : { waitMs, }),
  },);
  /**
   Releases the hold when this scope ends.
   */
  await using released = {
    async [Symbol.asyncDispose](): Promise<void> {
      await releaseHostHold({
        alias,
        os,
      },);
    },
  };
  return await fn();
}

//endregion Taking and releasing
