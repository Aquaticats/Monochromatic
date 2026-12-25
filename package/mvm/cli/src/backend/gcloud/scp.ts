/**
 Moving one file into or out of a Google Cloud machine with `scp` over a kept
 SSH connection (`./kept-ssh-connection.ts`), or through `gcloud compute scp`
 where none can be kept.

 IAP's bulk-transfer guidance is recorded as a limit of this route: a large
 transfer is compressed by scp's `--compress`, and a future chunk route needs a
 measured IAP transfer bound before one can be written down, so this build uses
 scp alone and documents the limit.

 @module
 */

import {
  mkdtemp,
  readFile,
  rm,
} from 'node:fs/promises';
import { join, } from 'node:path';

import { scratchParent, } from '@monochromatic-dev/scratch-parent/ts';

import { VM_PREFIX, } from '../../config.ts';
import { gcloudGuestAccountOf, } from './cachyos-guest.ts';
import { runGcloudWaitingForIap, } from './iap-not-ready-retry.ts';
import { runOnGcloudMachine, } from './kept-ssh-connection.ts';
import { maskGcloudText, } from './masking.ts';
import type { GcloudAnswer, } from './runner.ts';
import { targetScpArgs, } from './target.ts';
import { GCLOUD_EXEC_TIMEOUT_MS, } from './ssh.ts';

//region Transfer failure

/**
 Throws when one scp command did not succeed, masking the project id in its
 words.

 @param answer - what the scp command answered

 @param command - which command copied, for the message

 @param name - VM name for the message

 @param project - project id to mask, or empty text

 @param what - description of the failed transfer

 @throws Error when the command timed out or exited nonzero

 @example
 ```ts
 assertTransferSucceeded({ answer, command: 'scp', name: 'dev', project: '', what: 'pushing a' });
 ```
 */
function assertTransferSucceeded({
  answer,
  command,
  name,
  project,
  what,
}: {
  readonly answer: GcloudAnswer;
  readonly command: 'gcloud compute scp' | 'scp';
  readonly name: string;
  readonly project: string;
  readonly what: string;
},): void {
  if ((!answer.timedOut) && (answer.status === 0))
    return;
  /**
   The command's own words, masked.
   */
  const said = maskGcloudText({
    project,
    text: `${answer.stderr}${answer.stdout}`.trim(),
  },);
  throw new Error(
    `${what} failed: ${
      answer.timedOut
        ? `the ${command} command did not finish before its ${String(GCLOUD_EXEC_TIMEOUT_MS,)}ms deadline`
        : `${command} exited ${String(answer.status,)}`
    }${(said === '') ? '' : `: ${said}`} (machine ${name})`,
  );
}

//endregion Transfer failure

//region One copy

/**
 Copies one file to or from a machine, over the kept connection when there is or
 can be one.

 @param name - VM name without the mvm- prefix

 @param paths - source and destination, given how the machine's paths are named

 @param what - description of the transfer for a failure

 @throws Error when no one machine holds the name or the copy fails
 */
async function copyOnGcloudMachine({
  name,
  paths,
  what,
}: {
  readonly name: string;
  readonly paths: (onMachine: (guestPath: string,) => string,) => readonly string[];
  readonly what: string;
},): Promise<void> {
  /**
   What `scp` answered over a connection this backend made itself, or the
   machine to reach through `gcloud compute scp` when it made none.
   */
  const outcome = await runOnGcloudMachine({
    deadlineMs: GCLOUD_EXEC_TIMEOUT_MS,
    forwardStdin: false,
    name,
    operands(destination,) {
      return [
        '-C',
        ...paths(function onDestination(guestPath,) {
          return `${destination}:${guestPath}`;
        },),
      ];
    },
    program: 'scp',
  },);
  if (outcome.kind === 'answer') {
    assertTransferSucceeded({
      answer: outcome.answer,
      command: 'scp',
      name,
      project: outcome.project,
      what,
    },);
    return;
  }
  /**
   Target machine and its connection facts.
   */
  const { target, } = outcome;
  /**
   What the scp command answered.
   */
  const answer = await runGcloudWaitingForIap({
    args: [
      'compute',
      'scp',
      ...targetScpArgs(target,),
      ...paths(function onInstance(guestPath,) {
        return `${gcloudGuestAccountOf(target.machine
          .labels,)}@${VM_PREFIX}${name}:${guestPath}`;
      },),
    ],
    deadlineMs: GCLOUD_EXEC_TIMEOUT_MS,
    formatJson: false,
    name,
    project: target.project,
  },);
  assertTransferSucceeded({
    answer,
    command: 'gcloud compute scp',
    name,
    project: target.project
      .id,
    what,
  },);
}

//endregion One copy

//region Push

/**
 Pushes one host file into a Google Cloud machine through `gcloud compute scp`.

 @param guestPath - destination path on the machine

 @param hostPath - local source path

 @param name - VM name without the mvm- prefix

 @returns the guest path the file was written to

 @throws Error when no one machine holds the name or the copy fails

 @example
 ```ts
 await gcloudPush({ guestPath: '/home/ubuntu/a', hostPath: '/tmp/a', name: 'dev-01' });
 ```
 */
export async function gcloudPush({
  guestPath,
  hostPath,
  name,
}: {
  readonly name: string;
  readonly hostPath: string;
  readonly guestPath: string;
},): Promise<string> {
  await copyOnGcloudMachine({
    name,
    paths(onMachine,) {
      return [
        hostPath,
        onMachine(guestPath,),
      ];
    },
    what: `pushing ${hostPath} into ${name} at ${guestPath}`,
  },);
  return guestPath;
}

//endregion Push

//region Pull

/**
 Pulls one file out of a Google Cloud machine through `gcloud compute scp` and
 answers its bytes.

 @param guestPath - source path on the machine

 @param name - VM name without the mvm- prefix

 @returns file contents

 @throws Error when no one machine holds the name or the copy fails

 @example
 ```ts
 const bytes = await gcloudPull({ guestPath: '/home/ubuntu/out', name: 'dev-01' });
 ```
 */
export async function gcloudPull({
  guestPath,
  name,
}: {
  readonly name: string;
  readonly guestPath: string;
},): Promise<Buffer> {
  /**
   Throwaway directory holding the downloaded file; removed on scope exit.
   */
  const dir = await mkdtemp(join(
    await scratchParent({ name: 'mvm', },),
    'mvm-pull-',
  ),);
  /**
   Disposable guard removing the directory once the bytes are read.
   */
  await using _cleanup = {
    async [Symbol.asyncDispose](): Promise<void> {
      await rm(
        dir,
        {
          force: true,
          recursive: true,
        },
      );
    },
  };
  /**
   Local destination for the downloaded file.
   */
  const localPath = join(
    dir,
    'pulled',
  );
  await copyOnGcloudMachine({
    name,
    paths(onMachine,) {
      return [
        onMachine(guestPath,),
        localPath,
      ];
    },
    what: `pulling ${guestPath} from ${name}`,
  },);
  return await readFile(localPath,);
}

//endregion Pull
