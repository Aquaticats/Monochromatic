/**
 The direct readers of the IAM and STS reads mvm makes, or why there is none.

 `iamStsReadOf` translates `sts get-caller-identity`, `iam get-instance-profile`,
 `iam get-role-policy` and `iam get-role` into their direct readers, and says
 `not-known` or `not-understood` for anything else, which sends the read back
 to the `aws` command.

 @module
 */

import {
  getAwsCallerIdentity,
  getAwsInstanceProfile,
  getAwsRole,
  getAwsRolePolicy,
} from './aws-direct-iam-sts.ts';
import {
  NO_OPTION_WORDS,
  onlyOptions,
  wordsAfterOption,
  type DirectRead,
} from './read-aws-options.ts';

//region IAM and STS

/**
 The one word of a required option, or empty text when the option was absent
 or repeated.

 @param args - the call's words after service and operation

 @param option - option name such as `--role-name`

 @returns the word, or empty text
 */
function oneWord({
  args,
  option,
}: {
  readonly args: readonly string[];
  readonly option: string;
},): string {
  /**
   Words after the option.
   */
  const words = wordsAfterOption({
    args,
    option,
  },);
  if ((words === NO_OPTION_WORDS) || (words.length !== 1))
    return '';
  return words[0] ?? '';
}

/**
 The direct reader of one IAM or STS read, or why there is none.

 @param args - the call's words after service and operation

 @param service - `iam` or `sts`

 @param signal - abort signal that ends the read

 @returns the reader, or that the call or its arguments are not translated

 @example
 ```ts
 iamStsReadOf({ args: ['get-caller-identity'], service: 'sts' });
 ```
 */
export function iamStsReadOf({
  args,
  service,
  signal,
}: {
  readonly args: readonly string[];
  readonly service: 'iam' | 'sts';
  readonly signal?: AbortSignal;
},): DirectRead {
  /**
   Operation word and its arguments.
   */
  const [operation, ...rest] = args;
  if (service === 'sts') {
    if (operation !== 'get-caller-identity')
      return { kind: 'not-known', };
    if (rest.length > 0)
      return { kind: 'not-understood', };
    return {
      kind: 'run',
      run: async function run(): Promise<unknown> {
        return await getAwsCallerIdentity({
          ...((signal === undefined) ? {} : { signal, }),
        },);
      },
    };
  }
  if (operation === 'get-instance-profile') {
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
     Instance profile asked.
     */
    const instanceProfileName = oneWord({
      args: rest,
      option: '--instance-profile-name',
    },);
    if (instanceProfileName === '')
      return { kind: 'not-understood', };
    return {
      kind: 'run',
      run: async function run(): Promise<unknown> {
        return await getAwsInstanceProfile({
          instanceProfileName,
          ...((signal === undefined) ? {} : { signal, }),
        },);
      },
    };
  }
  if (operation === 'get-role-policy') {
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
      ],
    },))
      return { kind: 'not-understood', };
    /**
     Role asked.
     */
    const roleName = oneWord({
      args: rest,
      option: '--role-name',
    },);
    /**
     Policy asked.
     */
    const policyName = oneWord({
      args: rest,
      option: '--policy-name',
    },);
    if ((roleName === '') || (policyName === ''))
      return { kind: 'not-understood', };
    return {
      kind: 'run',
      run: async function run(): Promise<unknown> {
        return await getAwsRolePolicy({
          policyName,
          roleName,
          ...((signal === undefined) ? {} : { signal, }),
        },);
      },
    };
  }
  if (operation === 'get-role') {
    if (!onlyOptions({
      args: rest,
      options: [{
        max: 1,
        min: 1,
        name: '--role-name',
      },],
    },))
      return { kind: 'not-understood', };
    /**
     Role asked.
     */
    const roleName = oneWord({
      args: rest,
      option: '--role-name',
    },);
    if (roleName === '')
      return { kind: 'not-understood', };
    return {
      kind: 'run',
      run: async function run(): Promise<unknown> {
        return await getAwsRole({
          roleName,
          ...((signal === undefined) ? {} : { signal, }),
        },);
      },
    };
  }
  return { kind: 'not-known', };
}

//endregion IAM and STS
