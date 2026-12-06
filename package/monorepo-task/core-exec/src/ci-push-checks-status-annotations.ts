/**
 The reads the last job makes before it compares: the annotations on every job GitHub reports as cancelled.

 Not built yet: this is the placeholder the cases beside it are first run against.

 @module
 */

import type { StatusInput, } from './ci-push-checks-status-logic.ts';
import type { ProgramRunner, } from './ci-push-checks-types.ts';

/**
 Answers the input unchanged, so a case run against this placeholder sees every cancelled job as unexplained.

 @param request - the comparison's input and the program every read goes through

 @returns the input, without one annotation read

 @example
 ```ts
 await withAnnotations({ input, runner });
 ```
 */
export async function withAnnotations(request: {
  readonly input: StatusInput;
  readonly runner: ProgramRunner;
},): Promise<StatusInput> {
  return request.input;
}
