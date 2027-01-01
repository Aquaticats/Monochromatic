/**
 Listing, aging and removing the dev-tools images the Google Cloud backend
 stores in the project.

 One `gcloud compute images list` call reads every image mvm labelled; the
 lifetime rules split them into the fresh images a create may use and the
 expired ones to remove. An expired image is removed through the same module,
and an image without mvm's label is never returned, chosen, aged or removed.

 @module
 */

import { caughtValueText, } from '@monochromatic-dev/caught-value-core/ts';

import {
  type StoredCloudImage,
  storedImagesAt,
} from '../stored-cloud-images/index.ts';
import {
  GCLOUD_DEFAULT_IMAGE_FAMILY,
  LIST_TIMEOUT_MS,
} from './config.ts';
import {
  CACHYOS_DEV_TOOLS_IMAGE_LABEL_VALUE,
  CACHYOS_IMAGE_LABEL_VALUE,
} from './cachyos-image-labels.ts';
import { maskGcloudText, } from './masking.ts';
import { parseGcloudJson, } from './gcloud-answer-json.ts';
import { sendGcloudWriteUntilItAnswers, } from './gcloud-write-until-it-answers.ts';
import {
  runGcloud,
  type GcloudProject,
} from './runner.ts';
import { MVM_IMAGE_LABEL_KEY, } from './stored-image-labels.ts';
import { storedImageOfRecord, } from './stored-image-records.ts';

//region Shapes

/**
 One expired image the sweep could not remove, with why.

 @example
 ```ts
 const failure: ExpiredImageRemovalFailure = { name: 'mvm-devtools-old', reason: 'PERMISSION_DENIED' };
 ```
 */
export type ExpiredImageRemovalFailure = {
  /**
   Name of the image that stayed.
   */
  readonly name: string;
  /**
   Masked reason the delete failed.
   */
  readonly reason: string;
};

/**
 What one read of the stored images answered after the expired ones were swept.

 @example
 ```ts
 const state = await readGcloudStoredImagesAt({ project, nowMs: Date.now(), rl });
 ```
 */
export type GcloudStoredImagesState = {
  /**
   Fresh images, newest first.
   */
  readonly fresh: readonly StoredCloudImage[];
  /**
   The newest usable dev-tools image, when one stands.
   */
  readonly usable?: StoredCloudImage;
  /**
   Expired images the listing held, removed or not.
   */
  readonly expired: readonly StoredCloudImage[];
  /**
   Names of expired images that were removed.
   */
  readonly removed: readonly string[];
  /**
   Expired images this sweep could not remove.
   */
  readonly failures: readonly ExpiredImageRemovalFailure[];
};

//endregion Shapes

//region Listing

/**
 Values of the `mvm` label on the images mvm made.
 */
const MVM_IMAGE_LABEL_VALUES: readonly string[] = [
  'true',
  CACHYOS_IMAGE_LABEL_VALUE,
  CACHYOS_DEV_TOOLS_IMAGE_LABEL_VALUE,
];

/**
 What the images listing is filtered by: any of mvm's labels.
 */
const MVM_IMAGE_LISTING_FILTER: string = MVM_IMAGE_LABEL_VALUES
  .map(function holds(value,) {
    return `labels.${MVM_IMAGE_LABEL_KEY}=${value}`;
  },)
  .join(' OR ',);

/**
 Every dev-tools image mvm made, read from one `gcloud compute images list`
 call; an image without mvm's label is dropped here and never returned.

 @param project - project the commands run in

 @param deadlineMs - milliseconds the listing command may take

 @returns mvm's stored images, in listing order

 @throws Error when the command fails, times out, prints something other than a
 JSON list, or a record has no name

 @example
 ```ts
 const images = await listGcloudStoredImages({ project });
 ```
 */
export async function listGcloudStoredImages({
  deadlineMs = LIST_TIMEOUT_MS,
  project,
}: {
  readonly deadlineMs?: number;
  readonly project: GcloudProject;
},): Promise<readonly StoredCloudImage[]> {
  /**
   What the images listing answered.
   */
  const answer = await runGcloud({
    args: [
      'compute',
      'images',
      'list',
      '--no-standard-images',
      `--filter=${MVM_IMAGE_LISTING_FILTER}`,
      ...project.projectArgs,
    ],
    deadlineMs,
  },);
  /**
   Parsed JSON the command printed.
   */
  const parsed = parseGcloudJson({
    answer,
    project: project.id,
    what: 'images list',
  },);
  if (!Array.isArray(parsed,))
    throw new Error('the gcloud command for images list printed no JSON list',);
  return parsed
    .map(function oneImage(value,) {
      return storedImageOfRecord({
        value,
        what: 'images list',
      },);
    },)
    .filter(function ownedImage(image,) {
      return image.madeByMvm;
    },);
}

//endregion Listing

//region Removal

/**
 Deletes one dev-tools image by name, naming the command that failed when it
 does.

 @param imageName - image name to delete

 @param project - project the commands run in

 @param deadlineMs - milliseconds the delete command may take

 @throws Error when the delete does not succeed, naming the image and the masked command words

 @example
 ```ts
 await deleteGcloudStoredImage({ imageName: 'mvm-devtools-old', project });
 ```
 */
export async function deleteGcloudStoredImage({
  deadlineMs = LIST_TIMEOUT_MS,
  imageName,
  project,
}: {
  readonly deadlineMs?: number;
  readonly imageName: string;
  readonly project: GcloudProject;
},): Promise<void> {
  /**
   What `gcloud compute images delete` answered, asked again when Google gave
   no answer and settled by the images listing at the bound.
   */
  const answer = await sendGcloudWriteUntilItAnswers({
    args: [
      'compute',
      'images',
      'delete',
      imageName,
      '--quiet',
      ...project.projectArgs,
    ],
    confirmGone: {
      kind: 'images',
      name: imageName,
    },
    deadlineMs,
    project,
    what: `deleting Google Cloud image ${imageName}`,
  },);
  if ((!answer.timedOut) && (answer.status === 0))
    return;
  /**
   Masked command words.
   */
  const said = maskGcloudText({
    project: project.id,
    text: `${answer.stderr}${answer.stdout}`.trim(),
  },);
  /**
   Whether the delete stayed without an answer, so the image may still stand.
   */
  const unanswered = (answer.timedOut) || (answer.apiUnanswered === true);
  throw new Error(
    `deleting the Google Cloud image ${imageName} failed: ${
      answer.timedOut
        ? 'the gcloud command did not finish before its deadline'
        : ((answer.apiUnanswered === true) ? 'the request got no answer' : `exited ${String(answer.status,)}`)
    }${(said === '') ? '' : `: ${said}`}${unanswered ? `; the image ${imageName} may still stand` : ''}`,
  );
}

//endregion Removal

//region Aging and sweeping

/**
 Reads every dev-tools image at one time, removes the expired ones, and answers
 the fresh images left.

 A delete that fails is logged and kept in `failures`, so a create never fails
 because of a stored image and a listing command can still report what stayed.

 @param project - project the commands run in

 @param nowMs - current time in milliseconds since the Unix epoch

 @param rl - logger the sweep reports through

 @param deadlineMs - milliseconds each command may take

 @returns fresh images, the usable one, and what the sweep removed or failed to remove

 @throws Error when the images listing itself cannot be read

 @example
 ```ts
 const state = await readGcloudStoredImagesAt({ project, nowMs: Date.now(), rl });
 ```
 */
export async function readGcloudStoredImagesAt({
  deadlineMs = LIST_TIMEOUT_MS,
  nowMs,
  project,
  rl,
}: {
  readonly deadlineMs?: number;
  readonly nowMs: number;
  readonly project: GcloudProject;
  readonly rl: { readonly info: (message: string,) => void; };
},): Promise<GcloudStoredImagesState> {
  /**
   Every dev-tools image the listing holds.
   */
  const images = await listGcloudStoredImages({
    deadlineMs,
    project,
  },);
  /**
   Images split by the lifetime rules at this time.
   */
  const at = storedImagesAt({
    images,
    nowMs,
  },);
  /**
   Names of expired images removed.
   */
  const removed: string[] = [];
  /**
   Expired images that could not be removed.
   */
  const failures: ExpiredImageRemovalFailure[] = [];
  for (const image of at.expired) {
    try {
      // oxlint-disable-next-line no-await-in-loop -- one expired image deleted at a time, each reported by name
      await deleteGcloudStoredImage({
        deadlineMs,
        imageName: image.name,
        project,
      },);
      removed.push(image.name,);
      rl.info(`removed the expired dev-tools image ${image.name}`,);
    }
    catch (error: unknown) {
      /**
       Masked reason the delete failed.
       */
      const reason = caughtValueText(error,);
      failures.push({
        name: image.name,
        reason,
      },);
      rl.info(`could not remove the expired dev-tools image ${image.name}: ${reason}`,);
    }
  }
  /**
   Newest fresh dev-tools image of the default Ubuntu family; a create never
   takes a CachyOS image or one baked from another Ubuntu release.
   */
  const usable = at.fresh
    .find(function isDevTools(image,) {
      return (image.guestSystem === undefined)
        && (image.base === GCLOUD_DEFAULT_IMAGE_FAMILY);
    },);
  return {
    expired: at.expired,
    failures,
    fresh: at.fresh,
    removed,
    ...((usable === undefined) ? {} : { usable, }),
  };
}

//endregion Aging and sweeping

export {
  STORED_IMAGE_DIGEST_LABEL,
  STORED_IMAGE_MADE_AT_LABEL,
} from './stored-image-labels.ts';
