/**
 What stands in one AWS region for mvm's machines: the default network, the
 group of network rules that lets no connection in, and the newest Ubuntu 26.04
 image.

 @module
 */

import { tagged, } from '@monochromatic-dev/logger-core/ts';

import { AwsCallError, } from './failure.ts';
import { noteDefaultNetworkMade, } from './kept-on-this-computer.ts';
import {
  newestImageOf,
  requiredText,
  textsOfList,
} from './machine-answers.ts';
import {
  AWS_MARK_TAG,
  AWS_MARK_VALUE,
  AWS_SECURITY_GROUP,
  AWS_UBUNTU_IMAGE_NAMES,
  AWS_UBUNTU_PUBLISHER,
} from './machine-settings.ts';
import { isRefusedWith, } from './aws-call-refusals.ts';
import { readAws, } from './read-aws.ts';
import { writeAws, } from './write-aws.ts';

/**
 Logger root for mvm after removing the package log shim.
 */
const l = tagged({ tag: 'mvm', },);

//region Region

/**
 Ids of the groups of network rules of a region that carry mvm's name.

 @param region - region asked

 @returns the ids

 @example
 ```ts
 const ids = await awsSecurityGroupIds('us-east-1');
 ```
 */
export async function awsSecurityGroupIds(region: string,): Promise<readonly string[]> {
  return textsOfList({
    field: 'GroupId',
    key: 'SecurityGroups',
    value: await readAws({
      args: [
        'ec2',
        'describe-security-groups',
        '--filters',
        `Name=group-name,Values=${AWS_SECURITY_GROUP}`,
      ],
      region,
    },),
    what: 'ec2 describe-security-groups',
  },);
}

/**
 Id of the region's default network, made when the region has none.

 @param region - region asked

 @returns its id
 */
async function ensureDefaultNetwork(region: string,): Promise<string> {
  /**
   Default networks of the region, one at most.
   */
  const [standing,] = textsOfList({
    field: 'VpcId',
    key: 'Vpcs',
    value: await readAws({
      args: [
        'ec2',
        'describe-vpcs',
        '--filters',
        'Name=is-default,Values=true',
      ],
      region,
    },),
    what: 'ec2 describe-vpcs',
  },);
  if (standing !== undefined)
    return standing;
  l.info(`making Amazon's default network in ${region}, which has none`,);
  /**
   The network made.
   */
  const made = requiredText({
    path: [
      'Vpc',
      'VpcId',
    ],
    value: await writeAws({
      args: [
        'ec2',
        'create-default-vpc',
      ],
      region,
    },),
    what: 'ec2 create-default-vpc',
  },);
  await noteDefaultNetworkMade(region,);
  return made;
}

/**
 Finds or makes the region's group of network rules with no port open inward.

 @param region - region

 @returns its id

 @example
 ```ts
 const group = await ensureAwsSecurityGroup('us-east-1');
 ```
 */
export async function ensureAwsSecurityGroup(region: string,): Promise<string> {
  /**
   Groups of this name standing now.
   */
  const [standing,] = await awsSecurityGroupIds(region,);
  if (standing !== undefined)
    return standing;
  /**
   Network the group is made in.
   */
  const network = await ensureDefaultNetwork(region,);
  try {
    return requiredText({
      path: ['GroupId',],
      value: await writeAws({
        args: [
          'ec2',
          'create-security-group',
          '--group-name',
          AWS_SECURITY_GROUP,
          '--description',
          'mvm machines: nothing comes in, Session Manager is reached from inside',
          '--vpc-id',
          network,
          '--tag-specifications',
          JSON.stringify([{
            ResourceType: 'security-group',
            Tags: [{
              Key: AWS_MARK_TAG,
              Value: AWS_MARK_VALUE,
            },],
          },],),
        ],
        region,
      },),
      what: 'ec2 create-security-group',
    },);
  }
  catch (error: unknown) {
    if (!isRefusedWith({
      code: 'InvalidGroup.Duplicate',
      error,
    },))
      throw error;
    // Another create made it between the two calls.
    /**
     The group that create made.
     */
    const [theirs,] = await awsSecurityGroupIds(region,);
    if (theirs === undefined)
      throw error;
    return theirs;
  }
}

/**
 The newest Ubuntu 26.04 image of a region.

 @param region - region

 @returns its id

 @throws {@link AwsCallError} when the region lists none

 @example
 ```ts
 const image = await newestUbuntuImage('us-east-1');
 ```
 */
export async function newestUbuntuImage(region: string,): Promise<string> {
  /**
   The newest image listed.
   */
  const image = newestImageOf(await readAws({
    args: [
      'ec2',
      'describe-images',
      '--owners',
      AWS_UBUNTU_PUBLISHER,
      '--filters',
      `Name=name,Values=${AWS_UBUNTU_IMAGE_NAMES}`,
      'Name=state,Values=available',
    ],
    region,
  },),);
  if (image === '')
    throw new AwsCallError(`aws ec2 describe-images in ${region} lists no Ubuntu 26.04 image: ask another region with --location`,);
  return image;
}

//endregion Region
