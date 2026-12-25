/**
 Waiting on OVHcloud instances and snapshots: polling one instance until it
 reports itself running, polling a snapshot image until it reports itself
 usable, and the sentences each wait says when its bound passes.

 `instances.ts` re-exports these beside the reads that resolve a machine.

 @module
 */

import { wait, } from '@monochromatic-dev/async-time-core/ts';
import {
  tagged,
  type Logger,
} from '@monochromatic-dev/logger-core/ts';

import {
  getImage,
  getInstance,
} from './api-resources.ts';
import { POLL_INTERVAL_MS, } from './polling.ts';
import {
  failedReadsSentence,
  readForWait,
} from './repeatable-reads.ts';
import {
  INSTANCE_FAILED_STATUSES,
  INSTANCE_RUNNING_STATUS,
  type OvhInstance,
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
export const RUNNING_TIMEOUT_MS = 300_000;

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
