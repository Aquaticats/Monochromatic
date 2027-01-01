/**
 Exercises the literal-`rm`-path guard through a real Pi session.
 
 The session runs Pi's own agent loop, its `bash`, `write`, `read` and `codemode`
 tools, and the built extension, so a refusal here is a refusal where a model
 meets it. A recorder extension beside the guardrail records every `tool_call`
 the pipeline dispatches, which is how this verification answers what Pi hands an
 extension for a `codemode` call and for the calls a script makes.
 
 @module
 */

import { join, } from 'node:path';

import type { AgentSession, } from '@earendil-works/pi-coding-agent';
import type { ToolResultMessage, } from '@earendil-works/pi-ai';
import type { ForeignBorrowed, } from '@monochromatic-dev/ownership-marker-foreign-borrowed/ts';

import { mismatch, } from './pi-runtime-verifier-literal-rm-error.ts';
import {
  COLLAPSED_SCRIPT_NAME,
  disposeSession,
  LITERAL_SCRIPT_NAME,
  openLiteralRmSession,
  scriptedCalls,
  VIOLATING_SCRIPT_NAME,
  type LiteralRmSessionRequest,
} from './pi-runtime-verifier-literal-rm-session.ts';
import { CLOSING_TEXT, } from './pi-runtime-verifier-scripted-provider.ts';
import {
  recordedToolCalls,
  requireAbsent,
  requireRefusal,
  requireWritten,
  SCRIPT_REJECTION_TEXT,
  toolResultText,
  type RecordedToolCall,
} from './pi-runtime-verifier-literal-rm-checks.ts';



//region Types

/**
 One message Pi reports for the session, as the harness owns it.
 */
type SessionMessage = AgentSession['messages'][number];

/**
 What the real session showed.
 */
type LiteralRmSessionOutcome = {
  /**
   Summary naming each scripted call and what Pi answered.
   */
  readonly summary: string;
  /**
   Every tool call the recorder extension saw, in order.
   */
  readonly recordedCalls: readonly RecordedToolCall[];
};

//endregion Types

//region Verification

/**
 Runs the scripted calls through a real Pi session and checks what the model saw.
 
 @param packageDirectory - built package directory whose manifest names its extension
 
 @param agentDirectory - disposable Pi global directory
 
 @param sessionDirectory - disposable session-file directory
 
 @param workspaceRoot - working directory the session writes its scripts in
 
 @returns the verified outcome and every recorded tool call
 
 @throws {@link LiteralRmVerificationError} when Pi's answers or the workspace differ from the guardrail's contract
 
 @example
 ```typescript
 await verifyLiteralRmGuardAtPiBoundary(request);
 ```
 */
async function verifyLiteralRmGuardAtPiBoundary({
  packageDirectory,
  agentDirectory,
  sessionDirectory,
  workspaceRoot,
}: LiteralRmSessionRequest,): Promise<LiteralRmSessionOutcome> {
  /**
   Open session and the log its recorder extension appends to.
   */
  const {
    session,
    recorderLog,
  } = await openLiteralRmSession({
    packageDirectory,
    agentDirectory,
    sessionDirectory,
    workspaceRoot,
  },);
  /**
   Releases the session on every exit path of this verification.
   */
  using _owner = disposeSession(session,);

  await session.prompt('Run the scripted commands.',);
  /**
   Every tool result the real session produced, in the order Pi finished them.
   */
  const results: ForeignBorrowed<ToolResultMessage>[] = [];
  for (const message of session.messages) {
    if (message.role === 'toolResult')
      results.push(message,);
  }
  /**
   How many results the scripted run asked for.
   */
  const calls = scriptedCalls();
  /**
   How many results the scripted run asked for.
   */
  const expectedCallCount = calls.length;
  if (results.length !== expectedCallCount) {
    throw mismatch(
      `expected ${String(expectedCallCount,)} tool results, Pi produced ${String(results.length,)}`,
    );
  }
  /**
   The Bash, write and code-mode results, in the order the script asked for them.
   */
  const [
    deniedBashResult,
    allowedBashResult,
    deniedFamilyBashResult,
    deniedCollapsedBashResult,
    deniedWriteResult,
    allowedWriteResult,
    deniedCollapsedWriteResult,
    commandFileResult,
    literalCodemodeResult,
    buildingCodemodeResult,
    nestedCodemodeResult,
  ] = results;
  if ((deniedBashResult === undefined)
    || (allowedBashResult === undefined)
    || (deniedFamilyBashResult === undefined)
    || (deniedCollapsedBashResult === undefined)
    || (deniedWriteResult === undefined)
    || (allowedWriteResult === undefined)
    || (deniedCollapsedWriteResult === undefined)
    || (commandFileResult === undefined)
    || (literalCodemodeResult === undefined)
    || (buildingCodemodeResult === undefined)
    || (nestedCodemodeResult === undefined))
    throw mismatch('tool results are missing',);

  requireRefusal({
    result: deniedBashResult,
    label: 'computed-path bash call',
  },);
  if (allowedBashResult.isError) {
    throw mismatch(
      `the literal-path bash call was refused: ${toolResultText(allowedBashResult,)}`,
    );
  }
  requireRefusal({
    result: deniedFamilyBashResult,
    label: 'rmdir call',
  },);
  requireRefusal({
    result: deniedCollapsedBashResult,
    label: 'top-level-folder bash call',
  },);
  requireRefusal({
    result: deniedWriteResult,
    label: 'computed-path write call',
  },);
  requireRefusal({
    result: deniedCollapsedWriteResult,
    label: 'collapsed-target write call',
  },);
  await requireAbsent(join(
    workspaceRoot,
    COLLAPSED_SCRIPT_NAME,
  ),);
  await requireAbsent(join(
    workspaceRoot,
    VIOLATING_SCRIPT_NAME,
  ),);
  await requireWritten(join(
    workspaceRoot,
    LITERAL_SCRIPT_NAME,
  ),);
  if (commandFileResult.isError) {
    throw mismatch(
      `the notes-file write was refused: ${toolResultText(commandFileResult,)}`,
    );
  }
  if (literalCodemodeResult.isError) {
    throw mismatch(
      `the literal-path code-mode script was refused: ${toolResultText(literalCodemodeResult,)}`,
    );
  }
  requireRefusal({
    result: buildingCodemodeResult,
    label: 'code-mode script that builds its command',
  },);
  if (nestedCodemodeResult.isError) {
    throw mismatch(
      `the code-mode script that reads its command from a file was refused: ${
        toolResultText(nestedCodemodeResult,)}`,
    );
  }
  if (!toolResultText(nestedCodemodeResult,)
    .includes(SCRIPT_REJECTION_TEXT,)) {
    throw mismatch(
      `the nested Bash call of the third code-mode script was not refused: ${
        toolResultText(nestedCodemodeResult,)}`,
    );
  }

  /**
   Last assistant text of the run.
   */
  const lastAssistantText = session.getLastAssistantText() ?? '';
  if (!lastAssistantText.includes(CLOSING_TEXT,)) {
    throw mismatch(
      `the run did not end on the scripted closing text: ${JSON.stringify(lastAssistantText,)}`,
    );
  }

  return {
    summary: [
      'refused `rm -rf "$d"` on bash',
      'ran the literal-path bash call',
      'refused the computed-path write and left no file',
      'landed the literal-path write',
      `landed the notes file that holds a deletion no write guard reads`,
      'ran the code-mode script with a literal-path bash call',
      'refused the code-mode script that builds its command',
      'refused the nested bash call of a code-mode script that reads its command from a file',
      'refused `rmdir -p "$d"` on bash',
      'refused `rm -rf /home` on bash as a top-level folder',
      'refused a write of a script that deletes the filesystem root',
    ].join('; ',),
    recordedCalls: await recordedToolCalls(recorderLog,),
  };
}

//endregion Verification

export { callSentence, } from './pi-runtime-verifier-literal-rm-checks.ts';
export { verifyLiteralRmGuardAtPiBoundary, };
export { DELETION_TARGET, } from './pi-runtime-verifier-literal-rm-session.ts';
export { LiteralRmVerificationError, } from './pi-runtime-verifier-literal-rm-error.ts';
export type { LiteralRmSessionOutcome, };
export type { RecordedToolCall, } from './pi-runtime-verifier-literal-rm-checks.ts';
