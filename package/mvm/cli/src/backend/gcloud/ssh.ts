/**
 Running commands and an interactive shell on a Google Cloud machine through
 `gcloud compute ssh`.

 Standard input is forwarded on `exec` only when the caller asked for it;
 without that it is already at its end, so a command that reads its input does
 not wait for input that never comes.

 @module
 */

import { tagged, } from '@monochromatic-dev/logger-core/ts';

import { VM_PREFIX, } from '../../config.ts';
import type { ExecResult, } from '../../exec.ts';
import { shellLineFromWords, } from '../../exec-shell.ts';
import { gcloudGuestAccountOf, } from './cachyos-guest.ts';
import { runGcloudWaitingForIap, } from './iap-not-ready-retry.ts';
import { maskGcloudText, } from './masking.ts';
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
 Runs one command inside a Google Cloud machine through `gcloud compute ssh`.

 @param name - VM name without the mvm- prefix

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
  name,
  standardInput = 'end',
  words,
}: {
  readonly name: string;
  readonly standardInput?: 'end' | 'forward';
  readonly words: readonly string[];
},): Promise<ExecResult> {
  /**
   Target machine and its connection facts.
   */
  const target = await resolveGcloudTarget({ name, },);
  /**
   Line the guest's shell reads, built from the caller's words.
   */
  const command = shellLineFromWords({
    osFamily: 'linux',
    words,
  },);
  /**
   What the ssh command answered.
   */
  const answer = await runGcloudWaitingForIap({
    args: [
      'compute',
      'ssh',
      `${gcloudGuestAccountOf(target.machine
        .labels,)}@${VM_PREFIX}${name}`,
      ...targetSshArgs(target,),
      `--command=${command}`,
    ],
    deadlineMs: GCLOUD_EXEC_TIMEOUT_MS,
    formatJson: false,
    forwardStdin: standardInput === 'forward',
    name,
    project: target.project,
  },);
  if (answer.timedOut) {
    throw new Error(
      `the gcloud command for exec on ${name} did not finish before its ${String(GCLOUD_EXEC_TIMEOUT_MS,)}ms deadline: ${
        maskGcloudText({
          project: target.project
            .id,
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
