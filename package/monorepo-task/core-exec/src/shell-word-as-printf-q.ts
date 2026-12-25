/**
 How bash's `printf %q` writes one word, which a dry run of a release uses to print the command it would run, so that the
 line can be pasted into a shell.

 Follows bash's own rule: an empty word is `''`; a word holding a control character is written as `$'...'`; any other
 word has a backslash before each character the shell would read as something else.

 Pure functions without `node:` or workspace imports, each one linear pass.

 @module
 */

/**
 The characters bash puts a backslash before wherever they stand.
 */
const ALWAYS_ESCAPED = ' !"$&\'()*,;<>?[\\]^`{|}';

/**
 The first character code that is not a control character.
 */
const FIRST_PRINTABLE_CODE = 0x20;

/**
 The character code of delete, a control character above the printable ones.
 */
const DELETE_CODE = 0x7F;

/**
 The base `\ooo` escapes are written in.
 */
const OCTAL = 8;

/**
 The number of digits of an octal escape.
 */
const OCTAL_DIGITS = 3;

/**
 The characters `$'...'` has a letter for, in the order of {@link ANSI_C_LETTERS}.
 */
const ANSI_C_CHARACTERS = '\u001B\u0007\v\b\f\n\r\t\\\'';

/**
 The letter that follows the backslash for each character of {@link ANSI_C_CHARACTERS}.
 */
const ANSI_C_LETTERS = String.raw`Eavbfnrt\'`;

/**
 Whether a character is a control character.

 @param character - One character

 @returns Whether it is below the space or is delete

 @example
 ```ts
 const control = isControl('\n',); // true
 ```
 */
function isControl(character: string,): boolean {
  /**
   The character's code.
   */
  const code = character.codePointAt(0,) ?? 0;
  return (code < FIRST_PRINTABLE_CODE) || (code === DELETE_CODE);
}

/**
 Writes a word as `$'...'`.

 @param word - A word holding a control character

 @returns The quoted word

 @example
 ```ts
 const quoted = ansiC('a\nb',); // "$'a\\nb'"
 ```
 */
function ansiC(word: string,): string {
  return `$'${Array.from(
    word,
    function escape(character: string,): string {
      /**
       Where the character has a letter of its own, or -1.
       */
      const at = ANSI_C_CHARACTERS.indexOf(character,);
      if (at !== (-1))
        return `\\${ANSI_C_LETTERS.charAt(at,)}`;
      return isControl(character,)
        ? `\\${(character.codePointAt(0,) ?? 0)
          .toString(OCTAL,)
          .padStart(
            OCTAL_DIGITS,
            '0',
          )}`
        : character;
    },
  )
    .join('',)}'`;
}

/**
 Whether bash puts a backslash before a character at this place of a word.

 @param character - The character

 @param before - The character before it, empty at the start of the word

 @returns Whether it needs the backslash

 @example
 ```ts
 const escaped = needsBackslash({ character: '~', before: ':', },); // true
 ```
 */
function needsBackslash(
  {
    character,
    before,
  }: {
    readonly character: string;
    readonly before: string;
  },
): boolean {
  if (ALWAYS_ESCAPED.includes(character,))
    return true;
  // A comment sign starts a comment only at the start of a word; a tilde names a home folder there and after : or =.
  if (character === '#')
    return before === '';
  return (character === '~') && ((before === '') || (before === ':')
    || (before === '='));
}

/**
 Writes one word as bash's `printf %q` writes it.

 @param word - The word a program receives

 @returns The text a shell reads back as that word

 @example
 ```ts
 const quoted = shellWordAsPrintfQ('(pre-release)',); // '\\(pre-release\\)'
 ```
 */
export function shellWordAsPrintfQ(word: string,): string {
  if (word === '')
    return '\'\'';
  /**
   The word's characters, a character outside the first plane as one.
   */
  const characters = Array.from(word,);
  if (characters.some(function control(character: string,): boolean {
    return isControl(character,);
  },))
    return ansiC(word,);
  return characters.map(function escape(
    character: string,
    index: number,
  ): string {
    return needsBackslash({
      character,
      before: characters[index - 1] ?? '',
    },)
      ? `\\${character}`
      : character;
  },)
    .join('',);
}
