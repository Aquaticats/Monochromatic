/**
 Comparison of request thinking, model text, user- and system-role texts, and
 returned texts the request does not hold.
 
 @module
 */

import type {
  RequestContextText,
} from './api-request-blocks.ts';
import type { ConversationMessage, } from './conversation-types.ts';
import type {
  ContextTextsComparison,
  DisagreementKind,
  ExtraTextsComparison,
  ModelTextComparison,
  ThinkingComparison,
} from './request-log-comparison-types.ts';
import {
  countExactTextMatches,
  isAssembledFromParserTexts,
  stripSystemReminderWrapper,
} from './request-log-text-matching.ts';
import { messageTextOf, } from './request-log-tool-results-comparison.ts';

/**
 Result of comparing thinking and model texts.
 */
type ComparedThinkingAndModelTexts = Readonly<{
  /**
   Thinking counts.
   */
  readonly thinking: ThinkingComparison;
  /**
   Model text counts.
   */
  readonly modelText: ModelTextComparison;
  /**
   Disagreement kinds met.
   */
  readonly disagreementKinds: readonly DisagreementKind[];
}>;

/**
 Result of comparing user- and system-role texts.
 */
type ComparedContextTexts = Readonly<{
  /**
   Context text counts.
   */
  readonly report: ContextTextsComparison;
  /**
   Disagreement kinds met.
   */
  readonly disagreementKinds: readonly DisagreementKind[];
}>;

/**
 Result of comparing returned texts the request does not hold.
 */
type ComparedExtraTexts = Readonly<{
  /**
   Extra text counts by kind.
   */
  readonly report: ExtraTextsComparison;
  /**
   Disagreement kinds met.
   */
  readonly disagreementKinds: readonly DisagreementKind[];
}>;

/**
 Compares request thinking and model texts with returned messages.

 @param requestThinkingTexts - thinking texts the request sent

 @param requestModelTexts - assistant visible texts the request sent

 @param messages - messages the conversation layer returned

 @returns thinking and model text counts with disagreement kinds

 @example
 ```ts
 const compared = compareThinkingAndModelTexts({ requestThinkingTexts, requestModelTexts, messages });
 ```
 */
function compareThinkingAndModelTexts({
  requestThinkingTexts,
  requestModelTexts,
  messages,
}: {
  readonly requestThinkingTexts: readonly string[];
  readonly requestModelTexts: readonly string[];
  readonly messages: readonly ConversationMessage[];
}): ComparedThinkingAndModelTexts {
  /**
   Returned thinking texts in returned order.
   */
  const parserThinkingTexts = messages
    .filter(function isThinking(message,) {
      return message.kind === 'model-thinking';
    },)
    .map(function textOf(message: Extract<ConversationMessage, { readonly kind: 'model-thinking'; }>,) {
      return message.text;
    },);
  /**
   Returned model texts in returned order.
   */
  const parserModelTexts = messages
    .filter(function isModelText(message,) {
      return message.kind === 'model-text';
    },)
    .map(function textOf(message: Extract<ConversationMessage, { readonly kind: 'model-text'; }>,) {
      return message.text;
    },);
  /**
   Exact request thinking matches.
   */
  const exactThinking = countExactTextMatches({
    wanted: requestThinkingTexts,
    available: parserThinkingTexts,
  },);
  /**
   Exact request model text matches.
   */
  const exactModelTexts = countExactTextMatches({
    wanted: requestModelTexts,
    available: parserModelTexts,
  },);
  /**
   Disagreement kinds met by thinking and model texts.
   */
  const disagreementKinds: DisagreementKind[] = [];
  if ((requestThinkingTexts.length !== parserThinkingTexts.length)
    || (exactThinking !== requestThinkingTexts.length)) {
    disagreementKinds.push('thinking-mismatch',);
  }
  if ((requestModelTexts.length !== parserModelTexts.length)
    || (exactModelTexts !== requestModelTexts.length)) {
    disagreementKinds.push('model-text-mismatch',);
  }
  return {
    thinking: {
      inRequest: requestThinkingTexts.length,
      inParser: parserThinkingTexts.length,
      exactInParser: exactThinking,
    },
    modelText: {
      inRequest: requestModelTexts.length,
      inParser: parserModelTexts.length,
      exactInParser: exactModelTexts,
    },
    disagreementKinds,
  };
}

/**
 Collects the stripped non-empty texts returned by the layer.

 @param messages - messages the conversation layer returned

 @returns stripped returned texts in message order
 */
function strippedParserTextsOf({ messages, }: {
  readonly messages: readonly ConversationMessage[];
},): readonly string[] {
  /**
   Stripped non-empty texts collected in message order.
   */
  const texts: string[] = [];
  for (const message of messages) {
    /**
     Text the message carries, when any.
     */
    const text = messageTextOf({ message, },);
    if (text.length === 0) continue;
    /**
     Text without one outer system-reminder wrapper.
     */
    const stripped = stripSystemReminderWrapper({ text, },);
    if (stripped.length > 0) texts.push(stripped,);
  }
  return texts;
}

/**
 Compares texts the request sent in the user and system roles with returned texts.

 @param requestContextTexts - role-tagged request context texts

 @param messages - messages the conversation layer returned

 @returns counts of found, assembled and missing texts with disagreement kinds

 @example
 ```ts
 const compared = compareContextTexts({ requestContextTexts, messages });
 ```
 */
function compareContextTexts({
  requestContextTexts,
  messages,
}: {
  readonly requestContextTexts: readonly RequestContextText[];
  readonly messages: readonly ConversationMessage[];
}): ComparedContextTexts {
  /**
   Returned texts after wrapper stripping.
   */
  const parserTexts = strippedParserTextsOf({ messages, },);
  /**
   Set of returned texts for exact lookup.
   */
  const parserTextSet = new Set(parserTexts,);
  /**
   Mutable counts collected into the report.
   */
  const counts = {
    equal: 0,
    inside: 0,
    assembled: 0,
    missing: 0,
    missingUser: 0,
    missingSystem: 0,
  };
  for (const contextText of requestContextTexts) {
    /**
     Request text without one outer system-reminder wrapper.
     */
    const wanted = stripSystemReminderWrapper({ text: contextText.text, },);
    if (parserTextSet.has(wanted,)) {
      counts.equal += 1;
      continue;
    }
    if (isAssembledFromParserTexts({
      text: wanted,
      parserTexts,
    },)) {
      counts.assembled += 1;
      continue;
    }
    if (parserTexts.some(function containsWanted(parserText,) {
      return parserText.includes(wanted,);
    },)) {
      counts.inside += 1;
      continue;
    }
    counts.missing += 1;
    if (contextText.role === 'user') counts.missingUser += 1;
    else counts.missingSystem += 1;
  }
  /**
   Disagreement kinds met by context texts.
   */
  const disagreementKinds: DisagreementKind[] = [];
  if (counts.missing > 0) disagreementKinds.push('context-text-missing',);
  return {
    report: {
      inRequest: requestContextTexts.length,
      found: counts.equal + counts.inside,
      equalToAParserText: counts.equal,
      insideAParserText: counts.inside,
      assembled: counts.assembled,
      missing: counts.missing,
      missingByRole: {
        user: counts.missingUser,
        system: counts.missingSystem,
      },
    },
    disagreementKinds,
  };
}

/**
 Builds the kind label of one returned message for extra-text counts.

 @param message - returned message

 @returns stable kind name, with attachment type when the message names one
 */
function extraTextKindOf({ message, }: {
  readonly message: ConversationMessage;
},): string {
  /**
   Message viewed as a record to read its optional attachment type.
   */
  const record: Readonly<Record<string, unknown>> = { ...message, };
  /**
   Attachment type the message names, when it carries one.
   */
  const {attachmentType} = record;
  if (((typeof attachmentType) === 'string') && (attachmentType.length > 0)) {
    return `${message.kind}/${attachmentType}`;
  }
  return message.kind;
}

/**
 Compares returned non-thinking texts against every text the request holds.

 @param requestTextCorpus - texts the request sent

 @param messages - messages the conversation layer returned

 @returns extra text counts by kind with disagreement kinds

 @example
 ```ts
 const compared = compareExtraTexts({ requestTextCorpus, messages });
 ```
 */
function compareExtraTexts({
  requestTextCorpus,
  messages,
}: {
  readonly requestTextCorpus: readonly string[];
  readonly messages: readonly ConversationMessage[];
}): ComparedExtraTexts {
  /**
   Request texts and their stripped forms.
   */
  const requestTexts = requestTextCorpus
    .flatMap(function textsOf(text,) {
      /**
       Request text without one outer system-reminder wrapper.
       */
      const stripped = stripSystemReminderWrapper({ text, },);
      return (stripped === text) ? [text,] : [
        text,
        stripped,
      ];
    },);
  /**
   The same texts to look a whole text up in. Most returned texts stand in the
   request exactly, and searching the joined text for each of those would take
   the square of the session.
   */
  const wholeRequestTexts = new Set(requestTexts,);
  /**
   The texts joined, for a returned text that is only part of one.
   */
  const requestCorpus = requestTexts.join('\0',);
  /**
   Extra texts counted by message kind.
   */
  const byKind: Record<string, number> = {};
  /**
   Total extra texts found.
   */
  const state = { total: 0, };
  for (const message of messages) {
    if (message.kind === 'model-thinking') continue;
    /**
     Returned message text, when it carries one.
     */
    const text = messageTextOf({ message, },);
    if (text.length === 0) continue;
    /**
     Returned text without one outer system-reminder wrapper.
     */
    const stripped = stripSystemReminderWrapper({ text, },);
    /**
     Whether the text, or its stripped form, is one of the request's texts.
     */
    const whole = wholeRequestTexts.has(text,)
      || ((stripped.length > 0) && wholeRequestTexts.has(stripped,));
    if (whole
      || requestCorpus.includes(text,)
      || ((stripped.length > 0) && requestCorpus.includes(stripped,))) {
      continue;
    }
    state.total += 1;
    /**
     Kind label this extra text is counted under.
     */
    const kind = extraTextKindOf({ message, },);
    byKind[kind] = (byKind[kind] ?? 0) + 1;
  }
  /**
   Disagreement kinds met by extra texts.
   */
  const disagreementKinds: DisagreementKind[] = [];
  if (state.total > 0) disagreementKinds.push('extra-text',);
  return {
    report: {
      total: state.total,
      byKind,
    },
    disagreementKinds,
  };
}

export type {
  ComparedContextTexts,
  ComparedExtraTexts,
  ComparedThinkingAndModelTexts,
};

export {
  compareContextTexts,
  compareExtraTexts,
  compareThinkingAndModelTexts,
};
