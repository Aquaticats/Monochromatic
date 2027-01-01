/**
 Direct changes of the EC2 fleet and machine termination.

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
 ec2FleetWriteOf of this translation of the direct Amazon change.

 @example
 ```ts
 ec2FleetWriteOf();
 ```
 
 @returns the direct change or that this operation is not one of them
 */
export function ec2FleetWriteOf({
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
  if (operation === 'create-fleet') {
    if (!onlyOptions({
      args: rest,
      options: [
        {
          max: 1,
          min: 1,
          name: '--type',
        },
        {
          max: 1,
          min: 1,
          name: '--target-capacity-specification',
        },
        {
          max: 1,
          min: 0,
          name: '--spot-options',
        },
        {
          max: 1,
          min: 0,
          name: '--on-demand-options',
        },
        {
          max: 1,
          min: 1,
          name: '--launch-template-configs',
        },
      ],
    },))
      return { kind: 'not-understood', };
/**
 type of this change.
 */
    const type = requiredWord({
      args: rest,
      option: '--type',
    },);
/**
 capacity of this change.
 */
    const capacity = jsonOption({
      args: rest,
      option: '--target-capacity-specification',
    },);
/**
 configs of this change.
 */
    const configs = jsonOption({
      args: rest,
      option: '--launch-template-configs',
    },);
    if ((type !== 'instant') || (capacity === NOT_UNDERSTOOD)
      || (!isRecord(capacity,))
      || ((typeof capacity.DefaultTargetCapacityType) !== 'string')
      || (configs === NOT_UNDERSTOOD)
      || (!isUnknownArray(configs,)))
      return { kind: 'not-understood', };
    /**
     The one launch template configuration.
     */
    const [config] = configs;
    if ((!isRecord(config,)) || (!isRecord(config.LaunchTemplateSpecification,))
      || ((typeof config.LaunchTemplateSpecification
        .LaunchTemplateId) !== 'string')
      || (!isUnknownArray(config.Overrides,)))
      return { kind: 'not-understood', };
    /**
     Instance types of the request.
     */
    const instanceTypes: string[] = [];
    for (const override of config.Overrides) {
      if ((!isRecord(override,)) || ((typeof override.InstanceType) !== 'string'))
        return { kind: 'not-understood', };
      instanceTypes.push(override.InstanceType,);
    }
/**
 market of this change.
 */
    const market = capacity.DefaultTargetCapacityType;
/**
 templateId of this change.
 */
    const templateId = config.LaunchTemplateSpecification
      .LaunchTemplateId;
    return {
      kind: 'run',
      run: async function run(): Promise<unknown> {
        return await createAwsFleet({
          ...bounds,
          instanceTypes,
          market,
          templateId,
        },);
      },
    };
  }
  if (operation === 'terminate-instances') {
    if (!onlyOptions({
      args: rest,
      options: [{
        max: Number.POSITIVE_INFINITY,
        min: 1,
        name: '--instance-ids',
      },],
    },))
      return { kind: 'not-understood', };
    /**
     Instance ids asked.
     */
    const ids = wordsAfterOption({
      args: rest,
      option: '--instance-ids',
    },);
    if ((ids === NO_OPTION_WORDS) || (ids.length === 0))
      return { kind: 'not-understood', };
    return {
      kind: 'run',
      run: async function run(): Promise<unknown> {
        return await terminateAwsInstances({
          ...bounds,
          ids,
        },);
      },
    };
  }
  return { kind: 'not-known', };
}
