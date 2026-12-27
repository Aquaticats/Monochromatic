/**
 Direct EC2 launch template and fleet changes over HTTPS.

 Both operations take one client token across every attempt. Amazon's EC2 API
 reference for `CreateLaunchTemplate` says of `ClientToken`: "Unique,
 case-sensitive identifier you provide to ensure the idempotency of the request.
 If a client token isn't specified, a randomly generated token is used in the
 request to ensure idempotency."
 (https://docs.aws.amazon.com/AWSEC2/latest/APIReference/API_CreateLaunchTemplate.html).
 Its `CreateFleet` reference says of `ClientToken`: "Unique, case-sensitive
 identifier that you provide to ensure the idempotency of the request. If you
 do not specify a client token, a randomly generated token is used for the
 request to ensure idempotency."
 (https://docs.aws.amazon.com/AWSEC2/latest/APIReference/API_CreateFleet.html).
 Both point to Ensuring idempotency
 (https://docs.aws.amazon.com/AWSEC2/latest/APIReference/Run_Instance_Idempotency.html):
 "If you retry a request that completed successfully using the same client
 token and the same parameters, the retry succeeds without performing any
 further actions. If you retry a successful request using the same client
 token, but one or more of the parameters are different, other than the Region
 or Availability Zone, the retry fails with an `IdempotentParameterMismatch`
 error."

 @module
 */


import { randomUUID, } from 'node:crypto';

import { ec2Change, } from './aws-direct-ec2-write-request.ts';
import {
  tagSpecificationParams,
  launchTemplateDataParams,
  type ChangeBounds,
  type Ec2TagSpecification,
} from './aws-direct-ec2-write-params.ts';

/**
 Creates one launch template, carrying one client token across every attempt:
 the `CreateLaunchTemplate` API reference says `ClientToken` is a "Unique,
 case-sensitive identifier you provide to ensure the idempotency of the request.
 If a client token isn't specified, a randomly generated token is used in the
 request to ensure idempotency."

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
      // API reference: "Unique, case-sensitive identifier you provide to ensure the idempotency of the request."
      [
        'ClientToken',
        randomUUID(),
      ],
      [
        'LaunchTemplateName',
        options.launchTemplateName,
      ],
      ...tagSpecificationParams({
        prefix: 'TagSpecification',
        specifications: options.tags,
      }),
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
    params: [[
      'LaunchTemplateId',
      options.launchTemplateId,
    ],],
    retryWrite: true,
    what: `ec2 delete-launch-template in ${options.region}`,
  },);
}


/**
 Asks for one instant fleet, carrying one client token across every attempt:
 the `CreateFleet` API reference says `ClientToken` is a "Unique,
 case-sensitive identifier that you provide to ensure the idempotency of the
 request. If you do not specify a client token, a randomly generated token is
 used for the request to ensure idempotency."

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
    ? [
      'SpotOptions',
      'price-capacity-optimized',
    ]
    : [
      'OnDemandOptions',
      'lowest-price',
    ];
  return await ec2Change({
    action: 'CreateFleet',
    bounds: options,
    operation: 'CreateFleet',
    params: [
      // API reference: "Unique, case-sensitive identifier that you provide to ensure the idempotency of the request."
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
      ...options.instanceTypes
        .flatMap(function override(
          type,
          index
        ) {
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
    params: options.ids
      .map(function oneId(
        id,
        index
      ) {
        return [
          `InstanceId.${String(index + 1,)}`,
          id,
        ] as const;
      },),
    retryWrite: true,
    what: `ec2 terminate-instances in ${options.region}`,
  },);
}
