/**
 Reading one job's own answer and quoting annotation messages for the replacement decision.

 @module
 */

import {
  NOTHING_FOUND,
  present,
  type Absence,
} from './ci-push-checks-types.ts';
import type {
  JobAnswer,
  StatusInput,
} from './ci-push-checks-status-logic.ts';

/**
 One job's annotations as a reader sees them: the messages in one line, each quoted.

 @param messages - each annotation's own message

 @returns the messages, quoted and separated

 @example
 ```ts
 quotedOf({ messages: ['a', 'b'] }); // '"a"; "b"'
 ```
 */
export function quotedOf({ messages, }: { readonly messages: readonly string[]; },): string {
  return messages.map(function quoted(message: string,): string {
    return `"${message}"`;
  },)
    .join('; ',);
}

/**
 One job's own answer, out of the plan's input.

 @param input - the comparison's input

 @param job - the job's id, as the workflow spells it

 @returns the answer, or `present: false` when the workflow handed none

 @example
 ```ts
 answerFor({ input, job: 'heavy-linux' });
 ```
 */
export function answerFor({
  input,
  job,
}: {
  readonly input: StatusInput;
  readonly job: string;
},): Absence<JobAnswer> {
  for (const candidate of input.jobs) {
    if (candidate.job === job) return present(candidate,);
  }
  return NOTHING_FOUND;
}
