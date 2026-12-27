import type { Logger, } from '@monochromatic-dev/logger-core/ts';

/**
 Child manager types and the process-handle contract.

 Kept apart from the child manager so that module stays within the line cap;
 these declarations describe the process handle, spawn factory, and option
 shapes without touching the manager's state.
 */

/**
 State of the {@link Child}'s underlying process.
 
 - `idle`: no child running.
 - `running`: child alive; `current` is defined.
 - `stopping`: SIGTERM dispatched, awaiting exit (with possible SIGKILL escalation).
 
 State transitions are driven by the public methods plus the `exit` listener
 registered in `#spawnAndTrack`: a natural (uncommanded) exit also flips
 `running` to `idle` so the orchestrator's next event finds a clean slate.
 
 @example
 ```ts
 if (child.state === 'idle') await child.start();
 ```
 */
export type ChildState = 'idle' | 'running' | 'stopping';

/* oxlint-disable no-restricted-syntax/no-nullish-union -- mirrors node:child_process.ChildProcess 'exit' event: node delivers `code: number | null` (null when killed by signal) and `signal: NodeJS.Signals | null` (null when exited normally); this listener must be structurally assignable to `ChildProcess.once('exit', ...)`, so the nullish unions are dictated by the external API, not modelling our own optionality. */
/**
 Listener shape compatible with `ChildProcess.once('exit', ...)`.
 
 Hoisted so tests can build matching stubs without importing node's types directly,
 and so the {@link SpawnedChildHandle} signature stays readable.
 
 @param code - exit code if the child exited normally, `null` if it was killed
 
 @param signal - signal name if the child was killed by a signal, `null` otherwise
 */
export type ExitListener = (
  code: number | null,
  signal: NodeJS.Signals | null,
) => void;
/* oxlint-enable no-restricted-syntax/no-nullish-union */

/**
 Listener shape compatible with `ChildProcess.once('error', ...)`.
 
 Node emits this event when a child could not be spawned or an error reaches
 the handle after spawn; it carries an `Error` whose `code` names the errno
 condition for spawn failures.
 
 @param error - error the child handle emitted
 */
export type ErrorListener = (error: Error,) => void;

/* oxlint-disable no-restricted-syntax/no-nullish-union -- carries node:child_process.ChildProcess 'exit' values verbatim (see ExitListener); the nullish unions are the external API's shape, not our optionality. */
/**
 Exit outcome the OS reported for a child: `code` is the numeric exit
 status (`null` when the process was terminated by a signal) and `signal`
 names the terminating signal (`null` when it exited normally). Both
 nullish slots come straight from node's `ChildProcess` 'exit' values; the
 single declaration keeps that external-boundary union in one place so
 {@link waitForExit} / {@link tagExited} reuse it instead of re-spelling it.
 */
export type ExitResult = {
  /**
   Exit status code; `null` when the child was terminated by a signal.
   */
  readonly code: number | null;
  /**
   Terminating signal name; `null` when the child exited normally.
   */
  readonly signal: NodeJS.Signals | null;
};
/* oxlint-enable no-restricted-syntax/no-nullish-union */

/* oxlint-disable no-restricted-syntax/no-nullish-union -- mirrors node:child_process.ChildProcess so a real `ChildProcess` stays structurally assignable: `pid?: number | undefined` matches its optional+explicit-undefined `pid` (exactOptionalPropertyTypes forces the `| undefined` for assignability), and `exitCode: number | null` matches its `null`-while-running exit code. Both nullish slots are the external API's shape, not modelling our optionality. */
/**
 Minimum surface {@link Child} requires from a spawned process.
 
 `node:child_process.ChildProcess` satisfies this via structural compatibility;
 tests supply an in-memory fake implementing the same shape so the state-machine
 tests stay deterministic instead of depending on a real OS process.
 
 Return types on `once`/`off` are `void`: callers do not chain, and a `void`
 declaration here accepts `ChildProcess`'s `this`-returning methods without
 forcing the test fake to also pretend to be chainable.
 
 @example
 ```ts
 const handle: SpawnedChildHandle = nodeSpawn('node', ['src/server.ts'], { stdio: 'inherit', },);
 ```
 */
export type SpawnedChildHandle = {
  /**
   OS process id; absent (`pid?`) only if the spawn failed before assignment, matching `ChildProcess.pid`.
   */
  readonly pid?: number | undefined;
  /**
   Exit code once the process has exited; `null` while still running.
   */
  readonly exitCode: number | null;
  /**
   Whether `kill()` has been called against this handle.
   */
  readonly killed: boolean;
  /**
   Sends a signal to the child; mirrors `ChildProcess.kill`.
   */
  readonly kill: (signal?: NodeJS.Signals | number,) => boolean;
  /**
   Registers a one-shot listener for the child's `exit` or `error` event;
   mirrors `ChildProcess.once('exit', ...)` and `ChildProcess.once('error', ...)`.
   */
  readonly once: {
    (
      event: 'exit',
      listener: ExitListener,
    ): void;
    (
      event: 'error',
      listener: ErrorListener,
    ): void;
  };
  /**
   Removes a previously-registered `exit` or `error` listener; mirrors `ChildProcess.off`.
   */
  readonly off: {
    (
      event: 'exit',
      listener: ExitListener,
    ): void;
    (
      event: 'error',
      listener: ErrorListener,
    ): void;
  };
};
/* oxlint-enable no-restricted-syntax/no-nullish-union */

/**
 Factory that spawns a child process.
 
 The default factory wraps `child_process.spawn(command, args, { stdio: 'inherit' })`;
 tests inject a stub so the state-machine assertions do not depend on a real
 OS process. Splitting this interface out keeps the {@link Child} class free of
 test-only branches and keeps the spawn-options decision (stdio inheritance,
 env propagation, ...) at one site.
 
 @param args - command and argument list
 
 @returns spawned child handle
 
 @example
 ```ts
 const fake: SpawnFn = function fake() { return makeFakeHandle(); };
 const child = new Child({ command: 'node', spawn: fake, },);
 ```
 */
export type SpawnFn = (args: {
  readonly command: string;
  readonly args: readonly string[];
},) => SpawnedChildHandle;

/**
 Sends a signal to a process (or process group) by pid.
 
 Default implementation wraps `process.kill`; tests inject a recording
 function so assertions can verify which pid (positive for a single
 process, negative for a process group) received which signal without
 touching the real OS.
 
 @param args - pid (negative targets the matching process group on POSIX) and signal
 
 @example
 ```ts
 defaultProcessSignal({ pid: -1234, signal: 'SIGTERM', },);
 ```
 */
export type ProcessSignalFn = (
  args: {
    readonly pid: number;
    readonly signal: NodeJS.Signals | number;
  },
) => void;

/**
 Writes the terminal-clear escape sequence (or whatever side-effect the
 caller wants) before each child spawn.
 
 Default implementation writes `\x1b[2J\x1b[H` to `process.stdout`;
 tests inject a counting/recording function to assert call timing
 without polluting real stdout.
 
 @example
 ```ts
 const writes = { count: 0, };
 function recordingWriteClear(): void { writes.count += 1; }
 ```
 */
export type WriteClearFn = () => void;

/**
 Construction options for {@link Child}.
 */
export type ChildOptions = {
  /**
   Command to spawn (e.g. 'node').
   */
  readonly command: string;
  /**
   Argument list passed verbatim to the spawn factory. Defaults to empty.
   */
  readonly args?: readonly string[];
  /**
   SIGTERM-to-SIGKILL grace period (ms); defaults to {@link DEFAULT_STOP_TIMEOUT_MS}.
   */
  readonly stopTimeout?: number;
  /**
   Signal sent first when stopping or restarting the child; SIGKILL is
   still the escalation after `stopTimeout` regardless of this value.
   Defaults to 'SIGTERM'. 'SIGHUP' is the canonical "soft-reload"
   choice for servers that re-read config without exiting.
   */
  readonly killSignal?: NodeJS.Signals;
  /**
   When `true`, spawn with `detached: true` (POSIX `setsid`) so the
   child leads its own process group, and signal `-pid` (the negative
   pid) so the whole subtree receives the signal. When `false`, signal
   the direct child pid only. Defaults to `true`: the dev-server case
   commonly spawns its own workers (e.g. node `--watch`, vite) that we
   want to kill together with the parent.
   */
  readonly processGroup?: boolean;
  /**
   When `true`, run {@link writeClear} before every spawn (initial and
   restart). Defaults to `false` so the terminal scrollback is
   preserved unless the user opts in.
   */
  readonly clear?: boolean;
  /**
   Process-signal sink; injected by tests to record `(pid, signal)`
   pairs without firing real `process.kill`. Defaults to a thin wrapper
   around `process.kill`.
   */
  readonly processSignal?: ProcessSignalFn;
  /**
   Terminal-clear sink; injected by tests to count calls without
   polluting stdout. Defaults to writing `\\x1b[2J\\x1b[H` to `process.stdout`.
   */
  readonly writeClear?: WriteClearFn;
  /**
   Spawn factory; defaults to wrapping `node:child_process.spawn` with `stdio: 'inherit'`.
   */
  readonly spawn?: SpawnFn;
  /**
   Parent logger; the child composes a {@link Child} tag on top.
   */
  readonly logger?: Logger;
};
