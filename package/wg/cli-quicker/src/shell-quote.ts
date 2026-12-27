/**
 Quoting of values that are printed as part of a shell command for a person to copy.

 @module
 */

/**
 Shells a printed command is quoted for.
 */
export type ShellName = 'bash' | 'fish' | 'pwsh' | 'zsh';

/**
 Characters that bash, zsh and fish leave alone in a word,
 so a value made only of them is printed as it is there.
 */
const BARE_CHARACTERS = new Set('ABCDEFGHIJKLMNOPQRSTUVWXYZabcdefghijklmnopqrstuvwxyz0123456789@%+=:,./_-',);

/**
 Single quote character.
 */
const singleQuote = "'";

/**
 Highest code point of the ASCII control characters (the range from NUL to US).
 */
const LAST_C0_CONTROL = 0x1F;

/**
 Lowest code point of the range that holds DEL and the C1 control characters.
 */
const FIRST_DELETE_OR_C1 = 0x7F;

/**
 Lowest code point of the C1 control characters.
 */
const FIRST_C1_CONTROL = 0x80;

/**
 Highest code point of the C1 control characters.
 */
const LAST_C1_CONTROL = 0x9F;

/**
 Base in which a code point is written as hexadecimal digits.
 */
const HEXADECIMAL = 16;

/**
 Digits of one byte written in hexadecimal.
 */
const HEX_DIGITS_IN_BYTE = 2;

/**
 Digits of one UTF-16 code unit written in hexadecimal, which fish's `\u` escape takes.
 */
const HEX_DIGITS_IN_CODE_UNIT = 4;

/**
 Single-quote characters that end a PowerShell 7 single-quoted text:
 the ASCII apostrophe and the four Unicode single quotation marks that PowerShell 7 also reads as one.
 */
const POWERSHELL_SINGLE_QUOTES: ReadonlySet<string> = new Set([
  singleQuote,
  '\u2018',
  '\u2019',
  '\u201A',
  '\u201B',
],);

/**
 Double-quote characters that end a PowerShell 7 double-quoted text when not escaped or doubled.
 */
const POWERSHELL_DOUBLE_QUOTES: ReadonlySet<string> = new Set([
  '"',
  '\u201C',
  '\u201D',
  '\u201E',
],);

/**
 Short backtick escape letter of a control character in PowerShell 7, or the empty text when it has none.

 @param character - One character.

 @returns Its escape letter, or the empty text.

 @example
 ```ts
 powershellControlName({ character: '\n' }); // 'n'
 ```
 */
function powershellControlName({ character, }: { readonly character: string; },): string {
  if (character === '\u0000')
    return '0';
  if (character === '\u0007')
    return 'a';
  if (character === '\b')
    return 'b';
  if (character === '\u001B')
    return 'e';
  if (character === '\f')
    return 'f';
  if (character === '\n')
    return 'n';
  if (character === '\r')
    return 'r';
  if (character === '\t')
    return 't';
  if (character === '\v')
    return 'v';
  return '';
}

/**
 Reports whether a character is a control character,
 which would move the cursor or hide text when it is printed to a terminal.

 @param character - One character.

 @returns Whether it is a C0 or C1 control character or DEL.

 @example
 ```ts
 isControl({ character: '\n' }); // true
 ```
 */
function isControl({ character, }: { readonly character: string; },): boolean {
  /**
   Code point of the character.
   */
  const code = character.codePointAt(0,) ?? 0;
  return (code <= LAST_C0_CONTROL) || ((code >= FIRST_DELETE_OR_C1) && (code <= LAST_C1_CONTROL));
}

/**
 Reports whether any character of a value is a control character.

 @param value - Text to inspect.

 @returns Whether it holds one.

 @example
 ```ts
 hasControl({ value: 'a\nb' }); // true
 ```
 */
function hasControl({ value, }: { readonly value: string; },): boolean {
  return Array.from(
    value,
    function controlCharacter(character,): boolean {
      return isControl({ character, },);
    },
  )
    .some(Boolean,);
}

/**
 Reports whether every character of a non-empty value is one that bash, zsh and fish leave alone.

 @param value - Text to inspect.

 @returns Whether the value may be printed bare.

 @example
 ```ts
 isBare({ value: 'wg0' }); // true
 ```
 */
function isBare({ value, }: { readonly value: string; },): boolean {
  return Array.from(
    value,
    function bareCharacter(character,): boolean {
      return BARE_CHARACTERS.has(character,);
    },
  )
    .every(Boolean,);
}

/**
 Spells one character of a value inside an ANSI-C quoted string (`$'...'`) of bash and zsh.

 @param character - One character.

 @returns Its spelling.

 @example
 ```ts
 ansiCharacter({ character: '\n' }); // '\\n'
 ```
 */
function ansiCharacter({ character, }: { readonly character: string; },): string {
  if (character === '\\')
    return String.raw`\\`;
  if (character === '\'')
    return String.raw`\'`;
  if (character === '\n')
    return String.raw`\n`;
  if (character === '\t')
    return String.raw`\t`;
  if (isControl({ character, },)) {
    /**
     Code point of the control character.
     */
    const code = character.codePointAt(0,) ?? 0;
    /**
     Code point in two hexadecimal digits.
     */
    const hex = code.toString(HEXADECIMAL,)
      .padStart(
      HEX_DIGITS_IN_BYTE,
      '0',
      );
    // A C1 control is two bytes in UTF-8; `\xHH` alone would print one byte that is not valid text.
    return code >= FIRST_C1_CONTROL ? `\\xc2\\x${hex}` : `\\x${hex}`;
  }
  return character;
}

/**
 Spells one character of a value inside a single-quoted word of fish.

 @param character - One character.

 @returns Its spelling.

 @example
 ```ts
 fishSingleQuotedCharacter({ character: '\\' }); // '\\\\'
 ```
 */
function fishSingleQuotedCharacter({ character, }: { readonly character: string; },): string {
  if (character === '\\')
    return String.raw`\\`;
  if (character === singleQuote)
    return String.raw`\'`;
  return character;
}

/**
 Spells one character of a value inside a single-quoted word of PowerShell 7,
 where the ASCII apostrophe and the curly single quotation marks end the text and stand for themselves when doubled.

 @param character - One character.

 @returns Its spelling.

 @example
 ```ts
 powershellSingleQuotedCharacter({ character: "'" }); // "''"
 ```
 */
function powershellSingleQuotedCharacter({ character, }: { readonly character: string; },): string {
  if (POWERSHELL_SINGLE_QUOTES.has(character,))
    return character + character;
  return character;
}

/**
 Quotes a value as one single-quoted word for the shell given, when the value holds no control character.

 @param value - Text to put in a command.

 @param shell - Shell that reads the printed line.

 @returns The quoted text.

 @example
 ```ts
 singleQuotedWord({ value: "it's", shell: 'pwsh' }); // "'it''s'"
 ```
 */
function singleQuotedWord(
  {
    value,
    shell,
  }: {
    readonly value: string;
    readonly shell: ShellName;
  },
): string {
  /**
   The value with each character spelled as this shell spells it inside single quotes.
   */
  const spelling = shell === 'pwsh'
    ? powershellSingleQuotedCharacter
    : shell === 'fish'
      ? fishSingleQuotedCharacter
      : function posixCharacter(character: { readonly character: string; },): string {
        return character.character === singleQuote ? String.raw`'\''` : character.character;
      };
  /**
   The characters of the value, mapped to their spelling.
   */
  const spelled = Array.from(
    value,
    function spell(character,): string {
      /**
       One character with its code point isolated.
       */
      const single = { character, };
      return spelling(single,);
    },
  )
    .join('',);
  return `${singleQuote}${spelled}${singleQuote}`;
}

/**
 Quotes a value with a control character for bash and zsh in the ANSI-C form `$'...'`,
 so the printed line holds no control character and no line break.

 @param value - Text to put in a command.

 @returns The ANSI-C quoted word.

 @example
 ```ts
 posixControlWord({ value: 'a\nb' }); // "$'a\\nb'"
 ```
 */
function posixControlWord({ value, }: { readonly value: string; },): string {
  /**
   The value with each character written as an ANSI-C escape when it needs one.
   */
  const escaped = Array.from(
    value,
    function spell(character,): string {
      return ansiCharacter({ character, },);
    },
  )
    .join('',);
  return `$'${escaped}'`;
}

/**
 One piece of a fish word built character by character:
 the pieces finished so far and the ordinary characters collected since the last control character.
 */
type FishPieces = {
  /**
   Finished pieces of the word, in order.
   */
  readonly pieces: readonly string[];

  /**
   Ordinary characters not yet wrapped in single quotes.
   */
  readonly ordinary: string;
};

/**
 Quotes a value with a control character for fish,
 keeping each run of ordinary characters inside single quotes and writing each control character
 as fish's own escape beside it, so the printed line holds no control character and no line break.

 @param value - Text to put in a command.

 @returns The fish word.

 @example
 ```ts
 fishControlWord({ value: 'a\nb' }); // "'a'\\x0a'b'"
 ```
 */
function fishControlWord({ value, }: { readonly value: string; },): string {
  /**
   The pieces built so far, accumulated without a mutable local.
   */
  const built = Array.from(value,)
    .reduce<FishPieces>(
    function appendCharacter(
      state,
      character
    ): FishPieces {
      if (!isControl({ character, },)) {
        return {
          pieces: state.pieces,
          ordinary: state.ordinary + fishSingleQuotedCharacter({ character, },),
        };
      }
        /**
         Code point of the control character.
         */
      const code = character.codePointAt(0,) ?? 0;
        /**
         Finished ordinary run, or nothing when there is none.
         */
      const completed = state.ordinary === ''
        ? []
        : [`${singleQuote}${state.ordinary}${singleQuote}`,];
        // A C1 control is two bytes in UTF-8; fish's `\uXXXX` writes the character, `\xHH` only one byte.
        /**
         Escape of the control character in fish syntax.
         */
      const escape = ((code <= LAST_C0_CONTROL) || (code === FIRST_DELETE_OR_C1))
        ? `\\x${code.toString(HEXADECIMAL,)
          .padStart(
              HEX_DIGITS_IN_BYTE,
              '0',
            )}`
        : `\\u${code.toString(HEXADECIMAL,)
          .padStart(
              HEX_DIGITS_IN_CODE_UNIT,
              '0',
            )}`;
      return {
        pieces: [
          ...state.pieces,
          ...completed,
          escape,
        ],
        ordinary: '',
      };
    },
    {
      pieces: [],
      ordinary: '',
    },
    );
  /**
   Last ordinary run, wrapped in single quotes, or nothing when it is empty.
   */
  const last = built.ordinary === ''
    ? []
    : [`${singleQuote}${built.ordinary}${singleQuote}`,];
  return [
    ...built.pieces,
    ...last,
  ].join('',);
}

/**
 Spells one character of a value inside a double-quoted text of PowerShell 7,
 where a backtick starts an escape, `$` starts a variable and the ASCII double quote
 and the curly double quotation marks end the text.

 @param character - One character.

 @returns Its spelling.

 @example
 ```ts
 powershellDoubleQuotedCharacter({ character: '$' }); // '`$'
 ```
 */
function powershellDoubleQuotedCharacter({ character, }: { readonly character: string; },): string {
  if (character === '`')
    return '``';
  if (character === '$')
    return '`$';
  if (character === '"')
    return '`"';
  if (POWERSHELL_DOUBLE_QUOTES.has(character,))
    return character + character;
  /**
   Short backtick escape letter of this character, empty when it has none.
   */
  const named = powershellControlName({ character, },);
  if (named !== '')
    return `\`${named}`;
  if (isControl({ character, },)) {
    /**
     Code point of the control character in hexadecimal digits.
     */
    const code = (character.codePointAt(0,) ?? 0).toString(HEXADECIMAL,);
    return `\`u{${code}}`;
  }
  return character;
}

/**
 Quotes a value with a control character for PowerShell 7 in a double-quoted text with backtick escapes,
 so the printed line holds no control character and no line break.

 @param value - Text to put in a command.

 @returns The PowerShell word.

 @example
 ```ts
 powershellControlWord({ value: 'a\nb' }); // '"a`nb"'
 ```
 */
function powershellControlWord({ value, }: { readonly value: string; },): string {
  /**
   The value with each character written as a backtick escape when it needs one.
   */
  const escaped = Array.from(
    value,
    function spell(character,): string {
      return powershellDoubleQuotedCharacter({ character, },);
    },
  )
    .join('',);
  return `"${escaped}"`;
}

/**
 Quotes a value so the shell of the person reading the printed line reads it back as that one word.
 A value of safe characters is printed as it is for bash, zsh and fish;
 any other value is wrapped in single quotes spelled for that shell,
 with each single quote written as that shell needs it.
 A value with a control character, such as a newline or an escape,
 is written with escapes of that shell so that what is printed holds no control character and no line break:
 the ANSI-C form `$'...'` of bash and zsh,
 fish's own escapes beside single-quoted runs,
 or a double-quoted PowerShell 7 text with backtick escapes.
 PowerShell 7 never gets a bare word, because a word that starts with `@` splats a variable there.

 @param value - Text to put in a command.

 @param shell - Shell of the person who reads the printed line.

 @returns The quoted text.

 @throws Error when the value holds a NUL character, which no shell argument can hold.

 @example
 ```ts
 shellQuote({ value: "it's", shell: 'pwsh' }); // "'it''s'"
 ```
 */
export function shellQuote(
  {
    value,
    shell,
  }: {
    readonly value: string;
    readonly shell: ShellName;
  },
): string {
  if (value === '')
    return '\'\'';
  if (value.includes('\0',))
    throw new Error('A shell argument cannot contain a NUL character.',);
  if (!hasControl({ value, },)) {
    if ((shell !== 'pwsh') && isBare({ value, },))
      return value;
    return singleQuotedWord({
      value,
      shell,
    },);
  }
  if (shell === 'pwsh')
    return powershellControlWord({ value, },);
  if (shell === 'fish')
    return fishControlWord({ value, },);
  return posixControlWord({ value, },);
}
