/**
 Moving one file into or out of a Google Cloud machine through
 `gcloud compute scp`.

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
import { maskGcloudText, } from './masking.ts';
import type {
  GcloudAnswer,
  GcloudProject,
} from './runner.ts';
import {
  resolveGcloudTarget,
  targetScpArgs,
} from './target.ts';
import { GCLOUD_EXEC_TIMEOUT_MS, } from './ssh.ts';

//region Transfer failure

/**
 Throws when one scp command did not succeed, masking the project id in its
 words.

 @param answer - what the scp command answered

 @param name - VM name for the message

 @param project - project record whose id is masked

 @param what - description of the failed transfer

 @throws Error when the command timed out or exited nonzero

 @example
 ```ts
 assertTransferSucceeded({ answer, name: 'dev', project, what: 'pushing a' });
 ```
 */
function assertTransferSucceeded({
  answer,
  name,
  project,
  what,
}: {
  readonly answer: GcloudAnswer;
  readonly name: string;
  readonly project: GcloudProject;
  readonly what: string;
},): void {
  if ((!answer.timedOut) && (answer.status === 0))
    return;
  /**
   The command's own words, masked.
   */
  const said = maskGcloudText({
    project: project.id,
    text: `${answer.stderr}${answer.stdout}`.trim(),
  },);
  throw new Error(
    `${what} failed: ${
      answer.timedOut
        ? `the gcloud command did not finish before its ${String(GCLOUD_EXEC_TIMEOUT_MS,)}ms deadline`
        : `gcloud compute scp exited ${String(answer.status,)}`
    }${(said === '') ? '' : `: ${said}`} (machine ${name})`,
  );
}

//endregion Transfer failure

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
  /**
   Target machine and its connection facts.
   */
  const target = await resolveGcloudTarget({ name, },);
  /**
   What the scp command answered.
   */
  const answer = await runGcloudWaitingForIap({
    args: [
      'compute',
      'scp',
      ...targetScpArgs(target,),
      hostPath,
      `${gcloudGuestAccountOf(target.machine
        .labels,)}@${VM_PREFIX}${name}:${guestPath}`,
    ],
    deadlineMs: GCLOUD_EXEC_TIMEOUT_MS,
    formatJson: false,
    name,
    project: target.project,
  },);
  assertTransferSucceeded({
    answer,
    name,
    project: target.project,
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
   Target machine and its connection facts.
   */
  const target = await resolveGcloudTarget({ name, },);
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
  /**
   What the scp command answered.
   */
  const answer = await runGcloudWaitingForIap({
    args: [
      'compute',
      'scp',
      ...targetScpArgs(target,),
      `${gcloudGuestAccountOf(target.machine
        .labels,)}@${VM_PREFIX}${name}:${guestPath}`,
      localPath,
    ],
    deadlineMs: GCLOUD_EXEC_TIMEOUT_MS,
    formatJson: false,
    name,
    project: target.project,
  },);
  assertTransferSucceeded({
    answer,
    name,
    project: target.project,
    what: `pulling ${guestPath} from ${name}`,
  },);
  return await readFile(localPath,);
}

//endregion Pull
