/**
 Direct EC2 default network and security group changes over HTTPS.

 @module
 */


import {
  ec2Change,
  ec2LookAfterUncertain,
} from './aws-direct-ec2-write-request.ts';
import {
  describeAwsSecurityGroups,
  describeAwsVpcs,
} from './aws-direct-ec2-network-image-template-reads.ts';
import {
  tagSpecificationParams,
  type ChangeBounds,
  type Ec2TagSpecification,
} from './aws-direct-ec2-write-params.ts';
import {
  listAt,
  at,
} from './records.ts';
import { AwsUncertainError, } from './failure.ts';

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
        ...tagSpecificationParams({
          prefix: 'TagSpecification',
          specifications: options.tags,
        }),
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
    const answer = await ec2LookAfterUncertain({
      look: async function lookSecurityGroups(): Promise<unknown> {
        return await describeAwsSecurityGroups({
          filters: [{
            name: 'group-name',
            values: [options.groupName,],
          },],
          region: options.region,
          ...((options.signal === undefined) ? {} : { signal: options.signal, }),
        },);
      },
      originalError: error,
      what: `ec2 create-security-group in ${options.region}`,
    },);
    /**
     First group of the name.
     */
    const [firstGroup,] = listAt({
      key: 'SecurityGroups',
      value: answer,
      what: 'ec2 describe-security-groups',
    },);
    /**
     Id of the first group.
     */
    const groupId = at({
      path: ['GroupId',],
      value: firstGroup,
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
    const answer = await ec2LookAfterUncertain({
      look: async function lookVpcs(): Promise<unknown> {
        return await describeAwsVpcs({
          filters: [{
            name: 'is-default',
            values: ['true',],
          },],
          region: options.region,
          ...((options.signal === undefined) ? {} : { signal: options.signal, }),
        },);
      },
      originalError: error,
      what: `ec2 create-default-vpc in ${options.region}`,
    },);
    /**
     Default networks.
     */
    const [firstVpc,] = listAt({
      key: 'Vpcs',
      value: answer,
      what: 'ec2 describe-vpcs',
    },);
    /**
     Id of the first default network.
     */
    const vpcId = at({
      path: ['VpcId',],
      value: firstVpc,
    },);
    if ((typeof vpcId) === 'string')
      return { Vpc: { VpcId: vpcId, }, };
    throw error;
  }
}
