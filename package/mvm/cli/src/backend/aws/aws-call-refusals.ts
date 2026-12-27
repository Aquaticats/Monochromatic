/**
 Recognizing one refusal code of an AWS call.

 @module
 */

import {
  AwsCallError,
  AwsUncertainError,
} from './failure.ts';
import { amazonCodeOf, } from './refusal-kinds.ts';

/**
 Whether Amazon refused a call with one code.

 @param code - Amazon's code

 @param error - caught value

 @returns whether it is that refusal

 @example
 ```ts
 isRefusedWith({ code: 'NoSuchEntity', error: new Error('other') }); // false
 ```
 */
export function isRefusedWith({
  code,
  error,
}: {
  readonly code: string;
  readonly error: unknown;
},): boolean {
  return (error instanceof AwsCallError) && (!(error instanceof AwsUncertainError))
    && (amazonCodeOf(error.message,) === code);
}
