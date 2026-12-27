/**
 Direct IAM and STS calls over HTTPS: the reads of the standing roles and the
 calls that make them, signed for the global endpoints.

 Amazon's IAM User Guide, "Calling the IAM API using HTTP query requests",
 names one global endpoint for each service: `https://iam.amazonaws.com` and
 `https://sts.amazonaws.com`
 (`https://docs.aws.amazon.com/IAM/latest/UserGuide/reference_iam-query-requests.html`).
 The endpoint references place IAM in US East (N. Virginia)
 (`https://docs.aws.amazon.com/general/latest/gr/iam-service.html`) and say
 the global STS endpoint "is hosted in a single AWS Region, US East (N.
 Virginia)" (`https://docs.aws.amazon.com/general/latest/gr/sts.html`). Both
 endpoints are signed for `us-east-1`: the installed AWS CLI 2.37.9 endpoint
 rules set `signingRegion` to `us-east-1` for both hosts
 (`awscli/botocore/data/iam/2010-05-08/endpoint-rule-set-1.json` and
 `sts/2011-06-15/endpoint-rule-set-1.json`).

 @module
 */

import { wait, } from '@monochromatic-dev/async-time-core/ts';
import { tagged, } from '@monochromatic-dev/logger-core/ts';

import {
  askQuery,
  queryBody,
} from './aws-direct-read-helpers.ts';
import type { AwsDirectReadOptions, } from './aws-direct-read-types.ts';
import {
  awsRetryPauseMs,
  sendAwsRequest,
  type AwsChangeSendState,
} from './aws-request.ts';
import {
  AWS_CALL_ATTEMPTS,
  AWS_ACCOUNT_REGION,
} from './config.ts';
import { AwsUncertainError, } from './failure.ts';
import { parseQueryAnswer, } from './query-answer.ts';

/**
 Logger root for mvm after removing the package log shim.
 */
const l = tagged({ tag: 'mvm', },);

//region Constants

/**
 API version of IAM Query calls, from `aws-cli/2.37.9` botocore
 `iam/2010-05-08`.
 */
const IAM_API_VERSION = '2010-05-08';

/**
 API version of STS Query calls, from `aws-cli/2.37.9` botocore
 `sts/2011-06-15`.
 */
const STS_API_VERSION = '2011-06-15';

/**
 Region both global endpoints are signed for, as Amazon's endpoint rules and
 references name it (see the module doc).
 */
const IAM_STS_REGION = AWS_ACCOUNT_REGION;

//endregion Constants

//region Reads

/**
 What `aws sts get-caller-identity --output json` prints: the account and the
 caller of the sign-in.

 @param options - bounds and dependencies

 @returns the CLI-shaped answer

 @example
 ```ts
 const identity = await getAwsCallerIdentity();
 ```
 */
export async function getAwsCallerIdentity(
  options: AwsDirectReadOptions = {},
): Promise<unknown> {
  return await askQuery({
    action: 'GetCallerIdentity',
    operation: 'GetCallerIdentity',
    options,
    params: [],
    region: IAM_STS_REGION,
    service: 'sts',
    version: STS_API_VERSION,
    what: `sts get-caller-identity in ${IAM_STS_REGION}`,
  },);
}

/**
 What `aws iam get-instance-profile --instance-profile-name <name> --output json`
 prints.

 @param options - instance profile asked, bounds and dependencies

 @returns the CLI-shaped answer

 @example
 ```ts
 const profile = await getAwsInstanceProfile({ instanceProfileName: 'mvm-machine' });
 ```
 */
export async function getAwsInstanceProfile(
  options: AwsDirectReadOptions & { readonly instanceProfileName: string; },
): Promise<unknown> {
  return await askQuery({
    action: 'GetInstanceProfile',
    operation: 'GetInstanceProfile',
    options,
    params: [[
      'InstanceProfileName',
      options.instanceProfileName,
    ],],
    region: IAM_STS_REGION,
    service: 'iam',
    version: IAM_API_VERSION,
    what: `iam get-instance-profile in ${IAM_STS_REGION}`,
  },);
}

/**
 What `aws iam get-role-policy --role-name <name> --policy-name <name> --output json`
 prints.

 @param options - role and policy asked, bounds and dependencies

 @returns the CLI-shaped answer

 @example
 ```ts
 const policy = await getAwsRolePolicy({ policyName: 'mvm-session-manager', roleName: 'mvm-machine' });
 ```
 */
export async function getAwsRolePolicy(
  options: AwsDirectReadOptions & {
    readonly policyName: string;
    readonly roleName: string;
  },
): Promise<unknown> {
  return await askQuery({
    action: 'GetRolePolicy',
    operation: 'GetRolePolicy',
    options,
    params: [
      [
        'RoleName',
        options.roleName,
      ],
      [
        'PolicyName',
        options.policyName,
      ],
    ],
    region: IAM_STS_REGION,
    service: 'iam',
    version: IAM_API_VERSION,
    what: `iam get-role-policy in ${IAM_STS_REGION}`,
  },);
}

/**
 What `aws iam get-role --role-name <name> --output json` prints.

 @param options - role asked, bounds and dependencies

 @returns the CLI-shaped answer

 @example
 ```ts
 const role = await getAwsRole({ roleName: 'mvm-machine' });
 ```
 */
export async function getAwsRole(
  options: AwsDirectReadOptions & { readonly roleName: string; },
): Promise<unknown> {
  return await askQuery({
    action: 'GetRole',
    operation: 'GetRole',
    options,
    params: [[
      'RoleName',
      options.roleName,
    ],],
    region: IAM_STS_REGION,
    service: 'iam',
    version: IAM_API_VERSION,
    what: `iam get-role in ${IAM_STS_REGION}`,
  },);
}

//endregion Reads

//region Changes

/**
 Sends one IAM Query change and validates or parses its accepted answer.

 @param options - action, parameters, whether a repeat is harmless and bounds

 @returns the CLI-shaped answer

 @throws {@link AwsCallError} when Amazon refuses

 @throws {@link AwsUncertainError} when the request may have acted and its answer was lost or unreadable

 @example
 ```ts
 await iamChange({ action: 'CreateRole', operation: 'CreateRole', params: [], retryWrite: false, what: 'iam create-role in us-east-1' });
 ```
 */
async function iamChange(options: {
  readonly action: string;
  readonly operation: string;
  readonly params: readonly (readonly [
    string,
    string
  ])[];
  readonly retryWrite: boolean;
  readonly signal?: AbortSignal;
  readonly what: string;
},): Promise<unknown> {
  /**
   Bound inputs of this change.
   */
  const {
    action,
    operation,
    params,
    retryWrite,
    signal,
    what,
  } = options;
  /**
   Form body sent unchanged over every attempt.
   */
  const body = queryBody({
    action,
    params,
    version: IAM_API_VERSION,
  },);
  /**
   Whether any attempt of this change has called `fetch`, kept across every
   send of this body.
   */
  const sendState: AwsChangeSendState = { sent: false, };
  /**
   Attempts of an unreadable accepted answer: a repeat that is harmless may be
   asked again; one that is not ends at once.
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
      region: IAM_STS_REGION,
      retryWrite,
      sendState,
      service: 'iam',
      ...((signal === undefined) ? {} : { signal, }),
      what,
    },);
    try {
      return parseQueryAnswer({
        operation,
        service: 'iam',
        text: answer.text,
        what,
      },);
    }
    catch (error: unknown) {
      // The parser's words quote the body, which may hold identifiers; only the class is logged.
      l.debug(`aws ${what}: accepted answer could not be read: ${Error.isError(error,) ? error.name : 'parse failure'}`,);
      if (attempt < mostAttempts) {
        // oxlint-disable-next-line no-await-in-loop -- the pause between two attempts
        await wait(awsRetryPauseMs(attempt,),);
        continue;
      }
      throw new AwsUncertainError(`aws ${what} accepted the request and answered something mvm cannot read`,);
    }
  }
  throw new AwsUncertainError(`aws ${what} accepted the request and answered something mvm cannot read`,);
}

/**
 What `aws iam create-role` makes.

 Amazon's CreateRole API reference says `EntityAlreadyExistsException` is "The
 request was rejected because it attempted to create a resource that already
 exists" (`https://docs.aws.amazon.com/IAM/latest/APIReference/API_CreateRole.html`).
 Repeating a create is not harmless, so an uncertain answer is looked up with
 `iam get-role` and never sent again.

 @param options - role, trust policy, boundary and bounds

 @returns the CLI-shaped answer

 @throws {@link AwsCallError} when Amazon refuses

 @throws {@link AwsUncertainError} when the request may have acted and its answer was lost or unreadable

 @example
 ```ts
 await createAwsRole({ assumeRolePolicyDocument: '{}', permissionsBoundary: 'arn:aws:iam::000000000000:policy/mvm-role-boundary', roleName: 'mvm-machine' });
 ```
 */
export async function createAwsRole(options: {
  readonly assumeRolePolicyDocument: string;
  readonly permissionsBoundary: string;
  readonly roleName: string;
  readonly signal?: AbortSignal;
},): Promise<unknown> {
  return await iamChange({
    action: 'CreateRole',
    operation: 'CreateRole',
    params: [
      [
        'RoleName',
        options.roleName,
      ],
      [
        'AssumeRolePolicyDocument',
        options.assumeRolePolicyDocument,
      ],
      [
        'PermissionsBoundary',
        options.permissionsBoundary,
      ],
    ],
    retryWrite: false,
    ...((options.signal === undefined) ? {} : { signal: options.signal, }),
    what: `iam create-role in ${IAM_STS_REGION}`,
  },);
}

/**
 What `aws iam put-role-policy` writes.

 Amazon's PutRolePolicy API reference says it "Adds or updates an inline policy
 document that is embedded in the specified IAM role"
 (`https://docs.aws.amazon.com/IAM/latest/APIReference/API_PutRolePolicy.html`).
 Sending the same policy again leaves the same policy, so a repeat is harmless.

 @param options - role, policy name and document, and bounds

 @returns the CLI-shaped answer

 @throws {@link AwsCallError} when Amazon refuses

 @throws {@link AwsUncertainError} when the request may have acted and its answer was lost or unreadable

 @example
 ```ts
 await putAwsRolePolicy({ policyDocument: '{}', policyName: 'mvm-session-manager', roleName: 'mvm-machine' });
 ```
 */
export async function putAwsRolePolicy(options: {
  readonly policyDocument: string;
  readonly policyName: string;
  readonly roleName: string;
  readonly signal?: AbortSignal;
},): Promise<unknown> {
  return await iamChange({
    action: 'PutRolePolicy',
    operation: 'PutRolePolicy',
    params: [
      [
        'RoleName',
        options.roleName,
      ],
      [
        'PolicyName',
        options.policyName,
      ],
      [
        'PolicyDocument',
        options.policyDocument,
      ],
    ],
    retryWrite: true,
    ...((options.signal === undefined) ? {} : { signal: options.signal, }),
    what: `iam put-role-policy in ${IAM_STS_REGION}`,
  },);
}

/**
 What `aws iam create-instance-profile` makes.

 Amazon's CreateInstanceProfile API reference says `EntityAlreadyExistsException`
 is "The request was rejected because it attempted to create a resource that
 already exists"
 (`https://docs.aws.amazon.com/IAM/latest/APIReference/API_CreateInstanceProfile.html`).
 Repeating a create is not harmless, so an uncertain answer is looked up with
 `iam get-instance-profile` and never sent again.

 @param options - instance profile name and bounds

 @returns the CLI-shaped answer

 @throws {@link AwsCallError} when Amazon refuses

 @throws {@link AwsUncertainError} when the request may have acted and its answer was lost or unreadable

 @example
 ```ts
 await createAwsInstanceProfile({ instanceProfileName: 'mvm-machine' });
 ```
 */
export async function createAwsInstanceProfile(options: {
  readonly instanceProfileName: string;
  readonly signal?: AbortSignal;
},): Promise<unknown> {
  return await iamChange({
    action: 'CreateInstanceProfile',
    operation: 'CreateInstanceProfile',
    params: [[
      'InstanceProfileName',
      options.instanceProfileName,
    ],],
    retryWrite: false,
    ...((options.signal === undefined) ? {} : { signal: options.signal, }),
    what: `iam create-instance-profile in ${IAM_STS_REGION}`,
  },);
}

/**
 What `aws iam add-role-to-instance-profile` writes.

 Amazon's AddRoleToInstanceProfile API reference says "An instance profile can
 contain only one role, and this quota cannot be increased"
 (`https://docs.aws.amazon.com/IAM/latest/APIReference/API_AddRoleToInstanceProfile.html`),
 and adding a role the profile carries answers `EntityAlreadyExists` or
 `LimitExceeded`. Repeating is not harmless, so an uncertain answer is looked
 up with `iam get-instance-profile` and never sent again.

 @param options - instance profile and role names, and bounds

 @returns the CLI-shaped answer

 @throws {@link AwsCallError} when Amazon refuses

 @throws {@link AwsUncertainError} when the request may have acted and its answer was lost or unreadable

 @example
 ```ts
 await addAwsRoleToInstanceProfile({ instanceProfileName: 'mvm-machine', roleName: 'mvm-machine' });
 ```
 */
export async function addAwsRoleToInstanceProfile(options: {
  readonly instanceProfileName: string;
  readonly roleName: string;
  readonly signal?: AbortSignal;
},): Promise<unknown> {
  return await iamChange({
    action: 'AddRoleToInstanceProfile',
    operation: 'AddRoleToInstanceProfile',
    params: [
      [
        'InstanceProfileName',
        options.instanceProfileName,
      ],
      [
        'RoleName',
        options.roleName,
      ],
    ],
    retryWrite: false,
    ...((options.signal === undefined) ? {} : { signal: options.signal, }),
    what: `iam add-role-to-instance-profile in ${IAM_STS_REGION}`,
  },);
}

//endregion Changes
