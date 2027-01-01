/**
 The guardrail's answer, with the note before heavy work for a shell call it lets through.

 The note refuses nothing: an answer that carries it has no permission decision,
 so the call goes on as it would without the hook.

 @module
 */

import {
  guardrailHandler,
  type GuardrailOutput,
} from '@monochromatic-dev/claude-code-plugin-source/handler/guardrail';
import {
  noteBeforeHeavyWork,
  NO_NOTE,
} from '@monochromatic-dev/pi-plugin-guardrail/ts/heavy-work-note.ts';

//region Handler

/**
 Judges one tool call, and tells the agent where else heavy work can run when the computer is loaded.

 Only a shell call (`Bash` or `PowerShell`) the guardrail lets through gets the note:
 starting a subagent, reading and editing never do.

 @param event - `PreToolUse` event of Claude Code

 @returns the guardrail's answer, with the note as context for the agent where there is one

 @example
 ```ts
 await guardrailWithHeavyWorkNote(event);
 ```
 */
async function guardrailWithHeavyWorkNote(
  event: Parameters<typeof guardrailHandler>[0],
): Promise<GuardrailOutput> {
  /**
   The guardrail's own answer.
   */
  const answer = await guardrailHandler(event,);
  if ((answer.hookSpecificOutput !== undefined)
    || ((event.tool_name !== 'Bash') && (event.tool_name !== 'PowerShell')))
    return answer;
  /**
   Command line of the call; absent when the input carries none.
   */
  const command = 'command' in event.tool_input
    ? event.tool_input
      .command
    : undefined;
  if ((typeof command) !== 'string')
    return answer;
  /**
   Note of the command, if it is heavy and the computer loaded.
   */
  const note = await noteBeforeHeavyWork({
    command,
    cwd: event.cwd,
  },);
  return (note === NO_NOTE)
    ? answer
    : {
      hookSpecificOutput: {
        hookEventName: 'PreToolUse',
        additionalContext: note,
      },
    };
}

//endregion Handler

export { guardrailWithHeavyWorkNote, };
