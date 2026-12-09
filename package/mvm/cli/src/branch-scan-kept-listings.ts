/**
 A listing of rented machines kept in a branch, which names every machine the
 project had at the moment it was read, whatever round rented them.

 This is the class that does not depend on the moment a scan runs. The live-label
 class can only refuse the label of a machine that is alive when it runs, and a
 listing kept as evidence was read at a moment whose living machines may be gone at
 the merge and alive again later, when a round gives a machine a name another round
 used before. Six files on `main` on 2026-11-30 were one round's whole listing of the
 project's machines, and each passed a scan whose listing of live machines was
 empty at the merge.

 So a listing is refused by its own shape, and no liveness is needed to refuse it.
 The shape is what `mvm list` prints, one machine a line, and every word and clause
 of it is the printer's own (`./cli.ts:297-314`): a label of the round's own shape,
 one of the state words that backend's printer writes, and then either the size the
 machine was given, inside one pair of parentheses, or the place it stands in,
 written as `in` and the region the backend reports. A word that reads as a state
 only in English (`in` on its own), a sentence's `in` followed by an article, and a
 size named outside the parentheses are prose, and a list of prose is not a
 machine's line.

 Two nets refuse a line. The first reads the printer's own shape, clause by clause,
 and it is the one the round's controls ask about every row, cut and join. The
 second reads the matcher this package carried before this round
 (`./branch-scan-kept-listings-on-main.ts`) and refuses a line that carries a
 printer's size clause or a printer's place clause anywhere after its label, behind
 whatever character stands before the clause and whatever words stand between: a
 shape found one at a time cannot leave the next one open. A line that matcher
 refused passes here only when it carries neither clause, which is prose, a row with
 no clause, and a size a person typed in words.

 @module
 */

import type { ScannedText, } from './branch-scan-additions.ts';
import { isAListingLineAsMainReadsIt, } from './branch-scan-kept-listings-on-main.ts';
import { LISTING_STATES, } from './listing-states.ts';

//region The shape one line of a listing has

/**
 The letters a round's prefix is made of, and the number of them before the hyphen.
 */
const ROUND_PREFIX_LETTERS = 2;

/**
 The clause `mvm list` prints after the virtual CPUs a machine was given.
 */
const VCPUS_CLAUSE = ' vCPUs';

/**
 The clause `mvm list` prints after the memory a machine was given, in gibibytes.
 */
const MEMORY_CLAUSE = ' GiB';

/**
 The word `mvm list` prints before the place a machine stands in.
 */
const PLACE_WORD = 'in';

/**
 What `mvm list` puts between the virtual CPUs and the memory of one size.
 */
const SIZE_SEPARATOR = ', ';

/**
 What `mvm list` puts between a machine's state and the clause after it: two spaces
 (`./cli.ts:292` and `:313`). It is the one separation a sentence does not write, and
 the second net asks for it so that a sentence's ` in ` stays prose.
 */
const CLAUSE_SEPARATOR = '  ';

/**
 Whether a character is a lowercase ASCII letter.
 
 @param character - one character of a label
 
 @returns whether it is `a` to `z`

 @example
 ```ts
 isALowerLetter('y'); // true
 isALowerLetter('Y'); // false
 ```
 */
function isALowerLetter(character: string,): boolean {
  return (character >= 'a') && (character <= 'z');
}

/**
 Whether a character is an uppercase ASCII letter.

 @param character - one character of a place's name

 @returns whether it is `A` to `Z`

 @example
 ```ts
 isAUpperLetter('B'); // true
 isAUpperLetter('b'); // false
 ```
 */
function isAUpperLetter(character: string,): boolean {
  return (character >= 'A') && (character <= 'Z');
}

/**
 Whether a character is an ASCII digit.

 @param character - one character of a number `mvm list` prints

 @returns whether it is `0` to `9`

 @example
 ```ts
 isADigit('8'); // true
 isADigit('x'); // false
 ```
 */
function isADigit(character: string,): boolean {
  return (character >= '0') && (character <= '9');
}

/**
 Whether a character separates two words or clauses of a line `mvm list` printed.

 The printer writes a space; a tab and the carriage return of a line read from a
 file with Windows line endings are read as the same separation, so a listing kept
 in such a file is still read as one.

 @param character - one character of a line

 @returns whether the character separates two clauses

 @example
 ```ts
 isAWhitespaceCharacter(' ');  // true
 isAWhitespaceCharacter('a');  // false
 ```
 */
function isAWhitespaceCharacter(character: string,): boolean {
  return (character === ' ')
    || (character === '\t')
    || (character === '\r');
}

/**
 Whether a character may stand after a round's prefix, in the rest of a label.
 
 @param character - one character of a label
 
 @returns whether it is a lowercase letter, a digit or a hyphen

 @example
 ```ts
 isALabelBody('1'); // true
 isALabelBody('Z'); // false
 ```
 */
function isALabelBody(character: string,): boolean {
  return isALowerLetter(character,)
    || isADigit(character,)
    || (character === '-');
}

/**
 How many characters of a line its label of a round's own shape takes, or 0 when the
 line does not begin with one.
 
 @param line - one line of the branch's text
 
 @returns the label's length, and 0 when no label of that shape opens the line

 @example
 ```ts
 labelLengthAtStartOf('yd-01 active (2 vCPUs, 8 GiB)');     // 5
 labelLengthAtStartOf('mvm-yd-01 active (2 vCPUs, 8 GiB)'); // 0
 ```
 */
function labelLengthAtStartOf(line: string,): number {
  for (let offset = 0; offset < ROUND_PREFIX_LETTERS; offset += 1) {
    if (!isALowerLetter(line.charAt(offset,),)) return 0;
  }
  if (line.charAt(ROUND_PREFIX_LETTERS,) !== '-') return 0;
  /* The IIFE keeps the read cursor out of this function's own scope: a `let` at a
     function's root is what `no-function-root-let` refuses. */
  return (function readLabel(): number {
    /**
     Read cursor over the label's body, advancing to its end.
     */
    let index = ROUND_PREFIX_LETTERS + 1;
    while ((index < line.length) && isALabelBody(line.charAt(index,),)) index += 1;
    // A prefix with no body is a prefix and not a machine's label.
    return (index === (ROUND_PREFIX_LETTERS + 1)) ? 0 : index;
  })();
}

/**
 How many characters of a line its state takes, or 0 when no state a printer writes
 opens the rest of the line.

 The state is matched whole: `shut off` and `in shutdown` are one state each, and
 `in` on its own is none, because no printer writes that word alone. The state must
 end at a separation too, so a longer word that begins with a state is no state.

 @param body - what stands after a label, from its first non-space character

 @returns the state's length, and 0 when none opens the text

 @example
 ```ts
 stateLengthAtStartOf('shut off (4 vCPUs, 8 GiB)');       // 8
 stateLengthAtStartOf('in the root makes the root use it'); // 0
 ```
 */
function stateLengthAtStartOf(body: string,): number {
  /* The IIFE keeps the read cursor out of this function's own scope: a `let` at a
     function's root is what `no-function-root-let` refuses. */
  return (function longestState(): number {
    /**
     Length of the longest state that opens the text, and 0 when none does.
     */
    let longest = 0;
    for (const state of LISTING_STATES) {
      if (!body.startsWith(state,)) continue;
      /**
       Whether the state ends where the text does, or at a separation.
       */
      const endsAtASeparation = (body.length === state.length)
        || (isAWhitespaceCharacter(body.charAt(state.length,),));
      if (!endsAtASeparation) continue;
      if (state.length > longest) longest = state.length;
    }
    return longest;
  })();
}

/**
 How many characters of a number `mvm list` prints take, from the text's first
 character, or 0 when no digit stands there.

 The printer writes each number through `String`, so `4` is a number and `4.5` is
 one too; the digits after a point are read only when there are some.

 @param text - the text the number opens

 @returns the number's length, and 0 when no digit opens it

 @example
 ```ts
 numberLengthAtStartOf('16 GiB)');  // 2
 numberLengthAtStartOf('x vCPUs)'); // 0
 ```
 */
function numberLengthAtStartOf(text: string,): number {
  /* The IIFE keeps the read cursor out of this function's own scope: a `let` at a
     function's root is what `no-function-root-let` refuses. */
  return (function readNumber(): number {
    /**
     Read cursor over the number's whole part.
     */
    let index = 0;
    while (isADigit(text.charAt(index,),)) index += 1;
    if (index === 0) return 0;
    /**
     The character after the whole part, which is the point of a number that has a
     fractional part.
     */
    const point = text.charAt(index,);
    if (point !== '.') return index;
    /**
     Read cursor over the number's fractional part.
     */
    let afterPoint = index + 1;
    while (isADigit(text.charAt(afterPoint,),)) afterPoint += 1;
    return (afterPoint === (index + 1)) ? index : afterPoint;
  })();
}

/**
 Whether a line's text opens with the size clause `mvm list` prints, which is the
 virtual CPUs and the memory the machine was given inside one pair of parentheses.

 The printer writes one form: a parenthesis, the numbers with their units, and the
 parenthesis that closes it, as `(2 vCPUs, 8 GiB)`, `(2 vCPUs)` or `(8 GiB)`. A
 number outside those parentheses, a parenthesis holding anything else, and a size
 named in a sentence are no size clause.

 @param text - what stands after a label and a state, from its first non-space character

 @returns whether the printer's size clause opens the text

 @example
 ```ts
 isASizeClauseAtStart('(4 vCPUs, 8 GiB) and no more'); // true
 isASizeClauseAtStart('with 4 vCPUs');                 // false
 ```
 */
function isASizeClauseAtStart(text: string,): boolean {
  if (!text.startsWith('(',)) return false;
  /**
   Length of the first number, which is the virtual CPUs' or, on a line that carries
   no virtual CPUs, the memory's.
   */
  const firstNumberLength = numberLengthAtStartOf(text.slice(1,),);
  if (firstNumberLength === 0) return false;
  /**
   The units and everything after them, from the first unit's own character.
   */
  const units = text.slice(1 + firstNumberLength,);
  if (units.startsWith(VCPUS_CLAUSE,)) {
    /**
     Everything after the virtual CPUs' clause.
     */
    const afterVcpus = units.slice(VCPUS_CLAUSE.length,);
    if (afterVcpus.startsWith(')',)) return true;
    if (!afterVcpus.startsWith(SIZE_SEPARATOR,)) return false;
    /**
     Everything after the separator, which begins with the memory's number.
     */
    const memory = afterVcpus.slice(SIZE_SEPARATOR.length,);
    /**
     Length of the memory's number.
     */
    const memoryNumberLength = numberLengthAtStartOf(memory,);
    if (memoryNumberLength === 0) return false;
    return memory.slice(memoryNumberLength,)
      .startsWith(`${MEMORY_CLAUSE})`,);
  }
  if (!units.startsWith(MEMORY_CLAUSE,)) return false;
  return units.slice(MEMORY_CLAUSE.length,)
    .startsWith(')',);
}

/**
 Whether a character may stand in the name of a place a machine stands in.

 Only a cloud backend names a place, and it writes the region's public name, which
 holds uppercase letters, digits and hyphens, as `BHS5`, `GRA11` and `EU-WEST-PAR`
 do (`./branch-scan.unit.test.ts:1078-1086` holds the names a branch may carry,
 read from this project's own listings).

 @param character - one character of a place's name

 @returns whether it may stand in a region's name

 @example
 ```ts
 isAPlaceWordCharacter('5'); // true
 isAPlaceWordCharacter('_'); // false
 ```
 */
function isAPlaceWordCharacter(character: string,): boolean {
  return isAUpperLetter(character,)
    || isALowerLetter(character,)
    || isADigit(character,)
    || (character === '-');
}

/**
 How many characters of a place's name take, from the text's first character, or 0
 when no name of that shape stands there.

 A region's name begins with a letter, holds only letters, digits and hyphens, and
 ends with a letter or a digit. It also holds at least one character no plain
 lowercase English word holds, which is what tells `BHS5` and `EU-WEST-PAR` from
 the `the` of a sentence; a spelling a listing lowercased is read as one too, so a
 listing whose region reached it in another case is still a listing.

 @param text - the text the name opens

 @returns the name's length, and 0 when no region's name opens the text

 @example
 ```ts
 placeWordLengthAtStartOf('BHS5 and its machines'); // 4
 placeWordLengthAtStartOf('the root of it');       // 0
 ```
 */
function placeWordLengthAtStartOf(text: string,): number {
  /* The IIFE keeps the read cursor out of this function's own scope: a `let` at a
     function's root is what `no-function-root-let` refuses. */
  return (function readPlaceWord(): number {
    /**
     Read cursor over the name.
     */
    let index = 0;
    /**
     Whether the name holds a character a plain lowercase word never holds.
     */
    let holdsAPlaceMark = false;
    while (index < text.length) {
      /**
       One character under the cursor.
       */
      const character = text.charAt(index,);
      if (!isAPlaceWordCharacter(character,)) break;
      if (!isALowerLetter(character,)) holdsAPlaceMark = true;
      index += 1;
    }
    if (index === 0) return 0;
    if (!holdsAPlaceMark) return 0;
    /**
     The name's first character, which must be a letter.
     */
    const first = text.charAt(0,);
    /**
     Whether the name opens with a letter, in either case.
     */
    const startsWithALetter = isALowerLetter(first,)
      || isAUpperLetter(first,);
    if (!startsWithALetter) return 0;
    if (text.charAt(index - 1,) === '-') return 0;
    return index;
  })();
}

/**
 What one literal of a clause reads as, when a line's text is read against it.
 */
type LiteralRead = 'cut' | 'matched' | 'mismatched';

/**
 How one literal of a clause reads at one offset of a line's text.

 `matched` means every character of the literal stands there, `cut` means the text
 ended inside the literal, which is where a row a terminal or a log truncated ends,
 and `mismatched` means a character of the text is not the literal's next one.

 @param text - one line's text

 @param from - offset the literal is read from

 @param literal - the literal a printer writes there

 @returns how the literal reads

 @example
 ```ts
 readLiteralOf({ from: 1, literal: ' vCPUs', text: '(8 GiB)' }); // 'mismatched'
 ```
 */
function readLiteralOf({
  from,
  literal,
  text,
}: {
  readonly from: number;
  readonly literal: string;
  readonly text: string;
},): LiteralRead {
  /* The IIFE keeps the read cursor out of this function's own scope: a `let` at a
     function's root is what `no-function-root-let` refuses. */
  return (function readLiteral(): LiteralRead {
    /**
     Read cursor over the literal and over the text beside it.
     */
    let index = 0;
    while (index < literal.length) {
      if ((from + index) >= text.length) return 'cut';
      if (text.charAt(from + index,) !== literal.charAt(index,)) return 'mismatched';
      index += 1;
    }
    return 'matched';
  })();
}

/**
 Where the number a printer writes ends, read from one offset of a line's text.

 A printer writes each number through `String`, so `4` is a number and `4.5` is one;
 a text that ends inside a number ends after some of its characters and before the
 next, which is where a truncated row ends.

 @param text - one line's text

 @param from - offset the number is read from

 @returns the offset after the number's characters, which is `from` when no digit
 stands there

 @example
 ```ts
 digitsEndAtStartOf({ from: 1, text: '(16 GiB)' }); // 3
 digitsEndAtStartOf({ from: 1, text: '(16.5 GiB)' }); // 5
 ```
 */
function digitsEndAtStartOf({
  from,
  text,
}: {
  readonly from: number;
  readonly text: string;
},): number {
  /* The IIFE keeps the read cursor out of this function's own scope: a `let` at a
     function's root is what `no-function-root-let` refuses. */
  return (function readDigits(): number {
    /**
     Read cursor over the number's whole part.
     */
    let index = from;
    while (isADigit(text.charAt(index,),)) index += 1;
    if (index === from) return from;
    if (text.charAt(index,) !== '.') return index;
    /**
     Read cursor over the number's fractional part, which a truncated row may end
     inside.
     */
    let afterPoint = index + 1;
    while (isADigit(text.charAt(afterPoint,),)) afterPoint += 1;
    return afterPoint;
  })();
}

/**
 Whether a line's text is a cut of the size clause `mvm list` prints: the text ends
 inside that clause, after some of the characters the printer would have written.

 A terminal's wrap, a `cut -c1-N` and a log's truncation leave a row ending at any
 character of the clause, and the row still carries its label: `… running  (`,
 `… running  (2 vCPUs`, `… running  (2 vCPUs, ` and `… running  (2 vCPUs, 8 GiB`
 are one row's cuts. A whole clause is no cut, and a number or a parenthesis that is
 not the printer's own is none either.

 @param text - what stands after a label and a state, from its first non-space
 character

 @returns whether the line ends inside the printer's size clause

 @example
 ```ts
 isAProperSizePrefix('(2 vCPUs, 8 GiB'); // true
 isAProperSizePrefix('(2 vCPUs, 8 GiB)'); // false
 ```
 */
function isAProperSizePrefix(text: string,): boolean {
  if (!text.startsWith('(',)) return false;
  /**
   Offset after the first number, which is the virtual CPUs' or, on a line that
   carries no virtual CPUs, the memory's.
   */
  const numberEnd = digitsEndAtStartOf({
    from: 1,
    text,
  },);
  if (numberEnd === text.length) return true;
  if (numberEnd === 1) return false;
  /**
   How the virtual CPUs' unit reads from the number's end.
   */
  const vcpus = readLiteralOf({
    from: numberEnd,
    literal: VCPUS_CLAUSE,
    text,
  },);
  if (vcpus === 'cut') return true;
  if (vcpus === 'matched') {
    /**
     Offset after the virtual CPUs' clause.
     */
    const afterVcpus = numberEnd + VCPUS_CLAUSE.length;
    if (afterVcpus === text.length) return true;
    if (text.charAt(afterVcpus,) === ')') return false;
    /**
     How the separator between the two sizes reads.
     */
    const separator = readLiteralOf({
      from: afterVcpus,
      literal: SIZE_SEPARATOR,
      text,
    },);
    if (separator === 'cut') return true;
    if (separator === 'mismatched') return false;
    /**
     Offset after the memory's number.
     */
    const memoryEnd = digitsEndAtStartOf({
      from: afterVcpus + SIZE_SEPARATOR.length,
      text,
    },);
    if (memoryEnd === text.length) return true;
    /**
     How the memory's unit reads from its number's end.
     */
    const memory = readLiteralOf({
      from: memoryEnd,
      literal: MEMORY_CLAUSE,
      text,
    },);
    if (memory === 'cut') return true;
    if (memory === 'mismatched') return false;
    return (memoryEnd + MEMORY_CLAUSE.length) === text.length;
  }
  /**
   How the memory's unit reads, on a line that carries no virtual CPUs.
   */
  const memoryOnly = readLiteralOf({
    from: numberEnd,
    literal: MEMORY_CLAUSE,
    text,
  },);
  if (memoryOnly === 'cut') return true;
  if (memoryOnly === 'mismatched') return false;
  return (numberEnd + MEMORY_CLAUSE.length) === text.length;
}

/**
 Whether a line's text is a cut of the place clause `mvm list` prints: the text ends
 after the word `in` and some of the region's characters, or after `in` alone.

 A truncation can stop after `i`, after `in`, after `in `, or inside a region's name,
 as `in B`, `in EU-` and `in EU-WEST-` do. A whole region's name is no cut, and the
 printer writes no `in` that a letter, a digit or a hyphen does not follow.

 @param text - what stands after a label and a state, from its first non-space
 character

 @returns whether the line ends inside the printer's place clause

 @example
 ```ts
 isAProperPlacePrefix('in EU-'); // true
 isAProperPlacePrefix('in BHS5'); // false
 ```
 */
function isAProperPlacePrefix(text: string,): boolean {
  if (text.length === 0) return false;
  if (text.length < (PLACE_WORD.length + 1)) return `${PLACE_WORD} `.startsWith(text,);
  if (!text.startsWith(`${PLACE_WORD} `,)) return false;
  /**
   The region's characters and whatever follows them, from the region's first.
   */
  const place = text.slice(PLACE_WORD.length + 1,);
  if (place.length === 0) return true;
  /**
   The region's first character, which must be a letter for a name to follow.
   */
  const first = place.charAt(0,);
  if ((!isALowerLetter(first,)) && (!isAUpperLetter(first,))) return false;
  /* The IIFE keeps the read cursor out of this function's own scope: a `let` at a
     function's root is what `no-function-root-let` refuses. */
  return (function readsOnlyPlaceCharacters(): boolean {
    for (const character of place) {
      if (!isAPlaceWordCharacter(character,)) return false;
    }
    // A whole name is no cut, and one that ends at a hyphen is a cut still.
    return placeWordLengthAtStartOf(place,) !== place.length;
  })();
}

/**
 Whether a line's text is a cut of a clause `mvm list` prints, whose end the line
 no longer holds.

 A row a terminal wrapped, a command cut and a log truncated ends inside the clause
 the printer would have written there, and the row still names its machine: a cut
 row is a listing's line, and no other line is read by this rule.

 @param text - what stands after a label and a state, from its first non-space
 character

 @returns whether the line ends inside a size clause or a place clause

 @example
 ```ts
 isAClauseTheLineEndsInside('(2 vCPUs, 8 GiB'); // true
 isAClauseTheLineEndsInside('in EU-');          // true
 isAClauseTheLineEndsInside('in the plan');     // false
 ```
 */
function isAClauseTheLineEndsInside(text: string,): boolean {
  return isAProperSizePrefix(text,)
    || isAProperPlacePrefix(text,);
}

/**
 Whether a line's text opens with the place clause `mvm list` prints, which is the
 word `in` and the region a cloud machine stands in.

 The printer writes the clause only for a backend whose machines stand in more than
 one place (`./cli.ts:292`), and the region's own name after it. A sentence's `in`
 followed by an article, a pronoun or any other lowercase word is no place clause,
 and whatever character a person puts after the region of a quoted row stands where a
 region's name cannot continue: a period, a bracket, a quote, a backtick or an
 escape is read as the clause's end, so a row quoted in a sentence is still a row.

 @param text - what stands after a label and a state, from its first non-space character

 @returns whether the printer's place clause opens the text

 @example
 ```ts
 isAPlaceClauseAtStart('in BHS5');           // true
 isAPlaceClauseAtStart('in BHS5.');          // true
 isAPlaceClauseAtStart('in the root of it'); // false
 ```
 */
function isAPlaceClauseAtStart(text: string,): boolean {
  if (!text.startsWith(`${PLACE_WORD} `,)) return false;
  /**
   The region and everything after it, from the region's first character.
   */
  const place = text.slice(PLACE_WORD.length + 1,);
  /**
   Length of the region's name, and 0 when no name of that shape stands there. The
   name's own characters are the only ones this reads: whatever stands after them
   cannot continue the name, so the clause is the same clause wherever the row ends.
   */
  return placeWordLengthAtStartOf(place,) !== 0;
}

/**
 Whether a line is one machine's line of a listing `mvm list` printed.
 
 A line is such a line when the printer's own shape refuses it: a label of a round's
 own shape, a state a backend's printer writes, and then the size clause, the place
 clause, or the beginning of one where the line ends. Or when the matcher this
 package carried before this round refused it and neither of the round's two named
 exceptions applies.
 
 @param line - one line of the branch's text
 
 @returns whether the line is a listing's line for one machine

 @example
 ```ts
 isAListingLine('the log came from yd-01');            // false
 isAListingLine('mvm --backend ovh list --prefix yd-'); // false
 isAListingLine('an active machine is not a line');     // false
 ```
 */
export function isAListingLine(line: string,): boolean {
  return refusesThePrintersShape(line,)
    || refusesTheRuleOnMain(line,);
}

/**
 Whether the printer's own shape refuses a line, clause by clause.
 
 A line is such a line when it opens with a label of a round's own shape, the state
 that follows is one a backend's printer writes, and the line then carries either
 the size clause or the place clause the printer writes, or ends inside one of them.
 A command line that would print a listing carries none of those, and neither does
 prose that names one machine or uses one of the state words as an English word.
 
 @param line - one line of the branch's text
 
 @returns whether the printer's shape refuses the line

 @example
 ```ts
 refusesThePrintersShape('yd-01 active  (2 vCPUs, 8 GiB)'); // true
 refusesThePrintersShape('the log came from yd-01');         // false
 ```
 */
function refusesThePrintersShape(line: string,): boolean {
  /**
   How many characters the line's label takes, and 0 when it opens with none.
   */
  const labelLength = labelLengthAtStartOf(line,);
  if (labelLength === 0) return false;
  /**
   What stands after the label, which begins with the machine's state.
   */
  const afterLabel = line.slice(labelLength,)
    .trimStart();
  /**
   How many characters the state takes, and 0 when no state a printer writes opens
   the rest of the line.
   */
  const stateLength = stateLengthAtStartOf(afterLabel,);
  if (stateLength === 0) return false;
  /**
   What stands after the state, which begins with the size or the place clause.
   */
  const afterState = afterLabel.slice(stateLength,)
    .trimStart();
  return isASizeClauseAtStart(afterState,)
    || isAPlaceClauseAtStart(afterState,)
    || isAClauseTheLineEndsInside(afterState,);
}

//endregion The shape one line of a listing has

//region The second net: the matcher this package carried before this round

/**
 Whether the printer's size clause begins at the text's first character, which is
 the one after the parenthesis: a number, then ` vCPUs` or ` GiB`.

 The clause need not end here: a row a terminal cut short, or one a person shortened
 with three dots, holds the clause's beginning and not its end, and it is a
 machine's row all the same.

 @param text - the text after the parenthesis that opens a size clause

 @returns whether a printer's size clause begins there

 @example
 ```ts
 isASizeClauseBeginning('2 vCPUs, 8 GiB)'); // true
 isASizeClauseBeginning('2 vCPUs, 8 G...'); // true
 isASizeClauseBeginning('see the log');      // false
 ```
 */
function isASizeClauseBeginning(text: string,): boolean {
  /**
   Offset after the number the clause's first unit follows, and 0 when no digit
   opens the text.
   */
  const numberEnd = digitsEndAtStartOf({
    from: 0,
    text,
  },);
  if (numberEnd === 0) return false;
  return (readLiteralOf({
    from: numberEnd,
    literal: VCPUS_CLAUSE,
    text,
  },) === 'matched')
    || (readLiteralOf({
      from: numberEnd,
      literal: MEMORY_CLAUSE,
      text,
    },) === 'matched');
}

/**
 Whether a printer's size clause stands anywhere in a text: a parenthesis, a number,
 then ` vCPUs` or ` GiB`.

 Nothing is asked of the character before the parenthesis. A copy that lost the
 printer's two spaces, one that kept a no-break or a thin space in their place, and
 one that glued the clause to the state before it all wrote the printer's own clause,
 and that clause is what names the size a machine was given. The unit must be there,
 because a lone parenthesis is no clause a person would write.

 @param text - what stands after a label, as the line wrote it

 @returns whether a printer's size clause stands somewhere in the text

 @example
 ```ts
 holdsAPrinterSizeClause(' active (2 vCPUs, 8 GiB)');   // true
 holdsAPrinterSizeClause(' active\u00A0(2 vCPUs, 8 GiB)'); // true, a no-break space there
 holdsAPrinterSizeClause(' and it took 2 vCPUs, 8 GiB'); // false, no parenthesis
 ```
 */
function holdsAPrinterSizeClause(text: string,): boolean {
  /* The IIFE keeps the read cursor out of this function's own scope: a `let` at a
     function's root is what `no-function-root-let` refuses. */
  return (function scan(): boolean {
    /**
     Offset of the next parenthesis, and -1 once none follows.
     */
    let at = text.indexOf('(',);
    while (at !== (-1)) {
      if (isASizeClauseBeginning(text.slice(at + 1,),)) return true;
      at = text.indexOf(
        '(',
        at + 1,
      );
    }
    return false;
  })();
}

/**
 Whether a printer's place clause stands at one offset of a text: the word `in`, a
 space, and a region's name.

 A name that has a mark of a region's own, an uppercase letter, a digit or a hyphen,
 is a region's name wherever the word stands before it, so a clause behind a
 no-break space or glued to the state before it is one clause still. A name that has
 none, letters only, is a region's name when the printer's own two spaces stand
 before the word, which is what keeps a sentence's single-space ` in the` prose. A
 cut leaves a row ending right after `in ` or at a hyphen of its region, with no
 whole name to read, and that cut clause is a place clause wherever it stands.

 @param text - the text the clause is read at

 @param at - offset the word `in` stands at

 @returns whether a printer's place clause stands there

 @example
 ```ts
 aPlaceClauseAt({ at: 0, text: 'in BHS5 ' });        // true
 aPlaceClauseAt({ at: 0, text: ' in the root' });    // false, one space and no mark
 aPlaceClauseAt({ at: 0, text: '  in the root' });   // true, the printer's two spaces
 aPlaceClauseAt({ at: 0, text: 'in EU-' });          // true, a cut at a hyphen
 ```
 */
function aPlaceClauseAt({
  at,
  text,
}: {
  readonly at: number;
  readonly text: string;
},): boolean {
  if (!text.startsWith(
    `${PLACE_WORD} `,
    at,
  )) return false;
  /**
   Offset the region's name stands at.
   */
  const nameStart = at + PLACE_WORD.length
    + 1;
  /**
   The region's name and whatever follows it, from the name's first character.
   */
  const name = text.slice(nameStart,);
  if (placeWordLengthAtStartOf(name,) > 0) return true;
  if (isACutPlaceName(name,)) return true;
  /**
   The two characters before the word, which a lowercase name needs to be one.
   */
  const twoBefore = Math.max(
    at - 2,
    0,
  );
  return text.slice(
    twoBefore,
    at,
  ) === CLAUSE_SEPARATOR;
}

/**
 Whether a text is a region's name a cut left incomplete: nothing at all, or the
 characters a region's name is made of, ending at a hyphen.

 A terminal's wrap and a `cut -c1-N` can leave a row ending right after `in `, which
 is a name holding nothing, and one ending at a hyphen of its region, which is a name
 a hyphen ends. A whole lowercase word is no cut: it ends at a letter, which is what
 keeps the `the` of a sentence prose.

 @param text - what stands after the word `in` and its space

 @returns whether the text is a cut of a region's name

 @example
 ```ts
 isACutPlaceName('');         // true
 isACutPlaceName('EU-');      // true
 isACutPlaceName('EU-WEST-'); // true
 isACutPlaceName('the');      // false
 ```
 */
function isACutPlaceName(text: string,): boolean {
  if (text === '') return true;
  if (text.charAt(text.length - 1,) !== '-') return false;
  /**
   The name's first character, which must be a letter.
   */
  const first = text.charAt(0,);
  if ((!isALowerLetter(first,)) && (!isAUpperLetter(first,))) return false;
  for (const character of text) {
    if (!isAPlaceWordCharacter(character,)) return false;
  }
  return true;
}

/**
 Whether a printer's place clause stands anywhere in a text.

 @param text - what stands after a label, as the line wrote it

 @returns whether a printer's place clause stands somewhere in the text

 @example
 ```ts
 holdsAPrinterPlaceClause(' active  in BHS5'); // true
 holdsAPrinterPlaceClause(' active in the plan'); // false
 ```
 */
function holdsAPrinterPlaceClause(text: string,): boolean {
  /* The IIFE keeps the read cursor out of this function's own scope: a `let` at a
     function's root is what `no-function-root-let` refuses. */
  return (function scan(): boolean {
    /**
     The text a place clause opens with.
     */
    const marker = `${PLACE_WORD} `;
    /**
     Offset of the next marker, and -1 once none follows.
     */
    let at = text.indexOf(marker,);
    while (at !== (-1)) {
      if (aPlaceClauseAt({
        at,
        text,
      },)) return true;
      at = text.indexOf(
        marker,
        at + 1,
      );
    }
    return false;
  })();
}

/**
 Whether the matcher this package carried before this round refused the line, and the
 line holds a printer's size clause or a printer's place clause anywhere after its
 label.

 Those two clauses are the whole of what a listing's row carries besides its label:
 so a line the matcher refused passes here only when it carries neither, which is
 prose, a row with no clause, or a size a person typed in words. Whatever character
 stands before the clause and whatever words stand between the label and it, the line
 is refused.

 @param line - one line of the branch's text

 @returns whether the matcher on `main` refused the line and the line carries a
 printer's size or place clause

 @example
 ```ts
 refusesTheRuleOnMain('yd-01 active zz-02 no state (2 vCPUs, 8 GiB)'); // true
 refusesTheRuleOnMain('yd-01 in the root of the tree');                // false
 ```
 */
function refusesTheRuleOnMain(line: string,): boolean {
  if (!isAListingLineAsMainReadsIt(line,)) return false;
  /**
   What stands after the label, which is where a listing's state and clauses stand.
   */
  const afterLabel = line.slice(labelLengthAtStartOf(line,),);
  return holdsAPrinterSizeClause(afterLabel,)
    || holdsAPrinterPlaceClause(afterLabel,);
}

//endregion The second net: the matcher this package carried before this round


//region Which places hold one

/**
 The places a branch's text holds a listing of rented machines at.
 
 Every added line that is a listing's line is such a place, so a round is told each
 line to remove. The lines are refused whether or not their machines are alive when
 the scan runs, which is what the live-label class cannot do.
 
 @param additions - every piece of the branch's text
 
 @returns the places a listing stands at, in the order they were handed in

 @example
 ```ts
 keptListingsIn({ additions }); // ['doc/evidence/list.txt:1', 'doc/evidence/list.txt:2']
 ```
 */
export function keptListingsIn({
  additions,
}: {
  readonly additions: readonly ScannedText[];
},): readonly ScannedText['location'][] {
  /**
   The places found so far, in the order they were handed in.
   */
  const places: ScannedText['location'][] = [];
  for (const addition of additions) {
    if (!isAListingLine(addition.text,)) continue;
    places.push(addition.location,);
  }
  return places;
}

/**
 Whether one place is a place {@link keptListingsIn} named.
 
 @param place - the place to look for

 @param places - every place a listing stands at
 
 @returns whether the place holds a listing's line

 @example
 ```ts
 isAListingPlace({ place, places }); // true
 ```
 */
export function isAListingPlace({
  place,
  places,
}: {
  readonly place: ScannedText['location'];
  readonly places: readonly ScannedText['location'][];
},): boolean {
  return places.some(function isTheSamePlace(candidate,) {
    if (candidate.kind !== place.kind) return false;
    if ((candidate.kind === 'commit-message-line') || (place.kind === 'commit-message-line')) {
      return (candidate.kind === 'commit-message-line')
        && (place.kind === 'commit-message-line')
        && (candidate.commit === place.commit)
        && (candidate.line === place.line);
    }
    if (candidate.path !== place.path) return false;
    if (candidate.kind === 'added-line') {
      return (place.kind === 'added-line') && (candidate.line === place.line);
    }
    return place.kind === 'new-file-name';
  },);
}

//endregion Which places hold one
