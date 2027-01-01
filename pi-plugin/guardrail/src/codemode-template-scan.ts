/**
 Scans comments, quoted literals and template literals in a code-mode script.

 @module
 */

//region Constants

/**
 Quote characters that open a literal whose text is copied.
 */
export const QUOTED_DELIMITERS: ReadonlySet<string> = new Set([
  '"',
  '\'',
]);

/**
 Character that opens a template literal.
 */
export const TEMPLATE_DELIMITER = '`';

/**
 Character that makes the next one literal inside a literal.
 */
export const BACKSLASH = '\\';

/**
 Character that introduces a template substitution.
 */
export const DOLLAR_SIGN = '$';

/**
 Character that opens a template substitution.
 */
export const SUBSTITUTION_OPEN = '{';

/**
 Character that closes a template substitution.
 */
export const SUBSTITUTION_CLOSE = '}';

/**
 Character that starts a line comment.
 */
export const SLASH = '/';

/**
 Character that marks an arithmetic or concatenation operator.
 */
export const PLUS = '+';

/**
 Character that starts a block comment.
 */
export const ASTERISK = '*';

/**
 Character that ends a line comment.
 */
export const LINE_BREAK = '\n';

/**
 Text a template substitution stands in for, which keeps word boundaries.
 */
export const SUBSTITUTION_STAND_IN = ' ';

/**
 Sentinel returned when a scan finds no closing delimiter.
 */
export const UNTERMINATED = -1;

/**
 Program word, or empty text when no word stands where a command can begin.

 An empty program word cannot be confused with a real one, so this reader needs
 no separate absence value.
 */
export const NO_PROGRAM_WORD = '';

//endregion Constants

/**
 End of one template literal or substitution.
 */
export type ScanEnd = {
  /**
   Text read so far, empty for a substitution scan.
   */
  readonly text: string;
  /**
   Whether the scan met a substitution.
   */
  readonly holdsSubstitution: boolean;
  /**
   Offset just past the closing delimiter, or the source length when none closes.
   */
  readonly end: number;
};

//region Scanners

/**
 Finds the offset just past a quoted literal.
 
 @param source - script text being read
 
 @param from - offset just after the opening quote
 
 @returns offset just past the closing quote, or {@link UNTERMINATED} when none closes
 
 @example
 ```ts
 quotedLiteralEnd({ source: `'rm -rf'`, from: 1, }); // 8
 ```
 */
export function quotedLiteralEnd({
  source,
  from,
}: {
  readonly source: string;
  readonly from: number;
},): number {
  for (let offset = from; offset < source.length; offset += 1) {
    /**
     Character at the inspected offset.
     */
    const character = source[offset];
    if (character === BACKSLASH) {
      offset += 1;
      continue;
    }
    if (QUOTED_DELIMITERS.has(character ?? '',))
      return offset + 1;
  }
  return UNTERMINATED;
}

/**
 Finds the offset where a block comment ends.
 
 @param source - script text being read
 
 @param from - offset just after the opening characters
 
 @returns offset just past the closing characters, or the source length when none closes
 
 @example
 ```ts
 blockCommentEnd({ source: '/* text *\/', from: 2, }); // 10
 ```
 */
export function blockCommentEnd({
  source,
  from,
}: {
  readonly source: string;
  readonly from: number;
},): number {
  /**
   Offset of the characters closing the comment, or -1 when none close it.
   */
  const closing = source.indexOf(
    '*/',
    from,
  );
  return closing === UNTERMINATED
    ? source.length
    : closing + 2;
}

/**
 Finds the offset where a line comment ends.
 
 @param source - script text being read
 
 @param from - offset just after the opening characters
 
 @returns offset of the line break that ends the comment, or the source length when none ends it
 
 @example
 ```ts
 lineCommentEnd({ source: '// text\ntext();', from: 2, }); // 7
 ```
 */
export function lineCommentEnd({
  source,
  from,
}: {
  readonly source: string;
  readonly from: number;
},): number {
  /**
   Offset of the line break ending the comment, or -1 when the comment is the last line.
   */
  const lineBreak = source.indexOf(
    LINE_BREAK,
    from,
  );
  return lineBreak === UNTERMINATED
    ? source.length
    : lineBreak;
}

/**
 Finds the offset where a quoted literal ends, for callers that only skip it.
 
 @param source - script text being read
 
 @param from - offset just after the opening quote
 
 @returns offset just past the closing quote, or the source length when none closes
 
 @example
 ```ts
 skipQuotedLiteral({ source: `'a' + 'b'`, from: 1, }); // 3
 ```
 */
export function skipQuotedLiteral({
  source,
  from,
}: {
  readonly source: string;
  readonly from: number;
},): number {
  /**
   Offset just past the closing quote, or -1 when none closes.
   */
  const end = quotedLiteralEnd({
    source,
    from,
  },);
  return end === UNTERMINATED
    ? source.length
    : end;
}

/**
 Finds the offset where a template literal ends, for callers that only skip it.
 
 @param source - script text being read
 
 @param from - offset just after the opening backtick
 
 @returns offset just past the closing backtick, or the source length when none closes
 
 @example
 ```ts
 skipTemplateLiteral({ source: '`a${b}c`', from: 1, }); // 8
 ```
 */
export function skipTemplateLiteral({
  source,
  from,
}: {
  readonly source: string;
  readonly from: number;
},): number {
  return scanTemplate({
    source,
    from,
  },)
    .end;
}

/**
 Finds the offset just past the substitution that starts at one offset.
 
 @param source - script text being read
 
 @param from - offset just after `${`
 
 @returns offset just past the closing brace, or the source length when none closes
 
 @example
 ```ts
 substitutionEnd({ source: '${a} ', from: 2, }); // 3
 ```
 */
export function substitutionEnd({
  source,
  from,
}: {
  readonly source: string;
  readonly from: number;
},): number {
  return (function readsSubstitution(): number {
    /**
     Braces opened inside the substitution that are still to close.
     */
    let depth = 1;
    for (let offset = from; offset < source.length; offset += 1) {
      /**
       Character at the inspected offset.
       */
      const character = source[offset];
      if (QUOTED_DELIMITERS.has(character ?? '',)) {
        offset = skipQuotedLiteral({
          source,
          from: offset + 1,
        },) - 1;
        continue;
      }
      if (character === TEMPLATE_DELIMITER) {
        offset = skipTemplateLiteral({
          source,
          from: offset + 1,
        },) - 1;
        continue;
      }
      if ((character === SLASH) && (source[offset + 1] === SLASH)) {
        offset = lineCommentEnd({
          source,
          from: offset + 2,
        },) - 1;
        continue;
      }
      if ((character === SLASH) && (source[offset + 1] === ASTERISK)) {
        offset = blockCommentEnd({
          source,
          from: offset + 2,
        },) - 1;
        continue;
      }
      if (character === SUBSTITUTION_OPEN) {
        depth += 1;
        continue;
      }
      if (character !== SUBSTITUTION_CLOSE)
        continue;
      depth -= 1;
      if (depth === 0)
        return offset + 1;
    }
    return source.length;
  })();
}

/**
 Reads one template literal.
 
 @param source - script text being read
 
 @param from - offset just after the opening backtick
 
 @returns the text it copies, whether it holds a substitution, and where it ends
 
 @example
 ```ts
 scanTemplate({ source: '`rm -rf ${d}`', from: 1, }).text; // 'rm -rf  '
 ```
 */
export function scanTemplate({
  source,
  from,
}: {
  readonly source: string;
  readonly from: number;
},): ScanEnd {
  return (function readsTemplate(): ScanEnd {
    /**
     Text the literal copies, with each substitution replaced by a space.
     */
    const text: string[] = [];
    /**
     Whether the template met a substitution, so the script computes part of it.
     */
    let holdsSubstitution = false;
    for (let offset = from; offset < source.length; offset += 1) {
      /**
       Character at the inspected offset.
       */
      const character = source[offset];
      if (character === BACKSLASH) {
        offset += 1;
        continue;
      }
      if (character === TEMPLATE_DELIMITER) {
        return {
          text: text.join('',),
          holdsSubstitution,
          end: offset + 1,
        };
      }
      if ((character === DOLLAR_SIGN) && (source[offset + 1] === SUBSTITUTION_OPEN)) {
        holdsSubstitution = true;
        offset = substitutionEnd({
          source,
          from: offset + 2,
        },) - 1;
        text.push(SUBSTITUTION_STAND_IN,);
        continue;
      }
      text.push(character ?? '',);
    }
    return {
      text: text.join('',),
      holdsSubstitution,
      end: source.length,
    };
  })();
}

//endregion Scanners
