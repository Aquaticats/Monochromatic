/**
 What a listing of rented machines holds, by the two-letter prefix each machine's name begins with, and what the prompts of the
 rounds say about the machines they rented: the prefixes standing, the prefixes the rounds' prompts name, the masking of a
 provider's project identifier, and the lines the command `list-rented-machines-by-prefix-against-running-rounds` prints.

 A machine is never named here: a count, the two letters of a prefix and a round's own name are all these lines carry.

 Every read is an index scan over the text it is given rather than a regular expression, so the work is one pass over a listing
 of any length with no backtracking, as `AGENTS.md` rule `RG2` asks of a read of unbounded input.

 @module
 */

import { join, } from 'node:path';
import { entriesOrNothingIn, } from './newest-finished-run-of-a-name.ts';
import { readOrdinaryFile, } from './read-ordinary-file.ts';

//region Constants

/**
 The letters a lowercase machine prefix and a prompt's prefix are written with.
 */
const LOWERCASE_LETTERS = 'abcdefghijklmnopqrstuvwxyz';

/**
 The letters and digits a round's own name may begin with after the prefix's dash.
 */
const LETTERS_AND_DIGITS = `${LOWERCASE_LETTERS}0123456789`;

/**
 How many letters a machine's prefix holds.
 */
const PREFIX_LETTERS = 2;

/**
 The dash that stands between a machine's prefix and the round's own name.
 */
const PREFIX_SEPARATOR = '-';

/**
 The program's own prefix in front of every machine it made, which a listing row may carry and a prompt never writes.
 */
const PROGRAM_NAME_PREFIX = 'mvm-';

/**
 The backtick a prompt puts around the prefix it names.
 */
const BACKTICK = '`';

/**
 The words a prompt writes before the prefix it gives its round, each followed by a space and a backtick.

 A brief writes it as "have a name that begins `yg-`", "its machines begin `xh-`" or "prefix `xh-`", so those three words are
 what a prompt's promise to its round is read by.
 */
const PREFIX_A_PROMPT_NAMES = [
  'begins',
  'begin',
  'prefix',
] as const;

/**
 The end of the file name a round's prompt is written under.
 */
const PROMPT_FILE_END = '-prompt.md';

/**
 The mark of a prompt that resumes a round rather than starting it, which names no machine of its own.
 */
const RESUMED_PROMPT_MARK = '-resume-';

//endregion Constants

//region Reading letters

/**
 Says whether a character is one of the lowercase letters a prefix is written with.

 @param character - the character, which is empty at the end of a text

 @returns whether it is one of them

 @example
 ```ts
 const letter = isALowercaseLetter({ character: 'y' });
 ```
 */
function isALowercaseLetter({ character, }: { readonly character: string },): boolean {
  return (character !== '') && LOWERCASE_LETTERS.includes(character,);
}

/**
 Says whether a character is one of the letters or digits a round's own name may begin with.

 @param character - the character, which is empty at the end of a text

 @returns whether it is one of them

 @example
 ```ts
 const letterOrDigit = isALetterOrDigit({ character: '4' });
 ```
 */
function isALetterOrDigit({ character, }: { readonly character: string },): boolean {
  return (character !== '') && LETTERS_AND_DIGITS.includes(character,);
}

//endregion Reading letters

//region What a listing holds

/**
 How many machines one listing holds under one two-letter prefix.
 */
export type PrefixCount = {
  /**
   The two letters a machine's name begins with.
   */
  readonly prefix: string;

  /**
   How many machines carry them.
   */
  readonly count: number;
};

/**
 The machines one listing of rented machines stands for, counted by the two-letter prefix of each machine's name.
 */
export type StandingMachines = {
  /**
   How many rows of the listing are machines of a round.
   */
  readonly machines: number;

  /**
   How many machines carry each prefix, the prefixes in order.
   */
  readonly byPrefix: readonly PrefixCount[];

  /**
   How many rows of the listing are of another shape, so that a listing carrying something this count does not know is said
   rather than read as a machine.
   */
  readonly otherShapes: number;
};

/**
 Reads the two-letter prefix a machine's name begins with.

 @param name - a row of a listing of rented machines, or a machine's name on its own, with or without the program's `mvm-`

 @returns the prefix, or nothing when the name is of another shape

 @example
 ```ts
 const { prefix } = prefixOfMachineName({ name: 'mvm-yg-hopper' });
 ```
 */
export function prefixOfMachineName({ name, }: { readonly name: string },): { readonly prefix?: string } {
  /**
   The row without the spaces a listing puts in front of it.
   */
  const trimmed = name.trim();
  /**
   The name without the program's own prefix, which a listing row may carry.
   */
  const bare = trimmed.startsWith(PROGRAM_NAME_PREFIX,)
    ? trimmed.slice(PROGRAM_NAME_PREFIX.length,)
    : trimmed;
  // A prefix is two letters, then the dash that ends it, then at least one letter or digit of the round's own name, so a name
  // shorter than that is no machine of a round.
  if (bare.length <= (PREFIX_LETTERS + PREFIX_SEPARATOR.length)) {
    return {};
  }
  /**
   The two letters the name begins with.
   */
  const prefix = bare.slice(
    0,
    PREFIX_LETTERS,
  );
  /**
   The character a round's own name begins with after the dash.
   */
  const afterDash = bare.charAt(PREFIX_LETTERS + PREFIX_SEPARATOR.length,);
  return prefix
    .split('',)
    .every(function isALetter(character,) {
      return isALowercaseLetter({ character, },);
    },)
    && (bare.charAt(PREFIX_LETTERS,) === PREFIX_SEPARATOR)
    && isALetterOrDigit({ character: afterDash, },)
    ? { prefix, }
    : {};
}

/**
 Counts the machines a listing of rented machines holds, by the two-letter prefix of each machine's name.

 @param shown - what the listing program printed on its standard output

 @returns how many machines stand, how many carry each prefix, and how many rows are of another shape

 @example
 ```ts
 const standing = standingIn({ shown: 'mvm-yg-hopper   running  (4 vCPUs, 12 GiB)\n' });
 ```
 */
export function standingIn({ shown, }: { readonly shown: string },): StandingMachines {
  /**
   The rows of the listing that hold anything.
   */
  const rows = shown
    .split('\n',)
    .filter(function holdsSomething(line,) {
      return line.trim() !== '';
    },);
  /**
   The prefix each row's machine is named with, or nothing for a row of another shape.
   */
  const prefixes = rows.map(function prefixOf(row,) {
    return prefixOfMachineName({ name: row, },)
      .prefix;
  },);
  /**
   How many rows of the listing are machines of a round.
   */
  const machinePrefixes = prefixes.filter(function hasAPrefix(prefix,) {
    return prefix !== undefined;
  },);
  /**
   How many rows of the listing carry each prefix.
   */
  const counts = new Map<string, number>();
  for (const prefix of machinePrefixes) {
    if (prefix !== undefined) {
      counts.set(
        prefix,
        (counts.get(prefix,) ?? 0) + 1,
      );
    }
  }
  return {
    machines: machinePrefixes.length,
    byPrefix: [...counts.keys(),]
      .toSorted()
      .map(function countOf(prefix,) {
        return {
          prefix,
          count: counts.get(prefix,) ?? 0,
        };
      },),
    otherShapes: rows.length - machinePrefixes.length,
  };
}

/**
 Counts the lines of a stream that hold anything, which a program's error stream is read by.

 @param stream - what a program printed on one of its streams

 @returns how many lines of it hold anything

 @example
 ```ts
 const lines = lineCountOf({ stream: 'mvm: no answer\n' });
 ```
 */
export function lineCountOf({ stream, }: { readonly stream: string },): number {
  return stream
    .split('\n',)
    .filter(function holdsSomething(line,) {
      return line.trim() !== '';
    },)
    .length;
}

//endregion What a listing holds

//region What a prompt says

/**
 The prefixes the prompts of the rounds name, by the round's name.
 */
export type RoundPrefixes = {
  /**
   The prefixes each round's prompt names, by the round's name.
   */
  readonly byRound: ReadonlyMap<string, readonly string[]>;

  /**
   The rounds whose prompts name none, in order, which are the rounds that rent no machine.
   */
  readonly roundsNamingNone: readonly string[];
};

/**
 Reads the prefix one word of a prompt names, when the backtick and the dash that end it follow too.

 @param prompt - the prompt's own text

 @param from - where the word ends, which is where the space before the backtick must stand

 @returns the two letters, or nothing when the word names no prefix here

 @example
 ```ts
 const prefix = prefixAfterLead({ prompt: 'begins `yg-`', from: 6 });
 ```
 */
function prefixAfterLead({
  prompt,
  from,
}: {
  readonly prompt: string;
  readonly from: number;
},): { readonly prefix?: string } {
  /**
   Where the backtick that opens the prefix stands.
   */
  const open = from + 1;
  if ((prompt.charAt(from,) !== ' ') || (prompt.charAt(open,) !== BACKTICK)) {
    return {};
  }
  /**
   The two letters between the backtick and the dash.
   */
  const letters = prompt.slice(
    open + 1,
    open + 1
      + PREFIX_LETTERS,
  );
  /**
   Where the dash that ends the prefix stands.
   */
  const dash = open + 1
    + PREFIX_LETTERS;
  return (letters.length === PREFIX_LETTERS)
    && letters
      .split('',)
      .every(function isALetter(character,) {
        return isALowercaseLetter({ character, },);
      },)
    && (prompt.charAt(dash,) === PREFIX_SEPARATOR)
    && (prompt.charAt(dash + 1,) === BACKTICK)
    ? { prefix: letters, }
    : {};
}

/**
 Reads the prefixes a prompt names.

 @param prompt - the prompt's own text

 @returns every two-letter prefix its words name, in order and once each

 @example
 ```ts
 const prefixes = prefixesInPrompt({ prompt: 'Give your machine a name that begins `yg-`.' });
 ```
 */
export function prefixesInPrompt({ prompt, }: { readonly prompt: string },): readonly string[] {
  /**
   The prefixes found so far, which a prompt naming one twice names once.
   */
  const found = new Set<string>();
  for (const lead of PREFIX_A_PROMPT_NAMES) {
    /**
     Where this word stands in the prompt, or nothing when it stands nowhere.
     */
    let at = prompt.indexOf(lead,);
    while (at !== (-1)) {
      /**
       The prefix the word names here, which a word that names none leaves out.
       */
      const { prefix, } = prefixAfterLead({
        prompt,
        from: at + lead.length,
      },);
      if (prefix !== undefined) {
        found.add(prefix,);
      }
      at = prompt.indexOf(
        lead,
        at + lead.length,
      );
    }
  }
  return [...found,].toSorted();
}

/**
 Says whether a prompt file is the prompt of a round, which a resume's prompt of the same round is not.

 @param entry - one entry of the runs folder

 @returns whether it is a round's prompt

 @example
 ```ts
 const isAPrompt = isARoundsPrompt({ entry: 'yg-hopper-prompt.md' });
 ```
 */
export function isARoundsPrompt({ entry, }: { readonly entry: string },): boolean {
  return entry.endsWith(PROMPT_FILE_END,)
    && (entry !== PROMPT_FILE_END)
    && (!entry.includes(RESUMED_PROMPT_MARK,));
}

/**
 Reads the prefixes every prompt under the runs folder names.

 A prompt that cannot be read is a stop and not a round naming no prefix: a prompt this could not read says nothing about the
 machine of the round it belongs to, and reading it as silence would name a machine of that round as claimed by nobody.

 @param runsFolder - the folder the rounds' prompts live in

 @returns the prefixes each round's prompt names, and the rounds whose prompts name none

 @throws NotAnOrdinaryFileError when a prompt is a pipe or a device, which reading would wait on

 @throws the error a read gave, such as one for a folder that cannot be read

 @example
 ```ts
 const { byRound, roundsNamingNone } = await prefixesOfRoundsIn({ runsFolder: '/runs' });
 ```
 */
export async function prefixesOfRoundsIn({ runsFolder, }: { readonly runsFolder: string },): Promise<RoundPrefixes> {
  /**
   The prompts of the rounds, in order.
   */
  const prompts = (await entriesOrNothingIn(runsFolder,))
    .filter(function isAPrompt(entry,) {
      return isARoundsPrompt({ entry, },);
    },)
    .toSorted();
  /**
   The prefixes each round's prompt names.
   */
  const byRound = new Map<string, readonly string[]>();
  /**
   The rounds whose prompts name no prefix.
   */
  const roundsNamingNone: string[] = [];
  /* oxlint-disable eslint/no-await-in-loop -- one prompt after another, because every prompt of the folder is read and the first
     one that cannot be read stops the command. See doc/lint/sequential-awaits.md. */
  for (const prompt of prompts) {
    /**
     The round the prompt belongs to, which its file name carries.
     */
    const round = prompt.slice(
      0,
      -PROMPT_FILE_END.length,
    );
    /**
     The prefixes the prompt names.
     */
    const prefixes = prefixesInPrompt({ prompt: await readOrdinaryFile(join(
      runsFolder,
      prompt,
    ),), },);
    if (prefixes.length === 0) {
      roundsNamingNone.push(round,);
      continue;
    }
    byRound.set(
      round,
      prefixes,
    );
  }
  /* oxlint-enable eslint/no-await-in-loop */
  return {
    byRound,
    roundsNamingNone,
  };
}

/**
 Names the rounds whose prompt names one prefix.

 @param byRound - the prefixes each round's prompt names

 @param prefix - the prefix asked about

 @returns the rounds that name it, in order

 @example
 ```ts
 const rounds = roundsOfPrefix({ byRound, prefix: 'yg' });
 ```
 */
export function roundsOfPrefix({
  byRound,
  prefix,
}: {
  readonly byRound: ReadonlyMap<string, readonly string[]>;
  readonly prefix: string;
},): readonly string[] {
  /**
   The rounds found so far.
   */
  const rounds: string[] = [];
  for (const [round, prefixes,] of byRound) {
    if (prefixes.includes(prefix,)) {
      rounds.push(round,);
    }
  }
  return rounds.toSorted();
}

/**
 Says whether one of the units running now is the unit of a round.

 A round's unit is named after the round, and a round resumed from a finished run carries its resume's own words after that name,
 so a unit whose name begins with the round's own is the round's.

 @param round - the round's name, which its prompt file is named from

 @param runningNames - the names of the units running now

 @returns whether that round is running

 @example
 ```ts
 const running = isRunningRound({ round: 'yg-hopper', runningNames: ['yg-hopper'] });
 ```
 */
export function isRunningRound({
  round,
  runningNames,
}: {
  readonly round: string;
  readonly runningNames: readonly string[];
},): boolean {
  return runningNames.some(function isTheRound(name,) {
    return (name === round) || name.startsWith(`${round}${PREFIX_SEPARATOR}`,);
  },);
}

/**
 Reads the prefixes the rounds that are running now name in their prompts.

 @param byRound - the prefixes each round's prompt names

 @param runningNames - the names of the units running now

 @returns the prefixes a running round names, in order and once each

 @example
 ```ts
 const prefixes = prefixesOfRunningRounds({ byRound, runningNames: ['yg-hopper'] });
 ```
 */
export function prefixesOfRunningRounds({
  byRound,
  runningNames,
}: {
  readonly byRound: ReadonlyMap<string, readonly string[]>;
  readonly runningNames: readonly string[];
},): readonly string[] {
  /**
   The prefixes found so far, which two rounds naming one prefix name it once.
   */
  const found = new Set<string>();
  for (const [round, prefixes,] of byRound) {
    if (!isRunningRound({
      round,
      runningNames,
    },)) {
      continue;
    }
    for (const prefix of prefixes) {
      found.add(prefix,);
    }
  }
  return [...found,].toSorted();
}

/**
 Reads the prefixes that stand while no running round names them, which is where a machine whose round is gone appears.

 @param standing - the machines the listing holds

 @param runningPrefixes - the prefixes a running round names

 @returns the prefixes that stand and no running round names, in order

 @example
 ```ts
 const unclaimed = standingPrefixesNobodyNames({ standing, runningPrefixes: ['yg'] });
 ```
 */
export function standingPrefixesNobodyNames({
  standing,
  runningPrefixes,
}: {
  readonly standing: StandingMachines;
  readonly runningPrefixes: readonly string[];
},): readonly string[] {
  return standing.byPrefix
    .map(function prefixOfCount(countOfPrefix,) {
      return countOfPrefix.prefix;
    },)
    .filter(function nobodyNames(prefix,) {
      return !runningPrefixes.includes(prefix,);
    },);
}

//endregion What a prompt says
