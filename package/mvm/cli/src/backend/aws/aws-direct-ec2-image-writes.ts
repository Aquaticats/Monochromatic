/**
 Direct EC2 stored-image changes over HTTPS.

 @module
 */


import { wait, } from '@monochromatic-dev/async-time-core/ts';

import {
  ec2Change,
  ec2LookAfterUncertain,
} from './aws-direct-ec2-write-request.ts';
import {
  describeAwsImages,
} from './aws-direct-ec2-network-image-template-reads.ts';
import {
  tagSpecificationParams,
  type ChangeBounds,
  type Ec2TagSpecification,
} from './aws-direct-ec2-write-params.ts';
import { awsRetryMs, } from './machine-settings.ts';
import {
  listAt,
  at,
} from './records.ts';
import { AwsUncertainError, } from './failure.ts';

/**
 Makes one image from a machine. Without a client token it is never sent again
 after an uncertain answer: it looks for the image by its name and mvm's tag.

 @param options - image, source machine, tags and bounds

 @returns the CLI-shaped answer

 @example
 ```ts
 await createAwsImage({ description: 'd', imageName: 'mvm-devtools-x', instanceId: 'i-1', region: 'us-east-1', tags: [] });
 ```
 */
export async function createAwsImage(options: ChangeBounds & {
  readonly description: string;
  readonly imageName: string;
  readonly instanceId: string;
  readonly tags: readonly Ec2TagSpecification[];
}): Promise<unknown> {
  try {
    return await ec2Change({
      action: 'CreateImage',
      bounds: options,
      operation: 'CreateImage',
      params: [
        [
          'InstanceId',
          options.instanceId,
        ],
        [
          'Name',
          options.imageName,
        ],
        [
          'Description',
          options.description,
        ],
        [
          'NoReboot',
          'true',
        ],
        ...tagSpecificationParams({
          prefix: 'TagSpecification',
          specifications: options.tags,
        }),
      ],
      retryWrite: false,
      what: `ec2 create-image in ${options.region}`,
    },);
  }
  catch (error: unknown) {
    if (!(error instanceof AwsUncertainError))
      throw error;
/**
 looks of this change.
 */
    const looks = 3;
    for (let look = 1; look <= looks; look += 1) {
/**
 answer of this change.
 */
      // oxlint-disable-next-line no-await-in-loop -- one look at a time, a pause apart
      const answer = await ec2LookAfterUncertain({
        look: async function lookImage(): Promise<unknown> {
          return await describeAwsImages({
            filters: [
              {
                name: 'name',
                values: [options.imageName,],
              },
              {
                name: 'tag:mvm',
                values: ['true',],
              },
            ],
            region: options.region,
            ...((options.signal === undefined) ? {} : { signal: options.signal, }),
          },);
        },
        originalError: error,
        what: `ec2 create-image in ${options.region}`,
      },);
      /**
       Images the listing holds.
       */
      const images = listAt({
        key: 'Images',
        value: answer,
        what: 'ec2 describe-images',
      },);
      /**
       Image of the asked name.
       */
      const found = images.find(function sameName(image,) {
        return at({
          path: ['Name',],
          value: image,
        },) === options.imageName;
      },);
      if (found !== undefined) {
        return {
          ImageId: at({
            path: ['ImageId',],
            value: found,
          },),
        };
      }
      if (look < looks) {
        // oxlint-disable-next-line no-await-in-loop -- the pause between two looks
        await wait(awsRetryMs(),);
      }
    }
    throw error;
  }
}


/**
 Deregisters one image. A repeat targets the same image id and cannot make
 another; an image already gone counts as done to the caller.

 @param options - image id and bounds

 @returns the CLI-shaped answer

 @example
 ```ts
 await deregisterAwsImage({ imageId: 'ami-1', region: 'us-east-1' });
 ```
 */
export async function deregisterAwsImage(options: ChangeBounds & {
  readonly imageId: string;
}): Promise<unknown> {
  return await ec2Change({
    action: 'DeregisterImage',
    bounds: options,
    operation: 'DeregisterImage',
    params: [[
      'ImageId',
      options.imageId,
    ],],
    retryWrite: true,
    what: `ec2 deregister-image in ${options.region}`,
  },);
}


/**
 Deletes one snapshot. A repeat targets the same snapshot id and cannot make
 another; a snapshot already gone counts as done to the caller.

 @param options - snapshot id and bounds

 @returns the CLI-shaped answer

 @example
 ```ts
 await deleteAwsSnapshot({ region: 'us-east-1', snapshotId: 'snap-1' });
 ```
 */
export async function deleteAwsSnapshot(options: ChangeBounds & {
  readonly snapshotId: string;
}): Promise<unknown> {
  return await ec2Change({
    action: 'DeleteSnapshot',
    bounds: options,
    operation: 'DeleteSnapshot',
    params: [[
      'SnapshotId',
      options.snapshotId,
    ],],
    parse: false,
    retryWrite: true,
    what: `ec2 delete-snapshot in ${options.region}`,
  },);
}
