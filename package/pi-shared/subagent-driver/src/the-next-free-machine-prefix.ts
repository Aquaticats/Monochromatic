/**
 The next free machine prefix: the walk a wrapper round's prefixes come out of, and the three places a prefix is read from before
 one may be handed out.

 A first cut, written before the reads: the walk answers a prefix out of the series alone, so neither the prompts under the runs
 folder nor the labels of `origin/main`'s tree keep a prefix out of it.

 @module
 */

import { readdir, } from 'node:fs/promises';
import { MILLISECONDS_PER_SECOND, } from './driver-constants.ts';
import { GIT_ENVIRONMENT, GIT_TIMEOUT_SECONDS, } from './git-command.ts';
import type { RunCommand, } from './run-command.ts';

//region The series a walk runs

/**
 The letters a prefix's first half walks.
 */
export const PREFIX_FIRST_LETTERS_IN_HABIT_ORDER: string = 'abcdefghijklmnopqrstuvwxyz';

/**
 The letters a prefix's second half walks.
 */
const PREFIX_SECOND_LETTERS = 'abcdefghijklmnopqrstuvwxyz';

/**
 The letters one half of a prefix holds, which is what makes `xb` two of them.
 */
const LETTERS_IN_A_HALF = 2;

/**
 The letter a prefix's halves are read from, so a value the walk cannot use is refused rather than walked over.
 */
const A_LETTER = /^[a-z]$/u;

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
 What a prompt says when it names a prefix: "begins `up-`", "begin `up-`" or "prefix `up-`", which are the forms the session's
 helper reads and the forms every prompt the session writes carries.
 */
const PREFIX_A_PROMPT_NAMES = /(?:begins|begin|prefix) `([a-z]{2})-/gu;

/**
 The prefix inside one label of a tree, which is the first word of a label line or the value after `--prefix`.
 */
const PREFIX_OF_A_LABEL = /\b([a-z]{2})-r[0-9]+\b|--prefix ([a-z]{2})-/gu;

/**
 How many groups {@link PREFIX_OF_A_LABEL} holds, one per way a label names a prefix.
 */
const PREFIX_GROUPS: readonly number[] = [
  1,
  2,
];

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

/**
 Collects the prefixes one regular expression names in a text.

 @param text - the text to read

 @param pattern - the expression, which names a prefix in one of its groups

 @returns every prefix the text names, each once

 @example
 ```ts
 const prefixes = prefixesNamedIn({ text: 'prefix `yc-` and `xb-r1`', pattern: PREFIX_OF_A_LABEL },);
 ```
 */
function prefixesNamedIn({
  text,
  pattern,
}: {
  readonly text: string;
  readonly pattern: RegExp;
},): ReadonlySet<string> {
  /**
   Every prefix the text names.
   */
  const named = new Set<string>();
  for (const match of text.matchAll(pattern,)) {
    for (const group of PREFIX_GROUPS) {
      /**
       What this group matched, which is empty for the way a label does not write a prefix.
       */
      const prefix = match[group];
      if (prefix !== undefined) {
        named.add(prefix,);
      }
    }
  }
  return named;
}

/**
 Reads the prefixes a prompt names, in the words a prompt writes them.

 @param text - the prompt's text

 @returns every prefix the prompt names, each once

 @example
 ```ts
 const named = prefixesOfAPrompt('every machine of this round begins `up-`',);
 ```
 */
export function prefixesOfAPrompt(text: string,): ReadonlySet<string> {
  return prefixesNamedIn({
    text,
    pattern: PREFIX_A_PROMPT_NAMES,
  },);
}

/**
 Reads the prefixes the label lines of a tree grep name.

 @param text - what `git grep` printed for the tree

 @returns every prefix a label holds, each once

 @example
 ```ts
 const held = prefixesOfTreeLabels('origin/main:README.md:the machine xb-r1\n');
 ```
 */
export function prefixesOfTreeLabels(text: string,): ReadonlySet<string> {
  return prefixesNamedIn({
    text,
    pattern: PREFIX_OF_A_LABEL,
  },);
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
  if (value.length !== (LETTERS_IN_A_HALF * 2)) {
    return false;
  }
  for (const letter of value) {
    if (!A_LETTER.test(letter,)) {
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
  return (series.length > 0) && [...series,].every(function isALetter(letter,) {
    return A_LETTER.test(letter,);
  },);
}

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
   How many prefixes the walk skipped.
   */
  let skipped = 0;
  for (const prefix of prefixesOfTheWalk(series,)) {
    if (!used.has(prefix,)) {
      return {
        prefix,
        skipped,
      };
    }
    skipped += 1;
  }
  return { skipped, };
}

/**
 Reads every prompt of a runs folder, and every prefix one of them names.

 @param folder - the folder the driver writes its prompts and its run folders into

 @returns how many prompts were read, and every prefix one named

 @example
 ```ts
 const read = await prefixesInTheRunsFolder('/home/a/temp/agent/pi-runs',);
 ```
 */
export async function prefixesInTheRunsFolder(folder: string,): Promise<PromptsRead> {
  await readdir(
    folder,
    { withFileTypes: true, },
  );
  return {
    prompts: 0,
    prefixes: new Set<string>(),
  };
}

/**
 Reads every prefix a label of `origin/main`'s tree holds.

 @param request - how a command is run, and the checkout git is asked in

 @returns every prefix a label of the tree holds

 @example
 ```ts
 const read = await prefixesInTheTreeOfMain({ run: runCommandWithChildProcess, checkoutFolder: '/repo', },);
 ```
 */
export async function prefixesInTheTreeOfMain({
  run,
  checkoutFolder,
}: {
  readonly run: RunCommand;
  readonly checkoutFolder: string;
},): Promise<LabelsRead> {
  // The first cut checks that the branch is there and reads no label of its tree, so the answer is a tree with no label.
  await run({
    command: 'git',
    words: [
      'rev-parse',
      '--verify',
      '--quiet',
      'origin/main',
    ],
    folder: checkoutFolder,
    environment: GIT_ENVIRONMENT,
    timeoutMilliseconds: GIT_TIMEOUT_SECONDS * MILLISECONDS_PER_SECOND,
  },);
  return { prefixes: new Set<string>(), };
}

/**
 The line that follows the prefix: how many prompts were read, how many prefixes the walk skipped, and how many labels of the
 tree held one.

 @param counts - the three counts, each read from a place this command went to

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
  byPrompt,
  byTree,
  byCaller,
}: {
  readonly prompts: number;
  readonly skipped: number;
  readonly labels: number;
  readonly byPrompt: number;
  readonly byTree: number;
  readonly byCaller: number;
},): string {
  return `${String(prompts,)} prompt(s) read; ${String(skipped,)} prefix(es) skipped (${
    String(byPrompt,)
  } named by a prompt, ${String(byTree,)} held by a label of main's tree, ${
    String(byCaller,)
  } named as standing by the caller); ${String(labels,)} label(s) of main's tree`;
}
