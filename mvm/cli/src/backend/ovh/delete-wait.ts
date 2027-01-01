/**
 Waiting for accepted deletes to take their machines out of the project's listing
 and out of the provider's own record.

 A delete OVHcloud accepts does not end the machine: the instance stays in the
 listing as `DELETING`, then as `DELETED`, and only then does the listing drop it,
 and a machine that is still listed is still billed. So a destroy returns only
 when a read says the machine is gone.

 Two sources say that, and the wait reads both. The project's listing is what the
 bill follows, so a machine it still names is not gone. A machine it stops naming
 is read again by its own identifier, because that listing is a whole project's
 collection and one entry missing from one answer of it is not a machine ended.
 The provider's own documentation names that second read as the way a delete is
 confirmed: "the resource transitions to DELETING, the response echoes the
 instance, and the backend then removes it. Poll GET .../instance/{instanceId}
 until it returns InstanceDoesNotExist (404) to confirm removal."

 Neither answer ends the wait on its own, and one read of either is not proof: a
 machine is done when two reads an interval apart both find the listing without it
 and its own record gone. A provider that lists a machine again after one read
 called it gone therefore keeps the wait reading, which is what a destroy that
 answered done has to survive.

 A read the provider could not answer is not that answer: it says nothing about
 any machine, so this wait keeps the last state it read and reads again until its
 own deadline. Only a read the provider refused as a wrong request ends the wait
 at once, because no number of repeats mends a missing right or a signature the
 API will not accept. The one refusal that is an answer here is `404` from a
 machine's own record: it is the provider saying it holds no machine of that
 identifier, which is the answer its documentation gives for a removed instance.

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
import {
  getInstance,
  listInstances,
} from './api-resources.ts';
import { POLL_INTERVAL_MS, } from './polling.ts';
import {
  partitionInstanceRows,
} from './instance-rows.ts';
import {
  failedReadsSentence,
  readForWait,
} from './repeatable-reads.ts';
import {
  type OvhInstance,
  INSTANCE_DELETED_STATUS,
  INSTANCE_SOFT_DELETED_STATUS,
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
 How long to wait for an accepted delete to take a machine out of the project's
 listing and out of the provider's own record.

 Measured on 2026-11-30 and 2026-12-01 against the one project, on one `b3-8-flex`
 machine of this round (`package/mvm/cli/doc/what-an-ovhcloud-destroy-waits-for.md`
 holds each reading with its clock): the delete OVHcloud accepted at
 `2026-12-01T00:30:24.620Z` was listed as `DELETING` 9.4s later, was listed as
 `ACTIVE` *again* 66.1s after that, and was gone from the listing and from its own
 record at `2026-12-01T00:31:50.367Z`, 85.7s after the delete. The same machine's
 earlier delete, accepted at `2026-12-01T00:23:16.958Z`, was still listed as
 `DELETING` 301.3s later, when the first destroy gave up at five minutes, and the
 machine was gone only at `2026-12-01T00:31:50.367Z`, 513.4s after that first
 delete: a machine that comes back to `ACTIVE` after a delete makes the whole
 delete run again. A second machine of the round, whose create did reach `ACTIVE`,
 was listed as `DELETING` 6.1s after its delete was accepted and was gone 23.0s
 after it.

 Fifteen minutes is 1.8 times the longest of those waits and 39 times the shortest,
 so a delete the provider is slow about is not called a machine still standing,
 while a caller is held for a quarter of an hour at most before the answer that
 says the machine stands. The three readings of 2026-11-28 put the shortest waits
 between 11.7s and 19.8s.
 */
const DELETE_TIMEOUT_MS = 900_000;

/**
 HTTP status at which the provider says it holds no resource of the identifier a
 read named.

 The provider's own client maps it to a refusal (`github.com/ovh/python-ovh`,
 `ovh/client.py`, read on 2026-11-29), and for a machine whose delete was accepted
 it is the answer that the machine is gone.
 */
const STATUS_NOT_FOUND = 404;

/**
 How many reads in a row must find a machine gone before the wait calls it gone.

 One read is not proof: the provider answers from one project's whole listing and
 from one machine's own record, and a machine one of them stops naming can be
 named again by the next answer. Two reads an interval apart, both finding no
 machine, is what a caller may read as done.
 */
const SETTLED_GONE_READS = 2;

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
 One machine as the wait last knew it, when its bound passed before two reads in a
 row found it gone.
 */
export type StandingMachine = {
  /**
   VM name without the mvm- prefix.
   */
  readonly name: string;
  /**
   The status word the last answering read named, or the empty word when no read
   named one: the machine was gone from every answer, or no answer came.
   */
  readonly status: string;
  /**
   How many reads in a row had found the machine gone when the bound passed, so a
   reader can tell a machine that stands from one a single read called gone.
   */
  readonly goneReads: number;
};

/**
 One read of one machine, as the wait got it: gone, still held under the status
 this read named, or answered nothing this read can use, whose words it carries.
 */
type MachineRead =
  | {
    readonly kind: 'gone';
  }
    | {
      readonly kind: 'standing';
      readonly status: string;
    }
    | {
      readonly detail: string;
      readonly kind: 'unread';
    };

//endregion Shapes

//region Reading one machine

/**
 Reads one machine by its own identifier, telling the provider's three answers
 apart: it still holds the machine under a status, it no longer holds the machine
 at all, or it answered nothing this read can use.

 A `404` is the machine gone, not a refusal this wait must end on: the identifier
 was read from the same project's own listing a moment before, so the provider is
 saying it holds no machine of that identifier.

 @param instance - machine a delete was accepted for

 @returns the answer this read gave

 @throws {@link OvhApiError} when the provider refused the read as a wrong request

 @example
 ```ts
 const read = await readOwnRecord({ instance: { id: 'abc', name: 'dev-01' } });
 ```
 */
async function readOwnRecord({
  instance,
}: {
  readonly instance: DeletedInstance;
},): Promise<MachineRead> {
  try {
    /**
     The machine as one read of its record gave it, or what the provider said
     instead of an answer.
     */
    const read = await readForWait({
      read: function readOneInstance() {
        return getInstance({ instanceId: instance.id, },);
      },
    },);
    if (read.kind === 'failed') {
      return {
        detail: read.detail,
        kind: 'unread',
      };
    }
    /**
     The status this read named, which the standing answer carries.
     */
    const { status, } = read.value;
    if (status === INSTANCE_DELETED_STATUS) {
      return { kind: 'gone', };
    }
    return {
      kind: 'standing',
      status,
    };
  }
  catch (error: unknown) {
    if ((error instanceof OvhApiError) && (error.status === STATUS_NOT_FOUND)) {
      return { kind: 'gone', };
    }
    throw error;
  }
}

//endregion Reading one machine

//region What the listing says about one machine

/**
 Whether the project's listing still names a machine as one that stands.

 A row the listing no longer carries, or one it carries as `DELETED`, is not a
 machine the bill follows. A row it carries as `SOFT_DELETED` is: that status is
 OpenStack's mark that a server "will remain in the cloud for some configurable
 amount of time", so a machine under it can come back and is never called gone
 here.

 @param row - the machine's row in the listing, `undefined` when it carries none

 @returns whether the listing names a machine that stands

 @example
 ```ts
 isListedAsStanding({ row: { status: 'DELETING' } }); // true
 isListedAsStanding({ row: undefined }); // false
 ```
 */
function isListedAsStanding({
  row,
}: {
  readonly row?: OvhInstance;
},): boolean {
  if (row === undefined) {
    return false;
  }
  if (row.status === INSTANCE_DELETED_STATUS) {
    return false;
  }
  return row.status !== INSTANCE_SOFT_DELETED_STATUS;
}

//endregion What the listing says about one machine

//region What the wait says at its bound

/**
 Says in one line why a wait for accepted deletes gave up: each machine still
 standing with the status the last read gave it, each machine no read answered
 for, every read that failed and with what, what the bill costs, and the command
 that ends it.

 The line names every machine and what to run for it, because a reader of a
 failed destroy needs both: a machine the project still lists bills until it is
 deleted, and nothing else here ends that bill.

 @param machines - machines the wait had not seen gone on two reads in a row
 
 @param readFailures - every read that gave no answer, in the words it gave
 
 @param timeoutMs - how long the wait had
 
 @returns the one line the wait throws
 
 @example
 ```ts
 destructionTimeoutMessage({ machines: [{ name: 'dev-01', status: 'DELETING', goneReads: 0 }], readFailures: [], timeoutMs: 300_000 });
 ```
 */
export function destructionTimeoutMessage({
  machines,
  readFailures,
  timeoutMs,
}: {
  readonly machines: readonly StandingMachine[];
  readonly readFailures: readonly string[];
  readonly timeoutMs: number;
},): string {
  /**
   What the wait knows about each machine, clause by clause, in the order it was
   given them.
   */
  const known = machines.map(function describeMachine(machine,) {
    if (machine.goneReads > 0) {
      return `${machine.name} still stands at OVHcloud, and only one read in a row called it gone`;
    }
    if (machine.status === '') {
      return `${machine.name} still stands at OVHcloud, and no read of it answered in that time`;
    }
    return `${machine.name} still stands at OVHcloud as ${machine.status}`;
  },);
  /**
   The failed reads, when any read failed, in the words each answer gave.
   */
  const failures = (readFailures.length === 0)
    ? []
    : [failedReadsSentence({
      readFailures,
      subject: "the machine's record or the project's listing",
    },),];
  /**
   One command per name, so a reader can repeat any of them: a name a destroy
   reaches ends every machine the listing holds under it, so two machines of one
   name need one command and not two.
   */
  const commands = [
    ...new Set(machines.map(function nameOf(machine,) {
      return machine.name;
    },),),
  ].map(function destroyCommand(name,) {
    return `mvm --backend ovh destroy ${name}`;
  },);
  return `${[
    `after ${String(timeoutMs,)}ms, ${known.join('; ')}, and OVHcloud bills a machine until it is gone`,
    ...failures,
    `so run mvm --backend ovh list, then ${commands.join(', then ')}`,
  ].join('; ')}, and nothing here calls a machine gone on fewer than two reads of it.`;
}

//endregion What the wait says at its bound

//region Waiting for a delete

/**
 Waits for accepted deletes to take their machines out of the project's listing
 and out of the provider's own record, saying each status once.

 A machine is gone when two reads an interval apart both find it gone: no row of
 its own in the project's listing, and no status but deleted in its own record. A
 machine the listing still names is said once with the status the listing gave it,
 and a machine the listing has let go is read by its own identifier, whose status
 is said once too. A read the provider could not answer is said at `warn`, keeps
 the last state read, and is counted for the message the bound throws.

 The listing this answers is the last read that let the machines go, which is what
 says whether another machine still holds a name one of them carried: a destroy
 removes this host's folder for a name only when no listed machine holds it any
 more.
 
 @param instances - machines whose deletes OVHcloud has accepted
 
 @param pollIntervalMs - delay between reads, {@link POLL_INTERVAL_MS} by default
 
 @param rl - logger for the status lines, a module one by default
 
 @param timeoutMs - how long to read before giving up, {@link DELETE_TIMEOUT_MS} by default

 @param now - clock the bound is measured against, `Date.now` by default, so a
 caller can run the bound on a clock of its own

 @param waitFor - the pause between two reads of the listing, {@link wait} by
 default, so that same caller can take the pause without waiting for it

 @returns every instance of the project, as the read that let the machines go found it
 
 @throws Error from {@link destructionTimeoutMessage} when a machine is still
 standing at the bound, or when two reads in a row had not yet found it gone
 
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
   Deadline after which the wait gives up and names what is still standing,
   measured on the clock the caller gave.
   */
  const deadline = now() + timeoutMs;
  /**
   Statuses already said, per instance, so a status met twice is said once.
   */
  const said = new Map<string, string>();
  /**
   Machines the last poll found standing, by instance identifier.
   */
  const standing = new Map<string, StandingMachine>();
  /**
   How many reads in a row have found each machine gone, by instance identifier.
   */
  const goneReads = new Map<string, number>();
  /**
   Every read that gave no answer, in the words it gave, oldest first.
   */
  const readFailures: string[] = [];
  /**
   Says one machine's status once, whatever read named it.
   */
  function sayStatusOnce({
    instance,
    status,
  }: {
    readonly instance: DeletedInstance;
    readonly status: string;
  },): void {
    if (said.get(instance.id,) === status) {
      return;
    }
    logger.info(`instance ${instance.name} is ${status}`,);
    said.set(
      instance.id,
      status,
    );
  }
  do {
    /**
     Every machine this poll has not yet decided, so a read that failed leaves its
     machine named in the message the bound throws rather than silently dropped.
     */
    standing.clear();
    for (const instance of instances) {
      standing.set(
        instance.id,
        {
          name: instance.name,
          status: said.get(instance.id,) ?? '',
          goneReads: goneReads.get(instance.id,) ?? 0,
        },
      );
    }
    /**
     The project's listing as this poll found it, or what the provider said instead.
     */
    // oxlint-disable-next-line no-await-in-loop -- deliberate serial reading of one project's listing
    const listing = await readForWait({ read: listInstances, },);
    if (listing.kind === 'failed') {
      readFailures.push(listing.detail,);
      logger.warn(
        `the project's listing gave no read: ${listing.detail}; reading it again in ${String(pollIntervalMs,)}ms`,
      );
      // oxlint-disable-next-line no-await-in-loop -- deliberate serial reading of one project's listing
      await waitFor(pollIntervalMs,);
      continue;
    }
    /**
     Readable listing rows and the count of rows the listing could not show.
     */
    const parsed = partitionInstanceRows({
      instances: listing.value,
    },);
    /**
     Whether this listing can prove a machine absent, or only report readable rows.
     */
    const complete = parsed.unreadableCount === 0;
    if (!complete) {
      readFailures.push("the project's listing held unreadable machine rows",);
      logger.warn(`the project's listing held rows it could not read; reading it again in ${String(pollIntervalMs,)}ms`,);
    }
    /**
     The listing's rows by instance identifier, which is what a delete names.
     */
    const byId = new Map(parsed.readable
      .map(function keyById(instance,) {
        return [
          instance.id,
          instance,
        ] as const;
      },),);
    for (const instance of instances) {
      /**
       This machine's row in the listing, absent once the project dropped it.
       */
      const row = byId.get(instance.id,);
      if ((row !== undefined) && isListedAsStanding({ row, },)) {
        sayStatusOnce({
          instance,
          status: row.status,
        },);
        goneReads.delete(instance.id,);
        standing.set(
          instance.id,
          {
            name: instance.name,
            status: row.status,
            goneReads: 0,
          },
        );
        continue;
      }
      /**
       This machine as its own record answered, which the listing's silence makes
       the deciding read.
       */
      // oxlint-disable-next-line no-await-in-loop -- one machine's record, read after the listing it is checked against
      const own = await readOwnRecord({ instance, },);
      if (own.kind === 'unread') {
        readFailures.push(own.detail,);
        logger.warn(
          `the record of ${instance.name} gave no read: ${own.detail}; reading it again in ${String(pollIntervalMs,)}ms`,
        );
        goneReads.delete(instance.id,);
        standing.set(
          instance.id,
          {
            name: instance.name,
            status: said.get(instance.id,) ?? '',
            goneReads: 0,
          },
        );
        continue;
      }
      if (own.kind === 'standing') {
        sayStatusOnce({
          instance,
          status: own.status,
        },);
        goneReads.delete(instance.id,);
        standing.set(
          instance.id,
          {
            name: instance.name,
            status: own.status,
            goneReads: 0,
          },
        );
        continue;
      }
      /**
       How many reads in a row, this one included, have found the machine gone.
       */
      const seen = complete ? ((goneReads.get(instance.id,) ?? 0) + 1) : 0;
      goneReads.set(
        instance.id,
        seen,
      );
      if (seen < SETTLED_GONE_READS) {
        standing.set(
          instance.id,
          {
            name: instance.name,
            status: '',
            goneReads: seen,
          },
        );
      }
      else {
        standing.delete(instance.id,);
      }
    }
    if ((standing.size === 0) && complete) {
      return parsed.readable;
    }
    // oxlint-disable-next-line no-await-in-loop -- deliberate serial reading of one project's listing
    await waitFor(pollIntervalMs,);
  } while (now() < deadline);
  throw new Error(
    destructionTimeoutMessage({
      machines: [...standing.values(),],
      readFailures,
      timeoutMs,
    },),
  );
}

//endregion Waiting for a delete
