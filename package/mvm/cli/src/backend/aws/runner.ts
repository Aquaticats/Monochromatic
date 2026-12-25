/**
 The one place that runs the `aws` command.

 Every call asks for JSON with no pager, names the profile and the region, and
 stands in line: the command is slow to start and large once started, so no more
 run at once than this computer has processors.

 @module
 */

import { availableParallelism, } from 'node:os';

import { tagged, } from '@monochromatic-dev/logger-core/ts';

import { runProviderCommand, } from '../run-provider-command.ts';
import {
  AWS_CALL_TIMEOUT_MS,
  AWS_REMEDY,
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

//region Line

/**
 Calls running now, and the starts waiting for one of them to end.
 */
const line: {
  running: number;
  readonly waiting: (() => void)[];
} = {
  running: 0,
  waiting: [],
};

/**
 Runs work when a place in the line is free.

 @param work - one call of the command

 @returns what the work answers
 */
async function inLine<const Answer,>(work: () => Promise<Answer>,): Promise<Answer> {
  if (line.running < availableParallelism())
    line.running += 1;
  else {
    // oxlint-disable-next-line promise/avoid-new -- the place is handed over by the call that ends, which is a callback
    await new Promise<void>(function wait(resolve,) {
      line.waiting.push(resolve,);
    },);
  }
  try {
    return await work();
  }
  finally {
    /**
     The longest-waiting start, which takes this call's place.
     */
    const next = line.waiting.shift();
    if (next === undefined)
      line.running -= 1;
    else
      next();
  }
}

//endregion Line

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
}: {
  readonly args: readonly string[];
  readonly region: string;
},): Promise<unknown> {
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
   What the command answered.
   */
  const answer = await inLine(async function call() {
    l.debug(`aws ${what}`,);
    return await runProviderCommand({
      args: [
        ...args,
        ...((profile === '') ? [] : [
          '--profile',
          profile,
        ]),
        '--region',
        region,
        '--output',
        'json',
        '--no-cli-pager',
      ],
      command: awsCommand(),
      deadlineMs: AWS_CALL_TIMEOUT_MS,
      remedy: AWS_REMEDY,
    },);
  },);
  if (answer.timedOut) {
    throw new AwsCallError(
      `aws ${what} did not finish before its ${String(AWS_CALL_TIMEOUT_MS,)}ms deadline`,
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
  try {
    /**
     The JSON value the command printed.
     */
    const parsed: unknown = JSON.parse(answer.stdout,);
    return parsed;
  }
  catch (error: unknown) {
    // The parser's own message quotes the text, which may name the account, so only its class is logged.
    l.debug(`aws ${what}: ${Error.isError(error,) ? error.name : 'parse failure'}`,);
    throw new AwsCallError(`aws ${what} printed something that is not JSON`,);
  }
}
