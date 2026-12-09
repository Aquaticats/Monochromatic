/**
 The extension a run's Pi loads before it takes a prompt: every `bash` call's command is run behind one shell line that makes the
 command's own standard error the write end of a pipe, so a program that reads its standard error once its input has ended gets an
 error at once instead of waiting for good.

 The state it answers, measured on 2026-12-08, in two sentences. Pi's `bash` tool spawns its shell with
 `stdio: [commandFromStdin ? "pipe" : "ignore", "pipe", "pipe"]` (`dist/core/tools/bash.js:82` of
 `@earendil-works/pi-coding-agent` 1.8.0), and Node makes each of those two pipes a socket pair rather than a pipe
 (`uv__process_init_stdio` in libuv's `src/unix/process.c` calls `uv_socketpair(SOCK_STREAM, 0, fds, 0, 0)`), so a command's
 standard error is a stream both ends may read and nothing ever writes to the command's end. Vim's `fill_input_buf` (`src/ui.c`)
 closes descriptor 0 when its input ends, duplicates descriptor 2 onto it and reads, and under that tool the read never returns: a
 tool call stood for seven hours and thirty-six minutes, and `/proc` showed descriptor 0 and descriptor 2 to be one socket.

 Pi offers no way to change what the shell inherits: `spawnHook` receives the command, the folder and the environment and nothing
 else (`dist/core/tools/bash.d.ts:69-83`), and `operations` would mean spawning the shell here instead of through Pi's own backend.
 So this is a workaround at the driver's boundary, never a mend in the tool that owns the state, and the condition that removes it is
 the one thing that would make it unnecessary: the agent program's `bash` tool gives a command a standard error that cannot be read.

 The line is one shell statement. `exec 2> >(...)` replaces the shell's standard error with the write end of a pipe the shell makes
 with `pipe(2)`, and the process substitution's `cat` copies that pipe onto the descriptor the tool gave the shell, so every byte the
 command writes there reaches the tool unchanged and in the order it was written. A read of the write end fails at once with a bad
 file descriptor, because a descriptor the shell opened for writing only cannot be read.

 @module
 */

import type {
  ExtensionAPI,
  ToolCallEvent,
} from '@earendil-works/pi-coding-agent';
import { tagged, } from '@monochromatic-dev/logger-core/ts';
import type {
  ForeignBorrowed,
  ForeignHostCapability,
} from '@monochromatic-dev/ownership-marker-foreign-borrowed/ts';

//region Logger

/**
 Logger root for this extension.

 @example
 ```ts
 const child = tagged({ tag: someFunction.name, l });
 ```
 */
const l = tagged({ tag: 'standard-error-of-a-shell-command', },);

//endregion Logger

//region Constants

/**
 The one shell line this extension puts in front of every `bash` call's command, which gives that command a standard error it cannot
 read while everything it writes there still reaches Pi.

 A command that reads its own descriptor 2 fails at once with `EBADF` instead of blocking on the socket pair the tool hands it, and
 the `cat` of the process substitution forwards every byte to the descriptor the tool gave the shell.

 The write end of a real pipe is the only such descriptor a shell can make: Node's own `pipe` stdio is a socket pair on Linux, which
 both ends may read, so no option of the tool's spawn can produce this.
 */
export const PIPE_AT_A_COMMANDS_STANDARD_ERROR = 'exec 2> >(cat >&2)';

/**
 The name Pi's own tool carries a shell command, which is the one tool whose command this extension rewrites.
 */
const A_SHELL_COMMAND_TOOL = 'bash';

//endregion Constants

//region Types

/**
 What arming the pipe at a command's standard error needs.
 */
export type ArmingOfThePipeAtACommandsStandardError = {
  /**
   The extension API Pi hands its extensions, which owns what a handler can do with it.
   */
  readonly pi: ForeignHostCapability<ExtensionAPI>;
};

//endregion Types

//region The line in front of a command

/**
 The command one `bash` call runs: the shell line that puts a pipe at the command's standard error, and the command after it.

 Kept apart from the handler that calls it so this package's stand-in Pi plays the same line a run's Pi does, and so a test reads the
 line a call really runs rather than a copy of it.

 @param command - the command the call asks Pi's `bash` tool to run

 @returns the command the shell runs

 @example
 ```ts
 const command = commandBehindThePipe({ command: 'cat', });
 ```
 */
export function commandBehindThePipe({ command, }: { readonly command: string },): string {
  return `${PIPE_AT_A_COMMANDS_STANDARD_ERROR}\n${command}`;
}

//endregion The line in front of a command

//region Arming

/**
 Arms the pipe at every `bash` call's standard error, for the whole session this extension is loaded in.

 Pi lets a `tool_call` handler change a call's arguments by mutating the input it is handed, which is the object the tool is then run
 with (`dist/core/extensions/types.d.ts:1117-1119` and `dist/core/agent-loop.js` of the agent core), and this is the only place a
 loaded extension can put a line in front of a command without replacing the tool.

 @param pi - the extension API Pi hands its extensions

 @example
 ```ts
 armThePipeAtACommandsStandardError({ pi });
 ```
 */
export function armThePipeAtACommandsStandardError({ pi, }: ArmingOfThePipeAtACommandsStandardError,): void {
  /**
   Function-scoped logger for this arming, which says once per session what every command of it now runs behind.
   */
  const innerL = tagged({
    tag: armThePipeAtACommandsStandardError.name,
    l,
  },);
  innerL.debug(`every ${A_SHELL_COMMAND_TOOL} call runs its command behind ${PIPE_AT_A_COMMANDS_STANDARD_ERROR}`,);
  pi.on(
    'tool_call',
    function putAPipeAtACommandsStandardError(event: ForeignBorrowed<ToolCallEvent>,) {
      if (event.toolName !== A_SHELL_COMMAND_TOOL) {
        return undefined;
      }
      /**
       The call's arguments as the record Pi hands a handler, which is the object the tool is then run with.
       */
      const input: Record<string, unknown> = event.input;
      /**
       The command this call asks Pi's `bash` tool to run, which Pi validated as a string before any handler saw it; a command that
       is not one is left as it stands rather than rewritten into words no shell has.
       */
      const command = input.command;
      if (typeof command !== 'string') {
        return undefined;
      }
      input.command = commandBehindThePipe({ command, },);
      return undefined;
    },
  );
}

//endregion Arming

//region The extension

/**
 The extension Pi loads for every run of the driver: it arms the pipe at a shell command's standard error.

 @param pi - the extension API Pi hands its extensions

 @example
 ```ts
 // Pi loads this file with `--extension` and calls what it exports with itself.
 ```
 */
export default function aShellCommandsStandardErrorIsAWriteOnlyPipe(pi: ExtensionAPI,): void {
  armThePipeAtACommandsStandardError({ pi, },);
}

//endregion The extension
