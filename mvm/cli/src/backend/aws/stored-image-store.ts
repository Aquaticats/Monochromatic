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

import { caughtValueText, } from '@monochromatic-dev/caught-value-core/ts';

import {
  type StoredCloudImage,
  storedImagesAt,
} from '../stored-cloud-images/index.ts';
import { AwsCallError, } from './failure.ts';
import { AWS_UBUNTU_IMAGE_BASE, } from './machine-settings.ts';
import { isRefusedWith, } from './aws-call-refusals.ts';
import {
  AWS_IMAGE_NOT_MVMS,
  awsImageTagsOf,
  awsStoredImageOfTags,
} from './stored-image-labels.ts';
import {
  at,
  listAt,
} from './records.ts';
import { readAws, } from './read-aws.ts';
import { tellWriteAws, } from './write-aws.ts';

//region Constants

/**
 Sentinel for an `ec2 describe-images` record that names no mvm dev-tools
 image.
 */
export const NOT_AN_AWS_STORED_IMAGE: unique symbol = Symbol('returned when an ec2 describe-images record names no mvm dev-tools image');

/**
 Sentinel for an image id Amazon holds no image of.
 */
export const NO_AWS_STORED_IMAGE: unique symbol = Symbol('returned when Amazon holds no image of the id');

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

/**
 Whether a stored image the lifetime rules return carries Amazon's image id.

 @param value - one image the lifetime rules returned

 @returns whether it is an AWS stored image
 */
function isAwsStoredImage(value: StoredCloudImage,): value is AwsStoredImage {
  return ('imageId' in value) && ((typeof value.imageId) === 'string');
}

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
  const total = mappings.reduce(
    function sum(
      accumulated: number,
      mapping: unknown,
    ): number {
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
      return ((typeof size) === 'number') ? accumulated + size : accumulated;
    },
    0,
  );
  return (total > 0) ? { diskSizeGb: total, } : {};
}

/**
 Reads one image record into the stored-image facts the lifetime rules read.

 @param value - one record parsed from the command's JSON

 @returns the stored image, or {@link NOT_AN_AWS_STORED_IMAGE} for an image
 without mvm's tag

 @example
 ```ts
 awsStoredImageOfRecord(record);
 ```
 */
export function awsStoredImageOfRecord(value: unknown,): AwsStoredImage | typeof NOT_AN_AWS_STORED_IMAGE {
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
   Name field of the record.
   */
  const rawName = at({
    path: ['Name',],
    value,
  },);
  /**
   Name the image carries.
   */
  const name = ((typeof rawName) === 'string') ? rawName : '';
  if ((typeof imageId) !== 'string') return NOT_AN_AWS_STORED_IMAGE;
  if (name === '') return NOT_AN_AWS_STORED_IMAGE;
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
  if (facts === AWS_IMAGE_NOT_MVMS)
    return NOT_AN_AWS_STORED_IMAGE;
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

 @example
 ```ts
 const images = await listAwsStoredImages('us-east-1');
 ```
 */
export async function listAwsStoredImages(region: string,): Promise<readonly AwsStoredImage[]> {
  /**
   What the image listing answered.
   */
  const answer = await readAws({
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
      return (image === NOT_AN_AWS_STORED_IMAGE) ? [] : [image,];
    },);
}

/**
 Finds one image by its Amazon id in one region, or nothing when it is not there.

 @param region - region asked

 @param imageId - Amazon id of the AMI

 @param signal - abort signal that stops the call

 @returns the stored image, or {@link NO_AWS_STORED_IMAGE} when Amazon no longer holds it

 @example
 ```ts
 const image = await describeAwsStoredImage({ imageId: 'ami-0123456789abcdef0', region: 'us-east-1' });
 ```
 */
export async function describeAwsStoredImage({
  imageId,
  region,
  signal,
}: {
  readonly imageId: string;
  readonly region: string;
  readonly signal?: AbortSignal;
},): Promise<AwsStoredImage | typeof NO_AWS_STORED_IMAGE> {
  try {
    /**
     What `ec2 describe-images` answered.
     */
    const answer = await readAws({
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
    if (record === undefined) return NO_AWS_STORED_IMAGE;
    /**
     Stored image of the record, when it is mvm's.
     */
    const image = awsStoredImageOfRecord(record,);
    return (image === NOT_AN_AWS_STORED_IMAGE) ? NO_AWS_STORED_IMAGE : image;
  }
  catch (error: unknown) {
    if (isRefusedWith({
      code: 'InvalidAMIID.NotFound',
      error,
    },))
      return NO_AWS_STORED_IMAGE;
    throw error;
  }
}

/**
 Deletes one dev-tools image and every snapshot it carries in one region. An
 image or snapshot Amazon no longer holds counts as already removed.

 @param image - stored image to remove

 @param region - region the image stands in

 @throws {@link AwsCallError} when Amazon refuses for another reason

 @example
 ```ts
 await deleteAwsStoredImage({ image, region: 'us-east-1' });
 ```
 */
export async function deleteAwsStoredImage({
  image,
  region,
}: {
  readonly image: AwsStoredImage;
  readonly region: string;
},): Promise<void> {
  try {
    await tellWriteAws({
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
      await tellWriteAws({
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

 @example
 ```ts
 const state = await readAwsStoredImagesAt({ nowMs: Date.now(), region: 'us-east-1', rl });
 ```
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
    .filter(isAwsStoredImage,);
  /**
   Expired images kept as AWS records.
   */
  const expired = atTime.expired
    .filter(isAwsStoredImage,);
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
   Newest fresh image of the current Ubuntu base, when one stands.
   */
  const usable = fresh.find(function isCurrentBase(image,) {
    return image.base === AWS_UBUNTU_IMAGE_BASE;
  },);
  return {
    expired,
    failures,
    fresh,
    removed,
    ...((usable === undefined) ? {} : { usable, }),
  };
}

//endregion Listing and removal
