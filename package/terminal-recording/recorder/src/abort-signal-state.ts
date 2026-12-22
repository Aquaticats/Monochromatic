/**
 Reading an optional abort signal's state without narrowed-type surprises.

 TypeScript narrows `signal.aborted` across an `await`, although another task
 can abort the signal while a replay waits, so every check reads it through
 this function.
 */

/**
 Whether an optional abort signal has been aborted.

 @param signal - abort signal to read, when one was supplied

 @returns whether the signal exists and is aborted

 @example
 ```ts
 const stopped = isAbortSignalAborted(controller.signal);
 ```
 */
export function isAbortSignalAborted(signal?: AbortSignal,): boolean {
  return signal?.aborted === true;
}
