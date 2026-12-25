/**
 Text matching helpers shared by the request-log comparison: reminder-wrapper
 stripping, exact multiset matching, assembly from separate returned texts,
 and line-by-line membership in text returned beside a tool result.
 
 @module
 */

import { includedInEach, } from '@monochromatic-dev/find-many-included-strings-core/ts';

/**
 Shortest parser text piece that may stand as one part of an assembled text.

 Shorter pieces are common boilerplate that could falsely cover a missing
 request text piece by piece.
 */
const MIN_ASSEMBLED_PART_CHARS = 20;

/**
 Shortest request line that must be explained by returned event or notice text.

 Shorter lines are envelope framing and record status lines that may differ
 between the record text and the event text sent in its place.
 */
const MIN_SUBSTANTIVE_LINE_CHARS = 30;

/**
 Opening tag of the system-reminder wrapper a request text may carry.
 */
const SYSTEM_REMINDER_OPEN = '<system-reminder>';

/**
 Closing tag of the system-reminder wrapper a request text may carry.
 */
const SYSTEM_REMINDER_CLOSE = '</system-reminder>';

/**
 Start of the attribute the harness stamps on an event each time it delivers it.

 Its value differs between the event text a session record holds and the same
 event in a request, so texts are compared with the attribute removed.
 */
const EVENT_NONCE_ATTRIBUTE_OPEN = ' nonce="';

/**
 Start of the opening tag that frames one delivered event.

 A queued notice is recorded without this frame, so the text after the tag on
 its line is looked for when the whole line is not found.
 */
const EVENT_TAG_OPEN = '<event ';

/**
 Removes a leading system-reminder tag and the whitespace after it.

 @param text - text to strip

 @returns text without one leading wrapper tag
 */
function stripLeadingReminder({ text, }: {
  readonly text: string;
},): string {
  if (!text.startsWith(SYSTEM_REMINDER_OPEN,)) return text;
  return text.slice(SYSTEM_REMINDER_OPEN.length,)
    .trimStart();
}

/**
 Removes a trailing system-reminder tag and the whitespace before it.

 @param text - text to strip

 @returns text without one trailing wrapper tag
 */
function stripTrailingReminder({ text, }: {
  readonly text: string;
},): string {
  /**
   Text without trailing whitespace, where a closing tag ends.
   */
  const trimmedEnd = text.trimEnd();
  if (!trimmedEnd.endsWith(SYSTEM_REMINDER_CLOSE,)) return text;
  return trimmedEnd.slice(
    0,
    -SYSTEM_REMINDER_CLOSE.length,
  )
    .trimEnd();
}

/**
 Removes the outer `<system-reminder>` wrapper a request text may carry.

 @param text - request or layer text to normalize

 @returns text without one outer wrapper

 @example
 ```ts
 stripSystemReminderWrapper({ text: '<system-reminder>inner</system-reminder>' }); // 'inner'
 ```
 */
function stripSystemReminderWrapper({ text, }: {
  readonly text: string;
},): string {
  return stripTrailingReminder({ text: stripLeadingReminder({ text, },), },);
}

/**
 Counts wanted texts that have an exact match among available texts, with
 multiplicity.

 @param wanted - texts the request sends

 @param available - texts the layer returns

 @returns number of wanted texts matched by an available text

 @example
 ```ts
 countExactTextMatches({ wanted: ['a'], available: ['a', 'b'] }); // 1
 ```
 */
function countExactTextMatches({
  wanted,
  available,
}: {
  readonly wanted: readonly string[];
  readonly available: readonly string[];
}): number {
  /**
   Remaining counts of each available text.
   */
  const counts = new Map<string, number>();
  for (const text of available) {
    counts.set(
      text,
      (counts.get(text,) ?? 0) + 1,
    );
  }
  /**
   Wanted texts found and consumed.
   */
  const state = { matched: 0, };
  for (const text of wanted) {
    /**
     Remaining count of this text among available texts.
     */
    const count = counts.get(text,) ?? 0;
    if (count === 0) continue;
    state.matched += 1;
    counts.set(
      text,
      count - 1,
    );
  }
  return state.matched;
}

/**
 Reports whether one request text can be formed from several returned texts.

 Returned pieces of meaningful length that occur inside the request text are
 removed longest first; the request counts as assembled when only whitespace
 remains.
 
 @param text - request text to assemble
 
 @param parserTexts - texts the layer returned, already stripped
 
 @returns whether the request text is the returned pieces joined

 @example
 ```ts
 isAssembledFromParserTexts({ text: 'one\ntwo', parserTexts: ['one', 'two'] });
 ```
 */
function isAssembledFromParserTexts({
  text,
  parserTexts,
}: {
  readonly text: string;
  readonly parserTexts: readonly string[];
}): boolean {
  /**
   Distinct returned pieces that occur inside the request text.
   */
  const pieces = [...new Set(parserTexts.filter(function isUsefulPiece(piece,) {
    return (piece.length >= MIN_ASSEMBLED_PART_CHARS) && text.includes(piece,);
  },),),].toSorted(function longestFirst(
    left,
    right,
  ) {
    return (right.length - left.length) || left.localeCompare(right,);
  },);
  if (pieces.length === 0) return false;
  /**
   Request text with matched pieces removed.
   */
  const state = {
    remainder: text,
    removed: false,
  };
  for (const piece of pieces) {
    while (state.remainder
      .includes(piece,)) {
      /**
       Offset of the next occurrence of this piece in the remainder.
       */
      const at = state.remainder
        .indexOf(piece,);
      state.remainder = `${state.remainder
        .slice(
        0,
        at,
      )}${state.remainder
        .slice(at + piece.length,)}`;
      state.removed = true;
    }
  }
  return state.removed && (state.remainder
    .trim()
    .length
    === 0);
}

/**
 Splits text into lines on LF or CRLF without a regular expression.

 @param text - text to split

 @returns lines without their line endings

 @example
 ```ts
 linesOf({ text: 'one\r\ntwo' }); // ['one', 'two']
 ```
 */
function linesOf({ text, }: {
  readonly text: string;
},): readonly string[] {
  return text.split('\n',)
    .map(function withoutCarriageReturn(line,) {
      return line.endsWith('\r',) ? line.slice(
        0,
        -1,
      ) : line;
    },);
}

/**
 Removes the nonce attribute from every event tag of a text.

 The harness stamps a nonce on an event each time it delivers it,
 so one event carries one value in a session record and another in a request.

 @param text - event text from a request or from a returned message

 @returns text with every nonce attribute removed

 @example
 ```ts
 withoutEventNonces({ text: '<event nonce="a" kind="repl-eval">' });
 ```
 */
function withoutEventNonces({ text, }: {
  readonly text: string;
},): string {
  /**
   The text before the first nonce attribute, then the text after each attribute opener.
   */
  const [
    beforeFirst = '',
    ...afterOpeners
  ] = text.split(EVENT_NONCE_ATTRIBUTE_OPEN,);
  /**
   Each later piece without its attribute's value and closing quote.
   */
  const withoutValues = afterOpeners.map(function dropValue(piece,) {
    /**
     Offset of the quote that closes this attribute's value.
     */
    const close = piece.indexOf('"',);
    return (close === (-1))
      ? `${EVENT_NONCE_ATTRIBUTE_OPEN}${piece}`
      : piece.slice(close + 1,);
  },);
  return `${beforeFirst}${withoutValues.join('',)}`;
}

/**
 Splits text into the lines a returned event or notice must explain.

 Empty lines and generated `<system>` lines are skipped. Lines at or above the
 substantive length are checked first; shorter non-empty lines are checked only
 when the text has no substantive line.
 
 @param text - request result text to explain

 @returns lines to look for among returned texts

 @example
 ```ts
 linesToExplain({ text: 'short\nlong enough to be substantive event text' });
 ```
 */
function linesToExplain({ text, }: {
  readonly text: string;
},): readonly string[] {
  /**
   Non-empty trimmed lines other than generated system lines.
   */
  const lines = linesOf({ text: withoutEventNonces({ text, },), },)
    .map(function trimLine(line,) {
      return line.trim();
    },)
    .filter(function isRelevantLine(line,) {
      return (line.length > 0) && (!line.startsWith('<system>',));
    },);
  /**
   Lines long enough to be substantive event or notice text.
   */
  const substantive = lines.filter(function isSubstantive(line,) {
    return line.length >= MIN_SUBSTANTIVE_LINE_CHARS;
  },);
  return (substantive.length > 0) ? substantive : lines;
}

/**
 What may stand in returned text for one request line: the line, and for a line
 that opens an event the text after the tag, which a queued notice holds without
 its event frame.

 @param line - trimmed request line

 @returns the line, then its text after an event's opening tag when it has one

 @example
 ```ts
 formsOfLine({ line: '<event kind="x">done' }); // the line, then 'done'
 ```
 */
function formsOfLine({ line, }: {
  readonly line: string;
},): readonly string[] {
  if (!line.startsWith(EVENT_TAG_OPEN,)) return [line,];
  /**
   Offset of the end of the event's opening tag.
   */
  const tagEnd = line.indexOf('>',);
  return (tagEnd === (-1))
    ? [line,]
    : [
      line,
      line.slice(tagEnd + 1,)
        .trim(),
    ];
}

/**
 Reports, for each request result text, whether every one of its lines appears
 in returned text.

 The lines of every text that no returned line equals are looked for together:
 a search for each through all returned text took the square of the session
 when the two sides disagree.

 @param texts - request result texts to explain

 @param returnedLines - trimmed lines split from returned texts

 @param returnedText - all returned texts joined

 @returns one answer for each text, in order: whether all its relevant lines
 are found, false for a text with no relevant line

 @example
 ```ts
 resultTextsWhoseLinesAreHeld({ texts: [text], returnedLines, returnedText });
 ```
 */
function resultTextsWhoseLinesAreHeld({
  texts,
  returnedLines,
  returnedText,
}: {
  readonly texts: readonly string[];
  readonly returnedLines: ReadonlySet<string>;
  readonly returnedText: string;
}): readonly boolean[] {
  /**
   Lines that must be explained by returned event or notice text, by text.
   */
  const linesOfTexts = texts.map(function toExplain(text,) {
    return linesToExplain({ text, },);
  },);
  /**
   What may stand anywhere in the returned text for the lines no returned line
   equals, found in one reading of it.
   */
  const [inReturned = new Set<string>(),] = includedInEach({
    needles: linesOfTexts.flat()
      .filter(function equalsNone(line,) {
        return !returnedLines.has(line,);
      },)
      .flatMap(function forms(line,) {
        return formsOfLine({ line, },);
      },),
    texts: [returnedText,],
  },);
  /**
   Whether one request line stands in returned text in any of its forms.

   @param line - trimmed request line

   @returns whether it is held
   */
  function isHeld(line: string,): boolean {
    return returnedLines.has(line,)
      || formsOfLine({ line, },)
        .some(function formHeld(form,) {
          return (form.length === 0) || returnedLines.has(form,)
            || inReturned.has(form,);
        },);
  }
  return linesOfTexts.map(function allHeld(lines,) {
    return (lines.length > 0) && lines.every(isHeld,);
  },);
}

/**
 Builds the searchable text and line set from returned strings.

 @param returnedStrings - message texts and attached event envelopes

 @returns joined text and trimmed lines for membership checks

 @example
 ```ts
 const index = returnedTextIndex({ returnedStrings: ['event line one', 'event line two'] });
 ```
 */
function returnedTextIndex({ returnedStrings, }: {
  readonly returnedStrings: readonly string[];
}): Readonly<{
  readonly returnedText: string;
  readonly returnedLines: ReadonlySet<string>;
}> {
  /**
   Trimmed non-empty lines of all returned strings.
   */
  const lines = new Set<string>();
  /**
   Returned strings with the nonce attribute of every event tag removed.
   */
  const comparable = returnedStrings.map(function withoutNonces(text,) {
    return withoutEventNonces({ text, },);
  },);
  for (const text of comparable) {
    for (const line of linesOf({ text, },)) {
      /**
       Trimmed line text.
       */
      const trimmed = line.trim();
      if (trimmed.length > 0) lines.add(trimmed,);
    }
  }
  return {
    returnedText: comparable.join('\n',),
    returnedLines: lines,
  };
}

export {
  MIN_ASSEMBLED_PART_CHARS,
  MIN_SUBSTANTIVE_LINE_CHARS,
  countExactTextMatches,
  isAssembledFromParserTexts,
  linesOf,
  resultTextsWhoseLinesAreHeld,
  returnedTextIndex,
  stripSystemReminderWrapper,
};
