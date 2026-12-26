/**
 Changes to Amazon through the direct HTTPS path when it serves the call, and
 through the `aws` command only when the request provably never left.

 A change that may have reached Amazon is never sent a second time to make a
 second machine, image or schedule: an operation Amazon gives a `ClientToken`
 keeps one token across every attempt, one whose repeat is harmless says why,
 and one without either asks what stands after an uncertain answer. A timeout,
 cut connection or unreadable answer is never sent to the `aws` program.

 @module
 */


import { caughtValueText, } from '@monochromatic-dev/caught-value-core/ts';
import { tagged, } from '@monochromatic-dev/logger-core/ts';

import { AWS_COMMAND_ENV, } from './config.ts';
import {
  AwsCallError,
  AwsSignInError,
  AwsUncertainError,
} from './failure.ts';
import { maskAwsText, } from './masking.ts';
import type { AwsRead, } from './read-aws-options.ts';
import { amazonCodeOf, } from './refusal-kinds.ts';
import {
  runAws,
  tellAws,
} from './runner.ts';
import type { DirectWrite, } from './write-aws-arguments.ts';
import { ec2ImageWriteOf, } from './write-aws-ec2-image-translation.ts';
import { ec2FleetWriteOf, } from './write-aws-ec2-fleet-translation.ts';
import { ec2MachineWriteOf, } from './write-aws-ec2-machine-translation.ts';
import { schedulerWriteOf, } from './write-aws-scheduler-translation.ts';

/**
 What one change of a service operation is asked with.
 */
export type AwsWrite = AwsRead;

/**
 Logger root for mvm after removing the package log shim.
 */
const l = tagged({ tag: 'mvm', },);

//region Translation

/**
 directWriteOf of this translation of the direct Amazon change.

 @param write - service, operation, options and region

 @returns the direct change, or that the operation is not known
 */
function directWriteOf(write: AwsWrite,): DirectWrite {
  /**
   Service and operation words.
   */
  const [
    service,
    operation,
    ...rest
  ] = write.args;
  if ((service === undefined) || (operation === undefined))
    return { kind: 'not-known', };
  /**
   Words after service and operation.
   */
  const operationArgs = [
    operation,
    ...rest,
  ];
  if (service === 'ec2') {
/**
 machine of this change.
 */
    const machine = ec2MachineWriteOf({
      args: operationArgs,
      region: write.region,
      ...((write.signal === undefined) ? {} : { signal: write.signal, }),
    },);
    if (machine.kind !== 'not-known') return machine;
/**
 fleet of this change.
 */
    const fleet = ec2FleetWriteOf({
      args: operationArgs,
      region: write.region,
      ...((write.signal === undefined) ? {} : { signal: write.signal, }),
    },);
    if (fleet.kind !== 'not-known') return fleet;
    return ec2ImageWriteOf({
      args: operationArgs,
      region: write.region,
      ...((write.signal === undefined) ? {} : { signal: write.signal, }),
    },);
  }
  if (service === 'scheduler') {
    return schedulerWriteOf({
      args: operationArgs,
      region: write.region,
      ...((write.signal === undefined) ? {} : { signal: write.signal, }),
    },);
  }
  return { kind: 'not-known', };
}


//endregion Translation

//region Doing

/**
 Whether a refusal or an ended sign-in is Amazon's answer itself.

 @param error - what the direct path threw

 @returns whether it is thrown unchanged
 */
function isTheAnswer(error: unknown,): boolean {
  if (error instanceof AwsSignInError)
    return true;
  if (error instanceof AwsUncertainError)
    return true;
  return (error instanceof AwsCallError)
    && (amazonCodeOf(error.message,) !== '');
}

/**
 The words of a fallback line.

 @param error - what the direct path threw

 @returns safe text naming the failure
 */
function fallbackReason(error: unknown,): string {
  if (error instanceof AwsCallError)
    return maskAwsText(error.message,);
  return maskAwsText(caughtValueText(error,),);
}

/**
 Sends one change, either over HTTPS when the direct path serves it or through
 the `aws` command only when the request provably never left.

 @param write - service, operation, options and region

 @returns the CLI-shaped answer, or nothing for a call whose answer is unread

 @throws {@link AwsSignInError} when nobody is signed in or the sign-in has ended

 @throws {@link AwsCallError} when Amazon refuses or the change stays uncertain

 @example
 ```ts
 await writeAws({ args: ['ec2', 'terminate-instances', '--instance-ids', 'i-0'], region: 'us-east-1' });
 ```
 */
export async function writeAws(write: AwsWrite,): Promise<unknown> {
  return await performWrite({
    expectAnswer: true,
    write,
  },);
}

/**
 Sends one change whose answer mvm does not read, with the same rules as
 {@link writeAws}.

 @param write - service, operation, options and region

 @example
 ```ts
 await tellWriteAws({ args: ['ec2', 'delete-launch-template', '--launch-template-id', 'lt-0'], region: 'us-east-1' });
 ```
 */
export async function tellWriteAws(write: AwsWrite,): Promise<void> {
  await performWrite({
    expectAnswer: false,
    write,
  },);
}

/**
 Performs one change and chooses the path.

 @param expectAnswer - whether the caller reads an answer

 @param write - the change

 @returns the answer or nothing
 */
async function performWrite({
  expectAnswer,
  write,
}: {
  readonly expectAnswer: boolean;
  readonly write: AwsWrite;
},): Promise<unknown> {
  /**
   The call as messages name it.
   */
  const what = `${write.args
    .slice(
    0,
    2,
  )
    .join(' ',)} in ${write.region}`;
  /**
   The fallback through the `aws` command.
   
   @returns its answer or nothing
   */
  async function throughProgram(): Promise<unknown> {
    return await (expectAnswer
      ? runAws(write,)
      : tellAws(write,)
        .then(function nothing() {
          return undefined;
        },));
  }
  if (((process.env[AWS_COMMAND_ENV] ?? '') !== '')) {
    l.debug(`aws ${what}: ${AWS_COMMAND_ENV} names the command, so it runs this change`,);
    return await throughProgram();
  }
  /**
   What the direct path does with this change.
   */
  const direct = directWriteOf(write,);
  if (direct.kind === 'not-known') {
    l.debug(`aws ${what}: the direct Amazon path does not know this change, so aws runs it`,);
    return await throughProgram();
  }
  if (direct.kind === 'not-understood') {
    l.warn(`the Amazon change ${what} cannot go over HTTPS (the direct Amazon path does not understand these arguments), so aws runs it`,);
    return await throughProgram();
  }
  try {
    l.debug(`aws ${what}: changing over HTTPS`,);
    return await direct.run();
  }
  catch (error: unknown) {
    if (isTheAnswer(error,))
      throw error;
    l.warn(`the Amazon change ${what} cannot go over HTTPS (${fallbackReason(error,)}), so aws runs it`,);
    return await throughProgram();
  }
}
