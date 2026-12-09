/**
 What a session file holds up to its last whole entry: the part of a killed run's conversation a next run can start from.

 A process may be killed between any two instructions, so a session file a killed run leaves can end in the middle of a turn:

 - a line the writer had not finished, which is no record at all, and which Pi skips when it reads a session
   (`@earendil-works/pi-coding-agent` 1.8.0, `dist/core/session-manager.js:93`);
 - or a whole assistant message that asked for a tool whose result no entry answers. Pi keeps that message and puts it in the
   transcript it builds (`sessionEntryToContextMessages`, `dist/core/session-manager.js:166`).

 This module cuts both shapes, and that is this package's choice rather than a need: the request builder of `pi-ai` 1.8.0 repairs the
 second one by itself, inserting a result reading "No result provided" for every call nothing answered, at the next user message and
 at the end of the conversation, and skipping an errored or aborted assistant message whole
 (`@earendil-works/pi-ai`, `dist/api/transform-messages.js:138-210`, the words at `:155` and the skip at `:178`; the installed
 copy sits beside `pi-coding-agent` in the package store, which `readlink -f` on this package's `pi-coding-agent` folder names).

 What the cut buys is a transcript Pi hands the provider that ends on a whole turn by this package's own decision, so the continued
 agent makes that step again rather than being told, by a result no tool of this machine produced, that no result came; and it buys
 that from this package's side alone, whatever a later Pi does with such a turn. What it costs is that message's text and the calls
 it asked for, which the continued conversation does not see. Nothing is lost from the record: the session file the run was given is
 left exactly as it was, and the run's own feed says what the cut took.

 @module
 */

import {
  fieldsOf,
  isRecord,
  recordsIn,
} from './read-pi-fields.ts';
import type { PiRecord, } from './driver-types.ts';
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

/**
 One line of a session, as the entry it holds or as the fact that it is no record.
 */
type ALineOfASession =
  | { readonly entry: PiRecord }
    | { readonly noRecord: true };

//endregion What was left behind

//region Reading one entry

/**
 Reads one line of a session as the entry it holds, or as the fact that it is no record.

 Only a line that is no JSON at all is no record: a line that parses and holds no object is one this package cannot read as an
 entry, and that is no reason to cut a conversation.

 @param line - one line of a session, without its line feed

 @returns the entry, or the fact that the line is no record

 @throws the error a read of JSON gives that is no `SyntaxError`, which is no line this module may pass over

 @example
 ```ts
 const entry = lineOf({ line: '{"type":"message"}', },);
 ```
 */
function lineOf({ line, }: { readonly line: string },): ALineOfASession {
  try {
    /**
     What the line holds.
     */
    const parsed: unknown = JSON.parse(line,);
    return isRecord(parsed,) ? { entry: parsed, } : { noRecord: true, };
  }
  catch (error) {
    // A line the writer had not finished is no JSON, and that is the only failure a reader of a session may pass over: anything
    // else is a fault of this module's own reading and is thrown on.
    if (!(error instanceof SyntaxError)) {
      throw error;
    }
    return { noRecord: true, };
  }
}

/**
 Reads the tool calls one entry asks for, which is nothing for every entry that is not an assistant message asking for one.

 @param entry - one session entry

 @returns the identifiers of the calls it asks for

 @example
 ```ts
 const ids = toolCallsIn({ type: 'message', message: { role: 'assistant', content: [], }, },);
 ```
 */
function toolCallsIn(entry: PiRecord,): readonly string[] {
  if (entry.type !== 'message') {
    return [];
  }
  /**
   The message the entry carries.
   */
  const message = fieldsOf(entry.message,);
  if (message.role !== 'assistant') {
    return [];
  }
  return recordsIn(message.content,)
    .filter(function isAToolCall(part,) {
      return part.type === TOOL_CALL_PART;
    },)
    .flatMap(function idOf(part,) {
      return ((typeof part.id) === 'string') ? [part.id,] : [];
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
 How many entries stand, counted back from the end of a session, and what cutting the rest left behind.
 */
type CutOfASession = {
  /**
   How many lines of the session stand, counted from its start.
   */
  readonly standingLines: number;

  /**
   How many assistant messages were cut because a tool call of theirs has no result.
   */
  readonly openMessages: number;

  /**
   How many calls those messages asked for.
   */
  readonly openToolCalls: number;

  /**
   How many lines were cut because they are no record.
   */
  readonly noRecordLines: number;

  /**
   Whether a line that stands was reached, which ends the reading of the tail.
   */
  readonly stopped: boolean;
};

/**
 Counts the lines of a session that stand, walking back from its end to the last whole entry.

 The walk is one pass over the lines, from the end, and it stops at the first line that stands whole: nothing before that can change
 what the cut took.

 @param lines - every line the writer finished, as the entry it holds or as the fact that it is no record

 @returns how many lines stand, and what the cut took

 @example
 ```ts
 const cut = cutAtTheFirstWholeEntry({ lines: [{ entry: { type: 'message', }, },], });
 ```
 */
function cutAtTheFirstWholeEntry({ lines, }: { readonly lines: readonly ALineOfASession[] },): CutOfASession {
  /**
   What the walk back from the end has found so far, which is one object rather than a root binding so every line is read the same
   way and the answer is the object itself.
   */
  const found: {
    openMessages: number;
    openToolCalls: number;
    noRecordLines: number;
    stopped: boolean;
  } = {
    openMessages: 0,
    openToolCalls: 0,
    noRecordLines: 0,
    stopped: false,
  };
  for (let at = lines.length - 1; at >= 0; at -= 1) {
    /**
     The line being read, which is there: the loop runs over the lines of the session alone.
     */
    const line = lines[at];
    if (line === undefined) {
      continue;
    }
    if (found.stopped) {
      break;
    }
    if ('noRecord' in line) {
      found.noRecordLines += 1;
      continue;
    }
    /**
     The calls that entry asks for, which nothing after it answers, because nothing after it stands.
     */
    const calls = toolCallsIn(line.entry,);
    if (calls.length === 0) {
      found.stopped = true;
      continue;
    }
    found.openMessages += 1;
    found.openToolCalls += calls.length;
  }
  /**
   How many lines stand, counted from the start: every line less the ones the cut took.
   */
  const standingLines = lines.length
    - found.noRecordLines
    - found.openMessages;
  return {
    standingLines,
    openMessages: found.openMessages,
    openToolCalls: found.openToolCalls,
    noRecordLines: found.noRecordLines,
    stopped: found.stopped,
  };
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
   What walks back from the end found.
   */
  const cut = cutAtTheFirstWholeEntry({ lines: lines.map(function entryOf(line,) {
    return lineOf({ line, },);
  },), },);
  /**
   Whether the text ends inside a line the writer had not finished, which `wholeLinesOf` leaves out.
   */
  const unfinishedLast = shown.endsWith(LINE_FEED,) || (shown === '') ? 0 : 1;
  /**
   Every line that was cut because it is no record.
   */
  const unfinishedLines = cut.noRecordLines + unfinishedLast;
  /**
   The lines that stand, which are the ones the cut left.
   */
  const kept = lines.slice(
    0,
    cut.standingLines,
  );
  /**
   The text that stands, which is every line kept with its own line feed.
   */
  const text = kept
    .map(function withLineFeed(line,) {
      return `${line}${LINE_FEED}`;
    },)
    .join('',);
  if ((unfinishedLines === 0) && (cut.openMessages === 0)) {
    return { text, };
  }
  return {
    text,
    dropped: {
      openMessages: cut.openMessages,
      openToolCalls: cut.openToolCalls,
      unfinishedLines,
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
   What the cut took of the turn the kill landed in.
   */
  const messages = countedOf({
    count: dropped.openMessages,
    one: 'assistant message',
    many: 'assistant messages',
  },);
  /**
   The calls those messages asked for.
   */
  const calls = countedOf({
    count: dropped.openToolCalls,
    one: 'tool call',
    many: 'tool calls',
  },);
  /**
   The lines the writer had not finished.
   */
  const lines = countedOf({
    count: dropped.unfinishedLines,
    one: 'line',
    many: 'lines',
  },);
  /**
   Every shape the cut left behind, as its own clause.
   */
  const clauses = [
    ...((dropped.openMessages === 0) ? [] : [`${messages} asking for ${calls} no result answered`,]),
    ...((dropped.unfinishedLines === 0) ? [] : [`${lines} the writer had not finished`,]),
  ];
  return `the session file ended mid-turn, so the copy Pi resumes starts after its last whole entry and leaves out ${
    clauses.join(' and ',)
  }`;
}

//endregion Cutting the tail
