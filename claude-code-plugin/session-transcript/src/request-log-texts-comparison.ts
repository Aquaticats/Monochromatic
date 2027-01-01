/**
 Comparison of request thinking, model text, user- and system-role texts, and
 returned texts the request does not hold.
 
 @module
 */

import { includedInEach, } from '@monochromatic-dev/find-many-included-strings-core/ts';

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
  MIN_ASSEMBLED_PART_CHARS,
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
   Request texts as they are compared, each without one outer wrapper.
   */
  const wantedTexts = requestContextTexts.map(function stripped(contextText,): Readonly<{
    role: RequestContextText['role'];
    wanted: string;
  }> {
    return {
      role: contextText.role,
      wanted: stripSystemReminderWrapper({ text: contextText.text, },),
    };
  },);
  /**
   Texts that equal no returned text. Only these are looked for in and between
   the returned texts, all of them at once: asking about each in turn read every
   returned text once for each, the square of the session when the two sides
   disagree.
   */
  const unequal = wantedTexts
    .map(function textOf({ wanted, },): string {
      return wanted;
    },)
    .filter(function equalsNone(wanted,): boolean {
      return !parserTextSet.has(wanted,);
    },);
  /**
   Unequal texts that stand inside one of the returned texts.
   */
  const insideParserText = new Set(
    includedInEach({
      needles: unequal,
      texts: (unequal.length === 0) ? [] : parserTexts,
    },)
      .flatMap(function asList(held,): readonly string[] {
        return [...held,];
      },),
  );
  /**
   Returned texts long enough to be a part of an assembled one, asked about only
   when some request text equals none.
   */
  const longParserTexts = (unequal.length === 0)
    ? []
    : parserTexts.filter(function longEnough(parserText,): boolean {
      return parserText.length >= MIN_ASSEMBLED_PART_CHARS;
    },);
  /**
   Those of them each unequal text holds, in the order of the unequal texts.
   */
  const partsHeld = includedInEach({
    needles: longParserTexts,
    texts: unequal,
  },);
  /**
   The same by the text that holds them.
   */
  const partsByText = new Map(unequal.map(function withParts(
    wanted,
    index,
  ): readonly [
    string,
    ReadonlySet<string>,
  ] {
    return [
      wanted,
      partsHeld[index] ?? new Set<string>(),
    ];
  },),);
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
  for (const {
    role,
    wanted,
  } of wantedTexts) {
    if (parserTextSet.has(wanted,)) {
      counts.equal += 1;
      continue;
    }
    if (isAssembledFromParserTexts({
      text: wanted,
      parserTexts: [...partsByText.get(wanted,) ?? [],],
    },)) {
      counts.assembled += 1;
      continue;
    }
    if (insideParserText.has(wanted,)) {
      counts.inside += 1;
      continue;
    }
    counts.missing += 1;
    if (role === 'user') counts.missingUser += 1;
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
   Returned texts the request does not send whole, each with the forms it may
   stand in the request in.
   */
  const unsent = messages.flatMap(function unsentOf(message,): readonly {
    readonly message: ConversationMessage;
    readonly forms: readonly string[];
  }[] {
    if (message.kind === 'model-thinking')
      return [];
    /**
     Returned message text, when it carries one.
     */
    const text = messageTextOf({ message, },);
    if (text.length === 0)
      return [];
    /**
     Returned text without one outer system-reminder wrapper.
     */
    const stripped = stripSystemReminderWrapper({ text, },);
    /**
     The text and, when stripping leaves something else, its stripped form.
     */
    const forms = ((stripped.length > 0) && (stripped !== text)) ? [
      text,
      stripped,
    ] : [text,];
    return forms.some(function isSentWhole(form,): boolean {
      return wholeRequestTexts.has(form,);
    },)
      ? []
      : [{
        message,
        forms,
      },];
  },);
  /**
   Forms that stand anywhere in the request, found in one reading of it: a
   search for each in turn read the whole request once for each returned text
   the two sides disagree on.
   */
  const [inRequest = new Set<string>(),] = includedInEach({
    needles: unsent.flatMap(function formsOf({ forms, },): readonly string[] {
      return forms;
    },),
    texts: [requestCorpus,],
  },);
  /**
   Extra texts counted by message kind.
   */
  const byKind: Record<string, number> = {};
  /**
   Total extra texts found.
   */
  const state = { total: 0, };
  for (const {
    message,
    forms,
  } of unsent) {
    if (forms.some(function standsInRequest(form,): boolean {
      return inRequest.has(form,);
    },)) {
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
