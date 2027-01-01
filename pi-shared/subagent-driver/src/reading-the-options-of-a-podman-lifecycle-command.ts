/**
 How the options of one container lifecycle `podman` command read: which spellings select every container, the latest one, a filter
 or a `--cidfile`, and which words are container names.

 The tables it reads come from the installed podman 6.2.1 man pages, through `options-a-podman-command-accepts.data.ts`.

 @module
 */

import {
  GLOBAL_OPTIONS_OF_PODMAN,
  OPTIONS_OF_A_PODMAN_LIFECYCLE_COMMAND,
  type PodmanOption,
} from './options-a-podman-command-accepts.data.ts';
import type {
  PodmanLifecycleCommand,
  ReadingOfAPodmanCommand,
} from './reading-the-words-of-a-podman-command.ts';

//region Types

/**
 The parts of a lifecycle reading this module fills as it walks the command's options.
 */
type LifecycleBeingBuilt = {
  all: boolean;
  latest: boolean;
  running: boolean;
  filters: string[];
  names: string[];
  cidfiles: string[];
  depend: boolean;
  ignoreMissingCidfile: boolean;
  asksForHelp: boolean;
  unknownOption?: string;
};

/**
 What looking one spelling up answered: the option, or the sentinel that this command reads no option of that spelling.
 */
const NO_PODMAN_OPTION: unique symbol = Symbol('NO_PODMAN_OPTION: neither option table knows this spelling');

/**
 One option of this command, or the sentinel that none was found.
 */
type OptionOfACommand = PodmanOption | typeof NO_PODMAN_OPTION;

//endregion Types

//region Reading the options

/**
 Finds what one spelling of an option means for this command, including a global option it still reads after its verb.

 @param options - the command's own option table

 @param spelling - the spelling the run wrote

 @returns the option, or the sentinel when neither table knows that spelling

 @example
 ```ts
 const option = optionOfSpelling({ options: OPTIONS_OF_A_PODMAN_LIFECYCLE_COMMAND.stop, spelling: '--all' });
 ```
 */
function optionOfSpelling({
  options,
  spelling,
}: {
  readonly options: Readonly<Record<string, PodmanOption>>;
  readonly spelling: string;
},): OptionOfACommand {
  return options[spelling] ?? GLOBAL_OPTIONS_OF_PODMAN[spelling]
    ?? NO_PODMAN_OPTION;
}

/**
 Reads what one option does to a lifecycle command being built.

 @param name - the option's long name

 @param value - its value when it takes one, and empty text otherwise

 @param built - the reading being built

 @example
 ```ts
 const built = { all: false, latest: false, running: false, filters: [], names: [], cidfiles: [], depend: false, ignoreMissingCidfile: false, asksForHelp: false };
 applyLifecycleOption({ name: '--all', value: '', built });
 ```
 */
function applyLifecycleOption({
  name,
  value,
  built,
}: {
  readonly name: string;
  readonly value: string;
  readonly built: LifecycleBeingBuilt;
},): void {
  if (name === '--all') {
    built.all = true;
    return;
  }
  if (name === '--latest') {
    built.latest = true;
    return;
  }
  if (name === '--running') {
    built.running = true;
    return;
  }
  if (name === '--filter') {
    built.filters
      .push(value,);
    return;
  }
  if (name === '--cidfile') {
    built.cidfiles
      .push(value,);
    return;
  }
  if (name === '--depend') {
    built.depend = true;
    return;
  }
  if (name === '--ignore') {
    built.ignoreMissingCidfile = true;
    return;
  }
  if (name === '--help') {
    built.asksForHelp = true;
  }
}

/**
 Reads one lifecycle command's options and positional names.

 @param command - the lifecycle verb

 @param words - the words after that verb

 @param built - the reading being built

 @example
 ```ts
 const built = { all: false, latest: false, running: false, filters: [], names: [], cidfiles: [], depend: false, ignoreMissingCidfile: false, asksForHelp: false };
 readLifecycleWords({ command: 'stop', words: ['--all'], built });
 ```
 */
function readLifecycleWords({
  command,
  words,
  built,
}: {
  readonly command: PodmanLifecycleCommand;
  readonly words: readonly string[];
  readonly built: LifecycleBeingBuilt;
},): void {
  /**
   The options this command reads.
   */
  const options = OPTIONS_OF_A_PODMAN_LIFECYCLE_COMMAND[command];
  for (let index = 0; index < words.length;) {
    /**
     The word at this position.
     */
    const word = words[index] ?? '';
    if (word === '--') {
      built.names
        .push(...words.slice(index + 1,),);
      return;
    }
    if (word.startsWith('--',)) {
      /**
       The position of an equals sign that attaches the option's value.
       */
      const equals = word.indexOf('=',);
      /**
       The option's spelling.
       */
      const name = (equals === (-1)) ? word : word.slice(
        0,
        equals,
      );
      /**
       What this command's table holds for that spelling.
       */
      const option = optionOfSpelling({
        options,
        spelling: name,
      },);
      if (option === NO_PODMAN_OPTION) {
        built.unknownOption ??= name;
        index += 1;
        continue;
      }
      /**
       The value attached after an equals sign, or nothing.
       */
      let value: string = (equals === (-1)) ? '' : word.slice(equals + 1,);
      if ((option.arity === 'value') && (equals === (-1))) {
        value = words[index + 1] ?? '';
        index += 1;
      }
      applyLifecycleOption({
        name: option.name,
        value,
        built,
      },);
      index += 1;
      continue;
    }
    if (word.startsWith('-',) && (word !== '-')) {
      for (let offset = 1; offset < word.length; offset += 1) {
        /**
         The option of this letter.
         */
        const option = optionOfSpelling({
          options,
          spelling: `-${word.charAt(offset,)}`,
        },);
        if (option === NO_PODMAN_OPTION) {
          built.unknownOption ??= `-${word.charAt(offset,)}`;
          continue;
        }
        if (option.arity === 'none') {
          applyLifecycleOption({
            name: option.name,
            value: '',
            built,
          },);
          continue;
        }
        /**
         The rest of this word after the letter, which is the value when it is not empty.
         */
        const attached = word.slice(offset + 1,);
        /**
         The value this option reads.
         */
        const value = (attached === '') ? (words[index + 1] ?? '') : attached;
        if (attached === '') {
          index += 1;
        }
        applyLifecycleOption({
          name: option.name,
          value,
          built,
        },);
        break;
      }
      index += 1;
      continue;
    }
    built.names
      .push(word,);
    index += 1;
  }
}

/**
 Reads one lifecycle command with its options.

 @param command - the lifecycle verb

 @param words - the words after that verb

 @returns the reading, or nothing-to-guard when the command prints help or reaches nothing

 @example
 ```ts
 const reading = lifecycleReadingOf({ command: 'stop', words: ['--all'], });
 ```
 */
export function lifecycleReadingOf({
  command,
  words,
}: {
  readonly command: PodmanLifecycleCommand;
  readonly words: readonly string[];
},): ReadingOfAPodmanCommand {
  /**
   The reading being filled from the words.
   */
  const built: LifecycleBeingBuilt = {
    all: false,
    latest: false,
    running: false,
    filters: [],
    names: [],
    cidfiles: [],
    depend: false,
    ignoreMissingCidfile: false,
    asksForHelp: false,
  };
  readLifecycleWords({
    command,
    words,
    built,
  },);
  if (built.asksForHelp) {
    return { reaches: 'nothing-to-guard', };
  }
  return {
    reaches: 'lifecycle',
    command,
    all: built.all,
    latest: built.latest,
    running: built.running,
    filters: built.filters,
    names: built.names,
    cidfiles: built.cidfiles,
    depend: built.depend,
    ignoreMissingCidfile: built.ignoreMissingCidfile,
    ...((built.unknownOption === undefined) ? {} : { unknownOption: built.unknownOption, }),
  };
}

//endregion Reading the options
