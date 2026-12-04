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
 here assumes a prefix a round used is free: a prefix no place names may still stand, and a caller names it.

 @module
 */

import { readdir, } from 'node:fs/promises';
import { join, } from 'node:path';
import { MILLISECONDS_PER_SECOND, } from './driver-constants.ts';
import { errorCodeOf, } from './error-code-of.ts';
import { GIT_ENVIRONMENT, GIT_TIMEOUT_SECONDS, } from './git-command.ts';
import { readOrdinaryFile, } from './read-ordinary-file.ts';
import type { RunCommand, } from './run-command.ts';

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
  // The expression is reused across calls, so its own cursor is put back before a text is read with it.
  pattern.lastIndex = 0;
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
  if (value.length !== LETTERS_IN_A_PREFIX) {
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

 A prompt that is gone by the time it is opened names no prefix and is no stop: it is not there, which is not the same as a runs
 folder that could not be read. A prompt that is there and cannot be read is a stop, because it may name the prefix the walk must
 skip.

 @param folder - the folder the driver writes its prompts and its run folders into

 @returns how many prompts were read, and every prefix one named

 @throws MachinePrefixUnreadableError when no prompt of the folder could be read

 @example
 ```ts
 const read = await prefixesInTheRunsFolder('/home/a/temp/agent/pi-runs',);
 ```
 */
export async function prefixesInTheRunsFolder(folder: string,): Promise<PromptsRead> {
  /**
   The entries the runs folder holds.
   */
  const entries = await readdir(
    folder,
    { withFileTypes: true, },
  )
    .catch(function unreadable(caught: unknown,) {
      throw new MachinePrefixUnreadableError(
        `the prompts under the runs folder ${folder} could not be read: ${String(caught,)}. Name the folder a run's prompts are in with --runs-folder, and check that it is the runs folder this machine writes them into.`,
        { cause: caught, },
      );
    },);
  /**
   The prompt files, which are the entries a prompt's name and an ordinary file both mark.
   */
  const promptFiles = entries
    .filter(function isAPrompt(entry,) {
      return entry.name.endsWith(PROMPT_FILE_ENDING,) && (!entry.isDirectory());
    },)
    .map(function fileOf(entry,) {
      return join(
        folder,
        entry.name,
      );
    },);
  /**
   What each prompt file answered: the prefixes it named, or nothing when it was gone by the time it was opened.
   */
  const reads = await Promise.all(promptFiles.map(async function readOne(file,) {
    try {
      /**
       The prompt's text.
       */
      const text = await readOrdinaryFile(file,);
      return prefixesOfAPrompt(text,);
    }
    catch (caught) {
      if (errorCodeOf(caught,) === 'ENOENT') {
        // The file is not there any more, so it names nothing: a prompt that is gone is not a prompt that could not be read.
        return undefined;
      }
      throw new MachinePrefixUnreadableError(
        `the prompt ${file} could not be read, so the prefix it may name is unknown: ${String(caught,)}. Mend that file's permissions, or move it out of the runs folder.`,
        { cause: caught, },
      );
    }
  },),);
  /**
   Every prefix any prompt named.
   */
  const prefixes = new Set<string>();
  /**
   How many prompts were read, which is one per file that was opened and held text.
   */
  let prompts = 0;
  for (const read of reads) {
    if (read === undefined) {
      continue;
    }
    prompts += 1;
    for (const prefix of read) {
      prefixes.add(prefix,);
    }
  }
  return {
    prompts,
    prefixes,
  };
}

/**
 Asks git one question in the checkout folder and refuses every answer that is not the one read.

 @param request - what to ask, the folder to ask it in, and what a failure means

 @returns what the question printed

 @throws MachinePrefixUnreadableError when the question ended with any other status, printed anything on its error stream, or
 could not run at all

 @example
 ```ts
 const printed = await askedOfGit({ run, checkoutFolder: '/repo', words: ['rev-parse', '--verify', '--quiet', 'origin/main'], whatFailed: 'origin/main' },);
 ```
 */
async function askedOfGit({
  run,
  checkoutFolder,
  words,
  whatFailed,
}: {
  readonly run: RunCommand;
  readonly checkoutFolder: string;
  readonly words: readonly string[];
  readonly whatFailed: string;
},): Promise<{
  readonly status: number;
  readonly stdout: string;
}> {
  /**
   What git answered.
   */
  const answered = await run({
    command: 'git',
    words,
    folder: checkoutFolder,
    environment: GIT_ENVIRONMENT,
    timeoutMilliseconds: GIT_TIMEOUT_SECONDS * MILLISECONDS_PER_SECOND,
  },);
  /**
   What git said on its error stream, trimmed, so a line that says what failed is quoted in this command's own stop.
   */
  const complained = answered.stderr.trim();
  /**
   Where the question was asked, for the stop that names it.
   */
  const where = `git ${words.join(' ',)} in ${checkoutFolder}`;
  if (answered.problem !== undefined) {
    throw new MachinePrefixUnreadableError(
      `${whatFailed} could not be read: ${where} never ran to an exit (${answered.problem}). Check that git is on this PATH and that ${checkoutFolder} is a checkout.`,
    );
  }
  if (complained !== '') {
    throw new MachinePrefixUnreadableError(
      `${whatFailed} could not be read: ${where} said "${complained}" and ended with status ${String(answered.status,)}. Mend what that line names, then run this command again.`,
    );
  }
  return {
    status: answered.status,
    stdout: answered.stdout,
  };
}

/**
 Reads every prefix a label of `origin/main`'s tree holds.

 The tree is read whole and with no pathspec: a label stands in `AGENTS.md` or under `.agents/` as easily as under `package/`, and
 the session's own helper read only `package` and `doc`, which is narrower than the rule it serves. `git grep` answers `1` both for
 a tree with no label and for a pathspec it cannot use, so this gives no pathspec, checks `origin/main` first, and reads anything on
 the error stream as a stop.

 @param run - how a command is run, which a test replaces with a stand-in git

 @param checkoutFolder - the checkout git is asked in, which must be its root

 @returns every prefix a label of the tree holds

 @throws MachinePrefixUnreadableError when `origin/main` is not there, or the read ended with any other status or complained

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
  /**
   What git answered when asked whether the branch is there.
   */
  const verified = await askedOfGit({
    run,
    checkoutFolder,
    words: [
      'rev-parse',
      '--verify',
      '--quiet',
      'origin/main',
    ],
    whatFailed: "the branch origin/main of this checkout's tree",
  },);
  if (verified.status !== 0) {
    throw new MachinePrefixUnreadableError(
      `the branch origin/main of this checkout's tree could not be read: git rev-parse --verify --quiet origin/main in ${checkoutFolder} ended with status ${String(verified.status,)}. Fetch it with plain git (git fetch origin), then run this command again.`,
    );
  }
  /**
   What git answered when asked for the labels of the tree.
   */
  const grepped = await askedOfGit({
    run,
    checkoutFolder,
    words: [
      'grep',
      '--extended-regexp',
      LABEL_REGEXP_TEXT,
      'origin/main',
    ],
    whatFailed: "the labels of origin/main's tree",
  },);
  if ((grepped.status !== 0) && (grepped.status !== 1)) {
    throw new MachinePrefixUnreadableError(
      `the labels of origin/main's tree could not be read: git grep --extended-regexp ${LABEL_REGEXP_TEXT} origin/main in ${checkoutFolder} ended with status ${String(grepped.status,)}. That status is neither a tree with labels (0) nor a tree without one (1), so no prefix is handed out.`,
    );
  }
  // Status 1 is the good case as much as 0 is: git answers it for a tree with no label at all, and the stop for a read that could
  // not be made is the one above, which a complaining git has already taken.
  return { prefixes: prefixesOfTreeLabels(grepped.stdout,), };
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
}: {
  readonly prompts: number;
  readonly skipped: number;
  readonly labels: number;
},): string {
  return `${String(prompts,)} prompt(s) read; ${String(skipped,)} prefix(es) skipped; ${
    String(labels,)
  } label(s) of main's tree skipped`;
}
