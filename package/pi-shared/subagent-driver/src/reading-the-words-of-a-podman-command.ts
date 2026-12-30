/**
 How one `podman` command reads before any guard decides about it: the subcommand it names, the global options in front of that
 subcommand, and for a container lifecycle command the containers it selects and how.

 The guard only decides about a command that reaches containers of the account beyond this run's own: the five system and prune
 commands, and the five lifecycle commands with and without the `container` word. Every other command, every help and every
 version print reads as `nothing-to-guard` here, so the guard hands it on without asking podman anything.

 @module
 */

import {
  GLOBAL_OPTIONS_OF_PODMAN,
} from './options-a-podman-command-accepts.data.ts';
import { lifecycleReadingOf, } from './reading-the-options-of-a-podman-lifecycle-command.ts';

//region Types

/**
 The five commands that stop, kill, remove, pause or restart containers.
 */
export type PodmanLifecycleCommand = 'stop' | 'kill' | 'rm' | 'pause' | 'restart';

/**
 The five commands that reach every container of the account when they run at all.
 */
export type PodmanEveryContainerCommand =
  | 'system migrate'
    | 'system reset'
    | 'system prune'
    | 'container prune'
    | 'pod prune';

/**
 What one `podman` command would reach, as far as its words say.
 */
export type ReadingOfAPodmanCommand =
  | {
    /**
     The command reaches no container this guard decides about, so it is handed on untouched.
     */
    readonly reaches: 'nothing-to-guard';
  }
    | {
    /**
     The command acts on the account's containers as a whole.
     */
      readonly reaches: 'every-container';
      readonly command: PodmanEveryContainerCommand;
    }
    | {
    /**
     The command acts on containers it selects by name, by the latest creation, by a filter, or by every state it covers.
     */
      readonly reaches: 'lifecycle';
      readonly command: PodmanLifecycleCommand;
      readonly all: boolean;
      readonly latest: boolean;
      readonly running: boolean;
      readonly filters: readonly string[];
      readonly names: readonly string[];
      readonly cidfiles: readonly string[];
      readonly depend: boolean;
      readonly ignoreMissingCidfile: boolean;
      readonly unknownOption?: string;
    };

/**
 What the words before a subcommand came to: where the subcommand starts, or that the command only prints help or its version.
 */
type SubcommandPlace =
  | { readonly at: number }
    | { readonly printsAndExits: true };

//endregion Types

//region Global options and the subcommand

/**
 Reads the global options before the subcommand and says where the subcommand begins.

 @param words - the words the run gave `podman`, after its own name

 @returns the index of the subcommand, or that the command prints help or its version and stops

 @example
 ```ts
 const place = subcommandPlaceIn({ words: ['--root', '/x', 'stop', 'a'], });
 ```
 */
function subcommandPlaceIn({ words, }: { readonly words: readonly string[] },): SubcommandPlace {
  for (let index = 0; index < words.length;) {
    /**
     The word at this position.
     */
    const word = words[index] ?? '';
    if (word === '--') {
      return ((index + 1) < words.length) ? { at: index + 1, } : { printsAndExits: true, };
    }
    if ((!word.startsWith('-',)) || (word === '-')) {
      return { at: index, };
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
       What this table holds for that option.
       */
      const option = GLOBAL_OPTIONS_OF_PODMAN[name];
      if ((option?.name === '--help') || (option?.name === '--version')) {
        return { printsAndExits: true, };
      }
      index += ((option?.arity === 'value') && (equals === (-1))) ? 2 : 1;
      continue;
    }
    /**
     Whether a short option in this cluster took the next word, which ends the cluster.
     */
    let tookNextWord = false;
    for (let letter = 1; letter < word.length; letter += 1) {
      /**
       The option of this letter.
       */
      const option = GLOBAL_OPTIONS_OF_PODMAN[word.charAt(letter,)];
      if (option === undefined) {
        continue;
      }
      if ((option.name === '--help') || (option.name === '--version')) {
        return { printsAndExits: true, };
      }
      if (option.arity === 'value') {
        tookNextWord = (letter + 1) >= word.length;
        break;
      }
    }
    index += tookNextWord ? 2 : 1;
  }
  return { printsAndExits: true, };
}

/**
 What looking one every-container command up answered: its name, or the sentinel that these words name none.
 */
const NO_EVERY_CONTAINER_COMMAND: unique symbol = Symbol('these words name no every-container podman command');

/**
 Says which every-container command these words name, or nothing when they name none.

 @param words - the words of the subcommand and after it

 @returns the command's name, or the sentinel that these words name none

 @example
 ```ts
 const command = everyContainerCommandIn({ words: ['system', 'migrate'], });
 ```
 */
function everyContainerCommandIn({ words, }: { readonly words: readonly string[] },): PodmanEveryContainerCommand | typeof NO_EVERY_CONTAINER_COMMAND {
  /**
   The first and second words after the global options.
   */
  const [
    first,
    second,
    ...after
  ] = words;
  if ([
    '--help',
    '-h',
  ].some(function isHelp(word,) {
    return after.includes(word,);
  },)) {
    return NO_EVERY_CONTAINER_COMMAND;
  }
  if (first === 'pod') {
    return (second === 'prune') ? 'pod prune' : NO_EVERY_CONTAINER_COMMAND;
  }
  if (first === 'system') {
    if (second === 'migrate') {
      return 'system migrate';
    }
    return ((second === 'reset') || (second === 'prune')) ? `system ${second}` as PodmanEveryContainerCommand : NO_EVERY_CONTAINER_COMMAND;
  }
  return (first === 'container') && (second === 'prune') ? 'container prune' : NO_EVERY_CONTAINER_COMMAND;
}

//endregion Global options and the subcommand

//region Reading one command

/**
 The five lifecycle verbs, as a list a word can be checked against without a type assertion.
 */
const LIFECYCLE_COMMANDS: readonly PodmanLifecycleCommand[] = [
  'stop',
  'kill',
  'rm',
  'pause',
  'restart',
];

/**
 Says whether a word is one of the five lifecycle verbs.

 @param word - the word to check

 @returns whether the word names a lifecycle command

 @example
 ```ts
 const isStop = isALifecycleCommand('stop');
 ```
 */
function isALifecycleCommand(word: string,): word is PodmanLifecycleCommand {
  /**
   The same list, typed so that any text can be looked up in it.
   */
  const known: readonly string[] = LIFECYCLE_COMMANDS;
  return known.includes(word,);
}

/**
 Reads one `podman` command's words into what it would reach.

 @param words - the words the run gave `podman`, after its own name

 @returns what the command reaches, and for a lifecycle command what it selects

 @example
 ```ts
 const reading = readTheWordsOfAPodmanCommand({ words: ['stop', '--all'], });
 ```
 */
export function readTheWordsOfAPodmanCommand({
  words,
}: {
  readonly words: readonly string[];
},): ReadingOfAPodmanCommand {
  /**
   Where the subcommand starts, or that the command prints and exits.
   */
  const place = subcommandPlaceIn({ words, },);
  if ('printsAndExits' in place) {
    return { reaches: 'nothing-to-guard', };
  }
  /**
   The words from the subcommand onward.
   */
  const fromSubcommand = words.slice(place.at,);
  /**
   The subcommand word.
   */
  const subcommand = fromSubcommand[0] ?? '';
  /**
   The word after the subcommand, which names the verb of `system`, `container` and `pod`.
   */
  const second = fromSubcommand[1] ?? '';
  /**
   The every-container command these words name, when they name one.
   */
  const every = everyContainerCommandIn({ words: fromSubcommand, },);
  if (every !== NO_EVERY_CONTAINER_COMMAND) {
    return {
      reaches: 'every-container',
      command: every,
    };
  }
  if (subcommand === 'container') {
    if (isALifecycleCommand(second,)) {
      return lifecycleReadingOf({
        command: second,
        words: fromSubcommand.slice(2,),
      },);
    }
    return { reaches: 'nothing-to-guard', };
  }
  if (isALifecycleCommand(subcommand,)) {
    return lifecycleReadingOf({
      command: subcommand,
      words: fromSubcommand.slice(1,),
    },);
  }
  return { reaches: 'nothing-to-guard', };
}

//endregion Reading one command
