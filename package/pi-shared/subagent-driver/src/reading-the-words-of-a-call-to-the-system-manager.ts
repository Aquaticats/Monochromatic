/**
 How one call to `systemctl` or `systemd-run` reads: which manager it would ask, whether it stops before any manager at all, which
 option this table does not know, and which verb it names, read only from the words and from the tables beside this file.

 The two tools read their words differently, so each is read the way its own parser reads it
 (`src/shared/options.c` at v262, `OPTION_PARSER_STOP_AT_FIRST_NONOPTION`):
 `systemctl` moves its options out of the way wherever they stand (`systemctl start --user the-unit` and
 `systemctl --user start the-unit` are the same call), and stops at `--`;
 `systemd-run` stops at the first word that is not an option, so everything after the command word belongs to that command.

 @module
 */

import {
  OPTIONS_OF_SYSTEMCTL,
  OPTIONS_OF_SYSTEMD_RUN,
  type OptionOfATool,
} from './options-the-system-manager-tools-accept.data.ts';

//region Types

/**
 The two programs this package stands in for.
 */
export type SystemManagerProgram = 'systemctl' | 'systemd-run';

/**
 Which service manager a call would reach.
 */
export type ScopeOfACall = 'user' | 'system';

/**
 What one call's words say, before anything decides whether it may run.
 */
export type ReadingOfTheWords = {
  /**
   The manager the call names, which is the system manager when no word names another.
   */
  readonly scope: ScopeOfACall;

  /**
   The option that sends the call to another machine's manager, when one is given.
   */
  readonly elsewhere?: string;

  /**
   The option whose meaning this table does not know, when one is given.
   */
  readonly unknown?: string;

  /**
   Whether the call prints help or a version and never opens a connection, so no manager is asked anything.
   */
  readonly printsAndExits: boolean;

  /**
   Whether a word of the call says where the manager puts the unit's own slice, which `--slice=` does by naming one and
   `--slice-inherit` does by keeping the slice the call itself runs in.
   */
  readonly saysWhereTheUnitSits: boolean;

  /**
   The verb `systemctl` was given, or nothing when it was given none.
   */
  readonly verb?: string;

  /**
   The command `systemd-run` was asked to run, when the words name one.
   */
  readonly command?: string;
};

/**
 The parts of a reading this module writes as it walks the words.
 */
type ReadingBeingBuilt = {
  scope: ScopeOfACall;
  elsewhere?: string;
  unknown?: string;
  printsAndExits: boolean;
  saysWhereTheUnitSits: boolean;
  verb?: string;
  command?: string;
};

//endregion Types

//region The options of each tool

/**
 What a lookup of one option answered: the option, or this sentinel when this table has none of that name.

 A sentinel rather than `undefined`, because this repository models absence without a nullish union and a lookup of a name that is
 not in a table is absence travelling onward as a value.
 */
const NO_OPTION_OF_THIS_TABLE: unique symbol = Symbol(
  'a word of a call named an option this table of installed options does not hold',
);

/**
 What one lookup of an option answered.
 */
type LookupOfAnOption = OptionOfATool | typeof NO_OPTION_OF_THIS_TABLE;

/**
 The options that send a call to a service manager that is not this account's own.
 */
const OPTIONS_THAT_REACH_ANOTHER_MACHINE: ReadonlySet<string> = new Set([
  'capsule',
  'host',
  'machine',
],);

/**
 The options that make a tool print and leave without opening a connection.
 */
const OPTIONS_THAT_PRINT_AND_EXIT: ReadonlySet<string> = new Set([
  'help',
  'version',
],);

/**
 The options that say where the manager puts the unit's own slice, so a call that names one has already decided where its unit sits:
 `--slice=` names the slice, and `--slice-inherit` makes the unit part of the slice the call itself runs in (`man systemd-run`).
 */
const OPTIONS_THAT_SAY_WHERE_THE_UNIT_SITS: ReadonlySet<string> = new Set([
  'slice',
  'slice-inherit',
],);

/**
 Groups the table by the long name the tool is written with.

 @param options - one tool's table

 @returns each long name, and the row it is written as

 @example
 ```ts
 const longs = longsOf({ options: OPTIONS_OF_SYSTEMCTL, });
 ```
 */
function longsOf({ options, }: { readonly options: readonly OptionOfATool[] },): ReadonlyMap<string, OptionOfATool> {
  return new Map(options.flatMap(function longsOne(row,) {
    return (row.long === undefined) ? [] : [[
      row.long,
      row,
    ] as const];
  },),);
}

/**
 Groups the table by the short letter the tool is written with.

 @param options - one tool's table

 @returns each short letter, and the row it is written as

 @example
 ```ts
 const shorts = shortsOf({ options: OPTIONS_OF_SYSTEMD_RUN, });
 ```
 */
function shortsOf({ options, }: { readonly options: readonly OptionOfATool[] },): ReadonlyMap<string, OptionOfATool> {
  return new Map(options.flatMap(function shortsOne(row,) {
    return (row.short === undefined) ? [] : [[
      row.short,
      row,
    ] as const];
  },),);
}

/**
 The long options of both tools, by the name each is written as.
 */
const LONGS_OF_EACH_TOOL: Readonly<Record<SystemManagerProgram, ReadonlyMap<string, OptionOfATool>>> = {
  'systemctl': longsOf({ options: OPTIONS_OF_SYSTEMCTL, },),
  'systemd-run': longsOf({ options: OPTIONS_OF_SYSTEMD_RUN, },),
};

/**
 The short letters of both tools.
 */
const SHORTS_OF_EACH_TOOL: Readonly<Record<SystemManagerProgram, ReadonlyMap<string, OptionOfATool>>> = {
  'systemctl': shortsOf({ options: OPTIONS_OF_SYSTEMCTL, },),
  'systemd-run': shortsOf({ options: OPTIONS_OF_SYSTEMD_RUN, },),
};

/**
 Reads the long option one word names, the way the tool's parser resolves one: an exact name first, and otherwise the single
 name it is a prefix of (`--syst` is `--system` to the tool, and `--use` names two options and is an error there).

 @param program - the tool the word is given to

 @param name - the word after the two dashes, and before any `=`

 @returns the option, or nothing when this table has no name that word can be

 @example
 ```ts
 const option = optionOfALongName({ program: 'systemctl', name: 'syst', });
 ```
 */
function optionOfALongName({
  program,
  name,
}: {
  readonly program: SystemManagerProgram;
  readonly name: string;
},): LookupOfAnOption {
  /**
   The tool's own long options.
   */
  const longs = LONGS_OF_EACH_TOOL[program];
  /**
   The exact name, when the tool has it.
   */
  const exact = longs.get(name,);
  if (exact !== undefined) {
    return exact;
  }
  /**
   The option the word is the only prefix of, and nothing when this table has none or more than one.
   */
  /**
   Every option the word is a prefix of.
   */
  const prefixed = [...longs.entries(),].filter(function startsWithTheWord(entry: readonly [
    string,
    OptionOfATool
  ],) {
    return entry[0]
      .startsWith(name,);
  },);
  /**
   The one option the word can be, which the entries above hold when there is exactly one.
   */
  const only = prefixed.at(0,);
  return ((prefixed.length === 1) && (only !== undefined)) ? only[1] : NO_OPTION_OF_THIS_TABLE;
}

/**
 Says what one option does to the call's reading.

 @param option - the option the word names

 @returns the scope it changes, or that it prints and leaves

 @example
 ```ts
 const effect = effectOf({ option: { long: 'user', arity: 'none' }, });
 ```
 */
function effectOf({ option, }: { readonly option: OptionOfATool },): {
  readonly scope?: ScopeOfACall;
  readonly printsAndExits?: boolean;
} {
  if (option.long === 'user') {
    return { scope: 'user', };
  }
  if (option.long === 'system') {
    return { scope: 'system', };
  }
  return ((option.long !== undefined) && OPTIONS_THAT_PRINT_AND_EXIT.has(option.long,))
    ? { printsAndExits: true, }
    : {};
}

//endregion The options of each tool

//region Reading the words

/**
 Notes what one option does to the reading.

 @param reading - the reading being built

 @param option - the option the word names, or nothing when this table cannot place it

 @param word - the option as it was written, which a refusal names
 */
function noteTheOption({
  reading,
  option,
  word,
}: {
  readonly reading: ReadingBeingBuilt;
  readonly option: LookupOfAnOption;
  readonly word: string;
},): void {
  if (option === NO_OPTION_OF_THIS_TABLE) {
    reading.unknown ??= word;
    return;
  }
  if ((option.long !== undefined) && OPTIONS_THAT_REACH_ANOTHER_MACHINE.has(option.long,)) {
    reading.elsewhere = word;
  }
  if ((option.long !== undefined) && OPTIONS_THAT_SAY_WHERE_THE_UNIT_SITS.has(option.long,)) {
    reading.saysWhereTheUnitSits = true;
  }
  /**
   What this option says about the scope, or about leaving before any connection.
   */
  const effect = effectOf({ option, },);
  if (effect.scope !== undefined) {
    reading.scope = effect.scope;
  }
  if (effect.printsAndExits === true) {
    reading.printsAndExits = true;
  }
}

/**
 Walks one long option word, and the word after it when the option takes a value there.

 @param program - the tool the words are given to

 @param index - where the word stands

 @param word - the word, which begins with two dashes

 @param reading - the reading being built, which this notes the option to

 @returns where the reading goes on

 @example
 ```ts
 const next = stepOverALongOption({ program: 'systemctl', index: 1, word: '--user', reading, });
 ```
 */
function stepOverALongOption({
  program,
  index,
  word,
  reading,
}: {
  readonly program: SystemManagerProgram;
  readonly index: number;
  readonly word: string;
  readonly reading: ReadingBeingBuilt;
},): number {
  /**
   Where the name ends and an attached value begins.
   */
  const equals = word.indexOf(
    '=',
    2,
  );
  /**
   The name the word spells.
   */
  const name = (equals === (-1)) ? word.slice(2,) : word.slice(
    2,
    equals,
  );
  /**
   The option this table places the word as.
   */
  const option = optionOfALongName({
    program,
    name,
  },);
  noteTheOption({
    reading,
    option,
    word,
  },);
  /**
   Whether the value stands in the word after this one, which the tool then consumes whole.
   */
  const valueIsTheNextWord = (option !== NO_OPTION_OF_THIS_TABLE)
    && (option.arity === 'required')
    && (equals === (-1));
  return valueIsTheNextWord ? index + 2 : index + 1;
}

/**
 Walks the letters of one short option word, which may carry several letters and the value of the last of them.

 @param index - where the word stands

 @param word - the word, which begins with one dash and at least one more character

 @param shorts - the tool's own short letters

 @param reading - the reading being built, which this notes each letter to

 @returns where the reading goes on

 @example
 ```ts
 const next = walkTheLetters({ index: 1, word: '-qn10', shorts: SHORTS_OF_EACH_TOOL.systemctl, reading });
 ```
 */
function walkTheLetters({
  index,
  word,
  shorts,
  reading,
}: {
  readonly index: number;
  readonly word: string;
  readonly shorts: ReadonlyMap<string, OptionOfATool>;
  readonly reading: ReadingBeingBuilt;
},): number {
  for (let offset = 1; offset < word.length;) {
    /**
     The letter being read.
     */
    const letter = word.charAt(offset,);
    /**
     The option this table places the letter as, or nothing when this table has no such letter.
     */
    const option = shorts.get(letter,) ?? NO_OPTION_OF_THIS_TABLE;
    if (option === NO_OPTION_OF_THIS_TABLE) {
      // A letter this table does not know may be one that picks a manager, so the reading says so and goes on.
      reading.unknown = `-${letter}`;
      return index + 1;
    }
    noteTheOption({
      reading,
      option,
      word: `-${letter}`,
    },);
    if (option.arity !== 'none') {
      /**
       Whether the rest of this word is empty, so the value stands in the word after this one.
       */
      const valueIsTheNextWord = (option.arity === 'required') && (offset === (word.length - 1));
      return valueIsTheNextWord ? index + 2 : index + 1;
    }
    offset += 1;
  }
  return index + 1;
}


/**
 Walks one call's words, noting each option into the reading, and stops at the first word that is not an option.

 @param program - the tool the words are given to

 @param words - the words after the program's own name

 @param reading - the reading being built

 @returns where the walk stopped, which is the index of the first word it left unread

 @example
 ```ts
 const stoppedAt = walkTheWords({ program: 'systemctl', words: ['--user', 'status', 'a.service'], reading });
 ```
 */
function walkTheWords({
  program,
  words,
  reading,
}: {
  readonly program: SystemManagerProgram;
  readonly words: readonly string[];
  readonly reading: ReadingBeingBuilt;
},): number {
  for (let index = 0; index < words.length;) {
    /**
     The word being read.
     */
    const word = words.at(index,) ?? '';
    if (word === '--') {
      return index + 1;
    }
    if ((word === '-') || (!word.startsWith('-',))) {
      if (program === 'systemd-run') {
        reading.command = word;
        return index;
      }
      reading.verb ??= word;
      index += 1;
      continue;
    }
    index = word.startsWith('--',)
      ? stepOverALongOption({
        program,
        index,
        word,
        reading,
      },)
      : walkTheLetters({
        index,
        word,
        shorts: SHORTS_OF_EACH_TOOL[program],
        reading,
      },);
  }
  return words.length;
}

/**
 Reads one call's words into what the call would do, and where the tool would send it.

 A word this table cannot place is named in the reading and the walk goes on, because a later word may still say `--user`.

 @param program - the tool the words are given to

 @param words - the words after the program's own name

 @returns what the words say, with the last scope a word names winning as it does in the tool

 @example
 ```ts
 const reading = readTheWordsOfACall({ program: 'systemctl', words: ['kill', '--signal=KILL', 'x.service'], });
 ```
 */
export function readTheWordsOfACall({
  program,
  words,
}: {
  readonly program: SystemManagerProgram;
  readonly words: readonly string[];
},): ReadingOfTheWords {
  /**
   What the words have said so far.
   */
  const reading: ReadingBeingBuilt = {
    scope: 'system',
    printsAndExits: false,
    saysWhereTheUnitSits: false,
  };
  /**
   Where the walk of the words stopped: the index of the first word it left unread.
   */
  const stoppedAt = walkTheWords({
    program,
    words,
    reading,
  },);
  /**
   The first word after the options, which is `systemctl`'s verb and `systemd-run`'s command when the walk stopped at `--`.
   */
  const firstStandingWord = words[stoppedAt];
  if (firstStandingWord !== undefined) {
    if ((program === 'systemctl') && (reading.verb === undefined)) {
      reading.verb = firstStandingWord;
    }
    if ((program === 'systemd-run') && (reading.command === undefined)) {
      reading.command = firstStandingWord;
    }
  }
  return reading;
}

//endregion Reading the words
