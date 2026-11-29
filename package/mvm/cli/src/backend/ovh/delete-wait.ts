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

 @module
 */

import { wait, } from '@monochromatic-dev/async-time-core/ts';
import {
  tagged,
  type Logger,
} from '@monochromatic-dev/logger-core/ts';

import {
  OvhApiError,
  OvhUnreadableAnswerError,
} from './api.ts';
import { listInstances, } from './api-resources.ts';
import { POLL_INTERVAL_MS, } from './polling.ts';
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

/**
 Status at which the server gave up waiting on a request it had received, which
 says nothing about the request itself.
 */
const STATUS_REQUEST_TIMEOUT = 408;

/**
 Status at which the provider says the caller sent too many requests and may send
 the same one later.
 */
const STATUS_TOO_MANY_REQUESTS = 429;

/**
 Status at which the provider says it cannot serve the request for now.
 */
const STATUS_SERVICE_UNAVAILABLE = 503;

/**
 Status at which a gateway gave up waiting for the provider to answer.
 */
const STATUS_GATEWAY_TIMEOUT = 504;

/**
 First status of the range in which the server failed to answer the question
 asked, whatever the reason.
 */
const SERVER_ERROR_FIRST = 500;

/**
 One past the last status of the server-error range, the exclusive bound of
 {@link SERVER_ERROR_FIRST}.
 */
const SERVER_ERROR_END = 600;

/**
 Statuses at which OVHcloud says it is busy with the request rather than that the
 request was wrong, so the same request may be sent again.

 The three the provider's own client repeats, and it repeats nothing else
 (`github.com/ovh/sdk-python`, `src/ovhcloud/_core/_retry.py`, `_RETRYABLE_STATUS`:
 "the server says it is overloaded or not available for now",
 and not that the request was wrong), plus the status at which the server gave up
 on a request it did receive.
 */
const REPEATABLE_STATUSES: ReadonlySet<number> = new Set([
  STATUS_REQUEST_TIMEOUT,
  STATUS_TOO_MANY_REQUESTS,
  STATUS_SERVICE_UNAVAILABLE,
  STATUS_GATEWAY_TIMEOUT,
],);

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

/**
 A read of the project's listing that answered with the listing itself.
 */
type ListingAnswer = {
  /**
   Every instance the project listed, in OVHcloud's order.
   */
  readonly instances: readonly OvhInstance[];
  /**
   Which of the two answers this read gave.
   */
  readonly kind: 'listing';
};

/**
 A read of the project's listing that gave no listing, with what came back
 instead of one.
 */
type ListingFailure = {
  /**
   What the provider said, or what came back instead of a listing.
   */
  readonly detail: string;
  /**
   Which of the two answers this read gave.
   */
  readonly kind: 'failed';
};

/**
 One read of the project's listing as a wait for an accepted delete got it: the
 listing, or what the provider said instead of one.

 A read that gave no listing is not an empty listing: it says nothing about any
 machine, so a wait keeps the last state it read, and this answer's words say why
 it could not read one.
 */
type ListingRead = ListingAnswer | ListingFailure;

//endregion Shapes

//region Repeating a failed read

/**
 Whether a status the provider answered says the same read may be sent again.

 A listing read changes nothing and asks one question, so repeating it costs one
 request and risks nothing: the statuses here are the ones whose answer is not an
 answer about the request. Everything else is the provider saying the request
 itself is wrong (a missing right, a signature it will not accept, a project it
 does not hold), which no number of repeats mends.
 
 @param status - HTTP status the provider answered with
 
 @returns whether a read answered with that status may be repeated
 
 @example
 ```ts
 isRepeatableStatus({ status: 500 }); // true
 isRepeatableStatus({ status: 403 }); // false
 ```
 */
function isRepeatableStatus({ status }: {
  readonly status: number;
},): boolean {
  return REPEATABLE_STATUSES.has(status,)
    || ((status >= SERVER_ERROR_FIRST) && (status < SERVER_ERROR_END));
}

/**
 Reads the project's listing once for a wait, telling a read that gave no listing
 from one that gave an empty one.

 A delete has already been accepted by the time this runs, so a read the provider
 could not answer is not the destroy's answer: a machine is still billed until
 the listing drops it, and a read that produced no listing says nothing about
 where it stands. Only a failure repeating cannot mend is thrown, which is one
 that says the caller asked wrongly.
 
 @returns the listing, or the words the failure carries
 
 @throws {@link OvhApiError} when the provider answered a status that says the
 request itself is wrong
 
 @example
 ```ts
 const read = await readListingForDelete();
 ```
 */
async function readListingForDelete(): Promise<ListingRead> {
  try {
    return {
      instances: await listInstances(),
      kind: 'listing',
    };
  }
  catch (error: unknown) {
    if (error instanceof OvhApiError) {
      if (isRepeatableStatus({ status: error.status, },)) {
        return {
          detail: error.message,
          kind: 'failed',
        };
      }
      throw error;
    }
    if (error instanceof OvhUnreadableAnswerError) {
      return {
        detail: error.message,
        kind: 'failed',
      };
    }
    throw error;
  }
}

//endregion Repeating a failed read

//region What the wait says at its bound

/**
 Says how many reads of the listing failed and with what, counting the same words
 once, so a provider that answers the same error every time is said once.
 
 @param readFailures - every read of the listing that gave no listing, in the words it gave
 
 @returns the sentence naming the count and the words each answer gave
 
 @example
 ```ts
 readFailuresSentence({ readFailures: ['OVHcloud GET /v1/cloud/project/<project>/instance answered 500: Internal server error'] });
 ```
 */
function readFailuresSentence({ readFailures }: {
  readonly readFailures: readonly string[];
},): string {
  /**
   How many reads gave no listing.
   */
  const count = readFailures.length;
  /**
   How many times each answer was given, in the order first met.
   */
  const times = new Map<string, number>();
  for (const detail of readFailures) {
    times.set(
      detail,
      (times.get(detail,) ?? 0) + 1,
    );
  }
  if (times.size === 1) {
    /**
     The one answer every failed read gave.
     */
    const [detail,] = times.keys();
    return (count === 1)
      ? `one read of the project's listing failed, with ${String(detail,)}`
      : `${String(count,)} reads of the project's listing failed, each with ${String(detail,)}`;
  }
  /**
   One entry per distinct answer, each with how many reads gave it.
   */
  const causes: string[] = [];
  for (const [detail, met,] of times) {
    causes.push(`${detail} (${String(met,)} ${(met === 1) ? 'time' : 'times'})`,);
  }
  return `${String(count,)} reads of the project's listing failed: ${causes.join('; ',)}`;
}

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
    known.push(readFailuresSentence({ readFailures, },),);
  }
  /**
   One command per machine, so a reader can repeat any of them.
   */
  const commands = names.map(function destroyCommand(name,) {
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
 
 @param instances - machines whose deletes OVHcloud has accepted
 
 @param pollIntervalMs - delay between reads of the listing, {@link POLL_INTERVAL_MS} by default
 
 @param rl - logger for the status lines, a module one by default
 
 @param timeoutMs - how long to read before giving up, {@link DELETE_TIMEOUT_MS} by default
 
 @throws Error from {@link destructionTimeoutMessage} when a machine is still listed at the bound
 
 @throws {@link OvhApiError} when a read is refused as a wrong request, which
 repeating cannot mend
 
 @example
 ```ts
 await waitUntilDeleted({ instances: [{ id: 'abc', name: 'dev-01' }] });
 ```
 */
export async function waitUntilDeleted({
  instances,
  pollIntervalMs = POLL_INTERVAL_MS,
  rl,
  timeoutMs = DELETE_TIMEOUT_MS,
}: {
  readonly instances: readonly DeletedInstance[];
  readonly pollIntervalMs?: number;
  readonly rl?: Logger;
  readonly timeoutMs?: number;
},): Promise<void> {
  /**
   Logger scoped to this wait so its lines are namespaced.
   */
  const logger = rl ?? tagged({
    tag: waitUntilDeleted.name,
    l,
  },);
  /**
   Deadline after which the wait gives up and names what is still listed.
   */
  const deadline = Date.now() + timeoutMs;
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
    const read = await readListingForDelete();
    if (read.kind === 'failed') {
      readFailures.push(read.detail,);
      logger.warn(
        `the project's listing gave no read: ${read.detail}; reading it again in ${String(pollIntervalMs,)}ms`,
      );
      // oxlint-disable-next-line no-await-in-loop -- deliberate serial reading of one project's listing
      await wait(pollIntervalMs,);
      continue;
    }
    /**
     The listing keyed by instance identifier, which is what a delete names.
     */
    const byId = new Map<string, OvhInstance>();
    for (const instance of read.instances) {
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
      return;
    }
    // oxlint-disable-next-line no-await-in-loop -- deliberate serial reading of one project's listing
    await wait(pollIntervalMs,);
  } while (Date.now() < deadline);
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
