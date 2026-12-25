/**
 Listing, aging, baking and removing the dev-tools images the AWS backend
 stores in an account, one region at a time.

 One `aws ec2 describe-images` call reads every image mvm tagged in a region;
 the provider-neutral lifetime rules split them into fresh images a run may
 boot and expired ones to remove. An expired image is removed with its snapshot,
 on the same regional AMI pair. An image without mvm's tag is never returned,
 chosen, aged or removed.

 @module
 */

import { wait, } from '@monochromatic-dev/async-time-core/ts';

import { caughtValueText, } from '@monochromatic-dev/caught-value-core/ts';

import { MS_PER_MINUTE, } from '@monochromatic-dev/const-core/ts';

import {
  type StoredCloudImage,
  storedImagesAt,
} from '../stored-cloud-images/index.ts';
import { AwsCallError, } from './failure.ts';
import { isRefusedWith, } from './aws-call-refusals.ts';
import {
  awsImageTagsOf,
  awsStoredImageOfTags,
} from './stored-image-labels.ts';
import {
  at,
  listAt,
} from './records.ts';
import { awsRetryMs, } from './machine-settings.ts';
import {
  runAws,
  tellAws,
} from './runner.ts';

//region Constants

/**
 Longest an image wait lets Amazon build an AMI and its snapshot: Google Cloud
 made a dev-tools image in about two minutes on 2026-12-23, and Amazon's copy of
 a 50 GiB disk may take longer, so fifteen minutes is a last resort.
 */
export const AWS_IMAGE_AVAILABLE_TIMEOUT_MS: number = 15 * MS_PER_MINUTE;

/**
 Delay between two looks at an image being built, in milliseconds, when
 `MVM_AWS_RETRY_MS` names none.
 */
const IMAGE_POLL_MS = 10_000;

//endregion Constants

//region Shapes

/**
 One stored AWS dev-tools image with the snapshot ids that belong to it.
 */
export type AwsStoredImage = StoredCloudImage & {
  /**
   Amazon's id of the AMI.
   */
  readonly imageId: string;
  /**
   Ids of the snapshots the AMI holds.
   */
  readonly snapshotIds: readonly string[];
};

/**
 What one region's stored-image read answered after the expired ones were
 swept.
 */
export type AwsStoredImagesState = {
  readonly fresh: readonly AwsStoredImage[];
  readonly usable?: AwsStoredImage;
  readonly expired: readonly AwsStoredImage[];
  readonly removed: readonly string[];
  readonly failures: readonly {
    readonly name: string;
    readonly reason: string;
  }[];
};

//endregion Shapes

//region Reading records

/**
 The snapshot ids of one image record from its block device mappings.

 @param value - one image record

 @returns the snapshot ids
 */
function snapshotIdsOf(value: unknown,): readonly string[] {
  /**
   Block device mappings of the record.
   */
  const mappings = at({
    path: ['BlockDeviceMappings',],
    value,
  },);
  if (!Array.isArray(mappings,))
    return [];
  return mappings.flatMap(function snapshotOf(mapping: unknown,): readonly string[] {
    /**
     Snapshot id of this mapping, when it has one.
     */
    const id = at({
      path: [
        'Ebs',
        'SnapshotId',
      ],
      value: mapping,
    },);
    return ((typeof id) === 'string') && (id !== '') ? [id,] : [];
  },);
}

/**
 The disk size one image record lists, in gibibytes, when it lists one.

 @param value - one image record

 @returns the summed volume size, or none
 */
function diskSizeOf(value: unknown,): { readonly diskSizeGb?: number } {
  /**
   Block device mappings of the record.
   */
  const mappings = at({
    path: ['BlockDeviceMappings',],
    value,
  },);
  if (!Array.isArray(mappings,))
    return {};
  /**
   Sum of every EBS volume size in the mappings.
   */
  let total = 0;
  for (const mapping of mappings) {
    /**
     Volume size of this mapping.
     */
    const size = at({
      path: [
        'Ebs',
        'VolumeSize',
      ],
      value: mapping,
    },);
    if ((typeof size) === 'number')
      total += size;
  }
  return (total > 0) ? { diskSizeGb: total, } : {};
}

/**
 Reads one image record into the stored-image facts the lifetime rules read.

 @param value - one record parsed from the command's JSON

 @returns the stored image, or absent for an image without mvm's tag

 @example
 ```ts
 awsStoredImageOfRecord(record);
 ```
 */
export function awsStoredImageOfRecord(value: unknown,): AwsStoredImage | undefined {
  /**
   Amazon's id, name and state of the image.
   */
  const imageId = at({
    path: ['ImageId',],
    value,
  },);
  /**
   Provider name of the image, which is its `Name` field or its `Name` tag.
   */
  const tags = awsImageTagsOf(at({
    path: ['Tags',],
    value,
  },),);
  /**
   Name the image carries.
   */
  const name = ((typeof at({
    path: ['Name',],
    value,
  },)) === 'string')
    ? at({
      path: ['Name',],
      value,
    },) as string
    : '';
  if ((typeof imageId) !== 'string') return undefined;
  if (name === '') return undefined;
  /**
   Whether Amazon reports the image ready.
   */
  const state = at({
    path: ['State',],
    value,
  },);
  /**
   Stored facts the tags name.
   */
  const facts = awsStoredImageOfTags({
    name,
    tags,
  },);
  if (facts === undefined)
    return undefined;
  return {
    ...facts,
    ...diskSizeOf(value,),
    imageId,
    madeAtMs: ((typeof state) === 'string') && (state.toUpperCase() !== 'AVAILABLE')
      ? Number.NaN
      : facts.madeAtMs,
    snapshotIds: snapshotIdsOf(value,),
  };
}

//endregion Reading records

//region Listing and removal

/**
 Every dev-tools image mvm tagged in one region, read from one `ec2
 describe-images` call; an image without mvm's tag is dropped here.

 @param region - region asked

 @returns mvm's stored images

 @throws {@link AwsCallError} when Amazon refuses or answers no list
 */
export async function listAwsStoredImages(region: string,): Promise<readonly AwsStoredImage[]> {
  /**
   What the image listing answered.
   */
  const answer = await runAws({
    args: [
      'ec2',
      'describe-images',
      '--owners',
      'self',
      '--filters',
      'Name=tag:mvm,Values=true',
      'Name=state,Values=available',
    ],
    region,
  },);
  return listAt({
    key: 'Images',
    value: answer,
    what: 'ec2 describe-images',
  },)
    .flatMap(function oneImage(record,): readonly AwsStoredImage[] {
      /**
       Stored image of this record, when it is mvm's.
       */
      const image = awsStoredImageOfRecord(record,);
      return (image === undefined) ? [] : [image,];
    },);
}

/**
 Finds one image by its Amazon id in one region, or nothing when it is not there.

 @param region - region asked

 @param imageId - Amazon id of the AMI

 @returns the stored image, absent when Amazon no longer holds it
 */
export async function describeAwsStoredImage({
  imageId,
  region,
  signal,
}: {
  readonly imageId: string;
  readonly region: string;
  readonly signal?: AbortSignal;
},): Promise<AwsStoredImage | undefined> {
  try {
    /**
     What `ec2 describe-images` answered.
     */
    const answer = await runAws({
      args: [
        'ec2',
        'describe-images',
        '--image-ids',
        imageId,
      ],
      region,
      ...((signal === undefined) ? {} : { signal, }),
    },);
    /**
     First record of the answer.
     */
    const [record,] = listAt({
      key: 'Images',
      value: answer,
      what: 'ec2 describe-images',
    },);
    return (record === undefined) ? undefined : awsStoredImageOfRecord(record,);
  }
  catch (error: unknown) {
    if (isRefusedWith({
      code: 'InvalidAMIID.NotFound',
      error,
    },))
      return undefined;
    throw error;
  }
}

/**
 Deletes one dev-tools image and every snapshot it carries in one region. An
 image or snapshot Amazon no longer holds counts as already removed.

 @param image - stored image to remove

 @param region - region the image stands in

 @throws {@link AwsCallError} when Amazon refuses for another reason
 */
export async function deleteAwsStoredImage({
  image,
  region,
}: {
  readonly image: AwsStoredImage;
  readonly region: string;
},): Promise<void> {
  try {
    await tellAws({
      args: [
        'ec2',
        'deregister-image',
        '--image-id',
        image.imageId,
      ],
      region,
    },);
  }
  catch (error: unknown) {
    if (!isRefusedWith({
      code: 'InvalidAMIID.NotFound',
      error,
    },))
      throw error;
  }
  for (const snapshotId of image.snapshotIds) {
    try {
      // oxlint-disable-next-line no-await-in-loop -- one snapshot deleted at a time, each confirmed gone
      await tellAws({
        args: [
          'ec2',
          'delete-snapshot',
          '--snapshot-id',
          snapshotId,
        ],
        region,
      },);
    }
    catch (error: unknown) {
      if (!isRefusedWith({
        code: 'InvalidSnapshot.NotFound',
        error,
      },))
        throw error;
    }
  }
}

/**
 Reads every dev-tools image in one region at one time, removes the expired
 ones with their snapshots, and answers the fresh images left.

 @param region - region asked

 @param nowMs - current time in milliseconds since the Unix epoch

 @param rl - logger the sweep reports through

 @returns fresh images, the usable one, and what the sweep removed or failed to remove

 @throws Error when the image listing itself cannot be read
 */
export async function readAwsStoredImagesAt({
  nowMs,
  region,
  rl,
}: {
  readonly nowMs: number;
  readonly region: string;
  readonly rl: {
    readonly info: (message: string,) => void;
    readonly debug?: (message: string,) => void
  };
},): Promise<AwsStoredImagesState> {
  /**
   Every dev-tools image the listing holds.
   */
  const images = await listAwsStoredImages(region,);
  /**
   Images split by the lifetime rules at this time.
   */
  const atTime = storedImagesAt({
    images,
    nowMs,
  },);
  /**
   Fresh images kept as AWS records.
   */
  const fresh = atTime.fresh
    .flatMap(function asAws(image,) {
    return (image as AwsStoredImage).imageId === undefined ? [] : [image as AwsStoredImage,];
  },);
  /**
   Expired images kept as AWS records.
   */
  const expired = atTime.expired
    .flatMap(function asAws(image,) {
    return (image as AwsStoredImage).imageId === undefined ? [] : [image as AwsStoredImage,];
  },);
  /**
   Names of expired images removed.
   */
  const removed: string[] = [];
  /**
   Expired images that could not be removed.
   */
  const failures: {
    readonly name: string;
    readonly reason: string
  }[] = [];
  for (const image of expired) {
    try {
      // oxlint-disable-next-line no-await-in-loop -- one expired image deleted at a time, each reported by name
      await deleteAwsStoredImage({
        image,
        region,
      },);
      removed.push(image.name,);
      rl.info(`removed the expired AWS dev-tools image ${image.name} and its snapshot in ${region}`,);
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
      rl.info(`could not remove the expired AWS dev-tools image ${image.name}: ${reason}`,);
    }
  }
  /**
   Newest fresh image, when one stands.
   */
  const [usable,] = fresh;
  return {
    expired,
    failures,
    fresh,
    removed,
    ...((usable === undefined) ? {} : { usable, }),
  };
}

//endregion Listing and removal

//region Baking

/**
 What one created image came to.
 */
export type AwsCreatedImage = {
  readonly imageName: string;
  readonly imageId: string;
  readonly snapshotIds: readonly string[];
};

/**
 Makes an image from one machine's disk, tagged with mvm's tags on both the AMI
 and its snapshot, and waits until Amazon reports the AMI available.

 @param digest - recipe digest put in the tag

 @param imageName - AMI name

 @param instanceId - source machine

 @param madeAtMs - time recorded in the tag

 @param region - region the machine stands in

 @param rl - logger

 @param signal - abort signal that stops the wait

 @param tags - tags applied to image and snapshot

 @returns the image id and snapshot ids

 @throws Error when Amazon refuses or does not report the image available before the deadline
 */
export async function createAwsStoredImage({
  digest,
  imageName,
  instanceId,
  onCreated,
  region,
  rl,
  signal,
  tags,
}: {
  readonly digest: string;
  readonly imageName: string;
  readonly instanceId: string;
  readonly onCreated?: (imageId: string,) => void;
  readonly region: string;
  readonly rl: {
    readonly info: (message: string,) => void;
    readonly debug?: (message: string,) => void
  };
  readonly signal?: AbortSignal;
  readonly tags: readonly {
    readonly Key: string;
    readonly Value: string
  }[];
},): Promise<AwsCreatedImage> {
  rl.info(`making the AWS dev-tools image ${imageName} from machine ${instanceId} in ${region}`,);
  /**
   What `ec2 create-image` answered.
   */
  const answer = await runAws({
    args: [
      'ec2',
      'create-image',
      '--instance-id',
      instanceId,
      '--name',
      imageName,
      '--description',
      `mvm dev-tools image with recipe digest ${digest}`,
      '--no-reboot',
      '--tag-specifications',
      JSON.stringify([
        {
          ResourceType: 'image',
          Tags: tags,
        },
        {
          ResourceType: 'snapshot',
          Tags: tags,
        },
      ],),
    ],
    region,
    ...((signal === undefined) ? {} : { signal, }),
  },);
  /**
   Amazon's id of the new AMI.
   */
  const imageId = at({
    path: ['ImageId',],
    value: answer,
  },);
  if ((typeof imageId) !== 'string')
    throw new AwsCallError('aws ec2 create-image answered no ImageId',);
  onCreated?.(imageId,);
  /**
   When waiting for the image gives up.
   */
  const deadline = Date.now() + AWS_IMAGE_AVAILABLE_TIMEOUT_MS;
  /**
   Whether the bake has been interrupted.

   @returns whether it has
   */
  function isAborted(): boolean {
    return signal?.aborted === true;
  }
  for (;;) {
    if (isAborted()) {
      throw new Error(`the AWS dev-tools image bake was interrupted while waiting for ${imageId}`,);
    }
    // oxlint-disable-next-line no-await-in-loop -- one look at the image at a time
    const found = await describeAwsStoredImage({
      imageId,
      region,
      ...((signal === undefined) ? {} : { signal, }),
    },);
    if (isAborted()) {
      throw new Error(`the AWS dev-tools image bake was interrupted while waiting for ${imageId}`,);
    }
    if ((found !== undefined) && Number.isFinite(found.madeAtMs,)) {
      rl.info(`made the AWS dev-tools image ${imageName} (${imageId})`,);
      return {
        imageId,
        imageName,
        snapshotIds: found.snapshotIds,
      };
    }
    if (Date.now() >= deadline) {
      throw new Error(
        `the AWS image ${imageId} was not available within ${String(AWS_IMAGE_AVAILABLE_TIMEOUT_MS,)}ms; remove it with mvm --backend aws remove-image ${imageName}`,
      );
    }
    // oxlint-disable-next-line no-await-in-loop -- deliberate poll interval between image looks
    await wait(((process.env
      .MVM_AWS_RETRY_MS
      ?? '') === '') ? IMAGE_POLL_MS : awsRetryMs(),);
  }
}

//endregion Baking
