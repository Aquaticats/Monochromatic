/**
 Reading Amazon through the direct HTTPS path when it serves the call, and
 through the `aws` command with one line saying why when it does not.

 Every read of the backend asks here, so how a read goes is decided in one
 place:

 - With `MVM_AWS_COMMAND` set, every read goes through that command, as before:
   a test or a caller naming the command has only it to answer.
 - Otherwise a read the direct path knows goes over HTTPS.
 - A read the direct path does not know goes to the `aws` command without a
   word.
 - A call whose arguments it does not understand, credentials it cannot obtain
   and an answer it cannot read fall back to the `aws` command, with one line
   saying why.
 - A refusal of Amazon's, including an ended sign-in and a throttling that
   outlasted its attempts, is the answer: it is thrown as today and Amazon is
   not asked again through the command.

 @module
 */

import { caughtValueText, } from '@monochromatic-dev/caught-value-core/ts';
import { tagged, } from '@monochromatic-dev/logger-core/ts';

import { AWS_COMMAND_ENV, } from './config.ts';
import {
  AwsCallError,
  AwsNotSentError,
  AwsSignInError,
} from './failure.ts';
import { maskAwsText, } from './masking.ts';
import {
  directReadOf,
} from './read-aws-direct-read.ts';
import type { AwsRead, } from './read-aws-options.ts';
import { amazonCodeOf, } from './refusal-kinds.ts';
import { runAws, } from './runner.ts';

export type { AwsRead, } from './read-aws-options.ts';

/**
 Logger root for mvm after removing the package log shim.
 */
const l = tagged({ tag: 'mvm', },);

//region Reading

/**
 Whether a refusal of Amazon's, or an ended sign-in, is the answer itself rather
 than a reason to ask the command again.

 @param error - what the direct path threw

 @returns whether it is thrown on unchanged
 */
function isTheAnswer(error: unknown,): boolean {
  if (error instanceof AwsSignInError)
    return true;
  if (error instanceof AwsNotSentError)
    return false;
  return (error instanceof AwsCallError)
    && (amazonCodeOf(error.message,) !== '');
}

/**
 The words of a fallback line: why the direct path could not serve the read.

 @param error - what the direct path threw

 @returns safe text naming the failure
 */
function fallbackReason(error: unknown,): string {
  if (error instanceof AwsCallError)
    return maskAwsText(error.message,);
  return maskAwsText(caughtValueText(error,),);
}

/**
 Reads one Amazon answer: over HTTPS when the direct path serves the call,
 otherwise through the `aws` command, with one line saying why when the direct
 path knows the call and could not serve it.

 @param read - service, operation, their options and the region

 @returns the CLI-shaped answer

 @throws {@link AwsSignInError} when nobody is signed in or the sign-in has ended

 @throws {@link AwsCallError} when Amazon refuses, or the command fails

 @example
 ```ts
 const regions = await readAws({ args: ['ec2', 'describe-regions'], region: 'us-east-1' });
 ```
 */
export async function readAws(read: AwsRead,): Promise<unknown> {
  /**
   The call as messages name it.
   */
  const what = `${read.args
    .slice(
      0,
      2,
    )
    .join(' ',)} in ${read.region}`;
  if (((process.env[AWS_COMMAND_ENV] ?? '') !== '')) {
    l.debug(`aws ${what}: ${AWS_COMMAND_ENV} names the command, so it runs this read`,);
    return await runAws(read,);
  }
  /**
   What the direct path does with this call.
   */
  const direct = directReadOf(read,);
  if (direct.kind === 'not-known') {
    // Nothing went wrong and nobody can act on it: a rental makes several of these calls each time.
    l.debug(`aws ${what}: the direct Amazon path does not know this call, so aws runs it`,);
    return await runAws(read,);
  }
  if (direct.kind === 'not-understood') {
    l.warn(`the Amazon read ${what} cannot go over HTTPS (the direct Amazon path does not understand these arguments), so aws runs it`,);
    return await runAws(read,);
  }
  try {
    l.debug(`aws ${what}: asking over HTTPS`,);
    return await direct.run();
  }
  catch (error: unknown) {
    if (isTheAnswer(error,))
      throw error;
    l.warn(`the Amazon read ${what} cannot go over HTTPS (${fallbackReason(error,)}), so aws runs it`,);
    return await runAws(read,);
  }
}

//endregion Reading
