/**
 Executing every stage of one advisor tool call: checks, conversation lookup,
 serialization, reviewer calls with size retries, and outcome records.

 @module
 */

import { caughtValueText, } from '@monochromatic-dev/caught-value-core/ts';
import { tagged, } from '@monochromatic-dev/logger-core/ts';

import type {
  AdvisorCallRecord,
  RunAdvisorCallOptions,
} from './advisor-call-types.ts';
import {
  findConversationOutcome,
  readSettingsOutcome,
  refusalRecord,
  reviewerErrorRecord,
} from './advisor-call-stage-results.ts';
import {
  nonBlankText,
  userPathOptionsOf,
  NOT_A_NON_BLANK_STRING,
} from './advisor-call-values.ts';
import { reviewFoundConversation, } from './advisor-conversation-review-stage.ts';
import {
  conversationRefusalText,
  disabledRefusalText,
  missingSessionIdRefusalText,
  missingToolCallIdRefusalText,
  recursionRefusalText,
  settingsRefusalText,
  unexpectedFailureText,
} from './advisor-refusal-text.ts';
import {
  advisorSettingsFilePath,
} from './advisor-user-paths.ts';
import { diagnosticLogger, } from './diagnostic-logger.ts';
import { AdvisorReviewerError, } from './reviewer-error.ts';
import { ADVISOR_REVIEWER_MARKER_VARIABLE, } from './reviewer-environment.ts';
import type { ReviewerAttempt, } from './reviewer-types.ts';

//region Call execution

/**
 Run every stage of one advisor call, catching expected refusals and unexpected
 failures into one record.

 @param options - call inputs

 @returns outcome record the ledger and tool result read

 @example
 ```ts
 await executeAdvisorCall(options);
 ```
 */
export async function executeAdvisorCall(
  options: RunAdvisorCallOptions,
): Promise<AdvisorCallRecord> {
  /**
   Logger tagged for one advisor call's stages.
   */
  const l = tagged({
    tag: executeAdvisorCall.name,
    l: diagnosticLogger,
  },);
  /**
   Environment holding Claude Code's session variables.
   */
  const { environment, } = options;
  /**
   Path options for settings and the call ledger.
   */
  const pathOptions = userPathOptionsOf({
    ...(options.home === undefined ? {} : { home: options.home, }),
    environment,
  },);
  /**
   Settings file path named in disabled refusals.
   */
  const settingsPath = advisorSettingsFilePath(pathOptions,);
  /**
   Calling session id from the environment, or the absent sentinel.
   */
  const sessionId = nonBlankText(environment.CLAUDE_CODE_SESSION_ID,);
  /**
   Raw tool-call id value from request metadata.
   */
  const rawToolCallId = options.requestMeta?.['claudecode/toolUseId'];
  /**
   Tool-call id narrowed to non-blank text, or the absent sentinel.
   */
  const toolUseId = nonBlankText(rawToolCallId,);
  /**
   Reviewer attempts collected across every size retry, for the ledger.
   */
  const attempts: ReviewerAttempt[] = [];
  /**
   Serialized bytes recorded once the full conversation text is built.
   */
  const measured = { serializedTextBytes: 0, };
  try {
    l.debug(`call from session ${sessionId === NOT_A_NON_BLANK_STRING ? '(missing)' : sessionId} tool call ${toolUseId === NOT_A_NON_BLANK_STRING ? '(missing)' : toolUseId}`,);
    if (environment[ADVISOR_REVIEWER_MARKER_VARIABLE] !== undefined) {
      l.warn('refused call made from inside an advisor reviewer run',);
      return refusalRecord({
        outcome: 'recursion-refused',
        text: recursionRefusalText(ADVISOR_REVIEWER_MARKER_VARIABLE,),
      },);
    }
    /**
     Settings read outcome carrying either settings or the invalid message.
     */
    const settingsOutcome = await readSettingsOutcome(pathOptions,);
    if (settingsOutcome.kind === 'invalid') {
      l.warn(`refused call: invalid settings: ${settingsOutcome.message}`,);
      return refusalRecord({
        outcome: 'settings-invalid',
        text: settingsRefusalText(settingsOutcome.message,),
      },);
    }
    /**
     Validated settings with defaults applied.
     */
    const { settings, } = settingsOutcome;
    if (!settings.enabled) {
      l.warn(`refused call: advisor disabled in ${settingsPath}`,);
      return refusalRecord({
        outcome: 'disabled',
        text: disabledRefusalText(settingsPath,),
      },);
    }
    if (sessionId === NOT_A_NON_BLANK_STRING) {
      l.warn('refused call: CLAUDE_CODE_SESSION_ID is missing or blank',);
      return refusalRecord({
        outcome: 'missing-call-metadata',
        text: missingSessionIdRefusalText(),
      },);
    }
    if (toolUseId === NOT_A_NON_BLANK_STRING) {
      l.warn('refused call: request metadata carries no non-empty claudecode/toolUseId',);
      return refusalRecord({
        outcome: 'missing-call-metadata',
        text: missingToolCallIdRefusalText(),
      },);
    }
    /**
     Configured project folder from CLAUDE_PROJECT_DIR, or the absent sentinel.
     */
    const configuredProjectFolder = nonBlankText(environment.CLAUDE_PROJECT_DIR,);
    /**
     Caller project folder from CLAUDE_PROJECT_DIR or the server working folder.
     */
    const projectFolder = configuredProjectFolder === NOT_A_NON_BLANK_STRING
      ? options.cwd
      : configuredProjectFolder;
    /**
     Finder outcome carrying the found conversation or its refusal fields.
     */
    const findOutcome = await findConversationOutcome({
      sessionId,
      projectFolder,
      toolUseId,
      ...(options.question === undefined ? {} : { question: options.question, }),
      ...(options.home === undefined ? {} : { homeFolder: options.home, }),
      ...(options.serverStartedAtMs === undefined
        ? {}
        : { serverStartedAtMs: options.serverStartedAtMs, }),
    },);
    if (findOutcome.kind === 'not-found') {
      l.warn(`refused call: no calling conversation found (${findOutcome.errorKind})`,);
      return refusalRecord({
        outcome: 'conversation-not-found',
        text: conversationRefusalText({
          kind: findOutcome.errorKind,
          finderMessage: findOutcome.errorMessage,
        },),
      },);
    }
    return await reviewFoundConversation({
      found: findOutcome.found,
      options,
      projectFolder,
      settings,
      attempts,
      measured,
    },);
  }
  catch (error: unknown) {
    if (error instanceof AdvisorReviewerError) {
      l.warn(`advisor reviewer ended with ${error.kind}: ${error.message}`,);
      return reviewerErrorRecord({
        errorKind: error.kind,
        errorMessage: error.message,
        attempts: [...attempts,],
        deadlineMs: options.deadlineMs,
        serializedTextBytes: measured.serializedTextBytes,
      },);
    }
    /**
     Caught failure text for the plain refusal.
     */
    const failureText = caughtValueText(error,);
    l.error(`advisor call failed: ${failureText}`,);
    return refusalRecord({
      outcome: 'error',
      text: unexpectedFailureText(failureText,),
      serializedTextBytes: measured.serializedTextBytes,
      attempts: [...attempts,],
    },);
  }
}

//endregion Call execution
