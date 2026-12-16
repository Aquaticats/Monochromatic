/**
 Real Pi session that runs scripted Bash calls against the built guardrail extension.
 
 The session is Pi's own agent loop with its own tool registry,
 loaded through Pi's own resource loader from the package manifest,
 so a denied call is denied where a model would reach it.
 
 @module
 */

import { dirname, } from 'node:path';

import type { AgentSession, } from '@earendil-works/pi-coding-agent';
import type {
  ImageContent,
  TextContent,
  ToolResultMessage,
} from '@earendil-works/pi-ai';
import type { ForeignBorrowed, } from '@monochromatic-dev/ownership-marker-foreign-borrowed/ts';

import {
  commitSubjects,
  hasNoCommit,
} from './pi-runtime-verifier-repository.ts';
import { CLOSING_TEXT, } from './pi-runtime-verifier-scripted-provider.ts';
import {
  ALLOWED_COMMIT_MESSAGE,
  BASH_TOOL_NAME,
  BLOCKED_CALL_TEXT,
  DENIED_COMMIT_MESSAGE,
  DENIED_PATH_ASSIGNMENT_COMMIT_MESSAGE,
  PiGuardrailVerificationError,
  REMEDY_SENTENCE,
  DENIAL_PREFIX,
  disposeSession,
  openGuardedSession,
  type GuardedSessionRequest,
} from './pi-runtime-verifier-guarded-session.ts';




//region Types

/**
 One message Pi reports for the session, as the harness owns it.
 */
type SessionMessage = AgentSession['messages'][number];

/**
 What the real session showed.
 */
type GuardedSessionOutcome = {
  /**
   Summary naming each scripted call and what Pi answered.
   */
  readonly summary: string;
};

//endregion Types

//region Message reads

/**
 Reads every text part of one tool result.
 
 @param message - tool result message
 
 @returns its text content, joined with newlines
 
 @example
 ```typescript
 toolResultText({ content: [{ type: 'text', text: 'done' }] });
 ```
 */
function toolResultText(message: ForeignBorrowed<ToolResultMessage>,): string {
  return message.content
    .flatMap(function textParts(part: ForeignBorrowed<TextContent | ImageContent>,) {
      return part.type === 'text' ? [part.text,] : [];
    },)
    .join('\n',);
}

/**
 Collects the tool results of one session in the order Pi produced them.
 
 @param messages - session messages in order
 
 @returns every tool result message
 
 @example
 ```typescript
 const results = toolResultsOf(session.messages);
 ```
 */
function toolResultsOf(
  messages: readonly ForeignBorrowed<SessionMessage>[],
): readonly ForeignBorrowed<ToolResultMessage>[] {
  return messages.flatMap(function toolResults(message,) {
    return message.role === 'toolResult' ? [message,] : [];
  },);
}

//endregion Message reads



//region Assertions

/**
 Reports one mismatch between what Pi answered and what the guardrail promises.
 
 @param problem - what differed, in plain words
 
 @returns the error to throw
 
 @example
 ```typescript
 throw mismatch(`expected three tool results, Pi produced ${String(count,)}`);
 ```
 */
function mismatch(problem: string,): PiGuardrailVerificationError {
  return new PiGuardrailVerificationError(problem,);
}

/**
 Checks the result of the refused call and returns the text the model read.
 
 @param result - tool result of the denied call
 
 @param label - which denied call this result belongs to, named in a mismatch
 
 @returns the denial text
 
 @throws {@link PiGuardrailVerificationError} when the call was not refused with the remedy
 
 @example
 ```typescript
 const denialText = requireRefusal({ result: deniedResult, label: 'absolute-path commit' });
 ```
 */
function requireRefusal({
  result,
  label,
}: {
  readonly result: ForeignBorrowed<ToolResultMessage>;
  readonly label: string;
},): string {
  if ((result.toolName !== BASH_TOOL_NAME) || (!result.isError)) {
    throw mismatch(
      `the ${label} was not refused: ${JSON.stringify({
        toolName: result.toolName,
        isError: result.isError,
        text: toolResultText(result,),
      },)}`,
    );
  }
  /**
   What the model read as the failure of the refused call.
   */
  const denialText = toolResultText(result,);
  if (!denialText.includes(DENIAL_PREFIX,))
    throw mismatch(`the denial carries no refusal reason: ${denialText}`,);
  if (!denialText.includes(BLOCKED_CALL_TEXT,))
    throw mismatch(`the denial does not say the call was blocked: ${denialText}`,);
  if (!denialText.includes(REMEDY_SENTENCE,)) {
    throw mismatch(
      `the denial does not name the remedy \`${REMEDY_SENTENCE}\`: ${denialText}`,
    );
  }
  return denialText;
}

/**
 Checks the result of the read-only probe and returns its output.
 
 @param result - tool result of the read-only call
 
 @param stagedFileName - staged file the probe must print
 
 @returns the probe's output
 
 @throws {@link PiGuardrailVerificationError} when the probe was refused or printed nothing staged
 
 @example
 ```typescript
 const statusText = requireReadOnlyOutput(readOnlyResult, stagedFileName);
 ```
 */
function requireReadOnlyOutput({
  result,
  stagedFileName,
}: {
  readonly result: ForeignBorrowed<ToolResultMessage>;
  readonly stagedFileName: string;
},): string {
  if (result.isError)
    throw mismatch(`the read-only absolute-path probe was refused: ${toolResultText(result,)}`,);
  /**
   Output of the probe through the real Git binary.
   */
  const readOnlyText = toolResultText(result,);
  if (!readOnlyText.includes(stagedFileName,)) {
    throw mismatch(
      `the read-only probe printed no staged file: ${readOnlyText}`,
    );
  }
  return readOnlyText;
}

//endregion Assertions

//region Verification

/**
 Runs the scripted Bash calls through a real Pi session and checks what the model saw.
 
 @param packageDirectory - built package directory whose manifest names its extension
 
 @param agentDirectory - disposable Pi global directory
 
 @param sessionDirectory - disposable session-file directory
 
 @param repository - throwaway repository the Bash tool runs in
 
 @param realGitPath - absolute path of this host's real Git binary
 
 @returns the verified outcome
 
 @throws when Pi's answers or the repository's state differ from the guardrail's contract
 
 @example
 ```typescript
 await verifyAbsoluteGitGuardAtPiBoundary({ packageDirectory, agentDirectory, sessionDirectory, repository, realGitPath });
 ```
 */
async function verifyAbsoluteGitGuardAtPiBoundary({
  packageDirectory,
  agentDirectory,
  sessionDirectory,
  repository,
  realGitPath,
}: GuardedSessionRequest,): Promise<GuardedSessionOutcome> {
  /**
   Open session under test and its scripted provider.
   */
  const {
    session,
    provider,
  } = await openGuardedSession({
    packageDirectory,
    agentDirectory,
    sessionDirectory,
    repository,
    realGitPath,
  },);
  /**
   Releases the session on every exit path of this verification.
   */
  using _owner = disposeSession(session,);

  await session.prompt('Run the scripted commands.',);
  /**
   Every tool result the real session produced, in the order Pi finished them.
   */
  const results = toolResultsOf(session.messages,);
  if (results.length !== provider.callCount) {
    throw mismatch(
      `expected ${String(provider.callCount,)} tool results, `
        + `Pi produced ${String(results.length,)}`,
    );
  }
  /**
   The refused call, the read-only probe, and the call through the PATH wrapper, in that order.
   */
  const [
    deniedResult,
    readOnlyResult,
    wrapperResult,
    deniedPathAssignmentResult,
  ] = results;
  if ((deniedResult === undefined)
    || (readOnlyResult === undefined)
    || (wrapperResult === undefined)
    || (deniedPathAssignmentResult === undefined))
    throw mismatch('Bash tool results are missing',);

  requireRefusal({
    result: deniedResult,
    label: 'absolute-path commit',
  },);
  requireReadOnlyOutput({
    result: readOnlyResult,
    stagedFileName: repository.stagedFileName,
  },);

  if (await hasNoCommit({ repository, },)) {
    throw mismatch(
      `the repository has no commit after the wrapper commit: ${toolResultText(wrapperResult,)}`,
    );
  }
  /**
   Commit subjects the guarded session left behind.
   */
  const subjects = await commitSubjects({ repository, },);
  if (JSON.stringify(subjects,) !== JSON.stringify([ALLOWED_COMMIT_MESSAGE,],)) {
    throw mismatch(
      `expected one commit named ${JSON.stringify(ALLOWED_COMMIT_MESSAGE,)}, `
        + `found ${JSON.stringify(subjects,)}`,
    );
  }
  requireRefusal({
    result: deniedPathAssignmentResult,
    label: 'PATH-assignment commit',
  },);

  if (provider.responsesLeft() !== 0) {
    throw mismatch(
      `expected every scripted response to be used, ${String(provider.responsesLeft(),)} left`,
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
      `refused ${JSON.stringify(DENIED_COMMIT_MESSAGE,)} through ${realGitPath}`,
      `ran ${JSON.stringify(`${JSON.stringify(realGitPath,)} status --short`)}`,
      `landed ${JSON.stringify(ALLOWED_COMMIT_MESSAGE,)} through the PATH wrapper`,
      `refused ${JSON.stringify(DENIED_PATH_ASSIGNMENT_COMMIT_MESSAGE,)} `
        + `with ${JSON.stringify(dirname(realGitPath,),)} ahead on PATH`,
    ].join('; ',),
  };
}

//endregion Verification

export {
  DENIED_COMMIT_MESSAGE,
  PiGuardrailVerificationError,
} from './pi-runtime-verifier-guarded-session.ts';
export { verifyAbsoluteGitGuardAtPiBoundary, };
export type { GuardedSessionOutcome, };
export type { GuardedSessionRequest, } from './pi-runtime-verifier-guarded-session.ts';
