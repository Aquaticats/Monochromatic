/**
 What the stand-in's Pi does with a `bash` call: it plays Pi's own pipeline around one command, so a test sees whether the command
 reaches the shell or is refused before any program runs.

 The order is Pi's: `tool_execution_start`, then the `tool_call` hook, where a refusal ends the call before the tool runs, then
 `tool_execution_end` with what the tool answered. A command nothing refused is run by this play, in the folder the session works in,
 which is the whole of what Pi's bash tool would have done with it.

 @module
 */

import { execFile, } from 'node:child_process';
import { promisify, } from 'node:util';
import { env, } from 'node:process';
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
 Specialized promisified `execFile`, typed through Node's own adapter contract.
 */
const promisifyExecFile: (original: typeof execFile) => typeof execFile.__promisify__ = promisify;
const execFileAsync = promisifyExecFile(execFile,);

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
 Runs one command the guard allowed, in the folder this session works in.

 @param command - the shell command

 @returns what the command printed and the status it ended with
 */
async function runTheCommand(command: string,): Promise<{
  readonly status: number;
  readonly output: string;
}> {
  try {
    /**
     What the command printed, which a landed call leaves in the record.
     */
    const ended = await execFileAsync(SHELL_PATH, ['-c', command,],);
    return {
      status: 0,
      output: ended.stdout,
    };
  }
  catch (error) {
    /**
     The status and output the shell left, when the value the call failed with carries them.
     */
    const { code, stdout, } = error as { readonly code?: unknown; readonly stdout?: unknown };
    return {
      status: ((typeof code) === 'number') ? code : 1,
      output: ((typeof stdout) === 'string') ? stdout : '',
    };
  }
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
