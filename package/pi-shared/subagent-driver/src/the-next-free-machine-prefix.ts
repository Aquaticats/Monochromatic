/**
 The next free machine prefix: the walk a wrapper round's prefixes come out of, and the three places a prefix is read from before
 one may be handed out.

 Every machine a round rents carries the prefix the session gave the round, and the project's rule is that a machine's name is one
 no round has used before: a label that is gone when a branch is merged can stand again, and on 2026-11-30 six whole listings
 reached `main` that way, each passing a scan whose listing of live machines was empty at that moment
 (`package/pi-shared/subagent-driver/doc/rules-every-pi-brief-carries.md`). The session handed the prefixes out from a function of
 its own scratch folder, and on 2026-12-02 it gave a round `xb`, which `main` already printed as its own example label, so the
 branch scan read `main`'s example as a standing machine's name and the round had to destroy its machine
 (`doc/handover/cli-git-rust-implementation.md`, the entry beginning "A machine prefix the session handed out").

 A prefix is therefore read from three places before it is handed out: a prompt under the runs folder that names it, a label the
 tree of `origin/main` holds, and the caller's own `--also-used`, which is how a machine whose prompt is gone is kept out of the
 walk. The tree is read whole, because a label stands in `AGENTS.md` or under `.agents/` as easily as under `package/`. Nothing
 here assumes a prefix a round used is free: a prefix no place names may still stand, and a caller names it. The two reads of those
 places are `the-reads-of-a-machine-prefix.ts`, which this file's walk is handed the answer of.

 @module
 */

//region The series a walk runs

/**
 The letters a prefix's first half walks, in the order the session's own helper walks them: `u` to `z`, then `a` to `t`.
 */
export const PREFIX_FIRST_LETTERS_IN_HABIT_ORDER: string = 'uvwxyzabcdefghijklmnopqrst';

/**
 The letters a prefix's second half walks, always `a` to `z`. The session's helper walks this half in the same order for every
 first letter, so no series names it.
 */
const PREFIX_SECOND_LETTERS = 'abcdefghijklmnopqrstuvwxyz';

/**
 The letters a prefix holds, which is what makes `xb` one and `xbr` none.
 */
const LETTERS_IN_A_PREFIX = 2;

//endregion The series a walk runs

//region The shapes a prefix is read by

/**
 The ending a prompt of the runs folder has. A run folder of the same name holds no prompt and is not read.
 */
export const PROMPT_FILE_ENDING: string = '-prompt.md';

/**
 The regular expression text one label of a tree is read by, which is the session's own: a label of the round's shape (`xb-r1`) or
 an option that names a prefix (`--prefix yc-`). `\b` is a GNU extension that git's extended regular expressions accept.
 */
export const LABEL_REGEXP_TEXT: string = String.raw`\b[a-z]{2}-r[0-9]+\b|--prefix [a-z]{2}-`;

/**
 The words a prompt puts before a prefix it names, which are the three forms every prompt the session writes carries.
 */
const PROMPT_WORDS: readonly string[] = [
  'begins',
  'begin',
  'prefix',
];

/**
 The text a label line writes before the prefix an option names.
 */
const LABEL_OPTION_LEAD = '--prefix ';

/**
 The two characters a machine's label writes after its prefix.
 */
const LABEL_MACHINE_LEAD = '-r';

/**
 The space a prompt writes between one of its words and the code span a prefix stands in.
 */
const SPACE = ' ';

/**
 The backtick a prompt writes around a prefix.
 */
const CODE_SPAN = '`';

/**
 The hyphen a prefix is followed by, in a prompt and in a label.
 */
const HYPHEN = '-';

/**
 The characters a word of a label is made of, which is what a word boundary stands next to.
 */
const WORD_CHARACTERS = 'abcdefghijklmnopqrstuvwxyzABCDEFGHIJKLMNOPQRSTUVWXYZ0123456789_';

/**
 The characters a number after a machine's label is made of.
 */
const DIGITS = '0123456789';

//endregion The shapes a prefix is read by

/**
 A read that could not be made, so no prefix can be handed out from it. A tree nobody could read is never "no label of that
 prefix", and a runs folder nobody could read is never "no prompt names it".
 */
export class MachinePrefixUnreadableError extends Error {
  /**
   The name printed with the message.
   */
  override readonly name = 'MachinePrefixUnreadableError';
}

/**
 What the walk reached: the prefix it may hand out, and how many prefixes it skipped on the way.

 An exhausted series names no prefix at all, which a caller refuses rather than guessing one.
 */
export type PrefixWalk = {
  /**
   The first prefix of the walk that no place names, absent when every prefix of the series is named.
   */
  readonly prefix?: string;

  /**
   How many prefixes of the walk were named and skipped before that one.
   */
  readonly skipped: number;
};

/**
 What the prompts of a runs folder named.
 */
export type PromptsRead = {
  /**
   How many prompt files were read.
   */
  readonly prompts: number;

  /**
   Every prefix a prompt named.
   */
  readonly prefixes: ReadonlySet<string>;
};

/**
 What the tree of `origin/main` holds.
 */
export type LabelsRead = {
  /**
   Every prefix a label of the tree holds.
   */
  readonly prefixes: ReadonlySet<string>;
};

//region The scanners, one pass each and nothing backtracking

/**
 Says whether a character is one of the letters a prefix is made of.

 @param character - the character to read

 @returns whether it is a letter `a` to `z`

 @example
 ```ts
 const isALetter = isAOneLetter('u',);
 ```
 */
function isAOneLetter(character: string,): boolean {
  if (character.length !== SPACE.length) {
    return false;
  }
  return PREFIX_SECOND_LETTERS.includes(character,);
}

/**
 Says whether a character is one a word of a label is made of, which is what a word boundary stands next to.

 @param character - the character to read

 @returns whether it is a letter, a digit or an underscore

 @example
 ```ts
 const isAWord = isAWordCharacter('_',);
 ```
 */
function isAWordCharacter(character: string,): boolean {
  if (character.length !== SPACE.length) {
    return false;
  }
  return WORD_CHARACTERS.includes(character,);
}

/**
 Reads the prefix a prompt writes after one of its three words, when it writes one there.

 @param text - the prompt's text

 @param at - where the word ends

 @returns the prefix, or nothing when no prefix is written there

 @example
 ```ts
 const read = prefixAfterAPromptWord({ text: 'begins `up-`', at: 6 },); // { prefix: 'up' }
 ```
 */
function prefixAfterAPromptWord({
  text,
  at,
}: {
  readonly text: string;
  readonly at: number;
}): { readonly prefix?: string } {
  // A prompt writes the prefix as a code span of its two letters and the hyphen after them, so the space and the backtick tell a
  // word that merely starts the same way apart from one that names a prefix.
  if (text[at] !== SPACE) {
    return {};
  }
  /**
   Where the code span a prefix stands in begins.
   */
  const from = at + SPACE.length;
  if (text[from] !== CODE_SPAN) {
    return {};
  }
  /**
   Where the two letters of a prefix begin.
   */
  const lettersAt = from + CODE_SPAN.length;
  /**
   What stands where a prefix's letters stand, which is a prefix only when it is two letters.
   */
  const letters = text.slice(
    lettersAt,
    lettersAt + LETTERS_IN_A_PREFIX,
  );
  if (!isAPrefix(letters,)) {
    return {};
  }
  if (text[lettersAt + LETTERS_IN_A_PREFIX] !== HYPHEN) {
    return {};
  }
  return { prefix: letters, };
}

/**
 Reads the prefix an option of a label line names.

 @param text - what `git grep` printed for the tree

 @param at - where the option's own text begins

 @returns the prefix, or nothing when the option names none

 @example
 ```ts
 const read = prefixOfAnOptionLabel({ text: '--prefix yc-', at: 0 },); // { prefix: 'yc' }
 ```
 */
function prefixOfAnOptionLabel({
  text,
  at,
}: {
  readonly text: string;
  readonly at: number;
}): { readonly prefix?: string } {
  /**
   Where the two letters of a prefix begin.
   */
  const from = at + LABEL_OPTION_LEAD.length;
  /**
   What stands where a prefix's letters stand, which is a prefix only when it is two letters.
   */
  const letters = text.slice(
    from,
    from + LETTERS_IN_A_PREFIX,
  );
  if (!isAPrefix(letters,)) {
    return {};
  }
  if (text[from + LETTERS_IN_A_PREFIX] !== HYPHEN) {
    return {};
  }
  return { prefix: letters, };
}

/**
 Says where a number written after a label ends.

 @param text - what `git grep` printed for the tree

 @param at - where the number begins

 @returns where the first character that is no digit stands

 @example
 ```ts
 const end = endOfDigitsIn({ text: 'xb-r12 ', at: 4 },); // 6
 ```
 */
function endOfDigitsIn({
  text,
  at,
}: {
  readonly text: string;
  readonly at: number;
},): number {
  // A cursor is what a number's end is found by, and the lint rule that keeps a `let` out of a function's own scope asks for the
  // mutation to sit in a function of its own returning that value.
  return (function endOfTheNumber(): number {
    /**
     Where the first character that is no digit stands, from the number's own beginning.
     */
    let end = at;
    while (DIGITS.includes(text[end] ?? SPACE,)) {
      end += 1;
    }
    return end;
  })();
}

/**
 Reads the prefix a machine's label names.

 @param text - what `git grep` printed for the tree

 @param at - where the `-r` of a machine's label begins

 @returns the prefix, or nothing when no label stands there

 @example
 ```ts
 const read = prefixOfAMachineLabel({ text: 'the machine xb-r1', at: 12 },); // { prefix: 'xb' }
 ```
 */
function prefixOfAMachineLabel({
  text,
  at,
}: {
  readonly text: string;
  readonly at: number;
}): { readonly prefix?: string } {
  /**
   Where the two letters of a prefix begin.
   */
  const from = at - LETTERS_IN_A_PREFIX;
  /**
   What stands where a prefix's letters stand, which is a prefix only when it is two letters.
   */
  const letters = text.slice(
    from,
    at,
  );
  if (!isAPrefix(letters,)) {
    return {};
  }
  // A word boundary stands before the prefix's first letter, so a longer word that ends the same way names no label.
  if (isAWordCharacter(text[from - SPACE.length] ?? '',)) {
    return {};
  }
  /**
   Where the number after a machine's label begins.
   */
  const numberAt = at + LABEL_MACHINE_LEAD.length;
  /**
   Where that number ends.
   */
  const end = endOfDigitsIn({
    text,
    at: numberAt,
  },);
  if (end === numberAt) {
    return {};
  }
  // A word boundary stands after the number too, so a letter right after it names no label.
  if (isAWordCharacter(text[end] ?? '',)) {
    return {};
  }
  return { prefix: letters, };
}

/**
 Adds into a set every prefix one scanner reads at each place another text stands in a text.

 @param into - the set the prefixes are added to

 @param text - the text to read

 @param lead - the text each place begins with

 @param readAt - the scanner of one place

 @example
 ```ts
 const named = new Set<string>();
 addEveryPrefixOf({ into: named, text, lead: LABEL_OPTION_LEAD, readAt: prefixOfAnOptionLabel });
 ```
 */
function addEveryPrefixOf({
  into,
  text,
  lead,
  readAt,
}: {
  readonly into: Set<string>;
  readonly text: string;
  readonly lead: string;
  readonly readAt: (place: {
    readonly text: string;
    readonly at: number;
  }) => { readonly prefix?: string };
},): void {
  for (let at = text.indexOf(lead,); at !== (-1); at = text.indexOf(
    lead,
    at + lead.length,
  )) {
    /**
     What the scanner read at that place.
     */
    const read = readAt({
      text,
      at,
    },);
    if (read.prefix !== undefined) {
      into.add(read.prefix,);
    }
  }
}

/**
 Reads the prefixes a prompt names, in the words a prompt writes them: "begins `up-`", "begin `up-`" or "prefix `up-`".

 The text is scanned once per word, so a prompt of any length costs a pass per word and nothing backtracks.

 @param text - the prompt's text

 @returns every prefix the prompt names, each once

 @example
 ```ts
 const named = prefixesOfAPrompt('every machine of this round begins `up-`',);
 ```
 */
export function prefixesOfAPrompt(text: string,): ReadonlySet<string> {
  /**
   Every prefix the prompt names.
   */
  const named = new Set<string>();
  for (const word of PROMPT_WORDS) {
    addEveryPrefixOf({
      into: named,
      text,
      lead: word,
      readAt: function afterTheWord({
        text: read,
        at,
      },) {
        return prefixAfterAPromptWord({
          text: read,
          at: at + word.length,
        },);
      },
    },);
  }
  return named;
}

/**
 Reads the prefixes the label lines of a tree grep name: a machine's label (`xb-r1`) and an option that names a prefix
 (`--prefix yc-`).

 The text is scanned once per shape, so a line of any length costs one pass and nothing backtracks.

 @param text - what `git grep` printed for the tree

 @returns every prefix a label holds, each once

 @example
 ```ts
 const held = prefixesOfTreeLabels('origin/main:README.md:the machine xb-r1\n');
 ```
 */
export function prefixesOfTreeLabels(text: string,): ReadonlySet<string> {
  /**
   Every prefix a label of the text holds.
   */
  const named = new Set<string>();
  addEveryPrefixOf({
    into: named,
    text,
    lead: LABEL_OPTION_LEAD,
    readAt: prefixOfAnOptionLabel,
  },);
  addEveryPrefixOf({
    into: named,
    text,
    lead: LABEL_MACHINE_LEAD,
    readAt: prefixOfAMachineLabel,
  },);
  return named;
}

/**
 Says whether a value is a prefix: two letters, lower case, `a` to `z`.

 @param value - the value to read

 @returns whether it is a prefix

 @example
 ```ts
 const isAPrefix = isAPrefix('xb',);
 ```
 */
export function isAPrefix(value: string,): boolean {
  if (value.length !== LETTERS_IN_A_PREFIX) {
    return false;
  }
  for (const letter of value) {
    if (!isAOneLetter(letter,)) {
      return false;
    }
  }
  return true;
}

/**
 Says whether a series is one the walk can run: one or more letters, each `a` to `z`.

 @param series - the series to read

 @returns whether it is a series

 @example
 ```ts
 const isASeries = isASeries('uqa',);
 ```
 */
export function isASeries(series: string,): boolean {
  if (series.length === 0) {
    return false;
  }
  for (const letter of series) {
    if (!isAOneLetter(letter,)) {
      return false;
    }
  }
  return true;
}

//endregion The scanners, one pass each and nothing backtracking

//region The walk

/**
 Walks the prefixes a series names, first letter by first letter, each with the second half `a` to `z`.

 @param series - the first letters, in the order to walk them

 @returns every prefix of the walk, in the order it reaches them

 @example
 ```ts
 const walk = prefixesOfTheWalk('ua',); // ua, ub ... uz, aa, ab ... az
 ```
 */
export function prefixesOfTheWalk(series: string,): readonly string[] {
  /**
   Every prefix the walk reaches.
   */
  const walk: string[] = [];
  for (const first of series) {
    for (const second of PREFIX_SECOND_LETTERS) {
      walk.push(`${first}${second}`,);
    }
  }
  return walk;
}

/**
 Walks a series to the first prefix no place names.

 @param series - the first letters, in the order to walk them

 @param used - every prefix a place names, which the walk never hands out

 @returns the first prefix the walk may hand out, and how many it skipped before it

 @example
 ```ts
 const walk = firstFreePrefix({ series: 'ua', used: new Set(['ua',]), }); // { prefix: 'ub', skipped: 1 }
 ```
 */
export function firstFreePrefix({
  series,
  used,
}: {
  readonly series: string;
  readonly used: ReadonlySet<string>;
},): PrefixWalk {
  /**
   Every prefix the walk reaches.
   */
  const walk = prefixesOfTheWalk(series,);
  /**
   The first prefix of the walk that no place names, absent when every one of them is named.
   */
  const prefix = walk.find(function isFree(one,) {
    return !used.has(one,);
  },);
  if (prefix === undefined) {
    return { skipped: walk.length, };
  }
  return {
    prefix,
    skipped: walk.indexOf(prefix,),
  };
}

//endregion The walk

/**
 The line that follows the prefix: how many prompts were read, how many prefixes the walk skipped, and how many labels of the
 tree held one.

 @param prompts - how many prompts under the runs folder were read

 @param skipped - how many prefixes the walk refused before the one it hands out

 @param labels - how many distinct prefixes a label of `main`'s tree holds

 @returns the line, without its line ending

 @example
 ```ts
 const line = answerLineOf({ prompts: 2, skipped: 1, labels: 3 },);
 ```
 */
export function answerLineOf({
  prompts,
  skipped,
  labels,
}: {
  readonly prompts: number;
  readonly skipped: number;
  readonly labels: number;
},): string {
  return `${String(prompts,)} prompt(s) read; ${String(skipped,)} prefix(es) skipped; ${
    String(labels,)
  } label(s) of main's tree skipped`;
}
