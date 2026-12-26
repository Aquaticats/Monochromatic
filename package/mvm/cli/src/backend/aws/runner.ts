/**
 The one place that runs the `aws` command.

 Every call asks for JSON with no pager, names the profile and the region, and
 stands in line: the command is slow to start and large once started, so the
 line takes at most half of the memory left for its programs, at most one
 program per processor, and at least one, reading both limits each time a call
 joins an empty line.

 @module
 */

import {
  availableProcessors,
  memoryHeadroomBytes,
} from '@monochromatic-dev/computer-load-core/ts';
import { tagged, } from '@monochromatic-dev/logger-core/ts';

import { defaultLocalResourceSources, } from '../local-resources-gpu.ts';
import { runProviderCommand, } from '../run-provider-command.ts';
import { awsCallsAtOnce, } from './aws-calls-that-fit-memory.ts';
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
 The line every call of the command stands in.
 */
const inLine = createCallLine(async function callsAtOnce(): Promise<number> {
  /**
   Sources reading this computer's files.
   */
  const sources = defaultLocalResourceSources();
  /**
   Memory left before any limit, and processors this process may use.
   */
  const [
    availableBytes,
    processors,
  ] = await Promise.all([
    memoryHeadroomBytes(sources,),
    availableProcessors({ sources, }),
  ],);
  return awsCallsAtOnce({
    availableBytes,
    processors,
  },);
},);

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
