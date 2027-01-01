/**
 Making one AWS dev-tools image from a machine's disk: the AMI and its snapshot
 tagged with mvm's tags, then waiting until Amazon reports the AMI available.

 `ec2 create-image` answers the new AMI's id; one look at a time reads its
 snapshot ids, until the image is available or the wait gives up.

 @module
 */

import { wait, } from '@monochromatic-dev/async-time-core/ts';

import { MS_PER_MINUTE, } from '@monochromatic-dev/const-core/ts';

import { AwsCallError, } from './failure.ts';
import { awsRetryMs, } from './machine-settings.ts';
import { at, } from './records.ts';
import { writeAws, } from './write-aws.ts';
import {
  describeAwsStoredImage,
  NO_AWS_STORED_IMAGE,
} from './stored-image-store.ts';

//region Constants

/**
 Minutes an image wait lets Amazon build an AMI and its snapshot: Google Cloud
 made a dev-tools image in about two minutes on 2026-12-23, and Amazon's copy of
 a 50 GiB disk may take longer, so fifteen minutes is a last resort.
 */
const IMAGE_AVAILABLE_MINUTES = 15;

/**
 Longest an image wait lets Amazon build an AMI and its snapshot, in
 milliseconds.
 */
export const AWS_IMAGE_AVAILABLE_TIMEOUT_MS: number = IMAGE_AVAILABLE_MINUTES * MS_PER_MINUTE;

/**
 Delay between two looks at an image being built, in milliseconds, when
 `MVM_AWS_RETRY_MS` names none.
 */
const IMAGE_POLL_MS = 10_000;

//endregion Constants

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

 @param onCreated - called with Amazon's image id as soon as the create names it

 @param region - region the machine stands in

 @param rl - logger

 @param signal - abort signal that stops the wait

 @param tags - tags applied to image and snapshot

 @returns the image id and snapshot ids

 @throws Error when Amazon refuses or does not report the image available before the deadline

 @example
 ```ts
 const image = await createAwsStoredImage({ digest: '0123456789abcdef', imageName: 'mvm-devtools-20261223t120000z-0123456789ab', instanceId: 'i-0123456789abcdef0', region: 'us-east-1', rl, tags: awsStoredImageTags({ base: 'ubuntu-resolute-26.04-amd64', digest: '0123456789abcdef', madeAtMs: Date.now() }) });
 ```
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
  const answer = await writeAws({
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
    if ((found !== NO_AWS_STORED_IMAGE) && Number.isFinite(found.madeAtMs,)) {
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
