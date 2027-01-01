/**
 Says whether a thrown value is the error Pi's extension runner throws once a captured context is stale.

 Pi invalidates an extension context on reload, session replacement and disposal
 (`dist/core/extensions/runner.js:489`, `dist/core/agent-session.js:1098` of the installed
 `@earendil-works/pi-coding-agent` 1.10.0), and the error both places throw starts with the same sentence.

 @module
 */

/**
 The opening of Pi's stale-context error, copied from `@earendil-works/pi-coding-agent` 1.10.0
 `dist/core/extensions/runner.js:489` and `agent-session.js:1098`.
 */
const STALE_CONTEXT_ERROR_START = 'This extension ctx is stale after session replacement or reload';

/**
 Says whether a thrown value is Pi's stale-context error.

 @param error - value a guarded context access or API call threw

 @returns whether Pi threw it because the extension runtime is stale

 @example
 ```ts
 const stale = isTheErrorPiThrowsForAStaleContext({ error, },);
 ```
 */
export function isTheErrorPiThrowsForAStaleContext({ error, }: { readonly error: unknown; },): boolean {
  if (!Error.isError(error,)) {
    return false;
  }
  return error.message
    .startsWith(STALE_CONTEXT_ERROR_START,);
}
