/**
 Bootstrap selection failures must stop the plan rather than authorize a selection.

 The program writes no output line before it has a decision for every check, so a caller that sees a refusal knows no
 check's answer was invented.

 @example
 ```ts
 throw new SelectionError('GITHUB_OUTPUT is required to publish the plan');
 ```
 */
export class SelectionError extends Error {
  /**
   Stable diagnostic name for workflow logs and subprocess regression tests.
   */
  override readonly name = 'SelectionError';
}
