/**
 Sops process execution: decryption, stdin value setting, and the interactive
 edit subprocess.

 Nothing here forwards sops stdout or stderr into an error or log; failures
 carry only a class, a numeric exit code, and the store path.

 @module
 */

import {
  type ChildProcess,
  execFile,
  spawn,
} from 'node:child_process';
import { once, } from 'node:events';

import { tagged, } from '@monochromatic-dev/logger-core/ts';

import {
  MAX_SOPS_OUTPUT_BYTES,
  SOPS_TIMEOUT_MS,
} from './constants.ts';
import {
  collectChildStdout,
} from './sops-stdout-capture.ts';
import {
  classifyProcessFailure,
  readExitCode,
  readExitSignal,
  terminationFailure,
  type SopsFailure,
} from './sops-failure-classification.ts';
import {
  EnvLocalJsonDecryptError,
  EnvLocalJsonWriteError,
  type EnvLocalJsonWriteFailureReason,
} from './errors.ts';

//region Constants

/**
 Logger for subprocess lifecycle decisions; names store paths only.
 */
const sopsLogger = tagged({ tag: 'envLocalJsonSops', },);

/**
 Signal that ends a sops child that disregards SIGTERM so it cannot hold the
 read open or deliver a late reply.
 */
const SOPS_CHILD_KILL_SIGNAL = 'SIGKILL' as const;

//endregion Constants



//region Types

/**
 Outcome of one interactive `sops edit` subprocess.
 */
export type SopsEditOutcome =
  | {
    /**
     Normal exit with a numeric status.
     */
    readonly kind: 'exited';

    /**
     Exit status to pass through to the caller.
     */
    readonly code: number;
  }
    | {
    /**
     Termination by a signal.
     */
      readonly kind: 'signaled';

    /**
     Signal name reported by the child process.
     */
      readonly signal: string;
    };

//endregion Types

//region Decryption

/**
 Builds the abort listener that kills one decrypt child with SIGKILL so a
 child that disregards SIGTERM cannot hold the read open or reply late.

 @param child - decrypt child process to end

 @returns listener safe to register on timeout and caller abort signals

 @example
 ```ts
 const killChild = killSopsChildOnAbort({ child });
 ```
 */
function killSopsChildOnAbort({
  child,
}: {
  readonly child: ChildProcess;
},): () => void {
  return function killSopsChild(): void {
    child.kill(SOPS_CHILD_KILL_SIGNAL,);
  };
}

/**
 Captures one `sops --decrypt --output-type json` invocation.

 @param sopsPath - resolved sops executable

 @param storePath - encrypted store path

 @param childEnv - curated sops child environment

 @param signal - caller abort signal

 @returns decrypted JSON text

 @throws EnvLocalJsonDecryptError when sops fails, times out, is aborted, or
 exceeds the output bound

 @example
 ```ts
 const json = await runSopsDecrypt({ sopsPath, storePath, childEnv });
 ```
 */
export async function runSopsDecrypt({
  sopsPath,
  storePath,
  childEnv,
  signal,
}: {
  readonly sopsPath: string;
  readonly storePath: string;
  readonly childEnv: Readonly<Record<string, string>>;
  readonly signal?: AbortSignal;
},): Promise<string> {
  if (signal?.aborted === true) {
    throw new EnvLocalJsonDecryptError({
      path: storePath,
      kind: 'aborted',
    },);
  }
  /**
   Timeout signal owned by this sops invocation.
   */
  const timeoutSignal = AbortSignal.timeout(SOPS_TIMEOUT_MS,);
  try {
    /**
     Decryption child process.
     */
    const child = execFile(
      sopsPath,
      [
        '--decrypt',
        '--output-type',
        'json',
        storePath,
      ],
      {
        encoding: 'utf8',
        env: childEnv,
        killSignal: SOPS_CHILD_KILL_SIGNAL,
        maxBuffer: MAX_SOPS_OUTPUT_BYTES,
      },
    );
    /**
     Ends the child with SIGKILL when the caller aborts, the timeout passes, or
     its output exceeds the bound; SIGKILL reaches a child that ignores SIGTERM.
     */
    const killChild = killSopsChildOnAbort({ child, },);
    timeoutSignal.addEventListener(
      'abort',
      killChild,
      { once: true, },
    );
    signal?.addEventListener(
      'abort',
      killChild,
      { once: true, },
    );
    /**
     Disposable guard that removes abort listeners on every exit path.
     */
    using _removeAbortListeners = {
      [Symbol.dispose]: function removeAbortListeners(): void {
        timeoutSignal.removeEventListener(
          'abort',
          killChild,
        );
        signal?.removeEventListener(
          'abort',
          killChild,
        );
      },
    };
    /**
     Whole stdout of the child, its overflow flag, and its completion payload.
     */
    const capture = await collectChildStdout({
      completionSource: child,
      stdoutSource: child,
      onOverflow: killChild,
      maxBytes: MAX_SOPS_OUTPUT_BYTES,
    },);
    /**
     Reported exit code from the completion tuple.
     */
    const code = readExitCode({ exitEvent: capture.endEvent, });
    if (capture.overflow) {
      throw new EnvLocalJsonDecryptError({
        path: storePath,
        kind: 'output-limit',
      },);
    }
    if ((typeof code) !== 'number') {
      throw new EnvLocalJsonDecryptError({
        path: storePath,
        ...terminationFailure({
          ...(signal === undefined ? {} : { signal, }),
          timeoutSignal,
        },),
      },);
    }
    if (code !== 0) {
      throw new EnvLocalJsonDecryptError({
        path: storePath,
        kind: 'exit',
        exitCode: code,
      },);
    }
    return capture.output;
  }
  catch (error) {
    if (error instanceof EnvLocalJsonDecryptError)
      throw error;
    /**
     Failure class derived from the rejected child-process operation.
     */
    const failure = classifyProcessFailure({
      error,
      ...(signal === undefined ? {} : { signal, }),
      timeoutSignal,
    },);
    sopsLogger.debug(
      `sops decrypt failed for ${storePath}: ${failure.kind}${
        failure.exitCode === undefined ? '' : ` ${String(failure.exitCode,)}`
      }`,
    );
    throw new EnvLocalJsonDecryptError({
      path: storePath,
      ...failure,
    },);
  }
}

//endregion Decryption

//region Value setting

/**
 Sets one value in the encrypted store through stdin.

 The JSON-encoded value travels on stdin, never argv, so the process list
 never shows it. sops output is discarded and never forwarded.

 @param sopsPath - resolved sops executable

 @param storePath - encrypted store path to rewrite

 @param key - environment variable name to set

 @param value - string value to encrypt

 @param childEnv - curated sops child environment

 @throws EnvLocalJsonWriteError when sops fails, times out, or cannot start

 @example
 ```ts
 await runSopsSet({ sopsPath, storePath, key: 'A', value: 'x', childEnv });
 ```
 */
export async function runSopsSet({
  sopsPath,
  storePath,
  key,
  value,
  childEnv,
}: {
  readonly sopsPath: string;
  readonly storePath: string;
  readonly key: string;
  readonly value: string;
  readonly childEnv: Readonly<Record<string, string>>;
},): Promise<void> {
  /**
   Timeout signal owned by this one sops invocation.
   */
  const timeoutSignal = AbortSignal.timeout(SOPS_TIMEOUT_MS,);
  try {
    /**
     sops `set` child process; its output is never surfaced.
     */
    const child = spawn(
      sopsPath,
      [
        'set',
        '--value-stdin',
        storePath,
        `[${JSON.stringify(key,)}]`,
      ],
      {
        env: childEnv,
        signal: timeoutSignal,
        stdio: [
          'pipe',
          'ignore',
          'ignore',
        ],
      },
    );
    child.stdin
      .on(
      'error',
      function ignoreStdinError(): void {
        // A child that exits before reading stdin reports EPIPE; the exit
        // status below is the authoritative failure signal.
      },
      );
    child.stdin
      .end(JSON.stringify(value,),);
    /**
     Raw exit event of the sops child process.
     */
    const exitEvent: unknown = await once(
      child,
      'close',
    );
    /**
     Reported exit code from the event tuple.
     */
    const code = readExitCode({ exitEvent, });
    if ((typeof code) !== 'number') {
      throw new EnvLocalJsonWriteError({
        key,
        path: storePath,
        reason: timeoutSignal.aborted ? 'timeout' : 'terminated',
      },);
    }
    if (code !== 0) {
      throw new EnvLocalJsonWriteError({
        key,
        path: storePath,
        reason: 'sops-exit',
      },);
    }
  }
  catch (error) {
    if (error instanceof EnvLocalJsonWriteError)
      throw error;
    /**
     Failure class derived from the rejected child-process operation.
     */
    const failure = classifyProcessFailure({
      error,
      timeoutSignal,
    },);
    sopsLogger.debug(
      `sops set failed for ${storePath} key ${key}: ${failure.kind}`,
    );
    throw new EnvLocalJsonWriteError({
      key,
      path: storePath,
      reason: writeFailureReason({
        failure,
        timeoutSignal,
      },),
    },);
  }
}

/**
 Maps a process failure to the writer's failure reason union.

 @param failure - classified process failure

 @param timeoutSignal - timeout signal owned by this invocation

 @returns writer failure reason

 @example
 ```ts
 writeFailureReason({ failure, timeoutSignal });
 ```
 */
function writeFailureReason({
  failure,
  timeoutSignal,
}: {
  readonly failure: SopsFailure;
  readonly timeoutSignal: AbortSignal;
},): EnvLocalJsonWriteFailureReason {
  if (failure.kind === 'timeout')
    return 'timeout';
  if (failure.kind === 'output-limit')
    return 'output-limit';
  if ((failure.kind === 'spawn') || (failure.kind === 'aborted'))
    return 'spawn';
  if (timeoutSignal.aborted)
    return 'timeout';
  return 'sops-exit';
}

//endregion Value setting

//region Interactive editing

/**
 Runs `sops edit` with inherited stdio for the CLI subcommand.

 @param sopsPath - resolved sops executable

 @param storePath - encrypted store to edit

 @param childEnv - curated sops child environment

 @returns exit status to pass through, or the terminating signal

 @example
 ```ts
 const outcome = await runSopsEdit({ sopsPath, storePath, childEnv });
 ```
 */
export async function runSopsEdit({
  sopsPath,
  storePath,
  childEnv,
}: {
  readonly sopsPath: string;
  readonly storePath: string;
  readonly childEnv: Readonly<Record<string, string>>;
},): Promise<SopsEditOutcome> {
  /**
   Interactive sops child process attached to the caller's terminal.
   */
  const child = spawn(
    sopsPath,
    [
      'edit',
      storePath,
    ],
    {
      env: childEnv,
      stdio: 'inherit',
    },
  );
  /**
   Raw exit event of the interactive editor session.
   */
  const exitEvent: unknown = await once(
    child,
    'close',
  );
  /**
   Reported exit code from the event tuple.
   */
  const code = readExitCode({ exitEvent, });
  /**
   Reported terminating signal from the event tuple.
   */
  const signal = readExitSignal({ exitEvent, });
  if ((typeof code) === 'number')
    return {
      kind: 'exited',
      code,
    };
  if ((typeof signal) === 'string')
    return {
      kind: 'signaled',
      signal,
    };
  return {
    kind: 'exited',
    code: 1,
  };
}

//endregion Interactive editing
