// The readers a language-server lifetime check applies to the application's log, written as cursor scans.
// What: the text of a record without the colour escapes it carries, the level a record states, whether the text
// reports its own shutdown as a failure, and which of the three record shapes a healthy server prints it is: a
// standard error line, the end of a standard error, and a moot error answer, which is one of the two answers the
// application's relabelling keeps (src/logging/relabel.rs).
// Why: the application colours every record for a terminal, so a lifetime check that reads a record's level or the
// shape helix-lsp wrote would read the escape instead of the field when the escape is left in place, and it accepts
// a run only when no record states ERROR.

import { holdsIgnoringAsciiCase } from './ascii-case-fold.ts';

/**
 The ASCII_ZERO value used by this script.
 */
const ASCII_ZERO = 0x30;
/**
 The ASCII_NINE value used by this script.
 */
const ASCII_NINE = 0x39;
/**
 The ASCII_SEMICOLON value used by this script.
 */
const ASCII_SEMICOLON = 0x3B;
/**
 The CODE_TAB value used by this script.
 */
const CODE_TAB = 0x00_09;
/**
 The CODE_CARRIAGE_RETURN value used by this script.
 */
const CODE_CARRIAGE_RETURN = 0x00_0D;
/**
 The CODE_SPACE value used by this script.
 */
const CODE_SPACE = 0x00_20;
/**
 The CODE_NO_BREAK_SPACE value used by this script.
 */
const CODE_NO_BREAK_SPACE = 0x00_A0;
/**
 The CODE_OGHAM_SPACE value used by this script.
 */
const CODE_OGHAM_SPACE = 0x16_80;
/**
 The CODE_EN_QUAD value used by this script.
 */
const CODE_EN_QUAD = 0x20_00;
/**
 The CODE_LINE_SEPARATOR value used by this script.
 */
const CODE_LINE_SEPARATOR = 0x20_0A;
/**
 The CODE_LINE_SEPARATOR_10 value used by this script.
 */
const CODE_LINE_SEPARATOR_10 = 0x20_28;
/**
 The CODE_PARAGRAPH_SEPARATOR value used by this script.
 */
const CODE_PARAGRAPH_SEPARATOR = 0x20_29;
/**
 The CODE_WORD_JOINER value used by this script.
 */
const CODE_WORD_JOINER = 0x20_2F;
/**
 The CODE_MEDIUM_MATHEMATICAL_SPACE value used by this script.
 */
const CODE_MEDIUM_MATHEMATICAL_SPACE = 0x20_5F;
/**
 The CODE_IDEOGRAPHIC_SPACE value used by this script.
 */
const CODE_IDEOGRAPHIC_SPACE = 0x30_00;
/**
 The CODE_REPLACEMENT_CHARACTER value used by this script.
 */
const CODE_REPLACEMENT_CHARACTER = 0xFE_FF;

/**
 The escape character that starts a colour sequence.
 */
const ESCAPE = '\u001B';

/**
 The control sequence introducer that follows the escape character.
 */
const CONTROL_SEQUENCE_INTRODUCER = '[';

/**
 The select-graphic-rendition command, the only control command a colour sequence ends with.
 */
const SELECT_GRAPHIC_RENDITION = 'm';

/**
 Whether one UTF-16 code unit is a parameter of a colour sequence.
 
 What: a decimal digit or the separator between parameters, the set `[0-9;]` reached.
 
 Why: every other character, a space included, ends the parameter list, and a sequence whose list is followed by one of
 those is not a colour sequence at all.
 
 @param codeUnit - one code unit of the text, from `String#charCodeAt`
 
 @returns whether the character may stand inside a colour sequence's parameter list
 */
function isGraphicRenditionParameter(codeUnit: number): boolean {
  return ((codeUnit >= ASCII_ZERO) && (codeUnit <= ASCII_NINE)) || (codeUnit === ASCII_SEMICOLON);
}

/**
 The text of a log without the colour sequences it carries.
 
 What: one pass that keeps the span between colour sequences, the answer a global `\u001b\[[0-9;]*m` replacement gave to
 the same text: a sequence that ends in another command, or that ends nowhere, stays in the text, and an escape the
 introducer does not follow stays too.
 
 Why: a record states its level after its timestamp, so the escapes have to go before the level is read; the scan keeps
 the spans between them rather than joining one character at a time.
 
 
 @returns the same text without its colour sequences
 
 @param text - the standard error of a run, holding one coloured record per line
 
 @internal
 */
export function withoutColourSequences(text: string): string {
  if (!text.includes(ESCAPE)) return text;
  /**
   The kept value.
   */
  const kept: string[] = [];
  /**
   The scan value.
   */
  const scan = { keptFrom: 0 };
  for (let index = 0; index < text.length;) {
    if ((text[index] !== ESCAPE) || (text[index + 1] !== CONTROL_SEQUENCE_INTRODUCER)) {
      index += 1;
      continue;
    }
    /**
     The end value.
     */
    let end = index + 2;
    while ((end < text.length) && isGraphicRenditionParameter(text.codePointAt(end) ?? Number.NaN)) end += 1;
    if (text[end] !== SELECT_GRAPHIC_RENDITION) {
      // Not this command: the scan resumes one character on, so an escape inside the rejected text still matches.
      index += 1;
      continue;
    }
    kept.push(text.slice(
      scan.keptFrom,
      index
    ));
    index = end + 1;
    scan.keptFrom = index;
  }
  if (scan.keptFrom === 0) return text;
  kept.push(text.slice(scan.keptFrom));
  return kept.join('');
}

/**
 Whether one UTF-16 code unit is a character `\s` reaches.
 
 What: the WhiteSpace and LineTerminator set, spelled as the ranges it is.
 
 Why: a record separates its fields with a space, a no-break space or an ideographic space depending on the writer, and
 a scan that knows only the ASCII space would read a field that starts with one of the others as part of the field
 before it.
 
 @param codeUnit - one code unit of the text, from `String#charCodeAt`
 
 @returns whether the character is whitespace
 */
function isPatternWhitespace(codeUnit: number): boolean {
  return ((codeUnit >= CODE_TAB) && (codeUnit <= CODE_CARRIAGE_RETURN))
    || (codeUnit === CODE_SPACE)
    || (codeUnit === CODE_NO_BREAK_SPACE)
    || (codeUnit === CODE_OGHAM_SPACE)
    || ((codeUnit >= CODE_EN_QUAD) && (codeUnit <= CODE_LINE_SEPARATOR))
    || (codeUnit === CODE_LINE_SEPARATOR_10)
    || (codeUnit === CODE_PARAGRAPH_SEPARATOR)
    || (codeUnit === CODE_WORD_JOINER)
    || (codeUnit === CODE_MEDIUM_MATHEMATICAL_SPACE)
    || (codeUnit === CODE_IDEOGRAPHIC_SPACE)
    || (codeUnit === CODE_REPLACEMENT_CHARACTER);
}

/**
 Sentinel returned when a log line states no level.
 A unique symbol; callers narrow with `=== NO_LEVEL`.
 */
export const NO_LEVEL: unique symbol = Symbol('log record states no level');
/**
 The level names a record states, the five `tracing` writes.
 */
const LEVELS = [
  'TRACE',
  'DEBUG',
  'INFO',
  'WARN',
  'ERROR'
] as const;

/**
 The level a record states, or nothing when it states none.
 
 What: one pass that walks the first field, the whitespace after it, one of the five level names and the whitespace
 after that, the answer an anchored `^\S+\s+(TRACE|DEBUG|INFO|WARN|ERROR)\s` match gave to the same line.

 Why: the level is what decides whether a record reports a failure, so the line is read once from its start: a line
 whose first field is empty, whose level is spelled in another case, or whose level ends the line states no level.

 
 @returns the level name the record states, or NO_LEVEL when it states none
 
 @param line - one record of the application's log, with its colour sequences already removed
 
 @internal
 */
export function levelOf(line: string): string | typeof NO_LEVEL {
  return (function findLevel(): string | typeof NO_LEVEL {

  /**
   The index value.
   */
    let index = 0;
  /**
   The field start value.
   */
    const fieldStart = index;
    while ((index < line.length) && (!isPatternWhitespace(line.codePointAt(index) ?? Number.NaN))) index += 1;
  // A field is one or more non-whitespace characters, and the level follows one or more whitespace characters.
    if ((index === fieldStart) || (index === line.length)) return NO_LEVEL;
    while ((index < line.length) && isPatternWhitespace(line.codePointAt(index) ?? Number.NaN)) index += 1;
    for (const level of LEVELS) {
      if (!line.startsWith(
        level,
        index
      )) continue;
    /**
     The after value.
     */
      const after = index + level.length;
      if ((after < line.length) && isPatternWhitespace(line.codePointAt(after) ?? Number.NaN)) return level;
    }
    return NO_LEVEL;
  })();
}
/**
 The phrases a process prints when it reports its own shutdown as a failure, in lower case.
 */
const BARE_SHUTDOWN_PHRASES = [
  'context canceled',
  'streamclosed',
  'broken pipe'
] as const;

/**
 Whether a text reports a process's own shutdown as a failure.
 
 What: a search for each of the three phrases a process prints when it does, the answer an unanchored
 `context canceled|StreamClosed|broken pipe` pattern carrying the `i` flag gave to the same text.
 
 Why: a phrase is a bare shutdown error when it reaches the log at WARN or ERROR, or outside any record, and a phrase
 below WARN is labelled for what it is; the caller decides that by reading the record's level, so this reader answers
 the phrase alone and never the level.
 
 
 @returns whether the text holds one of the phrases in some case
 
 @param text - one record of the application's log, or text that reached the log outside any record
 
 @internal
 */
export function isBareShutdownError(text: string): boolean {
  return BARE_SHUTDOWN_PHRASES.some(function somePhrase(phrase) {
    return holdsIgnoringAsciiCase({
      text,
      phrase
    });
  });
}

/**
 The module path helix-lsp writes at the start of a record about one server's transport.
 */
const HELIX_TRANSPORT_PREFIX = 'helix_lsp::transport: ';

/**
 The wording a server's standard error line carries after the server's name.
 */
const SERVER_STANDARD_ERROR = ' err <- "';

/**
 Whether one code unit ends a line, which is where the pattern's `.` stopped.
 
 What: the four line terminators, the set `.` never crossed.
 
 Why: a record carries a quoted line that holds the escape `\n` rather than a newline, so a quote after a real line
 terminator closes nothing and the record is not this shape.
 
 @param codeUnit - one code unit of the text, from `String#charCodeAt`
 
 @returns whether the character is a line terminator
 */
function isLineTerminator(codeUnit: number): boolean {
  return (codeUnit === 0x00_0A) || (codeUnit === CODE_CARRIAGE_RETURN)
    || (codeUnit === CODE_LINE_SEPARATOR_10)
    || (codeUnit === CODE_PARAGRAPH_SEPARATOR);
}

/**
 Whether one of the transport record's tails answers yes, read from any place the module path stands in the line.
 
 What: for each occurrence of the module path in the line, the server's name as a run of non-whitespace characters and
 the text after it, handed to the shape that decides; the first tail that answers yes decides the line.
 
 Why: the three shapes are anchored at the end of a record but not at its start, because a log line carries its level
 and target in front of the module path, so a shape that read only the line's start would answer no to every record
 the application writes. A line that holds the module path twice is read from each position in turn, as the pattern
 read it.
 
 @param line - one record of the application's log, with its colour sequences already removed
 
 @param answers - the shape's question about the text that follows one server's name
 
 @returns whether any of the tails answers yes
 */
function someHelixTransportTail({
  line,
  answers
}: {
  readonly line: string;
  readonly answers: (tail: string) => boolean
}): boolean {
  for (let searchFrom = 0;;) {
    /**
     The prefix at value.
     */
    const prefixAt = line.indexOf(
      HELIX_TRANSPORT_PREFIX,
      searchFrom
    );
    if (prefixAt === (-1)) return false;
    /**
     The index value.
     */
    let index = prefixAt + HELIX_TRANSPORT_PREFIX.length;
    /**
     The name start value.
     */
    const nameStart = index;
    while ((index < line.length) && (!isPatternWhitespace(line.codePointAt(index) ?? Number.NaN))) index += 1;
    // A server's name is one or more non-whitespace characters, and every shape continues past one.
    if ((index !== nameStart) && answers(line.slice(index))) return true;
    searchFrom = prefixAt + 1;
  }
}

/**
 Whether a record is a line of a server's standard error.
 
 What: the transport prefix, the server's name, the standard error wording and one quoted line that ends the record; the
 answer an anchored `helix_lsp::transport: \S+ err <- ".*"$` match gave to the same record.
 
 Why: helix-lsp re-labels every transport record, and this shape is the one a healthy server produces for each line it
 writes to standard error, so the lifetime check has to tell it from the records that report a failure.
 
 
 @returns whether the record is a server standard error line
 
 @param line - one record of the application's log, with its colour sequences already removed
 
 @internal
 */
export function isServerStandardErrorLine(line: string): boolean {
  return someHelixTransportTail({
    line,
    answers: serverStandardErrorTail
  });
}

/**
 Whether a transport tail is a server standard error line.
 
 @param tail - text after the server name
 
 @returns whether the tail names a quoted standard error line
 */
function serverStandardErrorTail(tail: string): boolean {
  if (!tail.startsWith(SERVER_STANDARD_ERROR)) return false;
  /**
   The quoted value.
   */
  const quoted = tail.slice(SERVER_STANDARD_ERROR.length);
  if (!quoted.endsWith('"')) return false;
  for (let index = 0; index < (quoted.length - 1); index += 1) {
    if (isLineTerminator(quoted.codePointAt(index) ?? Number.NaN)) return false;
  }
  return true;
}

/**
 The wording a record carries when a server's standard error ends.
 */
const STANDARD_ERROR_END = ' err: <- StreamClosed';

/**
 Whether a record reports that a server's standard error ended.
 
 What: the transport prefix, the server's name and the wording of a standard error's end, which must end the record;
 the answer an anchored `helix_lsp::transport: \S+ err: <- StreamClosed$` match gave to the same record.
 
 Why: a server that closed its standard error is one of the three shapes a healthy server prints, so the lifetime
 check has to tell this record from one that reports a failure, and the wording ends the record it belongs to.
 
 
 @returns whether the record reports the end of a server's standard error
 
 @param line - one record of the application's log, with its colour sequences already removed
 
 @internal
 */
export function isServerStandardErrorEnd(line: string): boolean {
  return someHelixTransportTail({
    line,
    answers: standardErrorEndTail
  });
}

/**
 Whether a transport tail states that a server's standard error ended.
 
 @param tail - text after the server name
 
 @returns whether the tail is the standard error end wording
 */
function standardErrorEndTail(tail: string): boolean {
  return tail === STANDARD_ERROR_END;
}

/**
 The wording an answer carries after the server's name, up to the digits of its code.
 */
const MOOT_ERROR_ANSWER = ' <- ServerError(-3280';

/**
 The wording that follows the code of an answer the application treats as moot.
 */
const MOOT_ERROR_ANSWER_REST = '): ';

/**
 Whether a record is an error answer the application treats as moot.
 
 What: the transport prefix, the server's name, the answer wording, the one digit that completes `-32800` or `-32801`
 and the text that follows it; the answer an unanchored `helix_lsp::transport: \S+ <- ServerError\(-3280[01]\): `
 match gave to the same record.
 
 Why: the two codes are the answers a healthy server produces when a request is cancelled or modified, so the lifetime
 check has to tell them from an answer that reports a failure, and the other codes stay a failure.
 
 
 @returns whether the record is an error answer the application treats as moot
 
 @param line - one record of the application's log, with its colour sequences already removed
 
 @internal
 */
export function isMootErrorAnswer(line: string): boolean {
  return someHelixTransportTail({
    line,
    answers: mootErrorAnswerTail
  });
}

/**
 Whether a transport tail is a moot server error answer.
 
 @param tail - text after the server name
 
 @returns whether the tail names a moot answer code
 */
function mootErrorAnswerTail(tail: string): boolean {
  if (!tail.startsWith(MOOT_ERROR_ANSWER)) return false;
  /**
   The after wording value.
   */
  const afterWording = tail.slice(MOOT_ERROR_ANSWER.length);
  /**
   The digit value.
   */
  const digit = afterWording.slice(
    0,
    1
  );
  if ((digit !== '0') && (digit !== '1')) return false;
  return afterWording.slice(1)
    .startsWith(MOOT_ERROR_ANSWER_REST);
}
