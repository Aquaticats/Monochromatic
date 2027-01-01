/**
 The one place that runs the `aws` command.

 Every call asks for JSON with no pager, names the profile and the region, and
 stands in line: the command is slow to start and large once started, so only
 {@link AWS_PROGRAMS_AT_ONCE} run at once.

 @module
 */

import { availableParallelism, } from 'node:os';

import { tagged, } from '@monochromatic-dev/logger-core/ts';

import { runProviderCommand, } from '../run-provider-command.ts';
import { createCallLine, } from './calls-in-line.ts';
import {
  AWS_CALL_DEADLINE_ENV,
  AWS_REMEDY,
  awsCallDeadlineMs,
  awsCallEnvironment,
  awsCommand,
  awsProfile,
} from './config.ts';
import {
  AwsCallError,
  awsFailureOf,
} from './failure.ts';

/**
 Logger root for mvm after removing the package log shim.
 */
const l = tagged({ tag: 'mvm', },);

/**
 Programs of `aws` that run at once.

 Each took 99 to 110 MiB and 0.5 to 0.9 s of processor time on 2026-12-26, for
 four kinds of reads, and spends most of its seconds waiting for Amazon. One per
 processor, 23 at once, filled the 3 GB of an agent's unit, and the kernel ended
 four of them that day. Six take about 650 MiB.
 */
const AWS_PROGRAMS_AT_ONCE = 6;

/**
 The line every call of the command stands in.
 */
const inLine = createCallLine(Math.min(
  AWS_PROGRAMS_AT_ONCE,
  availableParallelism(),
),);

/**
 Runs one `aws` call and answers what it printed.

 @param args - service, operation and their options

 @param region - region the call asks

 @returns the words on standard output, and the call as messages name it

 @throws {@link AwsSignInError} when nobody is signed in or the sign-in has ended

 @throws {@link AwsCallError} when the call fails or does not end before its deadline

 @throws {@link ExecutableNotFoundError} when the `aws` command cannot be started
 */
async function printedByAws({
  args,
  region,
  signal,
}: {
  readonly args: readonly string[];
  readonly region: string;
  readonly signal?: AbortSignal;
},): Promise<{
  readonly printed: string;
  readonly what: string;
}> {
  /**
   Profile every call names, or empty text.
   */
  const profile = awsProfile();
  /**
   The call as messages and log lines name it: service and operation only, so
   no argument's value is repeated.
   */
  const what = `${args.slice(
    0,
    2,
  )
    .join(' ',)} in ${region}`;
  /**
   Milliseconds the command may run.
   */
  const deadlineMs = awsCallDeadlineMs();
  /**
   What the command answered.
   */
  const answer = await inLine(async function call() {
    l.debug(`aws ${what}`,);
    return await runProviderCommand({
      args: [
        ...args,
        '--profile',
        profile,
        '--region',
        region,
        '--output',
        'json',
        '--no-cli-pager',
      ],
      command: awsCommand(),
      deadlineMs,
      env: awsCallEnvironment(),
      remedy: AWS_REMEDY,
      ...((signal === undefined) ? {} : { signal, }),
    },);
  },);
  if (answer.timedOut) {
    throw new AwsCallError(
      `aws ${what} did not finish before its ${String(deadlineMs,)}ms deadline; set ${AWS_CALL_DEADLINE_ENV} to give it longer`,
    );
  }
  if (answer.status !== 0) {
    throw awsFailureOf({
      profile,
      said: answer.stderr,
      ...((answer.status === undefined) ? {} : { status: answer.status, }),
      what,
    },);
  }
  return {
    printed: answer.stdout,
    what,
  };
}

/**
 Runs one `aws` call and answers the JSON it printed.

 @param args - service, operation and their options

 @param region - region the call asks

 @returns the parsed JSON value

 @throws {@link AwsSignInError} when nobody is signed in or the sign-in has ended

 @throws {@link AwsCallError} when the call fails, does not end before its
 deadline, or prints something that is not JSON

 @throws {@link ExecutableNotFoundError} when the `aws` command cannot be started

 @example
 ```ts
 const regions = await runAws({ args: ['ec2', 'describe-regions'], region: 'us-east-1' });
 ```
 */
export async function runAws({
  args,
  region,
  signal,
}: {
  readonly args: readonly string[];
  readonly region: string;
  readonly signal?: AbortSignal;
},): Promise<unknown> {
  /**
   What the command printed.
   */
  const {
    printed,
    what,
  } = await printedByAws({
    args,
    region,
    ...((signal === undefined) ? {} : { signal, }),
  },);
  try {
    /**
     The JSON value the command printed.
     */
    const parsed: unknown = JSON.parse(printed,);
    return parsed;
  }
  catch (error: unknown) {
    // The parser's own message quotes the text, which may name the account, so only its class is logged.
    l.debug(`aws ${what}: ${Error.isError(error,) ? error.name : 'parse failure'}`,);
    throw new AwsCallError(`aws ${what} printed something that is not JSON`,);
  }
}

/**
 Runs one `aws` call whose answer mvm does not read: several operations answer
 nothing at all, and the command then prints nothing.

 @param args - service, operation and their options

 @param region - region the call asks

 @throws {@link AwsSignInError} when nobody is signed in or the sign-in has ended

 @throws {@link AwsCallError} when the call fails or does not end before its deadline

 @example
 ```ts
 await tellAws({ args: ['ec2', 'wait', 'instance-terminated', '--instance-ids', 'i-0'], region: 'us-east-1' });
 ```
 */
export async function tellAws({
  args,
  region,
  signal,
}: {
  readonly args: readonly string[];
  readonly region: string;
  readonly signal?: AbortSignal;
},): Promise<void> {
  await printedByAws({
    args,
    region,
    ...((signal === undefined) ? {} : { signal, }),
  },);
}
