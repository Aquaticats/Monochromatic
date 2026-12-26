/**
 Direct EC2 Query changes over HTTPS: the machine's life and the standing
 network, security group, launch template and stored image changes.

 Changes that carry Amazon's `ClientToken` keep one token across every attempt.
 A change without one either repeats harmlessly on the same target or, after an
 uncertain answer, looks in Amazon what stands before deciding.

 @module
 */

import { randomUUID, } from 'node:crypto';

import { wait, } from '@monochromatic-dev/async-time-core/ts';
import { isRecord, isUnknownArray, } from '@monochromatic-dev/type-guard-core/ts';

import { awsRetryMs, } from './machine-settings.ts';
import {
  describeAwsImages,
  describeAwsSecurityGroups,
  describeAwsVpcs,
} from './aws-direct-ec2-reads.ts';
import { queryBody, } from './aws-direct-read-helpers.ts';
import {
  awsRetryPauseMs,
  sendAwsRequest,
} from './aws-request.ts';
import { AWS_CALL_ATTEMPTS, } from './config.ts';
import { parseEc2Answer, } from './ec2-answer.ts';
import { listAt, at, } from './records.ts';
import {
  AwsCallError,
  AwsUncertainError,
} from './failure.ts';

//region Types

/**
 One tag as Amazon Query takes it.
 */
export type Ec2Tag = {
  readonly Key: string;
  readonly Value: string;
};

/**
 One tag specification as Amazon Query takes it.
 */
export type Ec2TagSpecification = {
  readonly ResourceType: string;
  readonly Tags: readonly Ec2Tag[];
};

/**
 Bounds every direct change shares.
 */
type ChangeBounds = {
  readonly region: string;
  readonly signal?: AbortSignal;
};

//endregion Types

//region Helpers

/**
 Query parameters of one tag specification list under one prefix.

 @param prefix - flattened name of the list

 @param specifications - tag specifications

 @returns the parameters
 */
function tagSpecificationParams(
  prefix: string,
  specifications: readonly Ec2TagSpecification[],
): readonly (readonly [string, string])[] {
  return specifications.flatMap(function oneSpecification(specification, specIndex) {
    /**
     One-based number of this specification.
     */
    const number = String(specIndex + 1,);
    return [
      [
        `${prefix}.${number}.ResourceType`,
        specification.ResourceType,
      ] as const,
      ...specification.Tags.flatMap(function oneTag(tag, tagIndex) {
        /**
         One-based number of this tag.
         */
        const tagNumber = String(tagIndex + 1,);
        return [
          [
            `${prefix}.${number}.Tag.${tagNumber}.Key`,
            tag.Key,
          ] as const,
          [
            `${prefix}.${number}.Tag.${tagNumber}.Value`,
            tag.Value,
          ] as const,
        ];
      },),
    ];
  },);
}

/**
 Query parameters of one launch template data object.

 @param data - launch template data as the `aws` call took it

 @returns flattened query parameters

 @throws {@link AwsCallError} when an unsupported field stands in it
 */
function launchTemplateDataParams(data: Readonly<Record<string, unknown>>,): readonly (readonly [string, string])[] {
  /**
   Parameters collected so far.
   */
  const params: (readonly [string, string])[] = [];
  /**
   Prefix of every launch template data field.
   */
  const root = 'LaunchTemplateData';
  for (const [key, value] of Object.entries(data,)) {
    if ((key === 'ImageId') || (key === 'InstanceInitiatedShutdownBehavior') || (key === 'UserData')) {
      params.push([
        `${root}.${key}`,
        String(value,),
      ],);
      continue;
    }
    if (key === 'IamInstanceProfile') {
      if (!isRecord(value,) || ((typeof value.Name) !== 'string'))
        throw new AwsCallError('the launch template data names no instance profile name',);
      params.push([
        `${root}.IamInstanceProfile.Name`,
        value.Name,
      ],);
      continue;
    }
    if (key === 'CpuOptions') {
      if (!isRecord(value,) || ((typeof value.NestedVirtualization) !== 'string'))
        throw new AwsCallError('the launch template data names no CpuOptions value',);
      params.push([
        `${root}.CpuOptions.NestedVirtualization`,
        value.NestedVirtualization,
      ],);
      continue;
    }
    if (key === 'MetadataOptions') {
      if (!isRecord(value,) || ((typeof value.HttpTokens) !== 'string'))
        throw new AwsCallError('the launch template data names no MetadataOptions value',);
      params.push([
        `${root}.MetadataOptions.HttpTokens`,
        value.HttpTokens,
      ],);
      continue;
    }
    if (key === 'BlockDeviceMappings') {
      if (!isUnknownArray(value,))
        throw new AwsCallError('the launch template data names no block device mappings',);
      for (const [index, mapping] of value.entries()) {
        if (!isRecord(mapping,))
          throw new AwsCallError('a launch template block device mapping is not an object',);
        /**
         One-based number of this mapping.
         */
        const number = String(index + 1,);
        params.push([
          `${root}.BlockDeviceMapping.${number}.DeviceName`,
          String(mapping.DeviceName,),
        ],);
        if (isRecord(mapping.Ebs,)) {
          for (const [ebsKey, ebsValue] of Object.entries(mapping.Ebs,)) {
            params.push([
              `${root}.BlockDeviceMapping.${number}.Ebs.${ebsKey}`,
              String(ebsValue,),
            ],);
          }
        }
      }
      continue;
    }
    if (key === 'NetworkInterfaces') {
      if (!isUnknownArray(value,))
        throw new AwsCallError('the launch template data names no network interfaces',);
      for (const [index, entry] of value.entries()) {
        if (!isRecord(entry,))
          throw new AwsCallError('a launch template network interface is not an object',);
        /**
         One-based number of this interface.
         */
        const number = String(index + 1,);
        for (const [field, fieldValue] of Object.entries(entry,)) {
          if (field === 'Groups') {
            if (!isUnknownArray(fieldValue,))
              throw new AwsCallError('a launch template network interface groups value is not a list',);
            for (const [groupIndex, group] of fieldValue.entries()) {
              params.push([
                `${root}.NetworkInterface.${number}.SecurityGroupId.${String(groupIndex + 1,)}`,
                String(group,),
              ],);
            }
            continue;
          }
          params.push([
            `${root}.NetworkInterface.${number}.${field}`,
            String(fieldValue,),
          ],);
        }
      }
      continue;
    }
    if (key === 'TagSpecifications') {
      if (!isUnknownArray(value,))
        throw new AwsCallError('the launch template data tag specifications are not a list',);
      /**
       Tag specifications parsed.
       */
      const specifications: Ec2TagSpecification[] = [];
      for (const entry of value) {
        if (!isRecord(entry,) || ((typeof entry.ResourceType) !== 'string') || (!isUnknownArray(entry.Tags,)))
          throw new AwsCallError('a launch template tag specification is not understood',);
        /**
         Tags parsed.
         */
        const tags: Ec2Tag[] = [];
        for (const tag of entry.Tags) {
          if (!isRecord(tag,) || ((typeof tag.Key) !== 'string') || ((typeof tag.Value) !== 'string'))
            throw new AwsCallError('a launch template tag is not understood',);
          tags.push({
            Key: tag.Key,
            Value: tag.Value,
          },);
        }
        specifications.push({
          ResourceType: entry.ResourceType,
          Tags: tags,
        },);
      }
      params.push(...tagSpecificationParams(`${root}.TagSpecification`, specifications,),);
      continue;
    }
    throw new AwsCallError(`the direct Amazon path does not understand launch template data field ${key}`,);
  }
  return params;
}

/**
 Sends one EC2 Query change and parses its accepted answer.

 @param options - operation, parameters, retry permission and bounds

 @returns the CLI-shaped answer

 @throws {@link AwsCallError} when Amazon refuses

 @throws {@link AwsUncertainError} when the request may have acted and its answer was lost or unreadable
 */
async function ec2Change({
  action,
  bounds,
  operation,
  params,
  parse = true,
  retryWrite,
  what,
}: {
  readonly action: string;
  readonly bounds: ChangeBounds;
  readonly operation: Parameters<typeof parseEc2Answer>[0]['operation'];
  readonly params: readonly (readonly [string, string])[];
  readonly parse?: boolean;
  readonly retryWrite: boolean;
  readonly what: string;
},): Promise<unknown> {
  /**
   Form body sent unchanged over every attempt, one token included.
   */
  const body = queryBody({
    action,
    params,
  },);
  /**
   Attempts of an unreadable accepted answer: one token makes a repeat safe.
   */
  const mostAttempts = retryWrite ? AWS_CALL_ATTEMPTS : 1;
  for (let attempt = 1; attempt <= mostAttempts; attempt += 1) {
    /**
     Amazon's accepted answer.
     */
    // oxlint-disable-next-line no-await-in-loop -- one attempt at a time
    const answer = await sendAwsRequest({
      body,
      operation,
      protocol: 'query',
      read: false,
      region: bounds.region,
      retryWrite,
      service: 'ec2',
      ...((bounds.signal === undefined) ? {} : { signal: bounds.signal, }),
      what,
    },);
    if (!parse)
      return {};
    try {
      return parseEc2Answer({
        operation,
        text: answer.text,
        what,
      },);
    }
    catch (error: unknown) {
      // The parser's words quote the body, which may hold identifiers; only the call is kept.
      void error;
      if (attempt < mostAttempts) {
        // oxlint-disable-next-line no-await-in-loop -- the pause between two attempts of the same token
        await wait(awsRetryPauseMs(attempt,),);
        continue;
      }
      throw new AwsUncertainError(`aws ${what} accepted the request and answered something mvm cannot read`,);
    }
  }
  throw new AwsUncertainError(`aws ${what} accepted the request and answered something mvm cannot read`,);
}

//endregion Helpers

//region Changes

/**
 Creates one launch template, carrying one client token across every attempt.

 @param options - template name, data, tags and bounds

 @returns the CLI-shaped answer

 @example
 ```ts
 await createAwsLaunchTemplate({ launchTemplateData: {}, launchTemplateName: 'mvm-dev-abcd', region: 'us-east-1', tags: [] });
 ```
 */
export async function createAwsLaunchTemplate(options: ChangeBounds & {
  readonly launchTemplateData: Readonly<Record<string, unknown>>;
  readonly launchTemplateName: string;
  readonly tags: readonly Ec2TagSpecification[];
},): Promise<unknown> {
  return await ec2Change({
    action: 'CreateLaunchTemplate',
    bounds: options,
    operation: 'CreateLaunchTemplate',
    params: [
      [
        'ClientToken',
        randomUUID(),
      ],
      [
        'LaunchTemplateName',
        options.launchTemplateName,
      ],
      ...tagSpecificationParams('TagSpecification', options.tags,),
      ...launchTemplateDataParams(options.launchTemplateData,),
    ],
    retryWrite: true,
    what: `ec2 create-launch-template in ${options.region}`,
  },);
}

/**
 Removes one launch template. A repeat targets the same template id only, so it
 can make nothing second.

 @param options - template id and bounds

 @returns the CLI-shaped answer

 @example
 ```ts
 await deleteAwsLaunchTemplate({ launchTemplateId: 'lt-0', region: 'us-east-1' });
 ```
 */
export async function deleteAwsLaunchTemplate(options: ChangeBounds & {
  readonly launchTemplateId: string;
}): Promise<unknown> {
  return await ec2Change({
    action: 'DeleteLaunchTemplate',
    bounds: options,
    operation: 'DeleteLaunchTemplate',
    params: [['LaunchTemplateId', options.launchTemplateId,],],
    retryWrite: true,
    what: `ec2 delete-launch-template in ${options.region}`,
  },);
}

/**
 Asks for one instant fleet, carrying one client token across every attempt.

 @param options - template, types, market and bounds

 @returns the CLI-shaped answer

 @example
 ```ts
 await createAwsFleet({ instanceTypes: ['m7i.large'], market: 'spot', region: 'us-east-1', templateId: 'lt-1' });
 ```
 */
export async function createAwsFleet(options: ChangeBounds & {
  readonly instanceTypes: readonly string[];
  readonly market: string;
  readonly templateId: string;
},): Promise<unknown> {
  /**
   Capacity type field name and allocation strategy of this market.
   */
  const strategy = (options.market === 'spot')
    ? ['SpotOptions', 'price-capacity-optimized',]
    : ['OnDemandOptions', 'lowest-price',];
  return await ec2Change({
    action: 'CreateFleet',
    bounds: options,
    operation: 'CreateFleet',
    params: [
      [
        'ClientToken',
        randomUUID(),
      ],
      [
        'Type',
        'instant',
      ],
      [
        'TargetCapacitySpecification.DefaultTargetCapacityType',
        options.market,
      ],
      [
        'TargetCapacitySpecification.TotalTargetCapacity',
        '1',
      ],
      [
        `${strategy[0]}.AllocationStrategy`,
        strategy[1] ?? '',
      ],
      [
        'LaunchTemplateConfigs.1.LaunchTemplateSpecification.LaunchTemplateId',
        options.templateId,
      ],
      [
        'LaunchTemplateConfigs.1.LaunchTemplateSpecification.Version',
        '1',
      ],
      ...options.instanceTypes.flatMap(function override(type, index) {
        return [[
          `LaunchTemplateConfigs.1.Overrides.${String(index + 1,)}.InstanceType`,
          type,
        ] as const];
      },),
    ],
    retryWrite: true,
    what: `ec2 create-fleet in ${options.region}`,
  },);
}

/**
 Terminates machines by id. Repeating targets the same ids, so it can make no
 second machine.

 @param options - instance ids and bounds

 @returns the CLI-shaped answer

 @example
 ```ts
 await terminateAwsInstances({ ids: ['i-0'], region: 'us-east-1' });
 ```
 */
export async function terminateAwsInstances(options: ChangeBounds & {
  readonly ids: readonly string[];
}): Promise<unknown> {
  return await ec2Change({
    action: 'TerminateInstances',
    bounds: options,
    operation: 'TerminateInstances',
    params: options.ids.map(function oneId(id, index) {
      return [
        `InstanceId.${String(index + 1,)}`,
        id,
      ] as const;
    },),
    retryWrite: true,
    what: `ec2 terminate-instances in ${options.region}`,
  },);
}

/**
 Makes a group of network rules. Its name is unique in its network, so a repeat
 either makes it or Amazon refuses it as a duplicate, which the caller already
 reconciles; an uncertain answer is answered by looking for the name.

 @param options - group, network, tags and bounds

 @returns the CLI-shaped answer

 @example
 ```ts
 await createAwsSecurityGroup({ description: 'd', groupName: 'mvm-no-inbound', region: 'us-east-1', tags: [], vpcId: 'vpc-1' });
 ```
 */
export async function createAwsSecurityGroup(options: ChangeBounds & {
  readonly description: string;
  readonly groupName: string;
  readonly tags: readonly Ec2TagSpecification[];
  readonly vpcId: string;
}): Promise<unknown> {
  try {
    return await ec2Change({
      action: 'CreateSecurityGroup',
      bounds: options,
      operation: 'CreateSecurityGroup',
      params: [
        [
          'GroupName',
          options.groupName,
        ],
        [
          'GroupDescription',
          options.description,
        ],
        [
          'VpcId',
          options.vpcId,
        ],
        ...tagSpecificationParams('TagSpecification', options.tags,),
      ],
      retryWrite: true,
      what: `ec2 create-security-group in ${options.region}`,
    },);
  }
  catch (error: unknown) {
    if (!(error instanceof AwsUncertainError))
      throw error;
    /**
     What the listing says stands now.
     */
    const answer = await describeAwsSecurityGroups({
      filters: [{
        name: 'group-name',
        values: [options.groupName,],
      },],
      region: options.region,
      ...((options.signal === undefined) ? {} : { signal: options.signal, }),
    },);
    /**
     First group of the name.
     */
    const groupId = at({
      path: [
        'SecurityGroups',
        0,
        'GroupId',
      ],
      value: answer,
    },);
    if ((typeof groupId) === 'string')
      return { GroupId: groupId, };
    throw error;
  }
}

/**
 Makes the region's default network when it has none. Without a client token it
 is repeated only if the first request provably did nothing; after an uncertain
 answer it looks for the default network instead.

 @param options - bounds

 @returns the CLI-shaped answer

 @example
 ```ts
 await createAwsDefaultVpc({ region: 'us-east-1' });
 ```
 */
export async function createAwsDefaultVpc(options: ChangeBounds,): Promise<unknown> {
  try {
    return await ec2Change({
      action: 'CreateDefaultVpc',
      bounds: options,
      operation: 'CreateDefaultVpc',
      params: [],
      retryWrite: false,
      what: `ec2 create-default-vpc in ${options.region}`,
    },);
  }
  catch (error: unknown) {
    if (!(error instanceof AwsUncertainError))
      throw error;
    /**
     What the listing says stands now.
     */
    const answer = await describeAwsVpcs({
      filters: [{
        name: 'is-default',
        values: ['true',],
      },],
      region: options.region,
      ...((options.signal === undefined) ? {} : { signal: options.signal, }),
    },);
    /**
     First default network.
     */
    const vpcId = at({
      path: [
        'Vpcs',
        0,
        'VpcId',
      ],
      value: answer,
    },);
    if ((typeof vpcId) === 'string')
      return { Vpc: { VpcId: vpcId, }, };
    throw error;
  }
}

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
        ...tagSpecificationParams('TagSpecification', options.tags,),
      ],
      retryWrite: false,
      what: `ec2 create-image in ${options.region}`,
    },);
  }
  catch (error: unknown) {
    if (!(error instanceof AwsUncertainError))
      throw error;
    const looks = 3;
    for (let look = 1; look <= looks; look += 1) {
      // oxlint-disable-next-line no-await-in-loop -- one look at a time, a pause apart
      const answer = await describeAwsImages({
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
    params: [['ImageId', options.imageId,],],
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
    params: [['SnapshotId', options.snapshotId,],],
    parse: false,
    retryWrite: true,
    what: `ec2 delete-snapshot in ${options.region}`,
  },);
}

//endregion Changes
