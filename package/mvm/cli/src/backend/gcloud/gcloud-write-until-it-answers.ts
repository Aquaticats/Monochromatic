/**
 Sending one Compute Engine write until Google answers: a call that got no
 answer is asked again with the same request id, after pauses that grow, inside
 the bound the shared gcloud-call helper names. A delete that answers not found
 on a repeat is done, as it already went; and a delete that stays unanswered
 until the bound is decided by one read of the listing, so a machine, disk, image,
 snapshot, router or NAT that is gone is reported gone.

 @module
 */

import { caughtValueText, } from '@monochromatic-dev/caught-value-core/ts';
import { tagged, } from '@monochromatic-dev/logger-core/ts';

import {
  askGcloudUntilItAnswers,
  GCLOUD_CALL_ANSWERED,
  GcloudNoAnswerError,
} from './a-gcloud-call-that-got-no-answer.ts';
import { LIST_TIMEOUT_MS, } from './config.ts';
import { parseGcloudJson, } from './gcloud-answer-json.ts';
import {
  listGcloudDisks,
  listGcloudMachines,
} from './machine-presence.ts';
import { newWriteRequestId, } from './gcloud-https-write-requests.ts';
import { isRecord, } from './record-fields.ts';
import { listGcloudRouters, } from './router-and-nat-records.ts';
import {
  runGcloud,
  type GcloudAnswer,
  type GcloudProject,
} from './runner.ts';

//region Constants

/**
 Logger root for mvm after removing the package log shim.
 */
const l = tagged({ tag: 'mvm', },);

//endregion Constants

//region Answers

/**
 Why one write answer is one that got no answer, or undefined when Google
 answered the call.

 @param answer - what the command or HTTPS write answered

 @returns the masked reason, or undefined for an answer

 @example
 ```ts
 writeGotNoAnswer({ status: 0, stderr: '', stdout: '', timedOut: false }); // undefined
 ```
 */
function writeGotNoAnswer(answer: GcloudAnswer,): string | typeof GCLOUD_CALL_ANSWERED {
  if (answer.apiUnanswered === true)
    return (answer.stderr === '') ? 'the Google Cloud API gave no answer' : answer.stderr;
  if (answer.timedOut)
    return (answer.stderr === '') ? 'the command did not finish before its deadline' : answer.stderr;
  return GCLOUD_CALL_ANSWERED;
}

/**
 Whether one failed answer says Google Cloud no longer holds the resource a
 delete named.

 @param answer - what the write answered

 @returns whether the answer is a not-found refusal

 @example
 ```ts
 writeAnswerSaysNotFound({ status: 1, stderr: 'HTTP 404: notFound', stdout: '', timedOut: false }); // true
 ```
 */
function writeAnswerSaysNotFound(answer: GcloudAnswer,): boolean {
  /**
   Both answer streams lower-cased, read only here and never quoted.
   */
  const text = `${answer.stderr}${answer.stdout}`.toLowerCase();
  return text.includes('notfound',) || text.includes('not found',);
}

/**
 The answer of a write that is done without a fresh operation record, with any
 output the provider answered kept.

 @param answer - last answer seen, when any

 @returns a successful answer

 @example
 ```ts
 writeDoneAnswer({ status: 0, stderr: '', stdout: '{}', timedOut: false });
 ```
 */
function writeDoneAnswer(answer?: GcloudAnswer,): GcloudAnswer {
  return {
    status: 0,
    stderr: '',
    stdout: answer?.stdout ?? '',
    timedOut: false,
  };
}

/**
 Last answer of a write whose tries stayed unanswered, as a failed answer.

 @param failure - bound error the helper threw, when it threw one

 @param last - last answer a try saw, when any

 @returns the last answer, or an unanswered answer naming the failure

 @example
 ```ts
 unansweredAfterTheBound({ failure, last });
 ```
 */
function unansweredAfterTheBound({
  failure,
  last,
}: {
  readonly failure?: unknown;
  readonly last?: GcloudAnswer;
},): GcloudAnswer {
  if (last !== undefined)
    return last;
  return {
    apiUnanswered: true,
    stderr: (failure === undefined) ? '' : caughtValueText(failure,),
    stdout: '',
    timedOut: false,
  };
}

//endregion Answers

//region Listing

/**
 A delete whose unanswered bound one listing read can settle: the kind of
 resource and the fields its listing names it by.
 */
export type GcloudDeleteConfirmGone =
  | {
    readonly kind: 'disks' | 'instances';
    readonly name: string;
    readonly zone: string
  }
    | {
      readonly kind: 'images' | 'snapshots';
      readonly name: string
    }
    | {
      readonly kind: 'routers';
      readonly name: string;
      readonly region: string
    }
    | {
      readonly kind: 'router-nats';
      readonly name: string;
      readonly region: string;
      readonly router: string
    };

/**
 Reads the listed resource once to decide whether a delete whose call stayed
 unanswered is already done. A listing that cannot be read says it still stands,
 so only an answering read can settle it.

 @param confirmGone - resource kind and the fields its listing names it by

 @param project - project the commands run in

 @returns whether the listing answered and no longer holds the resource

 @example
 ```ts
 await writeResourceIsGone({ confirmGone: { kind: 'instances', name: 'mvm-dev', zone: 'us-central1-a' }, project });
 ```
 */
async function writeResourceIsGone({
  confirmGone,
  project,
}: {
  readonly confirmGone: GcloudDeleteConfirmGone;
  readonly project: GcloudProject;
},): Promise<boolean> {
  try {
    if (confirmGone.kind === 'instances') {
      /**
       Machines the listing holds in the zone.
       */
      const machines = await listGcloudMachines({
        project,
        zones: [confirmGone.zone,],
      },);
      return !machines.some(function sameMachine(machine,) {
        return machine.fullName === confirmGone.name;
      },);
    }
    if (confirmGone.kind === 'disks') {
      /**
       Disks the listing holds in the zone.
       */
      const disks = await listGcloudDisks({
        project,
        zones: [confirmGone.zone,],
      },);
      return !disks.some(function sameDisk(disk,) {
        return disk.name === confirmGone.name;
      },);
    }
    if (confirmGone.kind === 'images') {
      /**
       What the images listing answered.
       */
      const answer = await runGcloud({
        args: [
          'compute',
          'images',
          'list',
          '--no-standard-images',
          `--filter=name=${confirmGone.name}`,
          ...project.projectArgs,
        ],
        deadlineMs: LIST_TIMEOUT_MS,
      },);
      /**
       Listed images.
       */
      const listed = parseGcloudJson({
        answer,
        project: project.id,
        what: 'images list',
      },);
      if (!Array.isArray(listed,))
        return false;
      return !listed.some(function sameImage(entry,) {
        return isRecord(entry,) && (entry.name === confirmGone.name);
      },);
    }
    if (confirmGone.kind === 'snapshots') {
      /**
       What the snapshots listing answered.
       */
      const answer = await runGcloud({
        args: [
          'compute',
          'snapshots',
          'list',
          `--filter=name=${confirmGone.name}`,
          ...project.projectArgs,
        ],
        deadlineMs: LIST_TIMEOUT_MS,
      },);
      /**
       Listed snapshots.
       */
      const listed = parseGcloudJson({
        answer,
        project: project.id,
        what: 'snapshots list',
      },);
      if (!Array.isArray(listed,))
        return false;
      return !listed.some(function sameSnapshot(entry,) {
        return isRecord(entry,) && (entry.name === confirmGone.name);
      },);
    }
    /**
     Routers the listing holds in the project.
     */
    const routers = await listGcloudRouters({
      deadlineMs: LIST_TIMEOUT_MS,
      project,
    },);
    if (confirmGone.kind === 'routers') {
      return !routers.some(function sameRouter(router,) {
        return (router.name === confirmGone.name)
          && (router.region === confirmGone.region);
      },);
    }
    if (confirmGone.kind !== 'router-nats')
      throw new Error('the delete names no resource a listing can settle',);
    /**
     Router that held the NAT, when it still stands.
     */
    const router = routers.find(function sameRouter(candidate,) {
      return (candidate.name === confirmGone.router)
        && (candidate.region === confirmGone.region);
    },);
    if (router === undefined)
      return true;
    return !router.nats
      .some(function sameNat(nat,) {
        return nat.name === confirmGone.name;
      },);
  }
  catch (error: unknown) {
    l.debug(`the listing that would decide the delete of ${confirmGone.name} could not be read: ${String(error,)}`,);
    return false;
  }
}

//endregion Listing

//region Writing

/**
 Sends one Compute Engine write until it answers, asking again with the same
 request id after growing pauses when an answer got no answer. A delete that
 answers not found on a repeat is done, and a delete still unanswered at the
 bound is settled by one read of the listing.

 @param answerWhenAccepted - whether a delete is answered when Google returned
 its operation, without waiting for the operation to finish

 @param args - gcloud words after the executable

 @param confirmGone - resource a delete names, whose listing decides an
 unanswered bound; absent for a write whose effect a listing cannot prove

 @param deadlineMs - milliseconds one try may take, or omitted

 @param project - project the commands run in

 @param signal - abort signal that ends the wait at once, when any

 @param what - operation named in the failure and debug line

 @returns the answer of the write, or of the listing that decided it gone

 @example
 ```ts
 const answer = await sendGcloudWriteUntilItAnswers({
   args: ['compute', 'instances', 'delete', 'mvm-dev', '--zone=us-central1-a', '--quiet'],
   confirmGone: { kind: 'instances', name: 'mvm-dev', zone: 'us-central1-a' },
   project,
   what: 'deleting Google Cloud instance mvm-dev in us-central1-a',
 });
 ```
 */
export async function sendGcloudWriteUntilItAnswers({
  answerWhenAccepted,
  args,
  confirmGone,
  deadlineMs,
  project,
  signal,
  what,
}: {
  readonly answerWhenAccepted?: boolean;
  readonly args: readonly string[];
  readonly confirmGone?: GcloudDeleteConfirmGone;
  readonly deadlineMs?: number;
  readonly project: GcloudProject;
  readonly signal?: AbortSignal;
  readonly what: string;
},): Promise<GcloudAnswer> {
  /**
   Request id of this write wish, sent with every repeat so Google makes or
   ends the same resource once.
   */
  const requestId = newWriteRequestId();
  /**
   Last answer a try gave, for the bound's listing decision and failure words.
   */
  const last: { answer?: GcloudAnswer; } = {};
  /**
   Error the helper threw when the bound passed, when it threw.
   */
  const bound: { error?: unknown; } = {};
  try {
    return await askGcloudUntilItAnswers({
      ask: async function oneWrite(attempt,): Promise<GcloudAnswer> {
        /**
         What this try answered.
         */
        const answer = await runGcloud({
          ...((answerWhenAccepted === true) ? { answerWhenAccepted: true, } : {}),
          args,
          ...((deadlineMs === undefined) ? {} : { deadlineMs, }),
          requestId,
          ...((signal === undefined) ? {} : { signal, }),
        },);
        last.answer = answer;
        if ((confirmGone !== undefined)
          && (attempt > 0)
          && (answer.status !== 0)
          && writeAnswerSaysNotFound(answer,)) {
          return writeDoneAnswer(answer,);
        }
        return answer;
      },
      ...((signal === undefined) ? {} : { signal, }),
      unanswered: writeGotNoAnswer,
      what,
    },);
  }
  catch (error: unknown) {
    if (!(error instanceof GcloudNoAnswerError))
      throw error;
    bound.error = error;
  }
  if ((signal?.aborted === true) || (confirmGone === undefined)) {
    return unansweredAfterTheBound({
      failure: bound.error,
      ...((last.answer === undefined) ? {} : { last: last.answer, }),
    },);
  }
  /**
   Whether the listing answered that the deleted resource is gone.
   */
  const gone = await writeResourceIsGone({
    confirmGone,
    project,
  },);
  if (gone)
    return writeDoneAnswer(last.answer,);
  return unansweredAfterTheBound({
    failure: bound.error,
    ...((last.answer === undefined) ? {} : { last: last.answer, }),
  },);
}

//endregion Writing
