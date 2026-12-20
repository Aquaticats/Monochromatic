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
  NO_OPTION_OF_THIS_TABLE,
  SHORTS_OF_SYSTEMCTL,
  SHORTS_OF_SYSTEMD_RUN,
  optionOfALongName,
  type LookupOfAnOption,
  type OptionOfATool,
} from './options-the-system-manager-tools-accept.data.ts';
import { notePropertyAssignment, } from './required-properties-of-a-unit-the-guard-starts.ts';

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

  /**
   Every unit property the call's own words set, by name, with a later assignment of one property replacing an earlier one as
   systemd itself reads it.
   */
  readonly properties: ReadonlyMap<string, string>;

  /**
   Whether the call carries `--scope`, so the unit it starts is a `.scope` rather than a `.service`.
   */
  readonly runsAsScope: boolean;

  /**
   The unit name the call's own words name, when they name one.
   */
  readonly unit?: string;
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
  runsAsScope: boolean;
  verb?: string;
  command?: string;
  unit?: string;
  properties: Map<string, string>;
};

//endregion Types

//region The options of each tool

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
 The short letters of both tools.
 */
const SHORTS_OF_EACH_TOOL: Readonly<Record<SystemManagerProgram, ReadonlyMap<string, OptionOfATool>>> = {
  'systemctl': SHORTS_OF_SYSTEMCTL,
  'systemd-run': SHORTS_OF_SYSTEMD_RUN,
};

/**
 An option value no caller wrote, as a symbol so an option with no value after it is told from an empty value.
 */
const NO_OPTION_VALUE: unique symbol = Symbol('a property or unit option ended with no value after it');

/**
 A word that follow an option, which is absent when the option is the last word of the call.
 */
const NO_NEXT_WORD: unique symbol = Symbol('final argv position with nothing after it');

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
  if (option.long === 'scope') {
    reading.runsAsScope = true;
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
  nextWord,
  reading,
}: {
  readonly program: SystemManagerProgram;
  readonly index: number;
  readonly word: string;
  readonly nextWord: string | typeof NO_NEXT_WORD;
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
  if ((option !== NO_OPTION_OF_THIS_TABLE) && (option.arity !== 'none')) {
    noteOptionValue({
      option,
      value: valueIsTheNextWord
        ? nextWord
        : ((equals === (-1)) ? NO_OPTION_VALUE : word.slice(equals + 1,)),
      reading,
    },);
  }
  return valueIsTheNextWord ? index + 2 : index + 1;
}

/**
 Notes the value one option carries into the reading, for the two options whose values the guard reads: a unit property and a
 unit name.

 @param option - the option the value belongs to

 @param value - the value as the caller wrote it, or nothing when the word named none

 @param reading - the reading being built
 */
function noteOptionValue({
  option,
  value,
  reading,
}: {
  readonly option: OptionOfATool;
  readonly value: string | typeof NO_OPTION_VALUE | typeof NO_NEXT_WORD;
  readonly reading: ReadingBeingBuilt;
},): void {
  if ((typeof value) === 'symbol') {
    return;
  }
  if (option.long === 'property') {
    notePropertyAssignment({
      properties: reading.properties,
      assignment: value,
    },);
  }
  if (option.long === 'unit') {
    /**
     The unit name without its outer spaces, or nothing when the word sets an empty name.
     */
    const unit = value.trim();
    if (unit === '') {
      delete reading.unit;
    }
    else {
      reading.unit = unit;
    }
  }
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
  nextWord,
  shorts,
  reading,
}: {
  readonly index: number;
  readonly word: string;
  readonly nextWord: string | typeof NO_NEXT_WORD;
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
       The rest of this word after the letter, which is the value when it is not empty.
       */
      const attached = word.slice(offset + 1,);
      /**
       Whether the rest of this word is empty, so the value stands in the word after this one.
       */
      const valueIsTheNextWord = (option.arity === 'required') && (attached === '');
      noteOptionValue({
        option,
        value: valueIsTheNextWord ? nextWord : ((attached === '') ? NO_OPTION_VALUE : attached),
        reading,
      },);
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
        nextWord: words.at(index + 1,) ?? NO_NEXT_WORD,
        reading,
      },)
      : walkTheLetters({
        index,
        word,
        nextWord: words.at(index + 1,) ?? NO_NEXT_WORD,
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
    runsAsScope: false,
    properties: new Map(),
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
