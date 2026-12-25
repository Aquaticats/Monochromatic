/**
 Streaming one guest command line on an AWS `run-commit` machine over the
 Session Manager connection, answering its exit code.

 The command goes through `sudo` because the shared `run-commit` script keeps
 its checkout and toolchain below `/root`, which the Ubuntu image opens to root
 alone, and `ssh` enters the machine as its default account.

 @module
 */

import { shellLineFromWords, } from '../../exec-shell.ts';
import { requireSessionPlugin, } from './session-manager-connection.ts';
import { runConnectedStreaming, } from './session-manager-stream.ts';
import {
  AWS_EXEC_TIMEOUT_MS,
  AWS_GUEST_ACCOUNT,
} from './machine-settings.ts';
import { awsTargetOf, } from './ssh-through-session.ts';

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
  return ended.status ?? 1;
}

//endregion Streaming
