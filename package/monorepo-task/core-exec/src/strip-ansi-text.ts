/**
 Removes SGR ANSI color sequences from captured program output.
 
 The scanner is linear over the text and keeps every byte that is not part of a
 valid `ESC [ <digits>(;<digits>)* m` sequence, so a long plain run or a broken
 escape stays as printed.
 
 @module
 */

//region Character predicates

/**
 ASCII code 27 (0x1B) for the ESC byte that opens every ANSI control sequence; named to satisfy `no-magic-numbers`.
 */
const ESC_CODE_POINT = 0x1B;

/**
 ESC byte string; located via `indexOf(ESC_CHAR, ...)` instead of a regex.
 */
const ESC_CHAR = String.fromCodePoint(ESC_CODE_POINT,);

/**
 Tests whether `c` is an ASCII digit (`0`-`9`).
 
 @param c - single character
 
 @returns whether `c` is an ASCII digit
 */
function isAsciiDigit(c: string,): boolean {
  return (c >= '0') && (c <= '9');
}

//endregion Character predicates

//region ANSI handling

/**
 Returns the length of a valid ANSI CSI sequence starting at
 `text[start]`, or `-1` when no valid sequence begins there.
 
 Mirrors the shape of `/\x1B\[\d+(?:;\d+)*m/` with a linear scan:
 after `ESC[`, accept one or more digits, optionally followed by
 `;<digits>` runs, ending at `m`.
 
 @param text - input string
 
 @param start - cursor at the candidate ESC byte
 
 @returns matched length, or `-1` for no match
 */
function ansiEscapeLength({
  text,
  start,
}: {
  readonly text: string;
  readonly start: number;
},): number {
  if (text.charAt(start,)
    !== ESC_CHAR)
    return -1;
  if (text.charAt(start + 1,)
    !== '[')
    return -1;

  return (function scan(): number {
    /**
     Cursor over the parameter bytes; the sequence requires at least one digit before any terminator.
     */
    let idx = start + 2;
    if (!isAsciiDigit(text.charAt(idx,),))
      return -1;
    idx += 1;
    while (idx < text
      .length) {
      /**
       Current char; drives the digit / terminator / separator transition.
       */
      const c = text.charAt(idx,);
      if (isAsciiDigit(c,)) {
        idx += 1;
        continue;
      }
      if (c === 'm')
        return (idx - start) + 1;
      if (c === ';') {
        // `;` opens another parameter run, which must begin with a digit.
        if (!isAsciiDigit(text.charAt(idx + 1,),))
          return -1;
        idx += 2;
        continue;
      }
      return -1;
    }
    return -1;
  })();
}

/**
 Strips ANSI escape codes from a string for reliable text matching.
 
 Invalid ESC bytes (e.g. non-CSI escapes) are preserved so the caller
 can still see them; only sequences matched by {@link ansiEscapeLength}
 (`\x1B[<digits>(;<digits>)*m`) are stripped.
 
 @param text - string potentially containing ANSI escape sequences
 
 @returns plain text with all ANSI codes removed
 
 @example
 ```ts
 stripAnsi('\x1B[31merror\x1B[0m');
 // 'error'
 ```
 
 @internal
 */
export function stripAnsi(text: string,): string {
  /**
   Output segments in order; joined once at the end so no intermediate string is recopied per chunk.
   */
  const parts: string[] = [];
  // Single forward pass; `idx` jumps by whole ANSI sequences, so the stride is variable and updated in the body.
  for (let cursorIndex = 0; cursorIndex < text
    .length;) {
    /**
     Position of the next ESC byte; `-1` means no further ANSI sequences.
     */
    const escIdx = text.indexOf(
      ESC_CHAR,
      cursorIndex,
    );
    if (escIdx === (-1)) {
      parts.push(text.slice(cursorIndex,),);
      break;
    }
    /**
     Length of the ANSI sequence at `escIdx`, or `-1` when invalid.
     */
    const escLen = ansiEscapeLength({
      text,
      start: escIdx,
    },);
    if (escLen === (-1)) {
      // Invalid escape: keep the ESC byte verbatim and resume just past it.
      parts.push(text.slice(
        cursorIndex,
        escIdx + 1,
      ),);
      cursorIndex = escIdx + 1;
    }
    else {
      // Valid ANSI sequence: keep the text before it and drop the sequence itself.
      parts.push(text.slice(
        cursorIndex,
        escIdx,
      ),);
      cursorIndex = escIdx + escLen;
    }
  }
  return parts.join('',);
}

//endregion ANSI handling
