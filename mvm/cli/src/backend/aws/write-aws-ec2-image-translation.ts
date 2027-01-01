/**
 Direct changes of the stored EC2 images and snapshots.

 @module
 */


import {
  isRecord,
  isUnknownArray,
} from '@monochromatic-dev/type-guard-core/ts';

import {
  onlyOptions,
  NO_OPTION_WORDS,
  wordsAfterOption
} from './read-aws-options.ts';
import {
  jsonOption,
  NOT_UNDERSTOOD,
  requiredWord,
  tagSpecificationsOption,
  type DirectWrite,
} from './write-aws-arguments.ts';
import {
  createAwsDefaultVpc,
  createAwsLaunchTemplate,
  createAwsSecurityGroup,
  deleteAwsLaunchTemplate,
  createAwsFleet,
  terminateAwsInstances,
  createAwsImage,
  deleteAwsSnapshot,
  deregisterAwsImage
} from './aws-direct-ec2-writes.ts';

/**
 ec2ImageWriteOf of this translation of the direct Amazon change.

 @example
 ```ts
 ec2ImageWriteOf();
 ```
 
 @returns the direct change or that this operation is not one of them
 */
export function ec2ImageWriteOf({
  args,
  region,
  signal,
}: {
  readonly args: readonly string[];
  readonly region: string;
  readonly signal?: AbortSignal;
},): DirectWrite {
  /**
   Operation word and its arguments.
   */
  const [
    operation,
    ...rest
  ] = args;
  /**
   Bounds every change carries.
   */
  const bounds = {
    region,
    ...((signal === undefined) ? {} : { signal, }),
  };
  if (operation === 'create-image') {
    if (!onlyOptions({
      args: rest,
      options: [
        {
          max: 1,
          min: 1,
          name: '--instance-id',
        },
        {
          max: 1,
          min: 1,
          name: '--name',
        },
        {
          max: 1,
          min: 1,
          name: '--description',
        },
        {
          max: 0,
          min: 0,
          name: '--no-reboot',
        },
        {
          max: 1,
          min: 1,
          name: '--tag-specifications',
        },
      ],
    },))
      return { kind: 'not-understood', };
/**
 instanceId of this change.
 */
    const instanceId = requiredWord({
      args: rest,
      option: '--instance-id',
    },);
/**
 imageName of this change.
 */
    const imageName = requiredWord({
      args: rest,
      option: '--name',
    },);
/**
 description of this change.
 */
    const description = requiredWord({
      args: rest,
      option: '--description',
    },);
/**
 tags of this change.
 */
    const tags = tagSpecificationsOption({
      args: rest,
      option: '--tag-specifications',
    },);
    if ((instanceId === NOT_UNDERSTOOD) || (imageName === NOT_UNDERSTOOD)
      || (description === NOT_UNDERSTOOD)
      || (tags === NOT_UNDERSTOOD))
      return { kind: 'not-understood', };
    return {
      kind: 'run',
      run: async function run(): Promise<unknown> {
        return await createAwsImage({
          ...bounds,
          description,
          imageName,
          instanceId,
          tags,
        },);
      },
    };
  }
  if (operation === 'deregister-image') {
    if (!onlyOptions({
      args: rest,
      options: [{
        max: 1,
        min: 1,
        name: '--image-id',
      },],
    },))
      return { kind: 'not-understood', };
/**
 imageId of this change.
 */
    const imageId = requiredWord({
      args: rest,
      option: '--image-id',
    },);
    if (imageId === NOT_UNDERSTOOD)
      return { kind: 'not-understood', };
    return {
      kind: 'run',
      run: async function run(): Promise<unknown> {
        return await deregisterAwsImage({
          ...bounds,
          imageId,
        },);
      },
    };
  }
  if (operation === 'delete-snapshot') {
    if (!onlyOptions({
      args: rest,
      options: [{
        max: 1,
        min: 1,
        name: '--snapshot-id',
      },],
    },))
      return { kind: 'not-understood', };
/**
 snapshotId of this change.
 */
    const snapshotId = requiredWord({
      args: rest,
      option: '--snapshot-id',
    },);
    if (snapshotId === NOT_UNDERSTOOD)
      return { kind: 'not-understood', };
    return {
      kind: 'run',
      run: async function run(): Promise<unknown> {
        return await deleteAwsSnapshot({
          ...bounds,
          snapshotId,
        },);
      },
    };
  }
  return { kind: 'not-known', };
}
