/**
 Pushing one host file into a Google Cloud machine, writing as root when the
 login account may not enter the path.

 @module
 */

import { caughtValueText, } from '@monochromatic-dev/caught-value-core/ts';
import { tagged, } from '@monochromatic-dev/logger-core/ts';

import {
  maskGcloudText,
} from './masking.ts';
import {
  loginAccountMayReach,
} from './gcloud-guest-transfer-guest-commands.ts';
import {
  maskingProject,
  pushFailureWords,
} from './gcloud-guest-transfer-failure-words.ts';
import {
  copyByLoginThenRoot,
  writeByRootOverSsh,
} from './gcloud-guest-transfer-push-ways.ts';
import { whatStandsAt, } from './gcloud-guest-transfer-what-stands-at.ts';
import { gcloudPush, } from './scp.ts';

/**
 Logger root for mvm after removing the package log shim.
 */
const l = tagged({ tag: 'mvm', },);

/**
 Pushes one host file into a Google Cloud machine, to a path the login account
 may write directly or as root when it may not enter that path.

 @param guestPath - absolute destination path on the machine

 @param hostPath - local source path

 @param name - VM name without the mvm- prefix

 @param project - project id to mask, or empty text

 @returns the guest path the file was written to

 @throws Error when both ways fail, saying what each answered and what stands at
 the path

 @example
 ```ts
 await pushFileToGcloudMachine({ guestPath: '/root/a', hostPath: '/tmp/a', name: 'dev-01', project: '' });
 ```
 */
export async function pushFileToGcloudMachine({
  guestPath,
  hostPath,
  name,
  project,
}: {
  readonly guestPath: string;
  readonly hostPath: string;
  readonly name: string;
  readonly project: string;
},): Promise<string> {
  /**
   Logger of this push.
   */
  const rl = tagged({
    tag: pushFileToGcloudMachine.name,
    l,
  },);
  /**
   Project id to mask in failure words, resolved on first failure when the
   caller named none.
   */
  const knownProject = { id: project, };
  /**
   Answers the project id to mask, resolving it once.

   @returns project id, or empty text
   */
  async function projectToMask(): Promise<string> {
    if (project !== '')
      return project;
    if (knownProject.id === '')
      knownProject.id = await maskingProject('',);
    return knownProject.id;
  }
  if (loginAccountMayReach(guestPath,)) {
    try {
      return await gcloudPush({
        guestPath,
        hostPath,
        name,
      },);
    }
    catch (error: unknown) {
      rl.debug(`could not push ${hostPath} with scp as the login account, so root installs it: ${maskGcloudText({
        project: await projectToMask(),
        text: caughtValueText(error,),
      },)}`,);
    }
  }
  try {
    return await copyByLoginThenRoot({
      guestPath,
      hostPath,
      name,
    },);
  }
  catch (first: unknown) {
    /**
     Why the first way failed, masked.
     */
    const firstWhy = maskGcloudText({
      project: await projectToMask(),
      text: caughtValueText(first,),
    },);
    rl.warn(`could not copy ${hostPath} to ${name} with scp and install it by root, so root writes it over SSH (this way holds the whole file as one text and ends at about 400 MB): ${firstWhy}`,);
    try {
      return await writeByRootOverSsh({
        guestPath,
        hostPath,
        name,
      },);
    }
    catch (second: unknown) {
      /**
       Why the second way failed, masked.
       */
      const secondWhy = maskGcloudText({
        project: await projectToMask(),
        text: caughtValueText(second,),
      },);
      rl.warn(`could not write ${guestPath} over SSH either: ${secondWhy}`,);
      /**
       What the machine holds there, asked while it still stands.
       */
      const stands = await whatStandsAt({
        guestPath,
        name,
        project: await projectToMask(),
      },);
      throw new Error(
        pushFailureWords({
          firstWhy,
          guestPath,
          hostPath,
          name,
          secondWhy,
          stands,
        },),
        { cause: second, },
      );
    }
  }
}
