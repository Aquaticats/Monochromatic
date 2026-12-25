/**
 The roles mvm's AWS machines run under and the scheduler deletes them under,
 made under the standing boundary policy when they are not there yet.

 @module
 */

import { caughtValueText, } from '@monochromatic-dev/caught-value-core/ts';
import { tagged, } from '@monochromatic-dev/logger-core/ts';

import { isRefusedWith, } from './aws-call-refusals.ts';
import { AWS_ACCOUNT_REGION, } from './config.ts';
import { AwsCallError, } from './failure.ts';
import { requiredText, } from './machine-answers.ts';
import {
  AWS_BOUNDARY_POLICY,
  AWS_MACHINE_POLICY,
  AWS_MACHINE_ROLE,
  AWS_MARK_TAG,
  AWS_MARK_VALUE,
  AWS_SCHEDULER_POLICY,
  AWS_SCHEDULER_ROLE,
} from './machine-settings.ts';
import { at, } from './records.ts';
import {
  runAws,
  tellAws,
} from './runner.ts';

/**
 Logger root for mvm after removing the package log shim.
 */
const l = tagged({ tag: 'mvm', },);

/**
 Makes something, taking "it is there already" as done: a create that was ended
 halfway, or another one running beside this, leaves parts standing.

 @param make - the call that makes it

 @example
 ```ts
 await unlessThere(async () => { await tellAws({ args: ['iam', 'create-role'], region: AWS_ACCOUNT_REGION }); });
 ```
 */
export async function unlessThere(make: () => Promise<void>,): Promise<void> {
  try {
    await make();
  }
  catch (error: unknown) {
    if ((!isRefusedWith({
      code: 'EntityAlreadyExists',
      error,
    },)) && (!isRefusedWith({
      code: 'LimitExceeded',
      error,
    },))) {
      throw error;
    }
    l.debug(`already there: ${Error.isError(error,) ? error.name : 'a refusal'}`,);
  }
}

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
      `the account has no policy named ${AWS_BOUNDARY_POLICY}, under which mvm makes its roles: create it from package/mvm/cli/src/backend/aws/permissions/${AWS_BOUNDARY_POLICY}.json (${caughtValueText(error,)})`,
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
