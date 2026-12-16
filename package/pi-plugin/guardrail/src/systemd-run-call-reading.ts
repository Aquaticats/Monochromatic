/**
 Reads one `systemd-run` call's words the way `systemd-run` reads them: where the options
 end, what the last scope option was, whether a slice is named, and whether the call only
 prints help or its version.

 Options may stand in any order, `--` ends them, and the first word that is not an option
 is the command word. A word whose spelling the shell computes at run time, or an option
 outside the installed option table, stops the read with the reason it cannot be read.

 @module
 */

import { shellWordCarriesExpansion, } from '@monochromatic-dev/agent-harness-shared-shell-command-analyzer/ts';
import {
  LONG_OPTIONS,
  SHORT_OPTIONS,
  type SystemdRunOption,
} from './options-the-systemd-run-table.data.ts';

//region Sentinels

/**
 Sentinel returned when the option table holds no option of the written name.
 */
const NO_OPTION: unique symbol = Symbol('systemd-run table holds no option with this written name',);

//endregion Sentinels

//region Types

/**
 One entry of the long option table, name and option row together.
 */
type LongOptionEntry = readonly [
  string,
  SystemdRunOption,
];

/**
 One word's value and source spelling, with its end offset when the parser supplied one.
 */
export type WordAt = {
  /**
   Value after quote removal.
   */
  readonly value: string;
  /**
   Original shell source spelling.
   */
  readonly sourceText: string;
  /**
   Offset just past the word's source spelling, when known.
   */
  readonly end?: number;
};

/**
 What reading one `systemd-run` call's own words came to.
 */
export type CallReadOutcome =
  | {
    /**
     The call is left as written.
     */
    readonly kind: 'leave';
  }
    | {
    /**
     The call is `--user`, names no slice, and needs the slice word.
     */
      readonly kind: 'needs-slice';
    }
    | {
    /**
     The call cannot be read without doubt.
     */
      readonly kind: 'unreadable';
    /**
     What stopped the reading.
     */
      readonly detail: string;
    };

/**
 What walking one short option word came to.
 */
type ShortWordOutcome =
  | {
    /**
     The walk of the short word finished.
     */
    readonly kind: 'ok';
    /**
     Index of the next word after this short word and any value it takes.
     */
    readonly nextIndex: number;
    /**
     Whether this word names where the unit sits.
     */
    readonly namesSlice: boolean;
    /**
     Whether this word asks the tool to print help and exit.
     */
    readonly printsAndExits?: boolean;
  }
    | {
    /**
     The short word expands at run time or carries an unknown letter.
     */
      readonly kind: 'unreadable';
    /**
     What made the short word unreadable.
     */
      readonly detail: string;
    };

//endregion Types

//region Option lookup

/**
 Finds the option row one long option name resolves to, accepting the unique prefix
 systemd's option parser accepts.

 @param name - text after the two dashes and before any `=`

 @returns the option row, or {@link NO_OPTION}

 @example
 ```typescript
 optionOfLongName({ name: 'sli' });
 ```
 */
function optionOfLongName({ name, }: { readonly name: string; },): SystemdRunOption | typeof NO_OPTION {
  /**
   Exact option row, when the table has this name.
   */
  const exact = LONG_OPTIONS.get(name,);
  if (exact !== undefined)
    return exact;
  /**
   Every option row whose long name starts with the written name.
   */
  const prefixed = [...LONG_OPTIONS.entries(),]
    .filter(function startsWithName(entry: LongOptionEntry,) {
      return entry[0]
        .startsWith(name,);
    },);
  /**
   The only row the name can resolve to, when there is exactly one.
   */
  const only = prefixed.at(0,);
  return (prefixed.length === 1) && (only !== undefined)
    ? only[1]
    : NO_OPTION;
}

//endregion Option lookup

//region Short option reading

/**
 Reads one short option word, including any letters clustered in it and any attached or
 following required value.

 @param word - short option word starting with `-`

 @param sourceText - word's source spelling

 @param index - index of that word

 @returns the next index and whether the word names a slice, or why it cannot be read

 @example
 ```typescript
 readShortOptionWord({ word: '-qu', sourceText: '-qu', index: 1 });
 ```
 */
function readShortOptionWord({
  word,
  sourceText,
  index,
}: {
  readonly word: string;
  readonly sourceText: string;
  readonly index: number;
},): ShortWordOutcome {
  if (shellWordCarriesExpansion(sourceText,)) {
    return {
      kind: 'unreadable',
      detail: `the option \`${sourceText}\` expands at run time`,
    };
  }
  return (function walkLetters(): ShortWordOutcome {
    /**
     Offset of the letter being read inside the short option word.
     */
    let letterOffset = 1;
    while (letterOffset < word.length) {
      /**
       Letter at the inspected offset.
       */
      const letter = word.charAt(letterOffset,);
      /**
       Option row this letter names.
       */
      const option = SHORT_OPTIONS.get(letter,);
      if (option === undefined) {
        return {
          kind: 'unreadable',
          detail: `the short option \`-${letter}\` is not in the systemd-run option table this guard reads`,
        };
      }
      /**
       Whether this letter names where the unit sits.
       */
      const namesSlice = (option.long === 'slice') || (option.long === 'slice-inherit');
      if (option.long === 'help') {
        return {
          kind: 'ok',
          nextIndex: index + 1,
          namesSlice: false,
          printsAndExits: true,
        };
      }
      if (option.required) {
        /**
         Whether the rest of this word carries the attached value.
         */
        const carriesAttachedValue = (letterOffset + 1) < word.length;
        return {
          kind: 'ok',
          nextIndex: carriesAttachedValue ? index + 1 : index + 2,
          namesSlice,
        };
      }
      if (namesSlice) {
        return {
          kind: 'ok',
          nextIndex: index + 1,
          namesSlice: true,
        };
      }
      letterOffset += 1;
    }
    return {
      kind: 'ok',
      nextIndex: index + 1,
      namesSlice: false,
    };
  })();
}

//endregion Short option reading

//region Call reading

/**
 Reads one `systemd-run` call's words and says whether it needs the slice word.

 @param words - words of the command, the command name first

 @param programIndex - index of the `systemd-run` program word in `words`

 @param wordAt - reader for one word value, source spelling and optional end offset

 @returns whether the call needs the slice, is left alone, or cannot be read without doubt

 @example
 ```typescript
 readSystemdRunCall({ words: ['systemd-run', '--user', '--', 'true'], programIndex: 0, wordAt });
 ```
 */
export function readSystemdRunCall({
  words,
  programIndex,
  wordAt,
}: {
  readonly words: readonly string[];
  readonly programIndex: number;
  readonly wordAt: (index: number,) => WordAt | typeof NO_WORD_SOURCE;
},): CallReadOutcome {
  return (function walkOptions(): CallReadOutcome {
    /**
     The manager the call names so far; the last scope option wins, as it does in the tool.
     */
    let scope: 'user' | 'system' = 'system';
    /**
     Whether any option before the command word names where the unit sits.
     */
    let namesSlice = false;
    /**
     Whether an option asks the tool to print help or its version and exit.
     */
    let printsAndExits = false;
    /**
     Index of the next word to read.
     */
    let index = programIndex + 1;
    while (index < words.length) {
      /**
       Value of the word at the current index.
       */
      const word = words[index];
      if (word === undefined)
        break;
      if (word === '--')
        break;
      /**
       Value, source spelling and end offset of the word being read.
       */
      const at = wordAt(index,);
      if (at === NO_WORD_SOURCE) {
        return {
          kind: 'unreadable',
          detail: 'a word of the call has no source spelling in the parsed command',
        };
      }
      if ((word === '-') || (!word.startsWith('-',))) {
        if (shellWordCarriesExpansion(at.sourceText,)) {
          return {
            kind: 'unreadable',
            detail: `the word \`${at.sourceText}\` expands at run time and may be an option or the command word`,
          };
        }
        break;
      }
      if (word.startsWith('--',)) {
        /**
         Offset of the attached value, or -1 when none is attached.
         */
        const equals = word.indexOf(
          '=',
          2,
        );
        /**
         Long option name before any attached value.
         */
        const name = (equals === (-1))
          ? word.slice(2,)
          : word.slice(
            2,
            equals,
          );
        /**
         Option row the name resolves to.
         */
        const option = optionOfLongName({ name, },);
        if (option === NO_OPTION) {
          return {
            kind: 'unreadable',
            detail: `the option \`${at.sourceText}\` is not in the systemd-run option table this guard reads`,
          };
        }
        if ((option.long === 'help') || (option.long === 'version'))
          printsAndExits = true;
        if (option.long === 'user')
          scope = 'user';
        if (option.long === 'system')
          scope = 'system';
        if ((option.long === 'slice') || (option.long === 'slice-inherit')) {
          namesSlice = true;
          if (scope === 'user')
            return { kind: 'leave', };
        }
        index += (option.required && (equals === (-1))) ? 2 : 1;
        continue;
      }
      /**
       What this short option word came to.
       */
      const shortWord = readShortOptionWord({
        word,
        sourceText: at.sourceText,
        index,
      },);
      if (shortWord.kind === 'unreadable')
        return shortWord;
      if (shortWord.printsAndExits === true)
        printsAndExits = true;
      if (shortWord.namesSlice) {
        namesSlice = true;
        if (scope === 'user')
          return { kind: 'leave', };
      }
      index = shortWord.nextIndex;
    }
    if ((scope !== 'user') || printsAndExits)
      return { kind: 'leave', };
    return namesSlice ? { kind: 'leave', } : { kind: 'needs-slice', };
  })();
}

//endregion Call reading

//region Word absence

/**
 Sentinel returned when a command record does not carry a requested word's source.
 */
export const NO_WORD_SOURCE: unique symbol = Symbol('command record does not carry this word source',);

//endregion Word absence
