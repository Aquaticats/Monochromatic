/**
 Word folding, branch-kind and scope thinning, and per-place run-commit names.

 @module
 */

import {
  createHash,
  randomBytes,
} from "node:crypto";
import {
  realpath,
  stat,
} from "node:fs/promises";
import { basename, } from "node:path";

import { gitQueryOf, } from "./commit-git-query.ts";
import {
  nameLimitsOfProvider,
  type PlaceNameLimits,
} from "./place-name-limits.ts";

//region Constants

/**
 Hexadecimal characters kept from the SHA-256 digest of the worktree path.
 */
const WORKTREE_HASH_HEX_LENGTH = 12;

/**
 Shortest head \`run\` can fill when the cut words are empty.
 */
const RUN_FALLBACK_LENGTH = 3;

/**
 Lowest and highest code points of the combining marks left after NFD
 decomposition, which are dropped so an accent folds to its plain letter.
 */
const COMBINING_MARK_LOW = 0x03_00;
/**
 Highest code point of the combining marks left after NFD decomposition, which
 are dropped so an accent folds to its plain letter.
 */
const COMBINING_MARK_HIGH = 0x03_6F;

/**
 Offset from an upper-case ASCII letter code point to its lower-case letter.
 */
const ASCII_CASE_OFFSET = 32;

//endregion Constants

//region Words

/**
 Folds one text into lowercase ASCII letters and digits separated by single
 hyphens: accents are stripped, every other character run becomes one hyphen,
 and leading and trailing hyphens go.

 @param text - text to fold

 @returns folded words, empty when nothing usable is left

 @example
 ```ts
 wordsOf('Fix: MVM CLI, long names!'); // 'fix-mvm-cli-long-names'
 ```
 */
export function wordsOf(text: string,): string {
  /**
   Folded words built one character at a time.
   */
  const state = {
    separator: false,
    words: '',
  };
  for (const character of text.normalize('NFD',)) {
    /**
     Code point of this decomposed character.
     */
    const code = character.codePointAt(0,);
    if ((code !== undefined) && (code >= COMBINING_MARK_LOW)
      && (code <= COMBINING_MARK_HIGH))
      continue;
    if (((character >= 'a') && (character <= 'z'))
      || ((character >= '0') && (character <= '9'))) {
      if (state.separator && (state.words !== ''))
        state.words += '-';
      state.words += character;
      state.separator = false;
      continue;
    }
    if ((character >= 'A') && (character <= 'Z')) {
      if (state.separator && (state.words !== ''))
        state.words += '-';
      state.words += String.fromCodePoint((code ?? 0) + ASCII_CASE_OFFSET,);
      state.separator = false;
      continue;
    }
    state.separator = true;
  }
  return state.words;
}

/**
 Cuts folded words at a word boundary so they fit a character budget, never in
 the middle of a word unless one word alone is longer than the budget.

 @param words - folded words, hyphens between words

 @param budget - most characters the result may have

 @returns the longest whole-word prefix within the budget, or the first word cut to the budget

 @example
 ```ts
 cutAtAWord({ words: 'the-memory-of-a-rented-machine', budget: 12 }); // 'the-memory'
 ```
 */
export function cutAtAWord({
  words,
  budget,
}: {
  readonly words: string;
  readonly budget: number;
},): string {
  if (budget <= 0)
    return '';
  if (words.length <= budget)
    return words;
  /**
   Last hyphen inside the budget, or -1 when the first word already is longer.
   */
  const hyphenAt = words.slice(
    0,
    budget + 1,
  )
    .lastIndexOf('-',);
  if (hyphenAt > 0)
    return words.slice(
      0,
      hyphenAt,
    );
  return words.slice(
    0,
    budget,
  );
}

/**
 Folds a caller's name prefix into valid lowercase words and checks it is not
 empty. Two lowercase letters stay valid, so an old round's prefix still works.

 @param prefix - words the caller gave, such as `qd`, `fix-lint` or `Fix lint!`

 @returns the folded words ending in one hyphen

 @throws Error when nothing usable is left

 @example
 ```ts
 normaliseRunCommitPrefix('qd'); // 'qd-'
 normaliseRunCommitPrefix('Fix lint'); // 'fix-lint-'
 ```
 */
export function normaliseRunCommitPrefix(prefix: string,): string {
  /**
   Folded words without a trailing hyphen.
   */
  const words = wordsOf(prefix,);
  if (words === '') {
    throw new Error(
      `run-commit --prefix needs words of lowercase letters and digits, and '${prefix}' has none: give words such as 'fix-lint' or a round's two letters such as 'qd'`,
    );
  }
  return `${words}-`;
}

//endregion Words

/**
 The twelve hexadecimal characters of the worktree path's digest, keeping two
 worktrees apart.

 @param root - any directory inside the worktree

 @returns twelve lowercase hexadecimal characters

 @throws Error when Git cannot name the worktree

 @example
 
 */
export async function worktreeDigestOf({ root, }: { readonly root: string },): Promise<string> {
  /**
   What Git answered for the worktree's top-level folder.
   */
  const answer = await gitQueryOf({
    args: [
      'rev-parse',
      '--show-toplevel',
    ],
    root,
  },);
  /**
   The worktree's top-level folder as Git prints it.
   */
  const top = answer.stdout
    .trim();
  if ((answer.status !== 0) || (top.length === 0))
    throw new Error(`the directory '${root}' is not inside a Git worktree, so run-commit cannot derive a machine name`,);
  /**
   The canonical path of the worktree, so a symlinked spelling maps to the same digest.
   */
  const canonical = await realpath(top,);
  return createHash('sha256',)
    .update(canonical,)
    .digest('hex',)
    .slice(
    0,
    WORKTREE_HASH_HEX_LENGTH,
    );
}

/**
 Cuts words to fit a budget and a name's first character rule: a name must
 begin with a lowercase letter, and an empty cut becomes `run`.

 @param words - folded words

 @param budget - characters available for words

 @returns head ready to stand before a suffix
 */
function headWithin({
  budget,
  words,
}: {
  readonly budget: number;
  readonly words: string;
},): string {
  /**
   Words cut at a word boundary to the budget.
   */
  const cut = cutAtAWord({
    budget,
    words,
  },);
  if (cut === '')
    return (budget >= RUN_FALLBACK_LENGTH) ? 'run' : '';
  /**
   First character of the cut words.
   */
  const first = cut.charAt(0,);
  if ((first >= 'a') && (first <= 'z'))
    return cut;
  return cutAtAWord({
    budget,
    words: `run-${cut}`,
  },);
}

/**
 The words one machine name carries before `-e` and its random hexadecimal
 digits, cut to that place's own limit.

 @param words - folded words, such as those {@link runCommitWordsOf} gives

 @param limits - the place's name limits and random digit count

 @returns the words before the random suffix

 @example
 ```ts
 machineNameHeadFor({ limits: GCLOUD_PLACE_NAME_LIMITS, words: 'memory-rented' }); // 'memory-rented'
 ```
 */
export function machineNameHeadFor({
  limits,
  words,
}: {
  readonly limits: PlaceNameLimits;
  readonly words: string;
},): string {
  /**
   Suffix length of `-e` and this place's random hexadecimal digits.
   */
  const suffixLength = 2 + limits.machineRandomHexDigits;
  return headWithin({
    budget: limits.machineNameMaxChars - suffixLength,
    words,
  },);
}

/**
 One machine name built for one place: the words, cut to that place's own
 limit, then `-e` and that place's random hexadecimal digits.

 @param words - folded words, such as those {@link runCommitWordsOf} gives

 @param limits - the place's name limits and random digit count

 @returns a machine name without mvm's prefix

 @example
 
 */
export function machineNameFor({
  limits,
  words,
}: {
  readonly limits: PlaceNameLimits;
  readonly words: string;
},): string {
  /**
   Random hexadecimal digits of this place.
   */
  const random = randomBytes(Math.ceil(limits.machineRandomHexDigits / 2,),)
    .toString('hex',)
    .slice(
    0,
    limits.machineRandomHexDigits,
    );
  /**
   Suffix that keeps two runs apart.
   */
  const suffix = `-e${random}`;
  return `${machineNameHeadFor({
    limits,
    words,
  },)}${suffix}`;
}

/**
 One template name built for one place: the words, cut to that place's own
 limit, then a hyphen and that place's digest characters.

 @param digest - worktree digest, twelve lowercase hexadecimal characters

 @param limits - the place's name limits and digest digit count

 @param words - folded words

 @returns a template name without mvm's prefix

 @example
 
 */
export function templateNameFor({
  digest,
  limits,
  words,
}: {
  readonly digest: string;
  readonly limits: PlaceNameLimits;
  readonly words: string;
},): string {
  /**
   Suffix of the worktree digest.
   */
  const suffix = `-${digest.slice(
    0,
    limits.templateHashHexDigits,
  )}`;
  return `${headWithin({
    budget: limits.templateNameMaxChars - suffix.length,
    words,
  },)}${suffix}`;
}

/**
 One caller's `--name` shortened to fit one place: unchanged when it fits, else
 whole words from the front, a hyphen and the digest of the full name so two
 long names with one beginning stay apart and the same name finds its template.

 @param limits - the place's name limits

 @param name - caller's template name

 @returns the name to use at this place

 @example
 ```ts
 namedTemplateNameFor({ limits: BEAM_PLACE_NAME_LIMITS, name: 'my-box' }); // 'my-box'
 ```
 */
export function namedTemplateNameFor({
  limits,
  name,
}: {
  readonly limits: PlaceNameLimits;
  readonly name: string;
},): string {
  if (name.length <= limits.templateNameMaxChars)
    return name;
  /**
   Digest of the full name, keeping two long names with one beginning apart.
   */
  const digest = createHash('sha256',)
    .update(name,)
    .digest('hex',)
    .slice(
    0,
    limits.templateHashHexDigits,
    );
  /**
   Hyphen and digest taking the end of the shortened name.
   */
  const suffix = `-${digest}`;
  return `${headWithin({
    budget: limits.templateNameMaxChars - suffix.length,
    words: name,
  },)}${suffix}`;
}

//endregion Per-place names
