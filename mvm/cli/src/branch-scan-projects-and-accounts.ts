/**
 The projects and accounts a line names: the handle a provider gives an account,
 and the number a project's or an account's own word names.

 Both are things a provider could bill, and neither is an address of a machine, so
 they are read here rather than with the shapes a machine's own identifier takes.
 A number is read only where the word that names a project or an account stands just
 in front of it: a line that names an account and prints a count somewhere else, such
 as the `account=another ... ms=12345` line a forced act's arm prints, holds no
 project's or account's number, and a quota answer that names a project in a URL and
 then prints the mebibytes it asked for holds none either.

 @module
 */

import {
  isAsciiDigit,
  tokensIn,
} from './branch-scan-characters.ts';

//region The words that name one

/**
 The words a line names a project, an account or a tenant with.
 */
const PROJECT_OR_ACCOUNT_WORDS: ReadonlySet<string> = new Set([
  'account',
  'accounts',
  'nic',
  'organisation',
  'organization',
  'project',
  'projects',
  'tenant',
  'tenants',
]);

/**
 The most words that may stand between such a word and the number it names: one,
 which is the word saying what the number is, as in `the account number <digits>
 billed it`. Nothing further, so a count the line prints in another clause is no
 account's number.
 */
const WORDS_NAMING_THE_NUMBER = 1;

/**
 Whether one word of a line names a project, an account or a tenant.
 
 @param text - one word of a line
 
 @returns whether the word is such a name, in either case it is written in

 @example
 ```ts
 isAProjectOrAccountWord('Project'); // true
 isAProjectOrAccountWord('BHS5');    // false
 ```
 */
function isAProjectOrAccountWord(text: string,): boolean {
  return PROJECT_OR_ACCOUNT_WORDS.has(text.toLowerCase(),);
}

/**
 Whether a line names a project, an account or a tenant in words.
 
 @param line - one line of the text being scanned
 
 @returns whether one of its words is such a name

 @example
 ```ts
 // Joined from its parts, so this file holds no account's number.
 const number = ['765', '4321'].join('');
 holdsAProjectOrAccountWord(`the account number ${number} billed it`); // true
 holdsAProjectOrAccountWord('the machine stood in BHS5');              // false
 ```
 */
export function holdsAProjectOrAccountWord(line: string,): boolean {
  return tokensIn(line,)
    .some(function isAProjectWord(token,) {
      return isAProjectOrAccountWord(token.text,);
    },);
}

//endregion The words that name one

//region The handles and numbers a provider writes one in

/**
 The letters an account handle opens with.
 */
const ACCOUNT_HANDLE_LETTERS = 2;

/**
 The fewest digits an account handle carries.
 */
const ACCOUNT_HANDLE_SHORTEST_NUMBER = 4;

/**
 The most digits an account handle carries.
 */
const ACCOUNT_HANDLE_LONGEST_NUMBER = 6;

/**
 The provider's own name an account handle ends with.
 */
const ACCOUNT_HANDLE_END = 'ovh';

/**
 How many parts an account handle's two hyphens cut it into.
 */
const ACCOUNT_HANDLE_PARTS = 3;

/**
 The shortest number a provider gives a project or an account.
 */
const SHORTEST_ACCOUNT_NUMBER = 5;

/**
 Whether a word is an account handle of the provider's own shape: two letters, a
 number of four to six digits, and the provider's name, joined by hyphens.
 
 @param text - one word of a line
 
 @returns whether it is two letters, four to six digits, and the provider's name

 @example
 ```ts
 // Joined from its parts, so this file holds no account's handle.
 const handle = ['zz', '12345', 'ovh'].join('-');
 looksLikeAnAccountHandle({ text: handle });          // true
 looksLikeAnAccountHandle({ text: ['zz', '1234', 'ovh'].join('-') }); // true
 ```
 */
function looksLikeAnAccountHandle({
  text,
}: {
  readonly text: string;
},): boolean {
  /**
   The handle's parts, split at its hyphens.
   */
  const parts = text.split('-',);
  if (parts.length !== ACCOUNT_HANDLE_PARTS) return false;
  /**
   The handle's three parts: its letters, its number and the provider's name.
   */
  const [lettersPart, numberPart, endPart,] = parts;
  if (lettersPart === undefined) return false;
  if (numberPart === undefined) return false;
  if (endPart === undefined) return false;
  if (lettersPart.length !== ACCOUNT_HANDLE_LETTERS) return false;
  for (const character of lettersPart) {
    /**
     The character lowercased, so a handle in capitals is no handle.
     */
    const lower = character.toLowerCase();
    if (lower !== character) return false;
    if (lower < 'a') return false;
    if (lower > 'z') return false;
  }
  if ((numberPart.length < ACCOUNT_HANDLE_SHORTEST_NUMBER)
    || (numberPart.length > ACCOUNT_HANDLE_LONGEST_NUMBER)) return false;
  for (const character of numberPart) {
    if (!isAsciiDigit(character,)) return false;
  }
  return endPart === ACCOUNT_HANDLE_END;
}

/**
 Whether a word is a number long enough to be a project's or an account's.
 
 @param text - one word of a line
 
 @returns whether it is digits only and at least five of them

 @example
 ```ts
 looksLikeAnAccountNumber({ text: '7654321' }); // true
 looksLikeAnAccountNumber({ text: '22' });      // false
 ```
 */
function looksLikeAnAccountNumber({
  text,
}: {
  readonly text: string;
},): boolean {
  if (text.length < SHORTEST_ACCOUNT_NUMBER) return false;
  for (const character of text) {
    if (!isAsciiDigit(character,)) return false;
  }
  return true;
}

/**
 Whether one of a line's words is the number a project's or an account's own word
 names, which is a word just in front of it.
 
 @param tokens - the line's words, in the order they stand
 
 @returns whether such a word stands a word or two before a number

 @example
 ```ts
 // Joined from its parts, so this file holds no account's number.
 const number = ['765', '4321'].join('');
 holdsANumberNamedByAWord({ tokens: tokensIn(`the account number ${number} billed it`) }); // true
 holdsANumberNamedByAWord({ tokens: tokensIn('the account was billed, and it ran 7654321 ms') }); // false
 ```
 */
function holdsANumberNamedByAWord({
  tokens,
}: {
  readonly tokens: readonly { readonly text: string }[];
},): boolean {
  /**
   How many words may follow the name, which is the one that says what the number is
   and the number itself.
   */
  const wordsAfterTheName = WORDS_NAMING_THE_NUMBER + 1;
  for (const [index, token,] of tokens.entries()) {
    if (!isAProjectOrAccountWord(token.text,)) continue;
    for (let offset = 1; offset <= wordsAfterTheName; offset += 1) {
      /**
       The word that stands that far after the name, which a number may be.
       */
      const candidate = tokens[index + offset];
      if (candidate === undefined) break;
      if (looksLikeAnAccountNumber({ text: candidate.text, },)) return true;
    }
  }
  return false;
}

/**
 Whether a line holds a project's or an account's own identifier, in either of the
 two shapes a provider writes one in: its handle, or the number its own word names.
 
 @param line - one line of the text being scanned
 
 @returns whether one of its words is such an identifier

 @example
 ```ts
 // Joined from its parts, so this file holds no account's handle.
 const handle = ['zz', '12345', 'ovh'].join('-');
 holdsAProjectOrAccountShape(`the account ${handle} billed it`); // true
 holdsAProjectOrAccountShape('the machine stood in BHS5');       // false
 ```
 */
export function holdsAProjectOrAccountShape(line: string,): boolean {
  /**
   The line's words, read once for both shapes.
   */
  const tokens = tokensIn(line,);
  return tokens.some(function isAnAccountHandle(token,) {
    return looksLikeAnAccountHandle({ text: token.text, },);
  },) || holdsANumberNamedByAWord({ tokens, },);
}

//endregion The handles and numbers a provider writes one in
