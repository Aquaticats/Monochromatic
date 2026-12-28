/**
 Streaming one guest command line on an AWS `run-commit` machine over the
 Session Manager connection, answering its exit code.

 The command goes through `sudo` because the shared `run-commit` script keeps
 its checkout and toolchain below `/root`, which the Ubuntu image opens to root
 alone, and `ssh` enters the machine as its default account.

 @module
 */

import { VM_PREFIX, } from '../../config.ts';
import { shellLineFromWords, } from '../../exec-shell.ts';
import { CONNECTION_LOST_EXIT_STATUS, } from '../run-commit/connection-lost.ts';
import {
  RUN_COMMIT_CONNECTION_LOST_EXIT_STATUS,
  connectionBrokeWhileRunningSentence,
} from '../run-commit/connection-gave-up.ts';
import {
  RUN_COMMIT_MACHINE_GONE_EXIT_STATUS,
  runCommitMachineGoneSentence,
} from '../run-commit/machine-gone.ts';
import {
  NO_AWS_RECORD,
  readAwsRecord,
} from './kept-on-this-computer.ts';
import { awsMachinesIn, } from './machines-found.ts';
import { requireSessionPlugin, } from './session-manager-connection.ts';
import { runConnectedStreaming, } from './session-manager-stream.ts';
import {
  AWS_EXEC_TIMEOUT_MS,
  AWS_GUEST_ACCOUNT,
} from './machine-settings.ts';
import { awsTargetOf, } from './ssh-through-session.ts';

//region Settling a broken connection

/**
 Says why a stream that ended with the connection's own status stopped, and
 answers the status the run ends with.

 @param name - machine name without mvm's prefix

 @param region - region the machine was made in

 @returns machine-gone status when the machine no longer runs, else connection-lost
 */
async function reportBrokenConnection({
  name,
  region,
}: {
  readonly name: string;
  readonly region: string;
},): Promise<number> {
  /**
   Name mvm prints for the machine.
   */
  const fullName = `${VM_PREFIX}${name}`;
  /**
   Machines Amazon still lists under the name, including ones shutting down.
   */
  const standing = await awsMachinesIn({
    name,
    region,
  },);
  /**
   Whether Amazon still lists a machine of the name that can run the command.
   */
  const runs = standing.some(function canRun(machine,) {
    return (machine.state === 'running') || (machine.state === 'pending');
  },);
  if (runs) {
    process.stderr
      .write(`${connectionBrokeWhileRunningSentence({ fullName, })}\n`,);
    return RUN_COMMIT_CONNECTION_LOST_EXIT_STATUS;
  }
  /**
   This computer's record of the machine, when it still stands.
   */
  const record = await readAwsRecord(name,);
  /**
   Whether the machine was rented at spot, from its lifecycle or its record.
   */
  const spot = standing.some(function isSpot(machine,) {
    return machine.spot;
  },) || ((record !== NO_AWS_RECORD) && (record.market === 'spot'));
  process.stderr
    .write(`${runCommitMachineGoneSentence({
    fullName,
    provider: 'aws',
    spotTakenBack: spot,
  })}\n`,);
  return RUN_COMMIT_MACHINE_GONE_EXIT_STATUS;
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
  signal,
  words,
}: {
  readonly name: string;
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
      name,
      region,
    },);
  }
  return ended.status ?? 1;
}

//endregion Streaming
