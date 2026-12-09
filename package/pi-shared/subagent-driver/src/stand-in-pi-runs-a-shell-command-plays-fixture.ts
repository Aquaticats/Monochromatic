/**
 What the stand-in's Pi does with a `bash` call: it plays Pi's own pipeline around one command, so a test sees whether the command
 reaches the shell or is refused before any program runs.

 The order is Pi's: `tool_execution_start`, then the `tool_call` hook, where a refusal ends the call before the tool runs, then
 `tool_execution_end` with what the tool answered. A command nothing refused is run by this play, in the folder the session works in,
 which is the whole of what Pi's bash tool would have done with it.

 @module
 */

import { spawn, } from 'node:child_process';
import { once, } from 'node:events';
import { env, } from 'node:process';
import { commandBehindThePipe, } from './a-shell-commands-standard-error-is-a-write-only-pipe-extension.ts';
import {
  answer,
  emit,
} from './stand-in-pi-records-fixture.ts';
import { standInMainCheckoutGuard, } from './stand-in-pi-main-checkout-guard-fixture.ts';

/**
 The scenario in which a run's Pi makes one `bash` call and ends.
 */
export const RUNS_A_SHELL_COMMAND_SCENARIO = 'runs-a-shell-command';

/**
 The variable naming the command this play's `bash` call runs.
 */
const COMMAND_VARIABLE = 'STAND_IN_PI_BASH_COMMAND';

/**
 The path of the shell this play runs a command with, which is the shell Pi's own bash tool would run.
 */
const SHELL_PATH = '/bin/bash';

/**
 The identifier of the one tool call this play makes.
 */
const TOOL_CALL_ID = 'call-1';

/**
 The status this play keeps of a command whose process left none, which is what a shell killed by a signal leaves.
 */
const STATUS_A_COMMAND_REPORTS_WITHOUT_ONE = 1;

/**
 Reads the command this play's `bash` call runs.

 @returns the command, as the call spells it

 @throws Error when the test named no command
 */
function commandToRun(): string {
  /**
   The command the test named.
   */
  const command = env[COMMAND_VARIABLE];
  if ((command === undefined) || (command === '')) {
    throw new Error(`the ${RUNS_A_SHELL_COMMAND_SCENARIO} scenario needs ${COMMAND_VARIABLE}`,);
  }
  return command;
}

/**
 Runs one command the guard allowed, in the folder this session works in, with the standard input Pi's own bash tool gives it and
 behind the line the driver's extension puts in front of every command of a run.

 Pi's bash tool spawns its shell with `stdio: [commandFromStdin ? "pipe" : "ignore", "pipe", "pipe"]`
 (`dist/core/tools/bash.js:82` of the installed `@earendil-works/pi-coding-agent` 1.8.0), so a command that reads its standard
 input to its end finds the null device there. An awaited `execFile` gives it a pipe that nothing writes to and nothing closes
 instead, and a program that reads such a pipe waits for good: on 2026-12-08 an editor held a run for seven hours and thirty-six
 minutes on one. So this play hands the command what Pi hands it, and a test of a command that reads its input sees Pi's state.

 The second half of what a run's Pi does to a command is this driver's, not Pi's: `armThePipeAtACommandsStandardError` puts
 {@link PIPE_AT_A_COMMANDS_STANDARD_ERROR} in front of every command through Pi's `tool_call` hook, and that line is what turns the
 socket Pi gives a command into a pipe whose read fails at once. This play puts the same line in front of the same command, because a
 test that played only Pi would show a state no round of this driver is in.

 @param command - the shell command

 @returns what the command printed and the status it ended with
 */
async function runTheCommand(command: string,): Promise<{
  readonly status: number;
  readonly output: string;
}> {
  /**
   The shell's process, whose input is the null device, which runs the command behind the pipe at its standard error, and whose
   output this play keeps the way Pi keeps it.
   */
  const child = spawn(
    SHELL_PATH,
    [
      '-c',
      commandBehindThePipe({ command, },),
    ],
    {
      stdio: [
        'ignore',
        'pipe',
        'pipe',
      ],
    },
  );
  /**
   What the command printed, which a landed call leaves in the record.
   */
  const printed: string[] = [];
  child.stdout
    ?.setEncoding('utf8',);
  child.stdout
    ?.on(
    'data',
    function keepWhatWasPrinted(chunk: string,) {
      printed.push(chunk,);
    },
    );
  // The standard error is drained and dropped, which is what this play kept of it before too: a command's own words on that
  // stream reach no record here, and Pi's own tool keeps them.
  child.stderr
    ?.resume();
  /**
   What the process reported when it closed, which is its status or the signal that ended it.
   */
  const closed: readonly unknown[] = await once(
    child,
    'close',
  );
  /**
   The status the shell left, which is nothing when a signal ended it.
   */
  const [status,] = closed;
  return {
    status: ((typeof status) === 'number') ? status : STATUS_A_COMMAND_REPORTS_WITHOUT_ONE,
    output: printed.join('',),
  };
}

/**
 Plays one `bash` call: the start, the hook's answer, and what Pi keeps of it.

 @param id - the prompt's identifier, answered before the play so the driver's watch begins

 @example
 ```ts
 await runOneShellCommand({ id: 'c1', });
 ```
 */
export async function runOneShellCommand({ id, }: { readonly id: unknown },): Promise<void> {
  /**
   The command this call runs.
   */
  const command = commandToRun();
  answer({ id, },);
  emit({ type: 'agent_start', },);
  emit({ type: 'turn_start', },);
  emit({
    type: 'tool_execution_start',
    toolCallId: TOOL_CALL_ID,
    toolName: 'bash',
    args: { command, },
  },);
  /**
   What the run's guard answered this call with, which is nothing when the command may run.
   */
  const answered = await standInMainCheckoutGuard()
    .refusalOf({
      toolName: 'bash',
      input: { command, },
    },);
  /**
   What the command printed and the status it ended with, which no command of a refused call leaves at all.
   */
  const landed = ('allowed' in answered) ? await runTheCommand(command,) : undefined;
  /**
   What Pi keeps of the call: the refusal's words, or what Pi's own bash tool answers a command it ran with, built as
   `createBashTool` builds it (`dist/core/tools/bash.js` of `@earendil-works/pi-coding-agent` 1.7.0).
   */
  const kept = ('refusal' in answered)
    ? answered.refusal
    : (landed?.output ?? '');
  emit({
    type: 'tool_execution_end',
    toolCallId: TOOL_CALL_ID,
    toolName: 'bash',
    isError: ('refusal' in answered) || ((landed?.status ?? 0) !== 0),
    result: {
      content: [
        {
          type: 'text',
          text: kept,
        },
      ],
    },
  },);
  emit({
    type: 'agent_end',
    messages: [],
  },);
  emit({ type: 'agent_settled', },);
}
