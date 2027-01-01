/**
 Plain refusal and failure text the calling model sees, each naming what
 happened and every valid way to fix it.

 @module
 */

import type { CallingConversationFinderErrorKind, } from './calling-conversation-types.ts';

//region Constants

/**
 Milliseconds in one second, used when naming a deadline in plain words.
 */
const MS_PER_SECOND = 1_000;

//endregion Constants

//region Public API

/**
 Refusal for a call made from inside an advisor reviewer run.

 @param markerVariable - recursion marker variable found in the environment

 @returns plain refusal naming the marker and how to call correctly

 @example
 ```ts
 recursionRefusalText('MONOCHROMATIC_DEV_ADVISOR_REVIEWER_RUN');
 ```
 */
export function recursionRefusalText(markerVariable: string,): string {
  return `The advisor refused this call because it came from inside an advisor reviewer run: the server environment carries ${markerVariable}. The reviewer has no advisor tool and must not call itself; call the advisor tool from the main Claude Code conversation instead.`;
}

/**
 Refusal for a settings file the server cannot use.

 @param settingsMessage - settings failure message naming the file, key and valid values

 @returns plain refusal naming the fault and the fix

 @example
 ```ts
 settingsRefusalText(error.message);
 ```
 */
export function settingsRefusalText(settingsMessage: string,): string {
  return `The advisor settings file could not be used: ${settingsMessage}. Fix that settings file and call the tool again.`;
}

/**
 Refusal for the owner's settings turning the advisor off.

 @param settingsPath - settings file path holding `enabled: false`

 @returns plain refusal naming the file and how to enable the tool

 @example
 ```ts
 disabledRefusalText('/home/owner/.config/monochromatic-dev/advisor/claude-code.jsonc');
 ```
 */
export function disabledRefusalText(settingsPath: string,): string {
  return `The advisor tool is turned off in ${settingsPath} (enabled is false). Set "enabled" to true in that file, or remove the file to use the defaults, then call the tool again.`;
}

/**
 Refusal when the calling session id is absent from the server environment.

 @returns plain refusal naming the variable and the fix

 @example
 ```ts
 missingSessionIdRefusalText();
 ```
 */
export function missingSessionIdRefusalText(): string {
  return 'The advisor could not tell which Claude Code conversation made this call because CLAUDE_CODE_SESSION_ID is missing or blank in the server environment. Claude Code sets that variable when it starts the server; call the tool from a normal Claude Code session.';
}

/**
 Refusal when the request metadata carries no tool-call id.

 @returns plain refusal naming the metadata key and the fix

 @example
 ```ts
 missingToolCallIdRefusalText();
 ```
 */
export function missingToolCallIdRefusalText(): string {
  return 'The advisor could not tell which tool call to review because the request metadata has no non-empty claudecode/toolUseId field. Claude Code sends that field with every tool call; call the tool from Claude Code rather than sending the request by hand.';
}

/**
 Refusal for a calling conversation that cannot be traced to a session file.

 @param kind - finder refusal kind

 @param finderMessage - finder refusal message naming what was looked for and where

 @returns plain refusal naming the finder's answer and the fix

 @example
 ```ts
 conversationRefusalText({ kind: error.kind, finderMessage: error.message });
 ```
 */
export function conversationRefusalText(
  {
    kind,
    finderMessage,
  }: {
    readonly kind: CallingConversationFinderErrorKind;
    readonly finderMessage: string;
  },
): string {
  if (kind === 'session-folder-unreadable') {
    return `${finderMessage} Check that the Claude Code projects folder under the home folder is readable by this account, then call the tool again.`;
  }
  if ((kind === 'script-call-ambiguous') || (kind === 'script-call-record-not-found')) {
    return finderMessage;
  }
  if (kind === 'call-record-not-found') {
    return `${finderMessage} Check that Claude Code saves this session to disk (a session started with --no-session-persistence keeps no file) and that the call record has been written, then call the tool again.`;
  }
  return `${finderMessage} Check that Claude Code saves this session to disk (a session started with --no-session-persistence keeps no file) and that CLAUDE_PROJECT_DIR names this project folder, then call the tool again.`;
}

/**
 Refusal when no whole-message cut can shorten the conversation enough.

 @param reason - why the next whole-message cut could not be made

 @returns plain refusal with the fix

 @example
 ```ts
 inputTooLargeRefusalText('leaving out whole messages cannot make it fit');
 ```
 */
export function inputTooLargeRefusalText(reason: string,): string {
  return `The conversation is too large for the reviewer even after whole messages were left out of the middle (${reason}). Start a new conversation or shorten large tool results, then call the tool again.`;
}

/**
 Refusal when the reviewer ran out of its deadline.

 @param deadlineMs - deadline duration in milliseconds

 @param reviewerMessage - reviewer error message naming the stopped attempt

 @returns plain refusal naming the deadline and the fix

 @example
 ```ts
 deadlineRefusalText({ deadlineMs: 600_000, reviewerMessage: error.message });
 ```
 */
export function deadlineRefusalText(
  {
    deadlineMs,
    reviewerMessage,
  }: {
    readonly deadlineMs: number;
    readonly reviewerMessage: string;
  },
): string {
  return `The advisor review did not finish before its deadline of ${String(Math.round(deadlineMs / MS_PER_SECOND,),)} seconds: ${reviewerMessage}. Try again, or start a new conversation if this conversation is very long.`;
}

/**
 Refusal when every configured reviewer model failed.

 @param reviewerMessage - reviewer error message naming every attempt and its failure reason

 @returns plain refusal naming the failures and the fix

 @example
 ```ts
 exhaustedRefusalText(error.message);
 ```
 */
export function exhaustedRefusalText(reviewerMessage: string,): string {
  return `The advisor could not get a review because no reviewer model answered: ${reviewerMessage}. Check the "reviewerModels" list in the advisor settings file and that the Claude Code login works, then call the tool again.`;
}

/**
 Refusal for a cancelled call; its reply is withheld by the MCP transport.

 @returns plain statement that the reviewer process was stopped

 @example
 ```ts
 cancelledRefusalText();
 ```
 */
export function cancelledRefusalText(): string {
  return 'The advisor call was cancelled, and its reviewer process was stopped.';
}

/**
 Refusal for an unexpected failure during a call.

 @param failureText - caught failure text

 @returns plain refusal naming the failure and the fix

 @example
 ```ts
 unexpectedFailureText('permission denied');
 ```
 */
export function unexpectedFailureText(failureText: string,): string {
  return `The advisor could not complete this call: ${failureText}. Check that the Claude Code session file is readable and the claude executable is installed, then call the tool again.`;
}

//endregion Public API
