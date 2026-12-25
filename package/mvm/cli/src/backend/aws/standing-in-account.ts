/**
 The things that stand in the account for mvm's machines and cost nothing: the
 role a machine runs under with its instance profile, the role Amazon's
 scheduler deletes machines under, and in each region a default network and a
 group of network rules that lets no connection in. Each is found, and made when
 it is not there.

 @module
 */

import { tagged, } from '@monochromatic-dev/logger-core/ts';

import { AWS_ACCOUNT_REGION, } from './config.ts';
import { AwsCallError, } from './failure.ts';
import { noteDefaultNetworkMade, } from './kept-on-this-computer.ts';
import {
  newestImageOf,
  requiredText,
  textsOfList,
} from './machine-answers.ts';
import {
  AWS_BOUNDARY_POLICY,
  AWS_MACHINE_POLICY,
  AWS_MACHINE_ROLE,
  AWS_MARK_TAG,
  AWS_MARK_VALUE,
  AWS_SCHEDULER_POLICY,
  AWS_SCHEDULER_ROLE,
  AWS_SECURITY_GROUP,
  AWS_UBUNTU_IMAGE_NAMES,
  AWS_UBUNTU_PUBLISHER,
} from './machine-settings.ts';
import { at, } from './records.ts';
import { amazonCodeOf, } from './refusal-kinds.ts';
import {
  runAws,
  tellAws,
} from './runner.ts';

/**
 Logger root for mvm after removing the package log shim.
 */
const l = tagged({ tag: 'mvm', },);

//region Refusals

/**
 Whether Amazon refused a call with one code.

 @param code - Amazon's code

 @param error - caught value

 @returns whether it is that refusal
 */
export function isRefusedWith({
  code,
  error,
}: {
  readonly code: string;
  readonly error: unknown;
},): boolean {
  return (error instanceof AwsCallError) && (amazonCodeOf(error.message,) === code);
}

/**
 Makes something, taking "it is there already" as done: a create that was ended
 halfway, or another one running beside this, leaves parts standing.

 @param make - the call that makes it
 */
async function unlessThere(make: () => Promise<void>,): Promise<void> {
  try {
    await make();
  }
  catch (error: unknown) {
    if (!isRefusedWith({
      code: 'EntityAlreadyExists',
      error,
    },)) {
      // A second role in an instance profile is refused this way; the profile then holds its role.
      if (!isRefusedWith({
        code: 'LimitExceeded',
        error,
      },))
        throw error;
    }
    l.debug(`already there: ${Error.isError(error,) ? error.name : 'a refusal'}`,);
  }
}

//endregion Refusals

//region Roles

/**
 The policy naming who may take a role.

 @param service - Amazon service that takes it

 @returns the policy's JSON text
 */
function trustOf(service: string,): string {
  return JSON.stringify({
    Statement: [{
      Action: 'sts:AssumeRole',
      Effect: 'Allow',
      Principal: { Service: service, },
    },],
    Version: '2012-10-17',
  },);
}

/**
 What a machine's role lets it do: Amazon's smallest Session Manager role.
 */
const MACHINE_MAY = JSON.stringify({
  Statement: [{
    Action: [
      'ssm:UpdateInstanceInformation',
      'ssmmessages:CreateControlChannel',
      'ssmmessages:CreateDataChannel',
      'ssmmessages:OpenControlChannel',
      'ssmmessages:OpenDataChannel',
    ],
    Effect: 'Allow',
    Resource: '*',
  },],
  Version: '2012-10-17',
},);

/**
 What the scheduler's role lets it do: end a machine mvm marked.
 */
const SCHEDULER_MAY = JSON.stringify({
  Statement: [{
    Action: 'ec2:TerminateInstances',
    Condition: { StringEquals: { [`aws:ResourceTag/${AWS_MARK_TAG}`]: AWS_MARK_VALUE, }, },
    Effect: 'Allow',
    Resource: 'arn:aws:ec2:*:*:instance/*',
  },],
  Version: '2012-10-17',
},);

/**
 Makes a role under the boundary and writes its inline policy.

 @param boundary - ARN of the boundary

 @param may - inline policy

 @param policy - inline policy's name

 @param role - role's name

 @param service - Amazon service that takes the role

 @throws {@link AwsCallError} naming the boundary when Amazon does not have it
 */
async function makeRole({
  boundary,
  may,
  policy,
  role,
  service,
}: {
  readonly boundary: string;
  readonly may: string;
  readonly policy: string;
  readonly role: string;
  readonly service: string;
},): Promise<void> {
  try {
    await unlessThere(async function createRole() {
      await tellAws({
        args: [
          'iam',
          'create-role',
          '--role-name',
          role,
          '--assume-role-policy-document',
          trustOf(service,),
          '--permissions-boundary',
          boundary,
        ],
        region: AWS_ACCOUNT_REGION,
      },);
    },);
  }
  catch (error: unknown) {
    if (!isRefusedWith({
      code: 'NoSuchEntity',
      error,
    },))
      throw error;
    throw new AwsCallError(
      `the account has no policy named ${AWS_BOUNDARY_POLICY}, under which mvm makes its roles: create it from package/mvm/cli/src/backend/aws/permissions/${AWS_BOUNDARY_POLICY}.json (${Error.isError(error,) ? error.message : ''})`,
    );
  }
  await tellAws({
    args: [
      'iam',
      'put-role-policy',
      '--role-name',
      role,
      '--policy-name',
      policy,
      '--policy-document',
      may,
    ],
    region: AWS_ACCOUNT_REGION,
  },);
}

/**
 ARN of the boundary in the account the sign-in belongs to.

 @returns the ARN, which is never printed
 */
async function boundaryArn(): Promise<string> {
  /**
   The account the sign-in belongs to.
   */
  const account = requiredText({
    path: ['Account',],
    value: await runAws({
      args: [
        'sts',
        'get-caller-identity',
      ],
      region: AWS_ACCOUNT_REGION,
    },),
    what: 'sts get-caller-identity',
  },);
  return `arn:aws:iam::${account}:policy/${AWS_BOUNDARY_POLICY}`;
}

/**
 The instance profile's ARN and whether it carries its role, or empty text when
 there is no profile.

 @returns what stands
 */
async function profileStanding(): Promise<{
  readonly arn: string;
  readonly hasRole: boolean;
}> {
  try {
    /**
     What Amazon answered.
     */
    const answer = await runAws({
      args: [
        'iam',
        'get-instance-profile',
        '--instance-profile-name',
        AWS_MACHINE_ROLE,
      ],
      region: AWS_ACCOUNT_REGION,
    },);
    /**
     Roles the profile carries.
     */
    const roles = at({
      path: [
        'InstanceProfile',
        'Roles',
      ],
      value: answer,
    },);
    return {
      arn: requiredText({
        path: [
          'InstanceProfile',
          'Arn',
        ],
        value: answer,
        what: 'iam get-instance-profile',
      },),
      hasRole: Array.isArray(roles,) && (roles.length > 0),
    };
  }
  catch (error: unknown) {
    if (!isRefusedWith({
      code: 'NoSuchEntity',
      error,
    },))
      throw error;
    return {
      arn: '',
      hasRole: false,
    };
  }
}

/**
 Makes the machine's role and instance profile when they are not there.

 @returns the profile's ARN, and whether anything was made just now, which
 Amazon takes a while to know everywhere
 */
async function ensureMachineRole(): Promise<{
  readonly arn: string;
  readonly made: boolean;
}> {
  /**
   What stands now.
   */
  const standing = await profileStanding();
  if (standing.hasRole) {
    return {
      arn: standing.arn,
      made: false,
    };
  }
  await makeRole({
    boundary: await boundaryArn(),
    may: MACHINE_MAY,
    policy: AWS_MACHINE_POLICY,
    role: AWS_MACHINE_ROLE,
    service: 'ec2.amazonaws.com',
  },);
  if (standing.arn === '') {
    await unlessThere(async function createProfile() {
      await tellAws({
        args: [
          'iam',
          'create-instance-profile',
          '--instance-profile-name',
          AWS_MACHINE_ROLE,
        ],
        region: AWS_ACCOUNT_REGION,
      },);
    },);
  }
  await unlessThere(async function addRole() {
    await tellAws({
      args: [
        'iam',
        'add-role-to-instance-profile',
        '--instance-profile-name',
        AWS_MACHINE_ROLE,
        '--role-name',
        AWS_MACHINE_ROLE,
      ],
      region: AWS_ACCOUNT_REGION,
    },);
  },);
  return {
    arn: (await profileStanding()).arn,
    made: true,
  };
}

/**
 Makes the scheduler's role when it, or its policy, is not there.

 @returns whether it was made just now
 */
async function ensureSchedulerRole(): Promise<boolean> {
  try {
    await runAws({
      args: [
        'iam',
        'get-role-policy',
        '--role-name',
        AWS_SCHEDULER_ROLE,
        '--policy-name',
        AWS_SCHEDULER_POLICY,
      ],
      region: AWS_ACCOUNT_REGION,
    },);
    return false;
  }
  catch (error: unknown) {
    if (!isRefusedWith({
      code: 'NoSuchEntity',
      error,
    },))
      throw error;
    await makeRole({
      boundary: await boundaryArn(),
      may: SCHEDULER_MAY,
      policy: AWS_SCHEDULER_POLICY,
      role: AWS_SCHEDULER_ROLE,
      service: 'scheduler.amazonaws.com',
    },);
    return true;
  }
}

/**
 The two roles a machine needs.
 */
export type AwsRoles = {
  /**
   ARN the scheduler is handed, which holds the account and is never printed.
   */
  readonly schedulerRoleArn: string;
  /**
   Whether something was made just now.
   */
  readonly made: boolean;
};

/**
 Finds or makes both roles.

 @returns what a create needs of them

 @example
 ```ts
 const roles = await ensureAwsRoles();
 ```
 */
export async function ensureAwsRoles(): Promise<AwsRoles> {
  /**
   Both, asked at once.
   */
  const [
    machine,
    schedulerMade,
  ] = await Promise.all([
    ensureMachineRole(),
    ensureSchedulerRole(),
  ],);
  return {
    made: machine.made || schedulerMade,
    // Both stand in one account, so the profile's ARN names the role's with two words changed.
    schedulerRoleArn: machine.arn
      .replace(
        `:instance-profile/${AWS_MACHINE_ROLE}`,
        `:role/${AWS_SCHEDULER_ROLE}`,
      ),
  };
}

//endregion Roles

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
    value: await runAws({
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
    value: await runAws({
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
    value: await runAws({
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
      value: await runAws({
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
 The newest Ubuntu 24.04 image of a region.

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
  const image = newestImageOf(await runAws({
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
    throw new AwsCallError(`aws ec2 describe-images in ${region} lists no Ubuntu 24.04 image`,);
  return image;
}

//endregion Region
