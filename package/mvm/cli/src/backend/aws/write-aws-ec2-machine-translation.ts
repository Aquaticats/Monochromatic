/**
 Direct changes of the EC2 machine and its standing security group.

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
 ec2MachineWriteOf of this translation of the direct Amazon change.

 @example
 ```ts
 ec2MachineWriteOf();
 ```
 
 @returns the direct change or that this operation is not one of them
 */
export function ec2MachineWriteOf({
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
  if (operation === 'create-default-vpc') {
    if (rest.length > 0)
      return { kind: 'not-understood', };
    return {
      kind: 'run',
      run: async function run(): Promise<unknown> {
        return await createAwsDefaultVpc(bounds,);
      },
    };
  }
  if (operation === 'create-security-group') {
    if (!onlyOptions({
      args: rest,
      options: [
        {
          max: 1,
          min: 1,
          name: '--group-name',
        },
        {
          max: 1,
          min: 1,
          name: '--description',
        },
        {
          max: 1,
          min: 1,
          name: '--vpc-id',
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
     Parsed arguments.
     */
    const groupName = requiredWord({
      args: rest,
      option: '--group-name',
    },);
/**
 description of this change.
 */
    const description = requiredWord({
      args: rest,
      option: '--description',
    },);
/**
 vpcId of this change.
 */
    const vpcId = requiredWord({
      args: rest,
      option: '--vpc-id',
    },);
/**
 tags of this change.
 */
    const tags = tagSpecificationsOption({
      args: rest,
      option: '--tag-specifications',
    },);
    if ((groupName === NOT_UNDERSTOOD) || (description === NOT_UNDERSTOOD)
      || (vpcId === NOT_UNDERSTOOD)
      || (tags === NOT_UNDERSTOOD))
      return { kind: 'not-understood', };
    return {
      kind: 'run',
      run: async function run(): Promise<unknown> {
        return await createAwsSecurityGroup({
          ...bounds,
          description,
          groupName,
          tags,
          vpcId,
        },);
      },
    };
  }
  if (operation === 'create-launch-template') {
    if (!onlyOptions({
      args: rest,
      options: [
        {
          max: 1,
          min: 1,
          name: '--launch-template-name',
        },
        {
          max: 1,
          min: 1,
          name: '--tag-specifications',
        },
        {
          max: 1,
          min: 1,
          name: '--launch-template-data',
        },
      ],
    },))
      return { kind: 'not-understood', };
/**
 name of this change.
 */
    const name = requiredWord({
      args: rest,
      option: '--launch-template-name',
    },);
/**
 tags of this change.
 */
    const tags = tagSpecificationsOption({
      args: rest,
      option: '--tag-specifications',
    },);
/**
 data of this change.
 */
    const data = jsonOption({
      args: rest,
      option: '--launch-template-data',
    },);
    if ((name === NOT_UNDERSTOOD) || (tags === NOT_UNDERSTOOD)
      || (data === NOT_UNDERSTOOD)
      || (!isRecord(data,)))
      return { kind: 'not-understood', };
    return {
      kind: 'run',
      run: async function run(): Promise<unknown> {
        return await createAwsLaunchTemplate({
          ...bounds,
          launchTemplateData: data,
          launchTemplateName: name,
          tags,
        },);
      },
    };
  }
  if (operation === 'delete-launch-template') {
    if (!onlyOptions({
      args: rest,
      options: [{
        max: 1,
        min: 1,
        name: '--launch-template-id',
      },],
    },))
      return { kind: 'not-understood', };
/**
 templateId of this change.
 */
    const templateId = requiredWord({
      args: rest,
      option: '--launch-template-id',
    },);
    if (templateId === NOT_UNDERSTOOD)
      return { kind: 'not-understood', };
    return {
      kind: 'run',
      run: async function run(): Promise<unknown> {
        return await deleteAwsLaunchTemplate({
          ...bounds,
          launchTemplateId: templateId,
        },);
      },
    };
  }
  return { kind: 'not-known', };
}
