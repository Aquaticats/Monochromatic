/**
 The characters one Rust source file is read through: the code points a path, a name and a comment are made of, and the
 small readers that step over them.

 Every reader of the loops command starts here, so one decision about what a name or a blank is serves the whole walk, and
 a comparison against a character is one named constant rather than a number in the middle of an expression.

 `codePointAt` is read rather than `charCodeAt` because the repository's linter asks for the code point
 (`unicorn/prefer-code-point`); a Rust source is ASCII in every shape this reading looks for, and a code unit above one
 byte is compared against no constant here.

 @module
 */

/**
 The code point of a line feed, which ends a line comment.
 */
const LINE_FEED = 10;

/**
 The code point of a carriage return, which a file written on another system ends a line with.
 */
const CARRIAGE_RETURN = 13;

/**
 The code point of a space.
 */
const SPACE = 32;

/**
 The code point of a tab.
 */
const TAB = 9;

/**
 The code point of a solidus, which opens and closes a comment.
 */
const SOLIDUS = 47;

/**
 The code point of an asterisk.
 */
const ASTERISK = 42;

/**
 The code point of a double quote, which opens and closes a string.
 */
export const DOUBLE_QUOTE = 34;

/**
 The code point of a single quote, which opens a character literal or a lifetime.
 */
export const SINGLE_QUOTE = 39;

/**
 The code point of a reverse solidus, which escapes the character after it.
 */
const REVERSE_SOLIDUS = 92;

/**
 The code point of a number sign, which a raw string's delimiters count.
 */
const NUMBER_SIGN = 35;

/**
 The code point of a colon, which a path's separator pairs.
 */
const COLON = 58;

/**
 The code point of a lowercase r, which opens a raw string.
 */
export const LOWERCASE_R = 114;

/**
 The code point of a lowercase b, which prefixes a byte string or a byte character.
 */
export const LOWERCASE_B = 98;

/**
 The code point of an underscore.
 */
const UNDERSCORE = 95;

/**
 The code point of the first digit.
 */
const FIRST_DIGIT = 48;

/**
 The code point of the last digit.
 */
const LAST_DIGIT = 57;

/**
 The code point of a lowercase a.
 */
const FIRST_LOWERCASE = 97;

/**
 The code point of a lowercase z.
 */
const LAST_LOWERCASE = 122;

/**
 The code point of an uppercase A.
 */
const FIRST_UPPERCASE = 65;

/**
 The code point of an uppercase Z.
 */
const LAST_UPPERCASE = 90;

/**
 The code a comparison reads past the end of a text as, which stands for no character this reading looks for.
 */
const PAST_THE_END = 0;

/**
 The code point at one place in a text.

 @param text - the text being read

 @param at - the place to read

 @returns the character's code point, and {@link PAST_THE_END} past either end of the text

 @example
 ```ts
 const code = codeAt({ text: 'crate::lock', at: 0 });
 ```
 */
export function codeAt({
  text,
  at,
}: {
  readonly text: string;
  readonly at: number;
},): number {
  return text.codePointAt(at,)
    ?? PAST_THE_END;
}

/**
 Whether a code point may stand in a Rust name.

 @param code - the code point to ask about

 @returns true when a name may hold it

 @example
 ```ts
 const part = isNameCode(95);
 ```
 */
export function isNameCode(code: number,): boolean {
  if ((code === UNDERSCORE) || ((code >= FIRST_DIGIT) && (code <= LAST_DIGIT)))
    return true;
  if ((code >= FIRST_LOWERCASE) && (code <= LAST_LOWERCASE))
    return true;
  return (code >= FIRST_UPPERCASE) && (code <= LAST_UPPERCASE);
}

/**
 Whether a code point may begin a Rust name.

 @param code - the code point to ask about

 @returns true when a name may begin with it

 @example
 ```ts
 const starts = startsAName(99);
 ```
 */
export function startsAName(code: number,): boolean {
  return ((code >= FIRST_LOWERCASE) && (code <= LAST_LOWERCASE))
    || ((code >= FIRST_UPPERCASE) && (code <= LAST_UPPERCASE))
    || (code === UNDERSCORE);
}

/**
 Whether a code point is a space, a tab or a line ending.

 @param code - the code point to ask about

 @returns true when the character is blank

 @example
 ```ts
 const blank = isBlank(SPACE);
 ```
 */
export function isBlank(code: number,): boolean {
  return (code === SPACE) || (code === TAB)
    || (code === LINE_FEED)
    || (code === CARRIAGE_RETURN);
}

/**
 The place after one line comment.

 @param text - the text being read

 @param at - the place of the comment's first solidus

 @returns the place after the line's ending, or the text's length

 @example
 ```ts
 const after = afterLineComment({ text: '// note\nfn x() {}', at: 0 });
 ```
 */
export function afterLineComment({
  text,
  at,
}: {
  readonly text: string;
  readonly at: number;
},): number {
  /* The IIFE keeps the cursor out of this function's own scope: a `let` at a function's root is what
     `no-function-root-let` refuses. */
  return (function afterLine(): number {
    /**
     Where the reader stands.
     */
    let index = at;
    while ((index < text.length) && (codeAt({
      text,
      at: index,
    },) !== LINE_FEED))
      index += 1;
    return index;
  })();
}

/**
 The place after one block comment, whose own comments nest in Rust.

 @param text - the text being read

 @param at - the place of the comment's first solidus

 @returns the place after its closing solidus and asterisk, or the text's length when it is never closed

 @example
 ```ts
 const after = afterBlockComment({ text: '/* a /* b *\\/ c *\\/ fn x() {}', at: 0 });
 ```
 */
export function afterBlockComment({
  text,
  at,
}: {
  readonly text: string;
  readonly at: number;
},): number {
  return (function afterBlock(): number {
    /**
     How deep inside block comments the reader stands.
     */
    const depth = { open: 0, };
    /**
     Where the reader stands.
     */
    const cursor = { at, };
    while (cursor.at < text.length) {
      if ((codeAt({
        text,
        at: cursor.at,
      },) === SOLIDUS) && (codeAt({
        text,
        at: cursor.at + 1,
      },) === ASTERISK)) {
        depth.open += 1;
        cursor.at += 2;
        continue;
      }
      if ((codeAt({
        text,
        at: cursor.at,
      },) === ASTERISK) && (codeAt({
        text,
        at: cursor.at + 1,
      },) === SOLIDUS)) {
        depth.open -= 1;
        cursor.at += 2;
        if (depth.open === 0)
          return cursor.at;
        continue;
      }
      cursor.at += 1;
    }
    return text.length;
  })();
}

/**
 The place of the next character that is neither blank nor inside a comment.

 @param text - the text being read

 @param at - the place to start at

 @returns the place of that character, or the text's length

 @example
 ```ts
 const next = afterBlanks({ text: '  // note\n  x', at: 0 });
 ```
 */
export function afterBlanks({
  text,
  at,
}: {
  readonly text: string;
  readonly at: number;
},): number {
  return (function afterSpaces(): number {
    /**
     Where the reader stands.
     */
    const cursor = { at, };
    while (cursor.at < text.length) {
      /**
       The code point at this place.
       */
      const code = codeAt({
        text,
        at: cursor.at,
      },);
      if (isBlank(code,)) {
        cursor.at += 1;
        continue;
      }
      if ((code === SOLIDUS) && (codeAt({
        text,
        at: cursor.at + 1,
      },) === SOLIDUS)) {
        cursor.at = afterLineComment({
          text,
          at: cursor.at,
        },);
        continue;
      }
      if ((code === SOLIDUS) && (codeAt({
        text,
        at: cursor.at + 1,
      },) === ASTERISK)) {
        cursor.at = afterBlockComment({
          text,
          at: cursor.at,
        },);
        continue;
      }
      return cursor.at;
    }
    return text.length;
  })();
}

/**
 The name that begins at one place.

 @param text - the text being read

 @param at - the place of the name's first character

 @returns the name and the place after it, and nothing when no name begins there

 @example
 ```ts
 const read = nameAt({ text: 'mod lock;', at: 4 });
 ```
 */
export function nameAt({
  text,
  at,
}: {
  readonly text: string;
  readonly at: number;
},): {
  readonly name?: string;
  readonly after: number
} {
  /**
   Where a name ends when none begins here.
   */
  const none = { after: at, };
  if (!startsAName(codeAt({
    text,
    at,
  },)))
    return none;
  return (function readName(): {
    readonly name: string;
    readonly after: number
  } {
    /**
     Where the name ends.
     */
    const cursor = { at: at + 1, };
    while ((cursor.at < text.length) && isNameCode(codeAt({
      text,
      at: cursor.at,
    },)))
      cursor.at += 1;
    return {
      name: text.slice(
        at,
        cursor.at,
      ),
      after: cursor.at,
    };
  })();
}

/**
 Whether two colons stand at one place, which is what joins a path's segments.

 @param text - the text being read

 @param at - the place to ask about

 @returns true when the separator stands there

 @example
 ```ts
 const joined = startsASeparator({ text: 'crate::lock', at: 5 });
 ```
 */
export function startsASeparator({
  text,
  at,
}: {
  readonly text: string;
  readonly at: number;
},): boolean {
  return (codeAt({
    text,
    at,
  },) === COLON) && (codeAt({
    text,
    at: at + 1,
  },) === COLON);
}

/**
 A path's segments after its first one, and the place after the path.

 `crate::foundation::locking::shift` is read from the place after `crate`, and the segments it holds are the three names
 that follow.
 */
export type ChainAfter = {
  /**
   The segments after the path's first segment.
   */
  readonly rest: readonly string[];
  /**
   The place after the path.
   */
  readonly after: number;
};

/**
 A path's segments from one place, its first segment already read.

 @param text - the text being read

 @param at - the place just after the first segment

 @returns the segments and the place after the path

 @example
 ```ts
 const chain = chainAfter({ text: 'crate::foundation::locking', at: 5 });
 ```
 */
export function chainAfter({
  text,
  at,
}: {
  readonly text: string;
  readonly at: number;
},): ChainAfter {
  return (function readChain(): ChainAfter {
    /**
     The segments read so far, after the prefix.
     */
    const rest: string[] = [];
    /**
     Where the reader stands.
     */
    const cursor = { at: afterBlanks({
      text,
      at,
    },), };
    while (startsASeparator({
      text,
      at: cursor.at,
    },)) {
      /**
       The name that would follow the separator.
       */
      const segment = nameAt({
        text,
        at: afterBlanks({
          text,
          at: cursor.at + 2,
        },),
      },);
      if (segment.name === undefined)
        break;
      rest.push(segment.name,);
      cursor.at = afterBlanks({
        text,
        at: segment.after,
      },);
    }
    return {
      rest,
      after: cursor.at,
    };
  })();
}
