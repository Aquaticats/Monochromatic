/**
 Pulling one file out of a Google Cloud machine, reading as root when the login
 account may not enter the path.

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
  pullFailureWords,
} from './gcloud-guest-transfer-failure-words.ts';
import {
  copyByRootThenScp,
  readByRootOverSsh,
} from './gcloud-guest-transfer-pull-ways.ts';
import { whatStandsAt, } from './gcloud-guest-transfer-what-stands-at.ts';
import { gcloudPull, } from './scp.ts';

/**
 Logger root for mvm after removing the package log shim.
 */
const l = tagged({ tag: 'mvm', },);

/**
 Pulls one file out of a Google Cloud machine, whoever on it may read the file.
 A path the login account may reach is fetched directly with one `scp`
 connection; a path only root may enter uses the two ways that read as root.

 @param guestPath - absolute path on the machine

 @param name - VM name without the mvm- prefix

 @param project - project id to mask, or empty text

 @returns file contents

 @throws Error when both ways fail, saying what each answered and what stands at
 the path

 @example
 ```ts
 const bytes = await pullFileFromGcloudMachine({ guestPath: '/root/out', name: 'wt-e1a2b3c4', project: '' });
 ```
 */
export async function pullFileFromGcloudMachine({
  guestPath,
  name,
  project,
}: {
  readonly guestPath: string;
  readonly name: string;
  readonly project: string;
},): Promise<Buffer> {
  /**
   Logger of this pull.
   */
  const rl = tagged({
    tag: pullFileFromGcloudMachine.name,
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
      return await gcloudPull({
        guestPath,
        name,
      },);
    }
    catch (error: unknown) {
      rl.debug(`could not fetch ${guestPath} with scp as the login account, so root copies it first: ${maskGcloudText({
        project: await projectToMask(),
        text: caughtValueText(error,),
      },)}`,);
    }
  }
  try {
    return await copyByRootThenScp({
      guestPath,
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
    rl.warn(`could not copy ${guestPath} by root and fetch it with scp, so root reads it over SSH (this way holds the whole file as one text and ends at about 400 MB): ${firstWhy}`,);
    try {
      return await readByRootOverSsh({
        guestPath,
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
      rl.warn(`could not read ${guestPath} over SSH either: ${secondWhy}`,);
      /**
       What the machine holds there, asked while it still stands.
       */
      const stands = await whatStandsAt({
        guestPath,
        name,
        project: await projectToMask(),
      },);
      throw new Error(
        pullFailureWords({
          firstWhy,
          guestPath,
          name,
          secondWhy,
          stands,
        },),
        { cause: second, },
      );
    }
  }
}
