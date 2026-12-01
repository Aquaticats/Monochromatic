/**
 Waiting for accepted deletes to take their machines out of the project's listing.

 A delete OVHcloud accepts does not end the machine: the instance stays in the
 listing as `DELETING`, then as `DELETED`, and only then does the listing drop it,
 and a machine that is still listed is still billed. So a destroy returns only
 when a read of the listing says the machine is gone.

 A read the provider could not answer is not that answer: it says nothing about
 any machine, so this wait keeps the last state it read and reads again until its
 own deadline. Only a read the provider refused as a wrong request ends the wait
 at once, because no number of repeats mends a missing right or a signature the
 API will not accept.

 Which failed read may be sent again, one read as a wait gets it, and the sentence
 counting the reads that failed are `./repeatable-reads.ts`'s: every wait over
 provider state of this backend reads them the same way.

 @module
 */

import { wait, } from '@monochromatic-dev/async-time-core/ts';
import {
  tagged,
  type Logger,
} from '@monochromatic-dev/logger-core/ts';

import {
  OvhApiError,
} from './api.ts';
import { listInstances, } from './api-resources.ts';
import { POLL_INTERVAL_MS, } from './polling.ts';
import {
  failedReadsSentence,
  readForWait,
} from './repeatable-reads.ts';
import {
  type OvhInstance,
  INSTANCE_DELETED_STATUS,
} from './types.ts';

/**
 Logger root for mvm after removing the package log shim.

 @example
 ```ts
 const rl = tagged({ tag: someFunction.name, l, },);
 ```
 */
const l = tagged({ tag: 'mvm', },);

//region Constants

/**
 How long to wait for an accepted delete to take the machine out of the
 project's listing.

 Measured on 2026-11-28 against the one project: a delete OVHcloud accepted at
 11:40:42.648Z was listed as `DELETED` at 11:40:54.346Z, 11.7s later; one
 accepted at 11:52:45.307Z was still `DELETING` at 11:53:01.246Z, 15.9s later;
 and a probe of this round read the listing as absent 19.8s after its own
 accepted delete. Five minutes is more than an order of magnitude past every
 reading, equals the wait a create already gives for a machine to start, and
 costs one read of the project's listing every {@link POLL_INTERVAL_MS}.
 */
const DELETE_TIMEOUT_MS = 300_000;

//endregion Constants

//region Shapes

/**
 A machine a delete has been accepted for, and the name its messages use.
 */
export type DeletedInstance = {
  /**
   Instance identifier, the value the project's listing carries.
   */
  readonly id: string;
  /**
   VM name without the mvm- prefix, named in the messages.
   */
  readonly name: string;
};

/**
 One machine the project still lists after its delete was accepted, with the
 status the last read gave it.
 */
export type StillDeleting = {
  /**
   VM name without the mvm- prefix.
   */
  readonly name: string;
  /**
   Status the project's listing gave the machine at the last read.
   */
  readonly status: string;
};

//endregion Shapes

//region What the wait says at its bound

/**
 Says why a wait for accepted deletes gave up: the machines still listed and where
 each stood, every read of the listing that failed and with what, what the bill
 costs, and the two commands that answer it.

 A read the provider could not answer says nothing about the machine, so the
 message names the machines no read answered for and gives the status the last
 answering read gave. The count of failed reads is the wait's own, so a reader can
 tell a provider that answered wrongly from one that never answered.
 
 @param pending - machines the last answering read still listed, each with its status
 
 @param readFailures - every read of the listing that gave no listing, in the words it gave
 
 @param timeoutMs - how long the wait had
 
 @param unread - machines no read of the listing answered for
 
 @returns the sentence the wait throws
 
 @example
 ```ts
 destructionTimeoutMessage({ pending: [{ name: 'dev-01', status: 'DELETING' }], readFailures: [], timeoutMs: 300_000, unread: [] });
 ```
 */
export function destructionTimeoutMessage({
  pending,
  readFailures,
  timeoutMs,
  unread,
}: {
  readonly pending: readonly StillDeleting[];
  readonly readFailures: readonly string[];
  readonly timeoutMs: number;
  readonly unread: readonly string[];
},): string {
  /**
   Machine names, in the order the wait was given them: those a read still listed,
   then those no read answered for.
   */
  const names = [
    ...pending.map(function nameOf(entry,) {
      return entry.name;
    },),
    ...unread,
  ];
  /**
   Where each machine the last answering read still listed stood.
   */
  const listed = pending.map(function nameAndStatus(entry,) {
    return `${entry.name} as ${entry.status}`;
  },);
  /**
   What the wait last knew, sentence by sentence, the first naming the machines and
   the bound.
   */
  const known = [`deleting ${names.join(', ',)} did not finish within ${String(timeoutMs,)}ms`,];
  if (pending.length > 0) {
    known.push(`the last read of the project's listing that answered still named ${listed.join(', ',)}`,);
  }
  if (unread.length > 0) {
    known.push(
      `the project's listing answered no read for ${unread.join(', ',)} in that time, so where it stood was never read`,
    );
  }
  if (readFailures.length > 0) {
    known.push(failedReadsSentence({
      readFailures,
      subject: "the project's listing",
    },),);
  }
  /**
   One command per name, so a reader can repeat any of them: a name a destroy
   reaches ends every machine the listing holds under it, so two machines of one
   name need one command and not two.
   */
  const commands = [
    ...new Set(names,),
  ].map(function destroyCommand(name,) {
    return `mvm --backend ovh destroy ${name}`;
  },);
  return `${known.join('; ',)}. OVHcloud bills an instance until it is deleted, so every machine the project still lists is still being paid for. Check the listing with mvm --backend ovh list, and delete again with ${commands.join(', ',)}.`;
}

//endregion What the wait says at its bound

//region Waiting for a delete

/**
 Waits for accepted deletes to take their machines out of the project's
 listing, saying each status once.

 A machine is gone when the project stops listing it or lists it as
 {@link INSTANCE_DELETED_STATUS}: only then does nothing bill for it and is its
 name free. A machine the project still lists as `DELETING` is still billed, so
 its status is said once and the wait keeps reading. A read the provider could not
 answer is said at `warn`, keeps the last state read, and is counted for the
 message the bound throws.

 The listing this answers is the read that let the machines go, which is what says
 whether another machine still holds a name one of them carried: a destroy removes
 this host's folder for a name only when no listed machine holds it any more.
 
 @param instances - machines whose deletes OVHcloud has accepted
 
 @param pollIntervalMs - delay between reads of the listing, {@link POLL_INTERVAL_MS} by default
 
 @param rl - logger for the status lines, a module one by default
 
 @param timeoutMs - how long to read before giving up, {@link DELETE_TIMEOUT_MS} by default

 @param now - clock the bound is measured against, `Date.now` by default, so a
 caller can run the bound on a clock of its own

 @param waitFor - the pause between two reads of the listing, {@link wait} by
 default, so that same caller can take the pause without waiting for it

 @returns every instance of the project, as the read that let the machines go found it
 
 @throws Error from {@link destructionTimeoutMessage} when a machine is still listed at the bound
 
 @throws {@link OvhApiError} when a read is refused as a wrong request, which
 repeating cannot mend
 
 @example
 ```ts
 const listing = await waitUntilDeleted({ instances: [{ id: 'abc', name: 'dev-01' }] });
 ```
 */
export async function waitUntilDeleted({
  instances,
  now = Date.now,
  pollIntervalMs = POLL_INTERVAL_MS,
  rl,
  timeoutMs = DELETE_TIMEOUT_MS,
  waitFor = wait,
}: {
  readonly instances: readonly DeletedInstance[];
  readonly now?: () => number;
  readonly pollIntervalMs?: number;
  readonly rl?: Logger;
  readonly timeoutMs?: number;
  readonly waitFor?: (milliseconds: number,) => Promise<void>;
},): Promise<readonly OvhInstance[]> {
  /**
   Logger scoped to this wait so its lines are namespaced.
   */
  const logger = rl ?? tagged({
    tag: waitUntilDeleted.name,
    l,
  },);
  /**
   Deadline after which the wait gives up and names what is still listed,
   measured on the clock the caller gave.
   */
  const deadline = now() + timeoutMs;
  /**
   Statuses already said, per instance, so a status met twice is said once.
   */
  const said = new Map<string, string>();
  /**
   Machines the last read of the listing still held, by instance identifier.
   */
  const stillListed = new Map<string, StillDeleting>();
  /**
   Every read that gave no listing, in the words it gave, oldest first.
   */
  const readFailures: string[] = [];
  do {
    /**
     The project's listing as this read found it, or what the provider said instead.
     */
    // oxlint-disable-next-line no-await-in-loop -- deliberate serial reading of one project's listing
    const read = await readForWait({ read: listInstances, },);
    if (read.kind === 'failed') {
      readFailures.push(read.detail,);
      logger.warn(
        `the project's listing gave no read: ${read.detail}; reading it again in ${String(pollIntervalMs,)}ms`,
      );
      // oxlint-disable-next-line no-await-in-loop -- deliberate serial reading of one project's listing
      await waitFor(pollIntervalMs,);
      continue;
    }
    /**
     The listing keyed by instance identifier, which is what a delete names.
     */
    const byId = new Map<string, OvhInstance>();
    for (const instance of read.value) {
      byId.set(
        instance.id,
        instance,
      );
    }
    stillListed.clear();
    for (const target of instances) {
      /**
       The machine as this read found it, absent once the project dropped it.
       */
      const current = byId.get(target.id,);
      if ((current === undefined) || (current.status === INSTANCE_DELETED_STATUS)) {
        continue;
      }
      if (current.status !== said.get(target.id,)) {
        logger.info(`instance ${target.name} is ${current.status}`,);
        said.set(
          target.id,
          current.status,
        );
      }
      stillListed.set(
        target.id,
        {
          name: target.name,
          status: current.status,
        },
      );
    }
    if (stillListed.size === 0) {
      return read.value;
    }
    // oxlint-disable-next-line no-await-in-loop -- deliberate serial reading of one project's listing
    await waitFor(pollIntervalMs,);
  } while (now() < deadline);
  throw new Error(
    destructionTimeoutMessage({
      pending: [...stillListed.values(),],
      readFailures,
      timeoutMs,
      unread: (stillListed.size === 0)
        ? instances.map(function nameOf(instance,) {
          return instance.name;
        },)
        : [],
    },),
  );
}

//endregion Waiting for a delete
