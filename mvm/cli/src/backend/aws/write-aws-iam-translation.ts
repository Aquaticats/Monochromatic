/**
 Direct changes of IAM: the roles, their inline policies, the instance profile
 and its role.

 @module
 */

import {
  addAwsRoleToInstanceProfile,
  createAwsInstanceProfile,
  createAwsRole,
  putAwsRolePolicy,
} from './aws-direct-iam-sts.ts';
import { onlyOptions, } from './read-aws-options.ts';
import {
  NOT_UNDERSTOOD,
  requiredWord,
  type DirectWrite,
} from './write-aws-arguments.ts';

/**
 The direct change of one IAM operation, or why there is none.

 @param args - words after `iam`

 @param signal - abort signal that ends the change

 @returns the change, or that it is not translated

 @example
 ```ts
 iamWriteOf({ args: ['create-instance-profile', '--instance-profile-name', 'mvm-machine'] });
 ```
 */
export function iamWriteOf({
  args,
  signal,
}: {
  readonly args: readonly string[];
  readonly signal?: AbortSignal;
},): DirectWrite {
  /**
   Operation word and its arguments.
   */
  const [operation, ...rest] = args;
  if (operation === 'create-role') {
    if (!onlyOptions({
      args: rest,
      options: [
        {
          max: 1,
          min: 1,
          name: '--role-name',
        },
        {
          max: 1,
          min: 1,
          name: '--assume-role-policy-document',
        },
        {
          max: 1,
          min: 1,
          name: '--permissions-boundary',
        },
      ],
    },))
      return { kind: 'not-understood', };
    /**
     Role name.
     */
    const roleName = requiredWord({
      args: rest,
      option: '--role-name',
    },);
    /**
     Trust policy document.
     */
    const assumeRolePolicyDocument = requiredWord({
      args: rest,
      option: '--assume-role-policy-document',
    },);
    /**
     Boundary policy ARN.
     */
    const permissionsBoundary = requiredWord({
      args: rest,
      option: '--permissions-boundary',
    },);
    if ((roleName === NOT_UNDERSTOOD) || (assumeRolePolicyDocument === NOT_UNDERSTOOD)
      || (permissionsBoundary === NOT_UNDERSTOOD))
      return { kind: 'not-understood', };
    return {
      kind: 'run',
      run: async function run(): Promise<unknown> {
        return await createAwsRole({
          assumeRolePolicyDocument,
          permissionsBoundary,
          roleName,
          ...((signal === undefined) ? {} : { signal, }),
        },);
      },
    };
  }
  if (operation === 'put-role-policy') {
    if (!onlyOptions({
      args: rest,
      options: [
        {
          max: 1,
          min: 1,
          name: '--role-name',
        },
        {
          max: 1,
          min: 1,
          name: '--policy-name',
        },
        {
          max: 1,
          min: 1,
          name: '--policy-document',
        },
      ],
    },))
      return { kind: 'not-understood', };
    /**
     Role name.
     */
    const roleName = requiredWord({
      args: rest,
      option: '--role-name',
    },);
    /**
     Policy name.
     */
    const policyName = requiredWord({
      args: rest,
      option: '--policy-name',
    },);
    /**
     Policy document.
     */
    const policyDocument = requiredWord({
      args: rest,
      option: '--policy-document',
    },);
    if ((roleName === NOT_UNDERSTOOD) || (policyName === NOT_UNDERSTOOD)
      || (policyDocument === NOT_UNDERSTOOD))
      return { kind: 'not-understood', };
    return {
      kind: 'run',
      run: async function run(): Promise<unknown> {
        return await putAwsRolePolicy({
          policyDocument,
          policyName,
          roleName,
          ...((signal === undefined) ? {} : { signal, }),
        },);
      },
    };
  }
  if (operation === 'create-instance-profile') {
    if (!onlyOptions({
      args: rest,
      options: [{
        max: 1,
        min: 1,
        name: '--instance-profile-name',
      },],
    },))
      return { kind: 'not-understood', };
    /**
     Instance profile name.
     */
    const instanceProfileName = requiredWord({
      args: rest,
      option: '--instance-profile-name',
    },);
    if (instanceProfileName === NOT_UNDERSTOOD)
      return { kind: 'not-understood', };
    return {
      kind: 'run',
      run: async function run(): Promise<unknown> {
        return await createAwsInstanceProfile({
          instanceProfileName,
          ...((signal === undefined) ? {} : { signal, }),
        },);
      },
    };
  }
  if (operation === 'add-role-to-instance-profile') {
    if (!onlyOptions({
      args: rest,
      options: [
        {
          max: 1,
          min: 1,
          name: '--instance-profile-name',
        },
        {
          max: 1,
          min: 1,
          name: '--role-name',
        },
      ],
    },))
      return { kind: 'not-understood', };
    /**
     Instance profile name.
     */
    const instanceProfileName = requiredWord({
      args: rest,
      option: '--instance-profile-name',
    },);
    /**
     Role name.
     */
    const roleName = requiredWord({
      args: rest,
      option: '--role-name',
    },);
    if ((instanceProfileName === NOT_UNDERSTOOD) || (roleName === NOT_UNDERSTOOD))
      return { kind: 'not-understood', };
    return {
      kind: 'run',
      run: async function run(): Promise<unknown> {
        return await addAwsRoleToInstanceProfile({
          instanceProfileName,
          roleName,
          ...((signal === undefined) ? {} : { signal, }),
        },);
      },
    };
  }
  return { kind: 'not-known', };
}
