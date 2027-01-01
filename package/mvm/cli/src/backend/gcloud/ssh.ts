/**
 Running commands on a Google Cloud machine over a kept SSH connection
 (`./kept-ssh-connection.ts`), through `gcloud compute ssh` where none can be
 kept, and an interactive shell through `gcloud compute ssh`.

 Standard input is forwarded on `exec` only when the caller asked for it;
 without that it is already at its end, so a command that reads its input does
 not wait for input that never comes.

 @module
 */

import { tagged, } from '@monochromatic-dev/logger-core/ts';

import { VM_PREFIX, } from '../../config.ts';
import type { ExecResult, } from '../../exec.ts';
import { shellLineFromWords, } from '../../exec-shell.ts';
import {
  commandInRunCommitMachineOf,
  runCommitCommandContextOf,
} from '../run-commit/exec-context.ts';
import { gcloudGuestAccountOf, } from './cachyos-guest.ts';
import { runGcloudWaitingForIap, } from './iap-not-ready-retry.ts';
import { runOnGcloudMachine, } from './kept-ssh-connection.ts';
import { maskGcloudText, } from './masking.ts';
import type { GcloudAnswer, } from './runner.ts';
import { runGcloudInteractive, } from './ssh-interactive.ts';
import {
  resolveGcloudTarget,
  targetSshArgs,
} from './target.ts';

/**
 Logger root for mvm after removing the package log shim.

 @example
 ```ts
 const rl = tagged({ tag: someFunction.name, l, });
 ```
 */
const l = tagged({ tag: 'mvm', },);

//region Constants

/**
 Longest one `gcloud compute ssh` command may take before mvm stops it.

 It reuses the Beam backend's one-hour exec bound
 (`package/mvm/cli/src/backend/beam/beam-exec-answer.ts`, `EXEC_TIMEOUT_MS`),
 which keeps a stuck command from waiting forever while leaving room for the
 work mvm hands a machine.
 */
export const GCLOUD_EXEC_TIMEOUT_MS = 3_600_000;

//endregion Constants

//region Exec

/**
 The exec result one answer gives.

 @param answer - what the command answered

 @param name - VM name for the message

 @param project - project id to mask, or empty text

 @returns exit code and both streams

 @throws Error when the command did not finish before its deadline
 */
function execResultOf({
  answer,
  name,
  project,
}: {
  readonly answer: GcloudAnswer;
  readonly name: string;
  readonly project: string;
},): ExecResult {
  if (answer.timedOut) {
    throw new Error(
      `the command for exec on ${name} did not finish before its ${String(GCLOUD_EXEC_TIMEOUT_MS,)}ms deadline: ${
        maskGcloudText({
          project,
          text: `${answer.stderr}${answer.stdout}`.trim(),
        },)
      }`,
    );
  }
  return {
    exitCode: answer.status ?? 255,
    stderr: answer.stderr,
    stdout: answer.stdout,
  };
}

/**
 Runs one command inside a Google Cloud machine through `gcloud compute ssh`.

 @param name - VM name without the mvm- prefix

 @param input - text handed to the command's standard input, when any

 @param standardInput - `end` gives the command an input already at its end,
 or `forward` hands it this process's own standard input

 @param words - words the caller gave, which become the line the guest's shell
 reads

 @returns captured stdout, stderr, and exit code

 @throws Error when no one machine holds the name, or when the command times out

 @example
 ```ts
 const result = await gcloudExec({ name: 'dev-01', words: ['uname -a'] });
 ```
 */
export async function gcloudExec({
  input,
  name,
  standardInput = 'end',
  words,
}: {
  readonly input?: string;
  readonly name: string;
  readonly standardInput?: 'end' | 'forward';
  readonly words: readonly string[];
},): Promise<ExecResult> {
  /**
   Whether the command reads this process's input, or the text handed to it.
   */
  const forwardsStdin = (standardInput === 'forward') || (input !== undefined);
  /**
   Target machine and its connection facts.
   */
  const target = await resolveGcloudTarget({ name, },);
  /**
   Line the guest's shell reads, built from the caller's words.
   */
  const rawCommand = shellLineFromWords({
    osFamily: 'linux',
    words,
  },);
  /**
   Machine the listing answered.
   */
  const { machine, } = target;
  /**
   Account and checkout of a run-commit machine, when this one is one.
   */
  const context = runCommitCommandContextOf({ metadata: machine.labels, },);
  /**
   Line the guest's shell reads, starting as a run-commit machine's command did.
   */
  const command = commandInRunCommitMachineOf({
    command: rawCommand,
    context,
  },);
  /**
   What the command answered over a connection this backend made itself, or the
   machine to reach through `gcloud compute ssh` when it made none.
   */
  const outcome = await runOnGcloudMachine({
    deadlineMs: GCLOUD_EXEC_TIMEOUT_MS,
    forwardStdin: forwardsStdin,
    ...(input === undefined ? {} : { input, }),
    name,
    operands(destination,) {
      return [
        destination,
        '--',
        command,
      ];
    },
    program: 'ssh',
    target,
  },);
  if (outcome.kind === 'answer') {
    return execResultOf({
      answer: outcome.answer,
      name,
      project: outcome.project,
    },);
  }
  /**
   Target machine resolved without a kept connection.
   */
  const { target: fallbackTarget, } = outcome;
  /**
   What the ssh command answered.
   */
  const answer = await runGcloudWaitingForIap({
    args: [
      'compute',
      'ssh',
      `${gcloudGuestAccountOf(fallbackTarget.machine
        .labels,)}@${VM_PREFIX}${name}`,
      ...targetSshArgs(fallbackTarget,),
      `--command=${command}`,
    ],
    deadlineMs: GCLOUD_EXEC_TIMEOUT_MS,
    formatJson: false,
    forwardStdin: forwardsStdin,
    ...(input === undefined ? {} : { input, }),
    name,
  },);
  return execResultOf({
    answer,
    name,
    project: fallbackTarget.project
      .id,
  },);
}

//endregion Exec

//region Shell

/**
 Opens an interactive shell inside a Google Cloud machine, attached to this
 process's own terminal streams.

 @param name - VM name without the mvm- prefix

 @throws Error when no one machine holds the name, or when gcloud cannot start

 @example
 ```ts
 await gcloudShell({ name: 'dev-01' });
 ```
 */
export async function gcloudShell({
  name,
}: {
  readonly name: string;
},): Promise<void> {
  /**
   Target machine and its connection facts.
   */
  const target = await resolveGcloudTarget({ name, },);
  /**
   Logger scoped to this session so connection notes are namespaced.
   */
  const rl = tagged({
    tag: gcloudShell.name,
    l,
  },);
  rl.info(
    `connecting to ${name} in ${target.machine
      .zone} (Ctrl+D or exit to disconnect)`,
  );
  /**
   What the interactive command answered.
   */
  const answer = await runGcloudInteractive({
    args: [
      'compute',
      'ssh',
      `${gcloudGuestAccountOf(target.machine
        .labels,)}@${VM_PREFIX}${name}`,
      ...targetSshArgs(target,),
    ],
  },);
  if ((answer.status !== undefined) && (answer.status !== 0)) {
    process.exitCode = answer.status;
  }
}

//endregion Shell
