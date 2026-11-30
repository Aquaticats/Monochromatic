/**
 The characters a line is read through: what may continue a machine's name, what
 makes a word, and how a word is split off a line.

 Every reader of a shape in this folder starts here, so one rule decides what a
 word is and each shape reads the same words.

 @module
 */

//region Characters

/**
 Whether a character continues a machine's name, which is what makes a label found
 in a line the whole label rather than the start of a longer one: `zz-live-onex` is
 another machine than `zz-live-one`, while `zz-live-one-guest-build.log` names the
 file of the machine `zz-live-one`.
 
 @param character - one character, or the empty string past either end of a line
 
 @returns whether it is an ASCII letter or digit

 @example
 ```ts
 extendsALabel('x');   // true
 extendsALabel('-');   // false
 extendsALabel('');    // false
 ```
 */
export function extendsALabel(character: string,): boolean {
  /**
   The character lowercased, so one test covers both cases and no letter outside
   ASCII counts.
   */
  const lower = character.toLowerCase();
  return ((lower >= 'a') && (lower <= 'z'))
    || ((lower >= '0') && (lower <= '9'));
}

/**
 Whether a character is an ASCII digit.
 
 @param character - one character, or the empty string past either end of a line
 
 @returns whether it is `0` to `9`

 @example
 ```ts
 isAsciiDigit('7'); // true
 isAsciiDigit('a'); // false
 ```
 */
export function isAsciiDigit(character: string,): boolean {
  return (character >= '0') && (character <= '9');
}

/**
 Whether a character is a hexadecimal digit of either case.
 
 @param character - one character, or the empty string past either end of a line
 
 @returns whether it is `0` to `9`, `a` to `f`, or `A` to `F`

 @example
 ```ts
 isHexDigit('f'); // true
 isHexDigit('g'); // false
 ```
 */
export function isHexDigit(character: string,): boolean {
  /**
   The character lowercased, so `A` to `F` need no second range.
   */
  const lower = character.toLowerCase();
  return isAsciiDigit(lower,)
    || ((lower >= 'a') && (lower <= 'f'));
}

/**
 Whether a character is base64, which a key's digest and its material are written
 in. A colon counts here because one of the digests is written with colons between
 its pairs.
 
 @param character - one character, or the empty string past either end of a line
 
 @returns whether it is a letter, a digit, `+`, `/`, `=`, or `:`

 @example
 ```ts
 isBase64('A'); // true
 isBase64(' '); // false
 ```
 */
export function isBase64(character: string,): boolean {
  return extendsALabel(character,)
    || ('+/=:'.includes(character,));
}

/**
 Punctuation a word of a line may carry, so one token holds a whole address with
 its port, or a path, instead of splitting it into pieces no shape recognises.
 */
const TOKEN_PUNCTUATION: string = '-_:/+@.';

/**
 Whether a character belongs to a word of a line.
 
 @param character - one character
 
 @returns whether it is an ASCII letter, a digit, or {@link TOKEN_PUNCTUATION}

 @example
 ```ts
 isTokenCharacter(':'); // true
 isTokenCharacter(' '); // false
 ```
 */
function isTokenCharacter(character: string,): boolean {
  return extendsALabel(character,)
    || TOKEN_PUNCTUATION.includes(character,);
}

//endregion Characters

//region Words

/**
 One word of a line: the characters between two that are not token characters.
 */
export type TokenInLine = {
  /**
   Where in the line the word starts, so a caller compares it with another
   position in that line.
   */
  readonly at: number;
  /**
   The word itself.
   */
  readonly text: string;
};

/**
 Splits a line into the words a shape is recognised in.
 
 @param line - one line of a file, a file name, or a commit message
 
 @returns every word in the order it stands, each with where it starts

 @example
 ```ts
 tokensIn('it answered on 10.0.0.5:22'); // [{ at: 15, text: '10.0.0.5:22' }]
 ```
 */
export function tokensIn(line: string,): readonly TokenInLine[] {
  /* The IIFE keeps the scan cursor out of this function's own scope: a `let` at a
     function's root is what `no-function-root-let` refuses. */
  return (function collect(): readonly TokenInLine[] {
    /**
     The words found so far, in the order they stand.
     */
    const tokens: TokenInLine[] = [];
    /**
     Scan cursor over `line`, advancing to its end in one pass.
     */
    let index = 0;
    while (index < line.length) {
      if (!isTokenCharacter(line.charAt(index,),)) {
        index += 1;
        continue;
      }
      /**
       Inclusive start of the word the cursor stands in.
       */
      const start = index;
      while ((index < line.length) && isTokenCharacter(line.charAt(index,),)) {
        index += 1;
      }
      tokens.push({
        at: start,
        text: line.slice(
          start,
          index,
        ),
      },);
    }
    return tokens;
  })();
}

/**
 Cuts a word's trailing periods off, which a sentence puts after an address and a
 shape cannot use.
 
 @param text - one word of a line
 
 @returns the word without the periods that end it

 @example
 ```ts
 // Joined from its labels, so this file holds no machine's name.
 const host = ['vps', '1a2b3c4d', 'vps', 'ovh', 'ca'].join('.');
 withoutTrailingDots(`${host}.`); // the same host without the period a sentence ends it with
 ```
 */
export function withoutTrailingDots(text: string,): string {
  /* The IIFE keeps the cut cursor out of this function's own scope: a `let` at a
     function's root is what `no-function-root-let` refuses. */
  return (function cut(): string {
    /**
     One past the last character that is not a period.
     */
    let end = text.length;
    while ((end > 0) && (text.charAt(end - 1,) === '.')) end -= 1;
    return text.slice(
      0,
      end,
    );
  })();
}

//endregion Words
