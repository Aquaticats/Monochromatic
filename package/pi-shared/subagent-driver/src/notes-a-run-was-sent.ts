/**
 What a run's feed says of every steering note it was sent, and which notes still stand in its inbox unlooked at.

 The driver writes one `inbox` line for each note it looked at, in `src/watch-pi-run.ts`: the entry's name, how it was sent, whether
 Pi took it, why not when it did not, and a preview of the text. A session that steers a round must read that line, because a note Pi
 kept aside is a note the round never acted on, and the session's own scratch helper did this check by hand (`gh issue view 6370`,
 "inbox-note delivery and its check"). The line's fields are the ones that writer puts there, so a field this module cannot read is
 left out rather than printed as `undefined`.

 @module
 */

import { isRecord, } from './read-pi-fields.ts';
import { wholeLinesOf, } from './whole-lines-of-a-feed.ts';

/**
 The kind of feed line a steering note's delivery is written as.
 */
const INBOX_RECORD_KIND = 'inbox';

/**
 The millisecond a feed line's own time is counted from, which the driver writes as `t`.
 */
export const MILLISECONDS_PER_FEED_SECOND = 1_000;

/**
 The character that begins a name the driver reads only after it is renamed, which is no waiting note.
 */
const KEPT_NAME_LEAD = '.';

/**
 One steering note as the feed records it.
 */
export type SentNote = {
  /**
   The entry's name in the inbox.
   */
  readonly file: string;

  /**
   Whether Pi took the note, as the feed's own line says.
   */
  readonly taken: boolean;

  /**
   How the driver sent it: `steer` for a turn Pi was in, `prompt` for a resting agent.
   */
  readonly sentAs?: string;

  /**
   Why Pi did not take it, when it did not.
   */
  readonly problem?: string;

  /**
   The head of the note the driver kept.
   */
  readonly preview?: string;

  /**
   Milliseconds after the run started, as the feed's own line says it.
   */
  readonly milliseconds?: number;
};

/**
 One line of a feed, read as the record it does or does not hold.
 */
type ReadRecord =
  | {
    readonly kind: 'a-record';

    /**
     The fields the line holds.
     */
    readonly record: Record<string, unknown>;
  }
    | {
      readonly kind: 'no-record';
    };

/**
 Reads one line of a feed as the record it holds.

 A line no tool of this package wrote is no record, and a reader that threw on it would print no note after it: the package's own
 reading of a summary leaves out what it cannot read the same way.

 @param line - one whole line of the feed

 @returns the record the line holds, or the answer that it holds none

 @example
 ```ts
 const held = recordIn({ line: '{"kind":"inbox"}' },);
 ```
 */
function recordIn({ line, }: { readonly line: string },): ReadRecord {
  try {
    /**
     The line as JSON parsed it.
     */
    const parsed: unknown = JSON.parse(line,);
    return isRecord(parsed,) ? {
      kind: 'a-record',
      record: parsed,
    } : { kind: 'no-record', };
  }
  catch (error) {
    // A line another tool left is no record, and a reader that threw here would print no note after it.
    if (!(error instanceof SyntaxError)) {
      throw error;
    }
    return { kind: 'no-record', };
  }
}

/**
 Reads the notes a run's feed records.

 @param shown - feed's text as it was read, whose last line may be one the writer has not finished

 @returns one entry per note the driver looked at, in the feed's own order

 @example
 ```ts
 const notes = notesInFeed({ shown: '{"t":1,"kind":"inbox","file":"a","success":true}\n' },);
 ```
 */
export function notesInFeed({ shown, }: { readonly shown: string },): readonly SentNote[] {
  return wholeLinesOf({ shown, },)
    .flatMap(function noteOf(line,) {
      if (line === '') {
        return [];
      }
      /**
       The feed's own record of one event, which a line another tool left is not.
       */
      const held = recordIn({ line, },);
      if (held.kind === 'no-record') {
        return [];
      }
      /**
       The fields the line holds.
       */
      const { record } = held;
      if (record.kind !== INBOX_RECORD_KIND) {
        return [];
      }
      return [{
        file: (typeof record.file) === 'string' ? record.file : '(no name)',
        taken: record.success === true,
        ...((typeof record.sentAs) === 'string' ? { sentAs: record.sentAs, } : {}),
        ...((typeof record.error) === 'string' ? { problem: record.error, } : {}),
        ...((typeof record.preview) === 'string' ? { preview: record.preview, } : {}),
        ...((typeof record.t) === 'number' ? { milliseconds: record.t, } : {}),
      },];
    },);
}

/**
 Reads the notes still standing in an inbox that the feed has no line for yet.

 @param entries - the inbox's entries

 @param sent - every note the feed records

 @returns the entries the driver has not looked at, which is what a note published a moment ago reads as

 @example
 ```ts
 const waiting = waitingNotesOf({ entries: ['a','.b'], sent: [] },);
 ```
 */
export function waitingNotesOf({
  entries,
  sent,
}: {
  readonly entries: readonly string[];
  readonly sent: readonly SentNote[];
},): readonly string[] {
  return entries.filter(function isWaiting(entry,) {
    return (!entry.startsWith(KEPT_NAME_LEAD,))
      && (!sent.some(function wasLookedAt(note,) {
        return note.file === entry;
      },));
  },);
}

/**
 Reads the line one sent note prints.

 @param note - the note as the feed records it

 @returns the line, which says whether Pi took it and how the driver sent it

 @example
 ```ts
 const line = sentNoteLineOf({ file: 'a', taken: true, sentAs: 'steer', milliseconds: 12_000 },);
 ```
 */
export function sentNoteLineOf(note: SentNote,): string {
  /**
   How long after the run started the driver looked at the note, when the feed says.
   */
  const after = (note.milliseconds === undefined)
    ? ''
    : ` after ${String(Math.round(note.milliseconds / MILLISECONDS_PER_FEED_SECOND,),)} s`;
  if (note.taken) {
    return `TAKEN: ${note.file} as ${note.sentAs ?? 'no form the feed names'}${after}`;
  }
  return `KEPT: ${note.file} is not taken${after}${((note.problem === undefined) ? '' : `: ${note.problem}`)}`;
}

/**
 Reads the line one note still standing in an inbox prints.

 @param file - the entry's name

 @returns the line

 @example
 ```ts
 const line = waitingNoteLineOf('a-note.txt');
 ```
 */
export function waitingNoteLineOf(file: string,): string {
  return `WAITING: ${file} stands in the inbox and the feed holds no line for it yet`;
}
