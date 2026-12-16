/**
 Reads a length of time as a person reads it in a line: whole minutes, or whole seconds below one minute, so a limit a test sets
 short is still told apart from the age of a call.

 @module
 */

import { MILLISECONDS_PER_SECOND, } from './driver-constants.ts';
import { MILLISECONDS_PER_MINUTE, } from './overdue-constants.ts';

/**
 Reads a length of time as a line prints it: whole minutes, or whole seconds below one minute.

 @param milliseconds - the length of time

 @returns the length in minutes, or in seconds below one minute

 @example
 ```ts
 const shown = durationTextOf(1_500,);
 ```
 */
export function durationTextOf(milliseconds: number,): string {
  return (milliseconds < MILLISECONDS_PER_MINUTE)
    ? `${String(Math.round(milliseconds / MILLISECONDS_PER_SECOND,),)} s`
    : `${String(Math.round(milliseconds / MILLISECONDS_PER_MINUTE,),)} min`;
}
