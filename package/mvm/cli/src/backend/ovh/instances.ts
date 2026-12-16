/**
 Reading and waiting on the instances of the one project.

 Every read here is scoped twice: to the project the credentials name, and to
 the instances whose name carries mvm's prefix. The schema gives an instance no
 label, so the prefix is the only ownership mark available, and it is applied
 before anything is listed, connected to, or deleted.

 The wait that ends an accepted delete lives in `./delete-wait.ts`: it reads the
 same listing, and a read the provider cannot answer it repeats rather than
 passing on, and it answers the listing that let the machines go, which is what
 says whether another machine still holds a deleted machine's name. The two waits
 here, over one machine and over one image, read a failure the same way, through
 `./repeatable-reads.ts`: a read that failed for a moment is read again inside
 their own bound, and only a refusal ends them.

 A command that resolves a machine by this listing makes one read of it, not a
 wait, and `./resolving-reads.ts` states what that read does: it is sent again by
 the same statuses, three reads at most, and only a refusal ends the command at
 once. Every resolving read of the listing goes through
 {@link listInstancesForResolution}, so a command that resolves a machine, reports
 the listing, or asks whether a name is free reads it the same way.

 @module
 */

import { wait, } from '@monochromatic-dev/async-time-core/ts';
import {
  tagged,
  type Logger,
} from '@monochromatic-dev/logger-core/ts';

import { VM_PREFIX, } from '../../config.ts';
import {
  getImage,
  getInstance,
  listInstances,
  namesNoImage,
} from './api-resources.ts';
import { POLL_INTERVAL_MS, } from './polling.ts';
import {
  failedReadsSentence,
  readForWait,
} from './repeatable-reads.ts';
import {
  readForResolution,
  RESOLVING_READ_ATTEMPTS,
} from './resolving-reads.ts';
import {
  type OvhImage,
  type OvhInstance,
  IPV4_VERSION,
  INSTANCE_DELETED_STATUS,
  INSTANCE_DELETING_STATUS,
  INSTANCE_FAILED_STATUSES,
  INSTANCE_RUNNING_STATUS,
  PUBLIC_IP_TYPE,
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
 How long to wait for an instance to report itself running. Unmeasured against
 OVHcloud: taken from the Hetzner backend's action timeout and corrected once
 the billed test reports what an instance of the first region of the default list
 needs.
 */
const RUNNING_TIMEOUT_MS = 300_000;

/**
 The image status that means a snapshot can be booted.
 */
const USABLE_IMAGE_STATUS = 'active';

/**
 How long to wait for a snapshot to become usable before trying the create
 anyway. A clone whose snapshot is still being written fails in OVHcloud's own
 words, which is better than blocking on a status name this backend has no
 schema value for.
 */
const SNAPSHOT_TIMEOUT_MS = 120_000;

//endregion Constants

//region Reading the listing for a command

/**
 Reads the project's instance listing once for a command that resolves a machine
 by it, sending the read again inside `./resolving-reads.ts`'s bound when the
 provider gave no answer, and ending with that module's sentence when the bound
 passes.

 Every command that finds a machine by name reads the listing here: `exec`,
 `push`, `pull` and `shell` through {@link findMvmInstance}, `create` and `clone`
 through {@link assertNameIsFree}, `list` and `destroy --all` through
 {@link listMvmInstances}, and `destroy` through its own read in
 `./destroy-and-list.ts`. The read changes nothing at the provider, which is what
 makes sending it again safe: only {@link RESOLVING_READ_ATTEMPTS} reads of one
 listing can ever be sent, and no request that creates, deletes or copies anything
 is made from this module at all.

 @returns every instance of the project, as the first read that answered found it

 @throws Error from `./resolving-reads.ts`'s sentence when no read answered named
 every failed read

 @throws {@link OvhApiError} when the provider refused the read as a wrong
 request, which is never sent again

 @example
 ```ts
 const instances = await listInstancesForResolution();
 ```
 */
export function listInstancesForResolution(): Promise<readonly OvhInstance[]> {
  return readForResolution({
    read: listInstances,
    subject: "the project's listing",
  },);
}

//endregion Reading the listing for a command

//region Ownership

/**
 Keeps the instances mvm owns: those whose name carries {@link VM_PREFIX} and
 that the project has not deleted.
 Everything else in the project belongs to someone else and is never listed,
 connected to, or deleted.
 An instance the project lists as {@link INSTANCE_DELETED_STATUS} is gone:
 counting it would report a machine that runs nowhere, and matching it would
 make a name ambiguous as soon as a new machine takes it.
 An instance the project lists as {@link INSTANCE_DELETING_STATUS} is not gone:
 it is still billed, so it stays one of mvm's machines, it counts against any
 limit on how many run at once, and a lookup by its name matches it.
 
 @param instances - every instance of the project
 
 @returns the instances whose name starts with the prefix and that still exist
 
 @example
 ```ts
 mvmInstances({ instances }); // drops 'web-1' from a project that also holds it
 ```
 */
export function mvmInstances({
  instances,
}: {
  readonly instances: readonly OvhInstance[];
},): readonly OvhInstance[] {
  return instances.filter(function ownedAndNotDeleted(instance,) {
    return (instance.status !== INSTANCE_DELETED_STATUS)
      && instance.name
        .startsWith(VM_PREFIX,);
  },);
}

/**
 The mvm-owned instances a project's listing holds under one name.

 The name is matched against the prefixed full name exactly, and the listing is
 scoped the way every read of this module scopes it: an instance whose name does
 not carry {@link VM_PREFIX} is not mvm's, and one the project lists as
 {@link INSTANCE_DELETED_STATUS} is gone, so neither holds this name.

 @param instances - every instance of the project

 @param name - VM name without the mvm- prefix

 @returns the machines of that name, in the listing's order

 @example
 ```ts
 mvmNamedIn({ instances, name: 'dev-01' }); // the project's machines named mvm-dev-01
 ```
 */
export function mvmNamedIn({
  instances,
  name,
}: {
  readonly instances: readonly OvhInstance[];
  readonly name: string;
},): readonly OvhInstance[] {
  /**
   Full instance name; the exact match target.
   */
  const fullName = `${VM_PREFIX}${name}`;
  return mvmInstances({ instances, },)
    .filter(function exactName(instance,) {
      return instance.name === fullName;
    },);
}

/**
 The mvm-owned instances whose unprefixed name is exactly `name`.

 The filter is applied twice: the listing is scoped to the tool's prefix, and the
 name must match the prefixed form exactly, so an instance another project owns
 is never resolved. A destroy reads this rather than one instance, because an
 instance that is already gone is not a failure of the destroy: what this host
 kept under that name is what the destroy came to end.

 A name more than one machine holds is refused with each machine's identifier and
 the status the listing gave it, because a person who meets that refusal needs both
 to tell the machines apart and to name one of them to a destroy.

 @param name - VM name without the mvm- prefix

 @returns the matching instances, empty when the project holds no instance of that
 name

 @throws Error when more than one instance has that name

 @example
 ```ts
 const matches = await mvmInstancesNamed({ name: 'dev-01' });
 ```
 */
export async function mvmInstancesNamed({
  name,
}: {
  readonly name: string;
},): Promise<readonly OvhInstance[]> {
  /**
   Owned instances whose name is exactly the full name.
   */
  const matches = mvmNamedIn({
    instances: await listInstancesForResolution(),
    name,
  },);
  if (matches.length > 1) {
    throw new Error(
      `ambiguous: ${String(matches.length,)} mvm-managed OVHcloud instances named ${name} (${
        matches.map(function identifierAndStatus(instance,) {
          return `${instance.id} as ${instance.status}`;
        },)
          .join(', ',)
      }): end one by its identifier with mvm --backend ovh destroy --by id <identifier>, or end every machine of that name with mvm --backend ovh destroy --by name ${name}.`,
    );
  }
  return matches;
}

/**
 Resolves one mvm-owned instance by its unprefixed name.
 
 @param name - VM name without the mvm- prefix
 
 @returns the single matching instance
 
 @throws Error when no instance, or more than one, has that name
 
 @example
 ```ts
 const instance = await findMvmInstance({ name: 'dev-01' });
 ```
 */
export async function findMvmInstance({
  name,
}: {
  readonly name: string;
},): Promise<OvhInstance> {
  /**
   The single owned instance of that name, which the guard below proves is there.
   */
  const [match,] = await mvmInstancesNamed({ name, },);
  if (match === undefined) {
    throw new Error(`no mvm-managed OVHcloud instance named ${name}`,);
  }
  return match;
}

/**
 Lists the instances mvm owns.
 
 @returns the owned instances, in OVHcloud's order
 
 @example
 ```ts
 const owned = await listMvmInstances();
 ```
 */
export async function listMvmInstances(): Promise<readonly OvhInstance[]> {
  return mvmInstances({ instances: await listInstancesForResolution(), },);
}

/**
 Refuses an instance the project is still deleting.

 A machine under {@link INSTANCE_DELETING_STATUS} still bills and still answers
 this backend's listing, so every lookup by name matches it; reaching it over
 SSH cannot work, so the operations that would reach it say why instead.
 
 @param instance - instance the lookup resolved
 
 @param name - VM name without the mvm- prefix, named in the message
 
 @throws Error when the project lists the instance as deleting
 
 @example
 ```ts
 assertNotDeleting({ instance, name: 'dev-01' });
 ```
 */
export function assertNotDeleting({
  instance,
  name,
}: {
  readonly instance: OvhInstance;
  readonly name: string;
},): void {
  if (instance.status !== INSTANCE_DELETING_STATUS) {
    return;
  }
  throw new Error(
    `instance ${name} is being deleted: OVHcloud lists it as ${instance.status}, so there is nothing to connect to and nothing to run a command in. Check the listing with mvm --backend ovh list, and mvm --backend ovh destroy ${name} waits until the project stops listing it.`,
  );
}

/**
 Refuses a name a listed machine holds.

 OVHcloud does not make an instance name unique, so a create or a clone under a
 name the project already lists would leave two machines whose names mvm cannot
 tell apart, and every later lookup by that name would refuse as ambiguous. The
 two settings that create a machine, create and clone, ask this first, before
 anything is read that could make a machine bill.

 A machine under {@link INSTANCE_DELETING_STATUS} is refused because it still
 bills and still answers the listing; a machine under any other status the schema
 names is refused because it is a machine of that name just the same. Only an
 instance the project lists as {@link INSTANCE_DELETED_STATUS} holds nothing, so
 a name it carries is free again.

 @param name - VM name without the mvm- prefix

 @throws Error from {@link nameHeldMessage} when the project lists a machine of
 that name

 @example
 ```ts
 await assertNameIsFree({ name: 'dev-01' });
 ```
 */
export async function assertNameIsFree({
  name,
}: {
  readonly name: string;
},): Promise<void> {
  /**
   The listed machines holding that name, in the listing's order.
   */
  const held = mvmNamedIn({
    instances: await listInstancesForResolution(),
    name,
  },);
  if (held.length === 0) {
    return;
  }
  throw new Error(nameHeldMessage({
    held,
    name,
  },),);
}

/**
 Says why a name cannot be created under, in the words a person reads.

 One sentence, naming the machine's name as the person typed it and the name the
 listing gives it, the status the listing gave, and the command that ends it. A
 name the project still lists as {@link INSTANCE_DELETING_STATUS} is said the way
 the destroy's own refusal says it, so a person who meets either sentence
 recognises the other. A name more than one machine holds is said with the
 statuses of all of them and the commands that end them, because `destroy` reads a
 name as every machine the listing holds under it, while `destroy --by id` reads
 one identifier as the one machine OVHcloud numbers that way.

 @param held - the listed machines holding the name, in the listing's order

 @param name - VM name without the mvm- prefix

 @returns the sentence the refusal throws

 @throws Error when no machine holds the name, which is no refusal at all

 @example
 ```ts
 nameHeldMessage({ held, name: 'dev-01' });
 ```
 */
export function nameHeldMessage({
  held,
  name,
}: {
  readonly held: readonly OvhInstance[];
  readonly name: string;
},): string {
  /**
   Full instance name, the one the listing carries.
   */
  const fullName = `${VM_PREFIX}${name}`;
  /**
   The one machine holding the name, and every machine after it.
   */
  const [first, ...others] = held;
  if (first === undefined) {
    throw new Error('no machine holds this name, so there is no sentence to say about one',);
  }
  if (others.length > 0) {
    /**
     Statuses the listing gave those machines, each said once, in the listing's order.
     */
    const statuses = [...new Set(held.map(function statusOf(instance,) {
      return instance.status;
    },),),];
    return `OVHcloud lists ${String(held.length,)} instances named ${fullName} as ${statuses.join(', ',)}, and OVHcloud bills each until it is deleted, so end every machine of that name with mvm --backend ovh destroy --by name ${name}, or one of them by its identifier with mvm --backend ovh destroy --by id <identifier>: every other command that finds a machine by name refuses a name more than one machine holds.`;
  }
  if (first.status === INSTANCE_DELETING_STATUS) {
    return `OVHcloud is still deleting ${fullName}: the project lists it as ${first.status}, and OVHcloud bills an instance until it is deleted, so wait for it to leave the listing (mvm --backend ovh list) or delete it again with mvm --backend ovh destroy ${name} before creating another machine with that name.`;
  }
  return `OVHcloud already lists ${fullName} as ${first.status}, and OVHcloud bills an instance until it is deleted, so a second machine called ${name} would leave two machines of that name, and exec, push, pull, shell and a clone's source would refuse that name until one of them is gone: end that machine with mvm --backend ovh destroy ${name}.`;
}

//endregion Ownership

//region Addresses

/**
 The public IPv4 of an instance, the address an SSH client reaches it on.
 
 @param instance - instance whose addresses are read
 
 @returns the public IPv4 address
 
 @throws Error when the instance has no public IPv4, naming what it does have
 
 @example
 ```ts
 const ip = publicIpv4({ instance });
 ```
 */
export function publicIpv4({
  instance,
}: {
  readonly instance: OvhInstance;
},): string {
  /**
   Public IPv4 the instance holds, when the API reports one.
   */
  const address = instance.ipAddresses
    .find(function isPublicIpv4(candidate,) {
      return (candidate.version === IPV4_VERSION) && (candidate.type === PUBLIC_IP_TYPE);
    },);
  if (address === undefined) {
    throw new Error(
      `instance ${instance.name} has no public IPv4 address (it reports ${
        instance.ipAddresses
          .map(function describe(candidate,) {
            return `v${String(candidate.version,)} ${candidate.type} ${candidate.ip}`;
          },)
          .join(', ',)
          || 'none'
      })`,
    );
  }
  return address.ip;
}

/**
 The account an SSH client logs in as on an instance, read from its image.
 
 An instance whose body names no image and no identifier at all names no image:
 asking for that empty identifier would ask for the project's whole image list,
 so this answers `''` without a request, which is the same answer a carried image
 with no `user` gives.
 
 @param instance - instance whose image is read
 
 @returns the image's `user`, `''` when the image names none or the instance
 names no image
 
 @example
 ```ts
 const user = await instanceImageUser({ instance }); // 'ubuntu'
 ```
 */
export async function instanceImageUser({
  instance,
}: {
  readonly instance: OvhInstance;
},): Promise<string> {
  /**
   The image as the instance carries it, which a body naming no identifier does
   not have.
   */
  const { image } = instance;
  if (image !== undefined) {
    return image.user;
  }
  if (namesNoImage(instance.imageId,)) {
    return '';
  }
  /**
   The image as the project reports it for the identifier the body named.
   */
  const reported = await getImage({ imageId: instance.imageId, },);
  return reported.user;
}

/**
 The account an SSH client logs in as on an instance, read from its image.
 
 @param instance - instance whose image is read
 
 @returns the image's `user`
 
 @throws Error when the image names no account
 
 @example
 ```ts
 const user = await instanceLoginUser({ instance }); // 'ubuntu'
 ```
 */
export async function instanceLoginUser({
  instance,
}: {
  readonly instance: OvhInstance;
},): Promise<string> {
  /**
   Account the image names, `''` when it names none.
   */
  const user = await instanceImageUser({ instance, },);
  if (user === '') {
    throw new Error(
      `the image of instance ${instance.name} names no login account to connect with, so mvm cannot know who to connect as`,
    );
  }
  return user;
}

//endregion Addresses

//region Waiting

/**
 Says why a wait for a running instance gave up, naming where the instance stood
 at the last read that answered, every read that failed and with what, what still
 bills, and the command that lists the project's machines.

 A read the provider could not answer says nothing about the instance, so the
 status named here is the one the last answering read gave, and the count of
 failed reads is the wait's own: a reader can tell an instance still building from
 one no read ever answered for.
 
 @param lastStatus - status the last answer read, or an empty string when no read answered
 
 @param name - VM name without the prefix, for the message
 
 @param readFailures - every read of the instance that gave no answer, in the words it gave
 
 @param timeoutMs - how long the wait had
 
 @returns the sentence the wait throws
 
 @example
 ```ts
 runningTimeoutMessage({ lastStatus: 'BUILD', name: 'dev-01', readFailures: [], timeoutMs: 300_000 });
 ```
 */
export function runningTimeoutMessage({
  lastStatus,
  name,
  readFailures,
  timeoutMs,
}: {
  readonly lastStatus: string;
  readonly name: string;
  readonly readFailures: readonly string[];
  readonly timeoutMs: number;
},): string {
  /**
   What the wait last saw of the instance, sentence by sentence, the first naming
   it and the bound.
   */
  const known = [
    `instance ${name} did not reach ${INSTANCE_RUNNING_STATUS} within ${String(timeoutMs,)}ms`,
    (lastStatus === '')
      ? 'no status was read from OVHcloud in that time'
      : `its last status was ${lastStatus}`,
  ];
  if (readFailures.length > 0) {
    known.push(failedReadsSentence({
      readFailures,
      subject: 'the instance',
    },),);
  }
  return `${known.join('; ',)}. OVHcloud bills an instance until it is deleted, so this machine is still being paid for. Check the project's machines with mvm --backend ovh list.`;
}

/**
 Says why a wait for a usable snapshot gave up, naming where the image stood at
 the last read that answered, every read that failed and with what, what still
 bills, and the command that lists the project's machines.

 This wait does not end the clone: the create that boots the image is attempted
 anyway, so OVHcloud's own answer says what is wrong with it. What this sentence
 says is what the wait knew when it stopped waiting.
 
 @param imageId - snapshot image the wait read
 
 @param lastStatus - status the last answer gave the image, or an empty string when no read answered
 
 @param readFailures - every read of the image that gave no answer, in the words it gave
 
 @param timeoutMs - how long the wait had
 
 @returns the sentence the wait says at its bound
 
 @example
 ```ts
 snapshotTimeoutMessage({ imageId: 'snapshot-1', lastStatus: 'saving', readFailures: [], timeoutMs: 120_000 });
 ```
 */
export function snapshotTimeoutMessage({
  imageId,
  lastStatus,
  readFailures,
  timeoutMs,
}: {
  readonly imageId: string;
  readonly lastStatus: string;
  readonly readFailures: readonly string[];
  readonly timeoutMs: number;
},): string {
  /**
   What the wait last saw of the image, sentence by sentence, the first naming it
   and the bound.
   */
  const known = [
    `snapshot ${imageId} did not report the status "${USABLE_IMAGE_STATUS}" within ${String(timeoutMs,)}ms`,
    (lastStatus === '')
      ? 'no status was read from OVHcloud in that time'
      : `its last status was ${lastStatus}`,
  ];
  if (readFailures.length > 0) {
    known.push(failedReadsSentence({
      readFailures,
      subject: 'the image',
    },),);
  }
  return `${known.join('; ')}. This clone tries to boot it anyway, so OVHcloud's own answer says what is wrong with it. OVHcloud bills a snapshot by its size every month until it is deleted, so this snapshot is still being paid for. Check the project's machines with mvm --backend ovh list.`;
}

/**
 Polls an instance until it reports itself running, saying each status it meets
 once, and reading again after a read the provider could not answer.

 A body that carries no `image` and an `imageId` that is the empty string is the
 state issue 6889 records: a create whose running body named no image read the
 project's whole image list as one image, before `766286ade7`. The answer now
 passes unseen, so the wait says it, at `info`, in the words the create's own log
 keeps: the region, and which of the two fields the body lacks. The machine
 stands while the wait runs, so nothing else of the answer is said.

 A read that fails for a moment says nothing about the instance, so this wait
 keeps the status the last answering read gave and reads again inside its own
 bound. Only a read the provider refused as a wrong request ends it at once,
 because no number of repeats mends a missing right or a signature the API will
 not accept.
 
 @param instanceId - instance to poll
 
 @param name - VM name without the prefix, for messages
 
 @param pollIntervalMs - delay between reads, {@link POLL_INTERVAL_MS} by default
 
 @param rl - logger for the status lines and the reads that failed, a module one by default
 
 @param timeoutMs - how long to read before giving up, {@link RUNNING_TIMEOUT_MS} by default

 @param now - clock the bound is measured against, `Date.now` by default, so a
 caller can run the bound on a clock of its own

 @param waitFor - the pause between two reads, {@link wait} by default, so that
 same caller can take the pause without waiting for it
 
 @returns the instance as it stands once running
 
 @throws Error when the instance reaches a failed status or outlasts the timeout
 
 @throws {@link OvhApiError} when a read is refused as a wrong request, which
 repeating cannot mend
 
 @example
 ```ts
 const running = await waitUntilRunning({ instanceId: 'abc', name: 'dev-01' });
 ```
 */
export async function waitUntilRunning({
  instanceId,
  name,
  now = Date.now,
  pollIntervalMs = POLL_INTERVAL_MS,
  rl,
  timeoutMs = RUNNING_TIMEOUT_MS,
  waitFor = wait,
}: {
  readonly instanceId: string;
  readonly name: string;
  readonly now?: () => number;
  readonly pollIntervalMs?: number;
  readonly rl?: Logger;
  readonly timeoutMs?: number;
  readonly waitFor?: (milliseconds: number,) => Promise<void>;
},): Promise<OvhInstance> {
  /**
   Logger scoped to this wait so its lines are namespaced.
   */
  const logger = rl ?? tagged({
    tag: waitUntilRunning.name,
    l,
  },);
  /**
   Deadline after which polling gives up, measured on the clock the caller gave.
   */
  const deadline = now() + timeoutMs;
  /**
   Statuses the polling reads, each kept once when it changes, so a status is said
   once and the give-up can name where the instance stood at the last answering
   read.
   */
  const seen: string[] = [];
  /**
   Every read that gave no answer, in the words it gave, oldest first.
   */
  const readFailures: string[] = [];
  while (now() < deadline) {
    /**
     The instance as it stands now, or what the provider said instead.
     */
    // oxlint-disable-next-line no-await-in-loop -- deliberate serial polling of one instance
    const read = await readForWait({
      read: function readInstance() {
        return getInstance({ instanceId, },);
      },
    },);
    if (read.kind === 'failed') {
      readFailures.push(read.detail,);
      logger.warn(
        `instance ${name} gave no read: ${read.detail}; reading it again in ${String(pollIntervalMs,)}ms`,
      );
      // oxlint-disable-next-line no-await-in-loop -- deliberate serial polling of one instance
      await waitFor(pollIntervalMs,);
      continue;
    }
    /**
     The instance as this read found it.
     */
    const instance = read.value;
    if (instance.status === INSTANCE_RUNNING_STATUS) {
      /**
       The state issue 6889 records, said at `info` so a create's own log keeps
       it: which of the two image fields this body lacks, and the empty
       `imageId` it carries. Nothing else of the answer, because the machine
       stands while this wait runs.
       */
      if ((instance.image === undefined) && (instance.imageId === '')) {
        logger.info(
          `the instance answer carries no image and an imageId that is the empty string, in region ${instance.region}`,
        );
      }
      return instance;
    }
    if (INSTANCE_FAILED_STATUSES.has(instance.status,)) {
      throw new Error(
        `instance ${name} reached the OVHcloud status ${instance.status} instead of running`,
      );
    }
    if (instance.status !== seen.at(-1,)) {
      logger.info(`instance ${name} is ${instance.status}`,);
      seen.push(instance.status,);
    }
    // oxlint-disable-next-line no-await-in-loop -- deliberate serial polling of one instance
    await waitFor(pollIntervalMs,);
  }
  throw new Error(
    runningTimeoutMessage({
      lastStatus: seen.at(-1,) ?? '',
      name,
      readFailures,
      timeoutMs,
    },),
  );
}

/**
 Waits for a snapshot image to become usable, then stops waiting.

 OVHcloud's image status values are not enumerated in the schema, so an
 unexpected value is not treated as a failure: the wait gives up at its deadline,
 says what it saw, and lets the create report OVHcloud's own answer. A read the
 provider could not answer is read again inside the same deadline, because it
 says nothing about the image, and a read the provider refused as a wrong request
 ends the clone at once.

 @param imageId - snapshot image to poll
 
 @param pollIntervalMs - delay between reads, {@link POLL_INTERVAL_MS} by default
 
 @param rl - logger for the reads that failed and the line said at the bound, a module one by default
 
 @param timeoutMs - how long to read before booting it anyway, {@link SNAPSHOT_TIMEOUT_MS} by default

 @param now - clock the bound is measured against, `Date.now` by default, so a
 caller can run the bound on a clock of its own

 @param waitFor - the pause between two reads, {@link wait} by default, so that
 same caller can take the pause without waiting for it
 
 @throws {@link OvhApiError} when a read is refused as a wrong request, which
 repeating cannot mend
 
 @example
 ```ts
 await waitForSnapshotReady({ imageId: 'abc' });
 ```
 */
export async function waitForSnapshotReady({
  imageId,
  now = Date.now,
  pollIntervalMs = POLL_INTERVAL_MS,
  rl,
  timeoutMs = SNAPSHOT_TIMEOUT_MS,
  waitFor = wait,
}: {
  readonly imageId: string;
  readonly now?: () => number;
  readonly pollIntervalMs?: number;
  readonly rl?: Logger;
  readonly timeoutMs?: number;
  readonly waitFor?: (milliseconds: number,) => Promise<void>;
},): Promise<void> {
  /**
   Logger scoped to this wait so its lines are namespaced.
   */
  const logger = rl ?? tagged({
    tag: waitForSnapshotReady.name,
    l,
  },);
  /**
   Deadline after which the create is attempted regardless, measured on the clock
   the caller gave.
   */
  const deadline = now() + timeoutMs;
  /**
   Statuses the answering reads gave, each kept when it changes, so the bound can
   name the one the last answering read gave.
   */
  const seen: string[] = [];
  /**
   Every read that gave no answer, in the words it gave, oldest first.
   */
  const readFailures: string[] = [];
  while (now() < deadline) {
    /**
     The image as it stands now, or what the provider said instead.
     */
    // oxlint-disable-next-line no-await-in-loop -- deliberate serial polling of one image
    const read = await readForWait({
      read: function readImage() {
        return getImage({ imageId, },);
      },
    },);
    if (read.kind === 'failed') {
      readFailures.push(read.detail,);
      logger.warn(
        `snapshot ${imageId} gave no read: ${read.detail}; reading it again in ${String(pollIntervalMs,)}ms`,
      );
      // oxlint-disable-next-line no-await-in-loop -- deliberate serial polling of one image
      await waitFor(pollIntervalMs,);
      continue;
    }
    /**
     The image as this read found it.
     */
    const image = read.value;
    if (image.status === USABLE_IMAGE_STATUS) {
      return;
    }
    if (image.status !== seen.at(-1,)) {
      seen.push(image.status,);
    }
    // oxlint-disable-next-line no-await-in-loop -- deliberate serial polling of one image
    await waitFor(pollIntervalMs,);
  }
  logger.warn(
    snapshotTimeoutMessage({
      imageId,
      lastStatus: seen.at(-1,) ?? '',
      readFailures,
      timeoutMs,
    },),
  );
}

//endregion Waiting
