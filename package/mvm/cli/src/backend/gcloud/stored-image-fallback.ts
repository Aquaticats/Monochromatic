/**
 Falling back from a refused stored dev-tools image to the plain Ubuntu family
 during one Google Cloud create: records why, discards anything the refused
 attempt left, and clears the stored image so the same option is tried on the
 plain family.

 @module
 */

import type {
  GcloudAnswer,
  GcloudProject,
} from './runner.ts';
import {
  outcomeAfterRefusal,
} from './create-cleanup.ts';
import { gcloudFailureText, } from './failure.ts';
import type { GcloudLog, } from './machine-presence.ts';
import { isStoredImageRefusal, } from './stored-image-refusal.ts';

//region Shapes

/**
 The image one create is currently booting, mutable so a refused stored image
 can give way to the plain family partway through its attempts.
 */
export type GcloudBootImageState = {
  /**
   Image to boot, or empty text for the plain Ubuntu family.
   */
  image: string;
  /**
   Project holding the image, or empty text when one is not named.
   */
  imageProject: string;
  /**
   Whether a stored image was refused and the plain family took over.
   */
  fellBackFromStoredImage: boolean;
  /**
   Whether the image is the system the caller asked for, so a refusal of it
   fails the create and nothing else is started.
   */
  readonly keepImage?: boolean;
};

//endregion Shapes

//region Fallback

/**
 Builds the mutable boot-image state one create's attempts carry.

 @param image - image the create was asked to boot, or absent

 @param imageProject - project holding the image, when one is named

 @param keepImage - whether no other image may take this one's place

 @returns the state, with no fallback recorded yet

 @example
 ```ts
 const state = bootImageStateOf({ image: 'mvm-devtools-fresh', imageProject: 'proj' });
 ```
 */
export function bootImageStateOf({
  image,
  imageProject,
  keepImage = false,
}: {
  readonly image?: string;
  readonly imageProject?: string;
  readonly keepImage?: boolean;
},): GcloudBootImageState {
  return {
    keepImage,
    fellBackFromStoredImage: false,
    image: image ?? '',
    imageProject: imageProject ?? '',
  };
}

/**
 Handles a create answer that refused the stored dev-tools image: says why,
 removes anything the refused attempt left, and clears the stored image so the
 plain Ubuntu family is tried next.

 @param state - mutable boot-image state of this create

 @param answer - what the failed create answered

 @param fullName - full machine name with mvm's prefix

 @param project - project the commands run in

 @param rl - logger the fallback reports through

 @param zones - ordered selected zones

 @returns whether the caller should retry on the plain family

 @example
 ```ts
 if (await fallBackFromRefusedStoredImage({ answer, fullName: 'mvm-dev', project, rl, state, zones })) continue;
 ```
 */
export async function fallBackFromRefusedStoredImage({
  answer,
  fullName,
  project,
  rl,
  state,
  zones,
}: {
  readonly answer: GcloudAnswer;
  readonly fullName: string;
  readonly project: GcloudProject;
  readonly rl: GcloudLog;
  readonly state: GcloudBootImageState;
  readonly zones: readonly string[];
},): Promise<boolean> {
  if ((state.image === '') || (state.imageProject === ''))
    return false;
  if (state.fellBackFromStoredImage || (state.keepImage === true))
    return false;
  if (!isStoredImageRefusal({
    answer,
    imageName: state.image,
  },))
    return false;
  /**
   Why the create refused the stored image, masked.
   */
  const reason = gcloudFailureText({
    answer,
    project: project.id,
  },);
  rl.info(`the stored dev-tools image ${state.image} was refused (${reason}); starting the plain Ubuntu family image instead`,);
  await outcomeAfterRefusal({
    fullName,
    nameTaken: false,
    project,
    rl,
    zones,
  },);
  state.image = '';
  state.imageProject = '';
  state.fellBackFromStoredImage = true;
  return true;
}

//endregion Fallback
