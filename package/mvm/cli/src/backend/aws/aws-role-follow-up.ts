/**
 Following up an IAM role or instance profile change: taking "it is there
 already" as done, asking what stands after an uncertain answer, and looking up
 a role.

 @module
 */

import { tagged, } from '@monochromatic-dev/logger-core/ts';

import { isRefusedWith, } from './aws-call-refusals.ts';
import { AWS_ACCOUNT_REGION, } from './config.ts';
import { readAws, } from './read-aws.ts';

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
 await unlessThere(async () => { await tellWriteAws({ args: ['iam', 'create-role'], region: AWS_ACCOUNT_REGION }); });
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
 Runs a look after an uncertain change, keeping the change's own failure when
 the look fails too.

 @param look - the look at what stands

 @param originalError - uncertain failure the change ended with

 @param what - the change, as messages name it

 @returns the look's value

 @throws the original uncertain failure when the look fails

 @example
 ```ts
 await afterUncertain({ look, originalError: error, what: 'iam create-role in us-east-1' });
 ```
 */
export async function afterUncertain<T>({
  look,
  originalError,
  what,
}: {
  readonly look: () => Promise<T>;
  readonly originalError: unknown;
  readonly what: string;
},): Promise<T> {
  try {
    return await look();
  }
  catch (lookError: unknown) {
    l.debug(`aws ${what}: the look after an uncertain answer failed: ${Error.isError(lookError,) ? lookError.name : 'look failure'}`,);
    throw originalError;
  }
}

/**
 Whether a role stands in the account now.

 @param role - role name

 @returns whether Amazon has the role

 @example
 ```ts
 await roleStanding('mvm-machine'); // true when the role stands
 ```
 */
export async function roleStanding(role: string,): Promise<boolean> {
  try {
    await readAws({
      args: [
        'iam',
        'get-role',
        '--role-name',
        role,
      ],
      region: AWS_ACCOUNT_REGION,
    },);
    return true;
  }
  catch (error: unknown) {
    if (!isRefusedWith({
      code: 'NoSuchEntity',
      error,
    },))
      throw error;
    return false;
  }
}
