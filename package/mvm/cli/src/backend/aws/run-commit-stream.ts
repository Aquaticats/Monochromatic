/**
 Streaming one guest command line on an AWS `run-commit` machine over the
 Session Manager connection, answering its exit code.

 The command goes through `sudo` because the shared `run-commit` script keeps
 its checkout and toolchain below `/root`, which the Ubuntu image opens to root
 alone, and `ssh` enters the machine as its default account.

 @module
 */

import { wait, } from '@monochromatic-dev/async-time-core/ts';
import { caughtValueText, } from '@monochromatic-dev/caught-value-core/ts';
import { tagged, } from '@monochromatic-dev/logger-core/ts';

import { VM_PREFIX, } from '../../config.ts';
import { shellLineFromWords, } from '../../exec-shell.ts';
import { CONNECTION_LOST_EXIT_STATUS, } from '../run-commit/connection-lost.ts';
import {
  RUN_COMMIT_CONNECTION_LOST_EXIT_STATUS,
  connectionBrokeAmazonUnansweredSentence,
  connectionBrokeWhileRunningSentence,
} from '../run-commit/connection-gave-up.ts';
import {
  NO_COMMAND_STATUS,
  RUN_COMMIT_COMMAND_STATUS_PATH,
  commandStatusFromText,
} from '../run-commit/run-commit-command-status.ts';
import {
  MACHINE_STILL_STANDS,
  RUN_COMMIT_MACHINE_GONE_EXIT_STATUS,
  runCommitMachineGoneSentence,
  type RunCommitMachineGoneReason,
} from '../run-commit/machine-gone.ts';
import {
  awsMachinesOfNameIncludingEnded,
  awsSpotStatusOfInstance,
} from './machines-found.ts';
import { awsMachineEndReason, } from './machine-end-reason.ts';
import {
  AWS_EXEC_TIMEOUT_MS,
  AWS_GUEST_ACCOUNT,
  awsRetryMs,
} from './machine-settings.ts';
import {
  requireSessionPlugin,
  runConnected,
} from './session-manager-connection.ts';
import { runConnectedStreaming, } from './session-manager-stream.ts';
import { awsTargetOf, } from './ssh-through-session.ts';

/**
 Logger root for mvm after removing the package log shim.
 */
const l = tagged({ tag: 'mvm', },);

//region Constants

/**
 Longest the tries asking Amazon about the machine take together, in
 milliseconds.

 It matches the bounded answer wait for `gcloud` (`a-gcloud-call-that-got-no-answer.ts`):
 a machine that is really gone is named by the first answer, while a computer
 without network is not waited on for ever.
 */
const AMAZON_ANSWER_WAIT_MS = 120_000;

/**
 Longest one ask of Amazon about the machine may take, in milliseconds: three
 such tries and the pauses between them fit inside {@link AMAZON_ANSWER_WAIT_MS}.
 */
const AMAZON_ANSWER_TRY_MS = 30_000;

/**
 How many tries ask Amazon about the machine before the run gives up.
 */
const AMAZON_ANSWER_TRIES = 3;

/**
 Longest the short connection reading the guest's command status file may take,
 in milliseconds.

 On 2026-12-25 one `aws ssm start-session` exec answered in 8 to 19 seconds, so
 30 seconds leaves room for the `cat` after it without holding a broken run.
 */
const COMMAND_STATUS_QUESTION_MS = 30_000;

//endregion Constants

//region Settling a broken connection

/**
 What asking Amazon about one machine came to.
 */
type AmazonMachineAnswer =
  | {
    readonly kind: 'gone';
    readonly spotStatus: string;
    readonly stateReason: string;
  }
    | {
      readonly kind: 'no-answer';
    }
    | {
      readonly kind: 'runs';
    };

/**
 Asks Amazon with a bound and a few tries whether the machine still runs and,
 when it does not, why Amazon says it ended.

 @param instanceId - Amazon's id of the machine

 @param name - machine name without mvm's prefix

 @param region - region the machine was made in

 @returns whether it runs, its end reasons, or that Amazon gave no answer
 */
async function askAmazonAboutMachine({
  instanceId,
  name,
  region,
}: {
  readonly instanceId: string;
  readonly name: string;
  readonly region: string;
},): Promise<AmazonMachineAnswer> {
  /**
   When the tries must stop.
   */
  const deadline = Date.now() + AMAZON_ANSWER_WAIT_MS;
  for (let attempt = 1; attempt <= AMAZON_ANSWER_TRIES; attempt += 1) {
    /**
     Time left inside the whole bound.
     */
    const remaining = deadline - Date.now();
    if (remaining <= 0)
      break;
    try {
      /**
       Signal bounding this one ask.
       */
      const tryMs = Math.min(
        AMAZON_ANSWER_TRY_MS,
        remaining,
      );
      /**
       Signal bounding this one ask.
       */
      const signal = AbortSignal.timeout(tryMs,);
      /**
       Machines Amazon lists under the name, ended ones too.
       */
      // oxlint-disable-next-line no-await-in-loop -- one ask at a time after the previous one failed
      const machines = await awsMachinesOfNameIncludingEnded({
        name,
        region,
        signal,
      },);
      /**
       The machine asked about, when Amazon still lists it.
       */
      const machine = machines.find(function sameId(candidate,) {
        return candidate.id === instanceId;
      },) ?? machines[0];
      if ((machine !== undefined)
        && ((machine.state === 'running') || (machine.state === 'pending'))) {
        return { kind: 'runs', };
      }
      /**
       Amazon's spot request status code, empty when it lists none.
       */
      let spotStatus = '';
      try {
        // oxlint-disable-next-line no-await-in-loop -- one ask at a time after the listing answered
        spotStatus = await awsSpotStatusOfInstance({
          instanceId,
          region,
          signal,
        },);
      }
      catch (error: unknown) {
        l.debug(`could not read the spot request status of ${instanceId}: ${caughtValueText(error,)}`,);
      }
      return {
        kind: 'gone',
        spotStatus,
        stateReason: machine?.stateReason ?? '',
      };
    }
    catch (error: unknown) {
      l.debug(`asking Amazon about ${name} failed on try ${String(attempt,)}: ${caughtValueText(error,)}`,);
      if (attempt === AMAZON_ANSWER_TRIES)
        break;
      /**
       Pause before the next try, bounded by the time left.
       */
      const pause = Math.min(
        awsRetryMs(),
        Math.max(
          0,
          deadline - Date.now(),
        ),
      );
      if (pause > 0) {
        // oxlint-disable-next-line no-await-in-loop -- one pause before the next ask
        await wait(pause,);
      }
    }
  }
  return { kind: 'no-answer', };
}

/**
 Reads the exit status the command phase left in the guest over one short
 connection, or answers undefined when that connection fails or no status
 stands there.

 @param instanceId - Amazon's id of the machine

 @param region - region the machine was made in

 @returns the command's own exit status, or undefined
 */
async function readCommandStatusOverShortConnection({
  instanceId,
  region,
}: {
  readonly instanceId: string;
  readonly region: string;
},): Promise<number | typeof NO_COMMAND_STATUS> {
  /**
   Line the guest's shell reads to print the status file as root.
   */
  const command = shellLineFromWords({
    osFamily: 'linux',
    words: [
      'sudo',
      '--non-interactive',
      '--',
      'cat',
      '--',
      RUN_COMMIT_COMMAND_STATUS_PATH,
    ],
  },);
  try {
    /**
     What the short connection answered.
     */
    const answer = await runConnected({
      args: [
        `${AWS_GUEST_ACCOUNT}@${instanceId}`,
        command,
      ],
      deadlineMs: COMMAND_STATUS_QUESTION_MS,
      region,
      tool: 'ssh',
    },);
    if (answer.timedOut || (answer.status !== 0))
      return NO_COMMAND_STATUS;
    /**
     Trimmed text the guest's status file held.
     */
    const printed = answer.stdout
      .trim();
    return commandStatusFromText(printed,);
  }
  catch (error: unknown) {
    l.debug(`could not read the command status of ${instanceId}: ${caughtValueText(error,)}`,);
    return NO_COMMAND_STATUS;
  }
}

/**
 Says why a stream that ended with the connection's own status stopped, and
 answers the status the run ends with.

 @param instanceId - Amazon's id of the machine

 @param name - machine name without mvm's prefix

 @param region - region the machine was made in

 @returns the command's own status, machine-gone status, or connection-lost status
 */
async function reportBrokenConnection({
  instanceId,
  name,
  onMachineGone,
  region,
}: {
  readonly instanceId: string;
  readonly name: string;
  readonly onMachineGone?: (reason: RunCommitMachineGoneReason,) => void;
  readonly region: string;
},): Promise<number> {
  /**
   Name mvm prints for the machine.
   */
  const fullName = `${VM_PREFIX}${name}`;
  /**
   What Amazon said about the machine.
   */
  const answer = await askAmazonAboutMachine({
    instanceId,
    name,
    region,
  },);
  if (answer.kind === 'no-answer') {
    process.stderr
      .write(`${connectionBrokeAmazonUnansweredSentence({ fullName, })}\n`,);
    return RUN_COMMIT_CONNECTION_LOST_EXIT_STATUS;
  }
  if (answer.kind === 'runs') {
    /**
     Status the guest's command phase left in its status file, when one stands.
     */
    const status = await readCommandStatusOverShortConnection({
      instanceId,
      region,
    },);
    if ((typeof status) === 'number')
      return status;
    process.stderr
      .write(`${connectionBrokeWhileRunningSentence({ fullName, })}\n`,);
    return RUN_COMMIT_CONNECTION_LOST_EXIT_STATUS;
  }
  /**
   Reason Amazon gave for the machine's end.
   */
  const reason = awsMachineEndReason({
    spotStatus: answer.spotStatus,
    stateReason: answer.stateReason,
  },);
  onMachineGone?.(reason,);
  process.stderr
    .write(`${runCommitMachineGoneSentence({
    fullName,
    provider: 'aws',
    reason,
  })}\n`,);
  return RUN_COMMIT_MACHINE_GONE_EXIT_STATUS;
}

/**
 Asks Amazon whether the named machine still runs after a named result file
 failed to come back, as a loss during a command asks.

 @param name - machine name without mvm's prefix

 @returns why the machine is gone when Amazon says it is, or that it stands

 @example
 ```ts
 const reason = await awsMachineGoneReasonAfterPull('dev');
 ```
 */
export async function awsMachineGoneReasonAfterPull(name: string,): Promise<RunCommitMachineGoneReason | typeof MACHINE_STILL_STANDS> {
  /**
   Machine this name stands for.
   */
  const {
    instanceId,
    region,
  } = await awsTargetOf(name,);
  /**
   What Amazon said about the machine.
   */
  const answer = await askAmazonAboutMachine({
    instanceId,
    name,
    region,
  },);
  if (answer.kind !== 'gone')
    return MACHINE_STILL_STANDS;
  return awsMachineEndReason({
    spotStatus: answer.spotStatus,
    stateReason: answer.stateReason,
  },);
}

//endregion Settling a broken connection

//region Streaming

/**
 Runs one guest command line as root and streams both output streams as they
 arrive.

 @param name - machine name without mvm's prefix

 @param signal - abort signal that stops the command when the run is interrupted

 @param words - guest command words

 @returns the guest command's exit code

 @throws Error when the machine cannot be reached or the command does not end in time

 @example
 ```ts
 const status = await streamAwsCommand({ name: 'wt-e1a2b3c4', words: ['sh', '-c', 'true'] });
 ```
 */
export async function streamAwsCommand({
  name,
  onMachineGone,
  signal,
  words,
}: {
  readonly name: string;
  readonly onMachineGone?: (reason: RunCommitMachineGoneReason,) => void;
  readonly signal?: AbortSignal;
  readonly words: readonly string[];
},): Promise<number> {
  await requireSessionPlugin();
  /**
   Machine this name stands for.
   */
  const {
    instanceId,
    region,
  } = await awsTargetOf(name,);
  /**
   Line the guest's shell reads, run as root.
   */
  const command = shellLineFromWords({
    osFamily: 'linux',
    words: [
      'sudo',
      '--non-interactive',
      '--',
      ...words,
    ],
  },);
  /**
   How the streamed command ended.
   */
  const ended = await runConnectedStreaming({
    args: [
      `${AWS_GUEST_ACCOUNT}@${instanceId}`,
      command,
    ],
    deadlineMs: AWS_EXEC_TIMEOUT_MS,
    region,
    ...(signal === undefined ? {} : { signal, }),
  },);
  if (ended.timedOut) {
    throw new Error(`the command for run-commit on ${name} did not finish before its ${String(AWS_EXEC_TIMEOUT_MS,)}ms deadline`,);
  }
  if (ended.status === CONNECTION_LOST_EXIT_STATUS) {
    return await reportBrokenConnection({
      instanceId,
      name,
      ...((onMachineGone === undefined) ? {} : { onMachineGone, }),
      region,
    },);
  }
  return ended.status ?? 1;
}

//endregion Streaming
