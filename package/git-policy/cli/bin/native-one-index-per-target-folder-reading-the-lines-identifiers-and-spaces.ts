/**
 The constants, types and identifier-and-space readers of an old index line.
 */

//region The words a line is walked by

/**
 The two characters every top-doc line opens with.
 */
export const DOC_PREFIX = '//!';

/**
 The one character a line's words are separated by.
 */
export const SPACE = ' ';

/**
 The one whitespace character a line's words are separated by besides a space.
 */
export const TAB = '\t';

/**
 The keyword a `mod` line declares with.
 */
export const MOD_KEYWORD = 'mod';

/**
 The keyword a `use` item re-exports with.
 */
export const USE_KEYWORD = 'use';

/**
 The keyword that widens a declaration's visibility, which a `use` item owes and a `mod` line may have.
 */
const PUBLIC_KEYWORD = 'pub';

/**
 The mark that starts a comment, which a `mod` line may follow its `;` with.
 */
export const COMMENT_MARK = '//';

/**
 The one character a `#[path]` value stands in.
 */
export const QUOTE = '"';

/**
 The one character a list entry wraps a file name in.
 */
export const BACKTICK = '`';

/**
 The two characters a `#[path]` attribute opens with.
 */
export const PATH_ATTRIBUTE = '#[path';

/**
 The one character that opens a brace group, and the one that closes it.
 */
export const OPENING_BRACE = '{';

/**
 The one character that closes a brace group.
 */
export const CLOSING_BRACE = '}';

/**
 The one character that ends a `use` item's statement.
 */
export const STATEMENT_END = ';';

/**
 The position no character stands at, which every scan that found nothing answers.
 */
export const NOT_FOUND = -1;

/**
 One identifier found in a line, and the position after it.
 */
export type Identifier = {
  /**
   The identifier's characters, and empty when no identifier starts at the position asked about.
   */
  readonly name: string;
  /**
   The position after the identifier's last character.
   */
  readonly end: number;
};

/**
 What one line says about being a `use` item.
 */
export type UseLine = {
  /**
   Whether the line opens a `use` item.
   */
  readonly isUse: boolean;
  /**
   Whether the item's own visibility is one an index may hold: `pub`, `pub(crate)` or `pub(super)`.
   */
  readonly isPublic: boolean;
  /**
   The module the item names first, and empty when the item names none on the lines read.
   */
  readonly module: string;
};

/**
 One whole `use` item: the lines it takes and the position after them, or the word that says it never closes.
 */
export type UseItem = {
  /**
   Which of the two states this reading is in.
   */
  readonly kind: 'closed';
  /**
   Every line of the item, its first included.
   */
  readonly lines: readonly string[];
  /**
   The position after the item's last line.
   */
  readonly end: number;
} | {
  /**
   Which of the two states this reading is in.
   */
  readonly kind: 'unclosed';
  /**
   Every line the reading took for the item, its first included, which is everything to the file's end.
   */
  readonly lines: readonly string[];
};

//endregion

//region Reading the characters of one line

/**
 Whether one character may start an identifier.

 @param character - one character of a line

 @returns whether the character is a letter or an underscore

 @example
 ```ts
 isIdentifierStart({ character: 'a' }); // true
 ```
 */
function isIdentifierStart({ character, }: {
  readonly character: string;
},): boolean {
  return ((character >= 'a') && (character <= 'z'))
    || ((character >= 'A') && (character <= 'Z'))
    || (character === '_');
}

/**
 Whether one character may stand inside an identifier.

 @param character - one character of a line

 @returns whether the character is a letter, a digit or an underscore

 @example
 ```ts
 isIdentifierPart({ character: '7' }); // true
 ```
 */
function isIdentifierPart({ character, }: {
  readonly character: string;
},): boolean {
  return isIdentifierStart({ character, },) || ((character >= '0') && (character <= '9'));
}

/**
 The identifier that starts at one position of a line.

 @param text - the text to read

 @param from - the position to read from

 @returns the identifier and the position after it, or an empty name and the same position

 @example
 ```ts
 identifierAt({ text: 'mod index_lock;', from: 4 }); // { name: 'index_lock', end: 14 }
 ```
 */
export function identifierAt({
  text,
  from,
}: {
  readonly text: string;
  readonly from: number;
},): Identifier {
  /**
   The character the identifier would start with.
   */
  const first = text.charAt(from,);
  if (!isIdentifierStart({ character: first, },)) {
    return {
      name: '',
      end: from,
    };
  }
  for (let at = from + 1; at <= text.length; at += 1) {
    /**
     The character this position holds, which an empty string stands for at the line's end.
     */
    const character = text.charAt(at,);
    if (isIdentifierPart({ character, },)) continue;
    return {
      name: text.slice(
        from,
        at,
      ),
      end: at,
    };
  }
  return {
    name: text.slice(from,),
    end: text.length,
  };
}

/**
 The position after a run of spaces and tabs.

 @param text - the text to read

 @param from - the position the run starts at

 @returns the position of the first character that is neither, or the text's length

 @example
 ```ts
 skipSpaces({ text: '  mod', from: 0 }); // 2
 ```
 */
export function skipSpaces({
  text,
  from,
}: {
  readonly text: string;
  readonly from: number;
},): number {
  for (let at = from; at < text.length; at += 1) {
    /**
     The character this position holds.
     */
    const character = text.charAt(at,);
    if ((character !== SPACE) && (character !== TAB)) return at;
  }
  return text.length;
}

/**
 The position after the one parenthesized word a visibility may carry, as in `pub(crate)`.

 @param text - the text to read

 @param from - the position the word would start at

 @returns the position after its closing bracket, or -1 when no bracket opens there

 @example
 ```ts
 parenthesizedEnd({ text: 'pub(crate) mod', from: 3 }); // 9
 ```
 */
function parenthesizedEnd({
  text,
  from,
}: {
  readonly text: string;
  readonly from: number;
},): number {
  /**
   The character the parenthesized reach would open with.
   */
  const opening = text.charAt(from,);
  if (opening !== '(') return -1;
  /**
   The position of the bracket that closes the reach.
   */
  const closing = text.indexOf(
    ')',
    from + 1,
  );
  if (closing === NOT_FOUND) return NOT_FOUND;
  return closing + 1;
}

/**
 The position after one declaration's visibility, as in `pub`, `pub(crate)` or `pub(super)`.

 @param text - the text to read

 @param from - the position the visibility would start at

 @returns the position of the keyword the visibility widens, which is the same position when it widens nothing

 @example
 ```ts
 visibilityEnd({ text: 'pub(crate) mod index_lock;', from: 0 }); // 11
 ```
 */
export function visibilityEnd({
  text,
  from,
}: {
  readonly text: string;
  readonly from: number;
},): number {
  if (!text.startsWith(
    PUBLIC_KEYWORD,
    from,
  )) return from;
  /**
   The position after the keyword and the spaces that follow it.
   */
  const afterKeyword = skipSpaces({
    text,
    from: (from + PUBLIC_KEYWORD.length),
  },);
  /**
   The position after the parenthesized reach, or -1 when the visibility names none.
   */
  const parenthesized = parenthesizedEnd({
    text,
    from: afterKeyword,
  },);
  if (parenthesized === NOT_FOUND) return afterKeyword;
  return skipSpaces({
    text,
    from: parenthesized,
  },);
}
