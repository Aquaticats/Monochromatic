/**
 Spawns the resolved terminal command as a child with inherited stdio and waits
 for its exit code.
 Uses `node:child_process` `spawn` with inherited stdio since Node lacks a native `execvp`.
 
 @module
 */

import { spawn, } from 'node:child_process';
import { constants, } from 'node:os';
import { caughtValueText, } from '@monochromatic-dev/caught-value-core/ts';
import { tagged, } from '@monochromatic-dev/logger-core/ts';

/**
 Logger root for terminal-exec after removing the package log shim.
 
 @example
 ```ts
 const rl = tagged({ tag: someFunction.name, l: parentLogger, },);
 ```
 */
const parentLogger = tagged({ tag: 'terminal-exec', },);

/**
 Tagged logger for this module.
 */
const l = tagged({
  tag: 'exec',
  l: parentLogger,
},);

/**
 Exit code for command-not-found errors.
 */
const EXIT_NOT_FOUND = 127;

/**
 Offset a shell adds to the signal number that ended a child (`128 + N`).
 */
const SIGNAL_EXIT_CODE_OFFSET = 128;

/**
 Spawns the terminal command, inheriting all stdio, and records its exit code
 on `process.exitCode`. The Node launcher stays alive as the child's parent.
 This replaces the shell script's `exec "$\@"` pattern.
 
 @param command - Complete command array where `command[0]` is the executable.
 
 @throws Error when the command array is empty.
 
 @example
 ```ts
 execvp(\{ command: ['/usr/bin/ghostty', '--gtk-single-instance=true', '-e', 'bash'] \})
 ```
 */
export function execvp({ command, }: { readonly command: readonly string[]; },): void {
  if (command.length
    === 0)
    throw new Error('execvp: empty command array',);

  /**
   First token separated so the args slice below can pass the rest to `spawn`.
   */
  const [executable,] = command;
  if (executable === undefined)
    throw new Error('execvp: unreachable (length checked above)',);
  /**
   Arguments without the executable, ready to feed spawn's separate argv parameter.
   */
  const args = command.slice(1,);

  l.debug(`exec: ${executable}`,);

  /**
   Owned spawn options isolated from command provenance.
   */
  const spawnOptions = { stdio: 'inherit', } as const;
  /**
   Spawned-process handle; its lifecycle events propagate the exit code.
   */
  const proc = spawn(
    executable,
    args,
    spawnOptions,
  );

  proc.on(
    'exit',
    function onExit(
      code,
      signal,
    ) {
      if (code !== null) {
        process.exitCode = code;
        return;
      }
      if (signal !== null) {
        // A shell reports death by signal N as 128 + N, never as command-not-found.
        process.exitCode = SIGNAL_EXIT_CODE_OFFSET + constants.signals[signal];
        return;
      }
      process.exitCode = EXIT_NOT_FOUND;
    },
  );
  proc.on(
    'error',
    /**
     Reports a process-spawn failure.
     
     @param err - Failure emitted by Node.
     
     @mutates err - `caughtValueText` may invoke string-conversion hooks.
     */
    function onError(err: unknown,): void {
      /**
       Failure detail preserving arbitrary thrown-value text.
       */
      const detail = caughtValueText(err,);
      console.error(`terminal-exec: failed to execute '${executable}': ${detail}`,);
      process.exitCode = EXIT_NOT_FOUND;
    },
  );
}
