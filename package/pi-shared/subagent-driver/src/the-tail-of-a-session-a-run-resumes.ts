/**
 What a session file holds up to its last whole entry: the part of a killed run's conversation a next run can start from.

 A process may be killed between any two instructions, so a session file a killed run leaves can end in the middle of a turn:

 - a line the writer had not finished, which is no record at all, and which Pi skips when it reads a session
   (`@earendil-works/pi-coding-agent` 1.8.0, `dist/core/session-manager.js:93`);
 - or a whole assistant message that asked for a tool whose result no entry answers. Pi keeps that message and puts it in the
   transcript it builds (`sessionEntryToContextMessages`, `dist/core/session-manager.js:160`), and nothing in Pi repairs it, so the
   continued run would meet a transcript that ends with a call nothing answered.

 Both are left behind by this module, which cuts the copy at the last whole entry and says what it cut. Nothing of the file the run
 was given is changed: the cut lands on the copy the run masks the session into.

 @module
 */

import { isRecord, } from './read-pi-fields.ts';
import { wholeLinesOf, } from './whole-lines-of-a-feed.ts';

//region Constants

/**
 The byte that ends a record of a session.
 */
const LINE_FEED = '\n';

/**
 The part of an assistant message's content that names a tool call.
 */
const TOOL_CALL_PART = 'toolCall';

//endregion Constants

//region What was left behind

/**
 What cutting a session at its last whole entry left behind.
 */
export type DroppedFromASessionTail = {
  /**
   How many whole assistant messages were cut because a tool call of theirs has no result.
   */
  readonly openMessages: number;

  /**
   How many tool calls those messages asked for.
   */
  readonly openToolCalls: number;

  /**
   How many lines were cut because the writer had not finished them, or because they are no record.
   */
  readonly unfinishedLines: number;
};

/**
 What stands of a session, and what was left behind when the file ended mid-turn.
 */
export type SessionTail = {
  readonly text: string;

  /**
   What the cut left behind, or nothing when the file ended on a whole entry.
   */
  readonly dropped?: DroppedFromASessionTail;
};

//endregion What was left behind

//region Reading one entry

/**
 Reads one line of a session as the entry it holds, or nothing when the line is no record.

 @param line - one line of a session, without its line feed

 @returns the entry, or nothing to say the line is no record

 @example
 ```ts
 const entry = entryIn('{"type":"message","message":{"role":"user","content":"hi"}}',);
 ```
 */
function entryIn(line: string,): Record<string, unknown> | undefined {
  try {
    /**
     What the line holds.
     */
    const parsed: unknown = JSON.parse(line,);
    return isRecord(parsed,) ? parsed : undefined;
  }
  catch {
    // A line no reader can parse is a record the writer had not finished, or one that was damaged: no entry either way.
    return undefined;
  }
}

/**
 Reads the tool calls one entry asks for, which is nothing for every entry that is not an assistant message asking for one.

 @param entry - one session entry

 @returns the identifiers of the calls it asks for

 @example
 ```ts
 const ids = toolCallsIn(entry);
 ```
 */
function toolCallsIn(entry: Record<string, unknown>,): readonly string[] {
  if (entry.type !== 'message') {
    return [];
  }
  /**
   The message the entry carries.
   */
  const message = isRecord(entry.message,) ? entry.message : {};
  if (message.role !== 'assistant') {
    return [];
  }
  /**
   The parts of the message.
   */
  const parts = Array.isArray(message.content) ? message.content : [];
  return parts
    .filter(function isAToolCall(part,) {
      return isRecord(part,) && (part.type === TOOL_CALL_PART);
    },)
    .flatMap(function idOf(part,) {
      return (typeof part.id === 'string') ? [part.id,] : [];
    },);
}

//endregion Reading one entry

//region Cutting the tail

/**
 Says how many of something one line of a sentence names.

 @param count - how many there are

 @param one - the word for one of them

 @param many - the word for more than one

 @returns the count and its word

 @example
 ```ts
 const said = countedOf({ count: 2, one: 'line', many: 'lines', },);
 ```
 */
function countedOf({
  count,
  one,
  many,
}: {
  readonly count: number;
  readonly one: string;
  readonly many: string;
},): string {
  return `${String(count,)} ${(count === 1) ? one : many}`;
}

/**
 Cuts a session file at its last whole entry: no line a writer had not finished, and no assistant message whose calls nothing
 answers.

 @param shown - the session file's text, as it was read

 @returns the text that stands, and what was left behind when anything was

 @example
 ```ts
 const tail = wholeSessionTailOf({ shown: '{"type":"message"}\n{"type":"mess', },);
 ```
 */
export function wholeSessionTailOf({ shown, }: { readonly shown: string },): SessionTail {
  /**
   Every line the writer finished, in order.
   */
  const lines = wholeLinesOf({ shown, },);
  /**
   Whether the text ends inside a line the writer had not finished, which `wholeLinesOf` leaves out.
   */
  const unfinishedLast = shown.endsWith(LINE_FEED,) ? 0 : Number(shown !== '');
  /**
   The entries those lines hold, and nothing for a line that is no record.
   */
  const entries = lines.map(entryIn,);
  /**
   How many entries are still standing, counted from the end of the file.
   */
  let kept = entries.length;
  /**
   The calls the cut messages asked for.
   */
  const openCalls: string[] = [];
  /**
   How many assistant messages were cut.
   */
  let openMessages = 0;
  /**
   How many lines were cut because they are no record: the one the writer had not finished, and any whole line no reader can parse.
   */
  let unfinished = unfinishedLast;
  while (kept > 0) {
    /**
     The last entry still standing.
     */
    const last = entries[kept - 1];
    if (last === undefined) {
      unfinished += 1;
      kept -= 1;
      continue;
    }
    /**
     The calls that entry asks for, which nothing after it answers, because nothing after it stands.
     */
    const calls = toolCallsIn(last,);
    if (calls.length === 0) {
      break;
    }
    openCalls.push(...calls,);
    openMessages += 1;
    kept -= 1;
  }
  /**
   The text that stands, which is every line kept, each with its own line feed.
   */
  const text = lines.slice(0, kept,)
    .map(function withLineFeed(line,) {
      return `${line}${LINE_FEED}`;
    },)
    .join('',);
  if ((unfinished === 0) && (openMessages === 0)) {
    return { text, };
  }
  return {
    text,
    dropped: {
      openMessages,
      openToolCalls: openCalls.length,
      unfinishedLines: unfinished,
    },
  };
}

/**
 Says what a cut session left behind, in the one line a run's feed carries.

 @param dropped - what the cut left behind

 @returns the sentence

 @example
 ```ts
 const said = droppedTextOf({ dropped: { openMessages: 1, openToolCalls: 2, unfinishedLines: 0 }, },);
 ```
 */
export function droppedTextOf({ dropped, }: { readonly dropped: DroppedFromASessionTail },): string {
  /**
   Every shape the cut left behind, as its own clause.
   */
  const clauses = [
    ...((dropped.openMessages === 0) ? [] : [
      `${countedOf({
        count: dropped.openMessages,
        one: 'assistant message',
        many: 'assistant messages',
      },)} asking for ${countedOf({
        count: dropped.openToolCalls,
        one: 'tool call',
        many: 'tool calls',
      },)} no result answered`,
    ]),
    ...((dropped.unfinishedLines === 0) ? [] : [
      `${countedOf({
        count: dropped.unfinishedLines,
        one: 'line',
        many: 'lines',
      },)} the writer had not finished`,
    ]),
  ];
  return `the session file ended mid-turn, so the copy Pi resumes starts after its last whole entry and leaves out ${
    clauses.join(' and ',)
  }`;
}

//endregion Cutting the tail
