/**
 What Pi's answer to a command the driver sent says: whether Pi took it, and the error or bound that ended the wait otherwise.

 @module
 */

import type { CommandAnswer, } from './driver-types.ts';

/**
 What the feed says of a message the driver sent: Pi's own word for a refusal, or the bound that ended the wait.

 @param answer - how waiting for Pi's answer ended

 @returns Pi's error text, the bound's problem, or nothing when Pi took the message

 @example
 ```ts
 const error = outcomeTextOf(answer,);
 ```
 */
export function outcomeTextOf(answer: CommandAnswer,): unknown {
  if (answer.ending !== 'answered') {
    return answer.problem;
  }
  /**
   Pi's own record, which is what an answered wait carries.
   */
  const { record } = answer;
  return record.error ?? null;
}

/**
 Tells whether Pi took the message.

 @param answer - how waiting for Pi's answer ended

 @returns whether Pi answered that it took it

 @example
 ```ts
 const taken = takenByPi(answer,);
 ```
 */
export function takenByPi(answer: CommandAnswer,): boolean {
  if (answer.ending !== 'answered') {
    return false;
  }
  /**
   Pi's own record, which is what an answered wait carries.
   */
  const { record } = answer;
  return record.success === true;
}
