/**
 Failure classification for sops child processes: reads a child-process
 rejection or completion event into a failure class without reading a
 message.

 Nothing here forwards sops stdout or stderr into an error or log; failures
 carry only a class and, when sops exited normally, a numeric exit code.

 @module
 */

import type {
  EnvLocalJsonDecryptFailureKind,
} from './errors.ts';

//region Types

/**
 Failure class and optional numeric exit code.
 */
export type SopsFailure = {
  /**
   Reader-facing failure class.
   */
  readonly kind: EnvLocalJsonDecryptFailureKind;

  /**
   Numeric exit code when sops exited normally.
   */
  readonly exitCode?: number;
};

//endregion Types

//region Failure classification

/**
 Narrowing shape of a Node child-process failure.

 @param value - rejection value

 @returns `true` for Error values that may carry process fields

 @example
 ```ts
 isProcessError(error);
 ```
 */
function isProcessError(value: unknown,): value is Error & {
  /**
   Exit code or spawn error code.
   */
  readonly code?: number | string;

  /**
   Whether the child was killed after a timeout.
   */
  readonly killed?: boolean;
} {
  return Error.isError(value,);
}

/**
 Explains why a child process terminated without a normal exit status.

 @param timeoutSignal - timeout signal owned by this invocation

 @param signal - caller abort signal, when present

 @returns timeout, caller abort, or generic signal failure

 @example
 ```ts
 terminationFailure({ timeoutSignal });
 ```
 */
export function terminationFailure({
  timeoutSignal,
  signal,
}: {
  readonly timeoutSignal: AbortSignal;
  readonly signal?: AbortSignal;
},): SopsFailure {
  if (timeoutSignal.aborted)
    return { kind: 'timeout', };
  if (signal?.aborted === true)
    return { kind: 'aborted', };
  return { kind: 'signal', };
}

/**
 Classifies a child-process failure without reading its message.

 @param error - rejection value

 @param timeoutSignal - timeout signal owned by this invocation

 @param signal - caller abort signal, when present

 @returns failure class and numeric exit code

 @example
 ```ts
 classifyProcessFailure({ error, timeoutSignal });
 ```
 */
export function classifyProcessFailure({
  error,
  timeoutSignal,
  signal,
}: {
  readonly error: unknown;
  readonly timeoutSignal: AbortSignal;
  readonly signal?: AbortSignal;
},): SopsFailure {
  if (!isProcessError(error,))
    return { kind: 'unknown', };
  if (error.name === 'AbortError')
    return terminationFailure({
      ...(signal === undefined ? {} : { signal, }),
      timeoutSignal,
    },);
  if (error.code === 'ERR_CHILD_PROCESS_STDIO_MAXBUFFER')
    return { kind: 'output-limit', };
  if (error.killed === true)
    return terminationFailure({
      ...(signal === undefined ? {} : { signal, }),
      timeoutSignal,
    },);
  if ((typeof error.code) === 'number')
    return {
      kind: 'exit',
      exitCode: error.code,
    };
  if ((typeof error.code) === 'string')
    return { kind: 'spawn', };
  return { kind: 'unknown', };
}

/**
 Combines the caller's abort signal with the per-invocation timeout.

 @param signal - caller abort signal, when present

 @param timeoutSignal - timeout signal owned by this invocation

 @returns abort signal covering both cancellation sources

 @example
 ```ts
 const combined = combineSignals({ timeoutSignal });
 ```
 */
function combineSignals({
  signal,
  timeoutSignal,
}: {
  readonly signal?: AbortSignal;
  readonly timeoutSignal: AbortSignal;
},): AbortSignal {
  return signal === undefined
    ? timeoutSignal
    : AbortSignal.any([
      signal,
      timeoutSignal,
    ],);
}

/**
 Extracts the reported exit code from an `exit` event tuple.

 @param exitEvent - raw event arguments

 @returns numeric exit code, or `undefined` when the child was signaled

 @example
 ```ts
 readExitCode({ exitEvent });
 ```
 */
export function readExitCode({ exitEvent, }: { readonly exitEvent: unknown; },): unknown {
  return Array.isArray(exitEvent,) ? exitEvent[0] : undefined;
}

/**
 Extracts the reported terminating signal from an `exit` event tuple.

 @param exitEvent - raw event arguments

 @returns signal name, or `undefined` when the child exited normally

 @example
 ```ts
 readExitSignal({ exitEvent });
 ```
 */
export function readExitSignal({ exitEvent, }: { readonly exitEvent: unknown; },): unknown {
  return Array.isArray(exitEvent,) ? exitEvent[1] : undefined;
}

//endregion Failure classification
