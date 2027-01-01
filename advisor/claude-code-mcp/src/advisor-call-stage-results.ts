/**
 Result shapes and refusal builders shared by the advisor call execution stages.

 @module
 */

import type { SerializedConversationItem, } from './serialized-conversation-types.ts';
import type {
  AdvisorCallOutcome,
  AdvisorCallRecord,
} from './advisor-call-types.ts';
import {
  cancelledRefusalText,
  deadlineRefusalText,
  exhaustedRefusalText,
} from './advisor-refusal-text.ts';
import { readAdvisorSettings, } from './advisor-settings.ts';
import type { AdvisorSettings, } from './advisor-settings-types.ts';
import { AdvisorSettingsError, } from './advisor-settings-error.ts';
import type { AdvisorUserPathOptions, } from './advisor-user-paths.ts';
import { CallingConversationFinderError, } from './calling-conversation-error.ts';
import type {
  CallingConversationFinderErrorKind,
  FindCallingConversationOptions,
  FoundCallingConversation,
} from './calling-conversation-types.ts';
import { findCallingConversation, } from './find-calling-conversation.ts';
import {
  failedAttemptsReason,
  NO_FALLBACK_REASON,
} from './advisor-ledger-record.ts';
import type {
  AdvisorReviewerErrorKind,
  ReviewerAttempt,
} from './reviewer-types.ts';

//region Types

/**
 Outcome of reading the settings file: validated settings or its invalid message.
 */
export type SettingsReadOutcome =
  | Readonly<{
    /**
     The settings file was usable.
     */
    readonly kind: 'ok';
    /**
     Settings with defaults applied.
     */
    readonly settings: AdvisorSettings;
  }>
    | Readonly<{
    /**
     The settings file raised an AdvisorSettingsError.
     */
      readonly kind: 'invalid';
    /**
     Plain message naming the file, key and valid values.
     */
      readonly message: string;
    }>;

/**
 Outcome of finding the calling conversation: the location or the refusal fields.
 */
export type FindConversationOutcome =
  | Readonly<{
    /**
     The calling conversation was located.
     */
    readonly kind: 'found';
    /**
     Located transcript file, end record and how it was traced.
     */
    readonly found: FoundCallingConversation;
  }>
    | Readonly<{
    /**
     The finder refused to trace the call to a file.
     */
      readonly kind: 'not-found';
    /**
     Finder refusal kind.
     */
      readonly errorKind: CallingConversationFinderErrorKind;
    /**
     Finder refusal message naming what was looked for and where.
     */
      readonly errorMessage: string;
    }>;

//endregion Types

//region Helpers

/**
 Read settings and keep only the expected invalid-settings failure as a value.

 @param pathOptions - home and environment for the settings path

 @returns settings, or the settings error message the file raised

 @example
 ```ts
 await readSettingsOutcome(pathOptions);
 ```
 */
export async function readSettingsOutcome(
  pathOptions: AdvisorUserPathOptions,
): Promise<SettingsReadOutcome> {
  try {
    return {
      kind: 'ok',
      settings: await readAdvisorSettings(pathOptions,),
    };
  }
  catch (error: unknown) {
    if (error instanceof AdvisorSettingsError) {
      return {
        kind: 'invalid',
        message: error.message,
      };
    }
    throw error;
  }
}

/**
 Find the calling conversation and keep only the expected finder refusal as a value.

 @param options - finder inputs

 @returns found conversation or the finder refusal kind and message

 @example
 ```ts
 await findConversationOutcome(finderOptions);
 ```
 */
export async function findConversationOutcome(
  options: FindCallingConversationOptions,
): Promise<FindConversationOutcome> {
  try {
    return {
      kind: 'found',
      found: await findCallingConversation(options,),
    };
  }
  catch (error: unknown) {
    if (error instanceof CallingConversationFinderError) {
      return {
        kind: 'not-found',
        errorKind: error.kind,
        errorMessage: error.message,
      };
    }
    throw error;
  }
}

/**
 Build a refusal record with zero serialized bytes and no attempts by default.

 @param outcome - how the call ended

 @param text - plain text the calling model sees

 @param serializedTextBytes - full serialized text size, defaulting to zero

 @param attempts - attempts made, defaulting to none

 @param fallbackReason - why earlier models did not answer, when any failed

 @returns refusal record ready for the ledger and the tool result

 @example
 ```ts
 refusalRecord({ outcome: 'disabled', text: '...' });
 ```
 */
export function refusalRecord(
  {
    outcome,
    text,
    serializedTextBytes = 0,
    attempts = [],
    fallbackReason,
  }: {
    readonly outcome: AdvisorCallOutcome;
    readonly text: string;
    readonly serializedTextBytes?: number;
    readonly attempts?: readonly ReviewerAttempt[];
    readonly fallbackReason?: string;
  },
): AdvisorCallRecord {
  return {
    outcome,
    text,
    isError: true,
    serializedTextBytes,
    attempts,
    ...(fallbackReason === undefined ? {} : { fallbackReason, }),
  };
}

/**
 Sum the characters of every serialized item before any cut.

 @param items - serialized conversation items

 @returns total character count of all item texts

 @example
 ```ts
 totalItemChars(serialized.items);
 ```
 */
export function totalItemChars(items: readonly SerializedConversationItem[],): number {
  return items.reduce(
    function addItemChars(
      total: number,
      item: SerializedConversationItem,
    ): number {
      /**
       Text characters this item contributes.
       */
      const { text, } = item;
      return total + text.length;
    },
    0,
  );
}

/**
 Build the refusal record for an exhausted, timed-out or cancelled reviewer error.

 @param errorKind - reviewer whole-call failure kind

 @param errorMessage - reviewer failure message naming the stopped attempts

 @param attempts - every reviewer attempt made during the call

 @param deadlineMs - call deadline in milliseconds

 @param serializedTextBytes - full serialized text size in UTF-8 bytes

 @returns refusal record with outcome matching the error kind

 @example
 ```ts
 reviewerErrorRecord({ errorKind: 'exhausted', errorMessage: message, attempts, deadlineMs, serializedTextBytes });
 ```
 */
export function reviewerErrorRecord(
  {
    errorKind,
    errorMessage,
    attempts,
    deadlineMs,
    serializedTextBytes,
  }: {
    readonly errorKind: AdvisorReviewerErrorKind;
    readonly errorMessage: string;
    readonly attempts: readonly ReviewerAttempt[];
    readonly deadlineMs: number;
    readonly serializedTextBytes: number;
  },
): AdvisorCallRecord {
  if (errorKind === 'cancelled') {
    return refusalRecord({
      outcome: 'cancelled',
      text: cancelledRefusalText(),
      serializedTextBytes,
      attempts,
    },);
  }
  /**
   Plain reason the failed attempts did not answer.
   */
  const fallbackReason = failedAttemptsReason(attempts,);
  if (errorKind === 'deadline') {
    return refusalRecord({
      outcome: 'reviewer-deadline',
      text: deadlineRefusalText({
        deadlineMs,
        reviewerMessage: errorMessage,
      },),
      serializedTextBytes,
      attempts,
      ...(fallbackReason === NO_FALLBACK_REASON ? {} : { fallbackReason, }),
    },);
  }
  return refusalRecord({
    outcome: 'reviewer-exhausted',
    text: exhaustedRefusalText(errorMessage,),
    serializedTextBytes,
    attempts,
    ...(fallbackReason === NO_FALLBACK_REASON ? {} : { fallbackReason, }),
  },);
}

//endregion Helpers
