/**
 The parts a Google Cloud clone uses: naming its temporary snapshot, deleting that
 snapshot quietly, describing the clone attempt, and judging a create answer.

 @module
 */

import { randomBytes, } from 'node:crypto';

import { VM_PREFIX, } from '../../config.ts';
import {
  bootDiskTypeForMachineType,
  DELETE_TIMEOUT_MS,
} from './config.ts';
import type { CreateAnswerRead, } from './create-answer.ts';
import { GCLOUD_CREATE_TIMEOUT_MS, } from './create-limits.ts';
import type { GcloudCreateAttempt, } from './create-size.ts';
import { sendGcloudWriteUntilItAnswers, } from './gcloud-write-until-it-answers.ts';
import { maskGcloudText, } from './masking.ts';
import {
  runGcloud,
  type GcloudAnswer,
  type GcloudProject,
} from './runner.ts';
import type { GcloudMachine, } from './types.ts';

//region Constants

/**
 Bytes of randomness in a temporary snapshot's name suffix.
 */
const SNAPSHOT_SUFFIX_BYTES = 4;

/**
 Longest part of the destination name a snapshot name carries before its random
 suffix, keeping the snapshot name within Compute Engine's 63-character limit.
 */
const SNAPSHOT_NAME_DESTINATION_CHARS = 40;

/**
 Label list a clone's temporary snapshot carries.
 */
const SNAPSHOT_LABELS = 'mvm=true';

//endregion Constants

//region Snapshot name and cleanup

/**
 Builds the snapshot name one clone creates.

 @param destination - destination VM name without the mvm- prefix

 @returns a valid Compute Engine snapshot name under 63 characters

 @example
 ```ts
 const name = snapshotNameOf('dev-02');
 ```
 */
export function snapshotNameOf(destination: string,): string {
  /**
   Random suffix keeping two clones of one destination from colliding.
   */
  const suffix = randomBytes(SNAPSHOT_SUFFIX_BYTES,)
    .toString('hex',);
  return `${VM_PREFIX}clone-${destination.slice(
    0,
    SNAPSHOT_NAME_DESTINATION_CHARS,
  )}-${suffix}`;
}

/**
 The label list a temporary snapshot carries.

 @returns the label list

 @example
 ```ts
 snapshotLabels();
 ```
 */
export function snapshotLabels(): string {
  return SNAPSHOT_LABELS;
}

/**
 Deletes a temporary snapshot quietly, logging rather than throwing when the
 cleanup fails.

 @param deadlineMs - milliseconds one delete try may take

 @param name - snapshot name to delete

 @param project - project the command runs in

 @param rl - logger the cleanup reports through

 @example
 ```ts
 await deleteSnapshotQuietly({ name: 'mvm-clone-dev', project, rl });
 ```
 */
export async function deleteSnapshotQuietly({
  deadlineMs = DELETE_TIMEOUT_MS,
  name,
  project,
  rl,
}: {
  readonly deadlineMs?: number;
  readonly name: string;
  readonly project: GcloudProject;
  readonly rl: {
    readonly debug: (message: string,) => void;
    readonly info: (message: string,) => void
  };
},): Promise<void> {
  /**
   What the snapshot delete command answered, asked again when Google gave no
   answer and settled by the snapshots listing at the bound.
   */
  const answer = await sendGcloudWriteUntilItAnswers({
    args: [
      'compute',
      'snapshots',
      'delete',
      name,
      '--quiet',
      ...project.projectArgs,
    ],
    confirmGone: {
      kind: 'snapshots',
      name,
    },
    deadlineMs,
    project,
    what: `deleting temporary snapshot ${name}`,
  },);
  if ((answer.timedOut) || (answer.status !== 0)) {
    /**
     The delete command's masked words.
     */
    const said = maskGcloudText({
      project: project.id,
      text: `${answer.stderr}${answer.stdout}`.trim(),
    },);
    /**
     Whether the delete stayed without an answer, so the snapshot may still stand.
     */
    const unanswered = (answer.timedOut) || (answer.apiUnanswered === true);
    rl.info(
      `deleting the temporary snapshot ${name} failed: ${
        answer.timedOut
          ? 'it did not finish before its deadline'
          : ((answer.apiUnanswered === true) ? 'the request got no answer' : `it exited ${String(answer.status,)}`)
      }${(said === '') ? '' : `: ${said}`}${unanswered ? `; the snapshot ${name} may still stand` : ''}`,
    );
  }
}

//endregion Snapshot name and cleanup

//region Clone attempt

/**
 Builds the clone attempt in the source machine's zone and machine type.

 @param machineType - machine type the clone asks for

 @param source - source machine read from the listing

 @returns the attempt's zone, type and disk facts

 @example
 ```ts
 const attempt = cloneAttempt({ machineType: 'n4-highcpu-4', source });
 ```
 */
export function cloneAttempt({
  machineType,
  source,
}: {
  readonly machineType: string;
  readonly source: GcloudMachine;
},): GcloudCreateAttempt {
  return {
    bootDiskType: bootDiskTypeForMachineType(machineType,),
    machineType,
    memoryGiB: 0,
    priceList: {
      reason: 'a clone keeps its source size and reads no size price list',
      status: 'unavailable',
    },
    region: source.region,
    vcpus: 0,
    zone: source.zone,
  };
}

//endregion Clone attempt

//region Answer checks

/**
 The masked words of one create answer.

 @param answer - what the create command answered

 @param project - project record whose id is masked

 @returns the trimmed masked words

 @example
 ```ts
 const said = maskedCreateWords({ answer, project });
 ```
 */
export function maskedCreateWords({
  answer,
  project,
}: {
  readonly answer: GcloudAnswer;
  readonly project: GcloudProject;
},): string {
  return maskGcloudText({
    project: project.id,
    text: `${answer.stderr}${answer.stdout}`.trim(),
  },);
}

/**
 Whether a failed create answer refused the zone for capacity.

 @param answer - what the failed create command answered

 @returns whether the refusal carried a capacity code

 @example
 ```ts
 isCapacityAnswer({ stderr: 'code: ZONE_RESOURCE_POOL_EXHAUSTED', status: 1, stdout: '', timedOut: false }); // true
 ```
 */
export function isCapacityAnswer(answer: GcloudAnswer,): boolean {
  /**
   Both streams lower-cased, read only here and never quoted.
   */
  const text = `${answer.stderr}${answer.stdout}`.toLowerCase();
  return text.includes('zone_resource_pool_exhausted',);
}

/**
 Throws when one run of a clone's `gcloud compute instances create` answered
 with neither success nor a usable machine.

 @param answer - what the create command answered

 @param project - project record whose id is masked

 @param readMachine - reader returning the machine an answer names, or its problem

 @param what - action named in the refusal

 @throws Error unless the command succeeded and its answer named a machine

 @example
 ```ts
 assertCreateSucceeded({ answer, project, readMachine, what: 'cloning dev into dev-02' });
 ```
 */
export function assertCreateSucceeded({
  answer,
  project,
  readMachine,
  what,
}: {
  readonly answer: GcloudAnswer;
  readonly project: GcloudProject;
  readonly readMachine: (answer: GcloudAnswer,) => CreateAnswerRead;
  readonly what: string;
},): void {
  if (answer.timedOut) {
    /**
     The command's masked words.
     */
    const said = maskedCreateWords({
      answer,
      project,
    },);
    throw new Error(
      `${what} failed: the gcloud command did not finish before its ${String(GCLOUD_CREATE_TIMEOUT_MS,)}ms deadline${(said === '') ? '' : `: ${said}`}`,
    );
  }
  if (answer.status === 0) {
    /**
     What reading the create answer found.
     */
    const read = readMachine(answer,);
    if (read.machine === undefined) {
      throw new Error(
        `${what} failed after an answer this code could not read: ${read.problem}`,
      );
    }
    return;
  }
  /**
   The command's masked words, or a plain status clause when silent.
   */
  const said = maskedCreateWords({
    answer,
    project,
  },);
  throw new Error(
    `${what} failed: ${(said === '') ? `gcloud compute instances create exited ${String(answer.status,)}` : said}`,
  );
}

//endregion Answer checks
