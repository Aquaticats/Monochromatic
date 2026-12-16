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
  type SystemdRunOption,
} from './options-the-systemd-run-table.data.ts';
import {
  readShortOptionWord,
  type PropertyReading,
} from './systemd-run-short-option-reading.ts';
import {
  propertySliceEffect,
  type PropertySliceEffect,
} from './systemd-run-property-reading.ts';

//region Sentinels

/**
 Sentinel returned when the option table holds no option of the written name.
 */
const NO_OPTION: unique symbol = Symbol('systemd-run table holds no option with this written name',);

/**
 Sentinel returned when no option value had a shell-computed property name.
 */
const NO_UNKNOWN_PROPERTY_DETAIL: unique symbol = Symbol('shell-computed property name absent after option scan',);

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
 What reading one property option came to, including a word without source spelling.
 */
type PropertyReadingOutcome =
  | PropertySliceEffect
    | {
    /**
     A word of the call has no source spelling in the parsed command.
     */
      readonly kind: 'unreadable';
    /**
     What stopped the reading.
     */
      readonly detail: string;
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

//endregion Types

//region Property reading

/**
 Reads one property option's value and classifies what it says about where the unit sits.

 @param property - property value's place, attached or in the next word

 @param optionSource - source spelling of the option word, for a refusal that names it

 @param words - words of the call

 @param index - index of the option word

 @param wordAt - reader for one word value, source spelling and optional end offset

 @returns whether the property names `Slice`, another fixed property, an unknown name, or
 cannot be read because a word has no source spelling

 @example
 ```typescript
 propertyReadingOutcome({ property: { kind: 'attached', value: 'Slice=agent.slice' }, ... });
 ```
 */
function propertyReadingOutcome({
  property,
  optionSource,
  words,
  index,
  wordAt,
}: {
  readonly property: PropertyReading;
  readonly optionSource: string;
  readonly words: readonly string[];
  readonly index: number;
  readonly wordAt: (index: number,) => WordAt | typeof NO_WORD_SOURCE;
},): PropertyReadingOutcome {
  if (property.kind === 'attached') {
    return propertySliceEffect({
      value: property.value,
      sourceText: optionSource,
    },);
  }
  /**
   Word after the property option.
   */
  const nextWord = words[index + 1];
  if (nextWord === undefined)
    return { kind: 'other', };
  /**
   Parsed record of the word after the property option.
   */
  const nextAt = wordAt(index + 1,);
  if (nextAt === NO_WORD_SOURCE) {
    return {
      kind: 'unreadable',
      detail: 'a word of the call has no source spelling in the parsed command',
    };
  }
  return propertySliceEffect({
    value: nextAt.value,
    sourceText: nextAt.sourceText,
  },);
}

//endregion Property reading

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
     Detail of a property value whose key the shell may compute, held until the call's
     manager is known.
     */
    let unknownPropertyDetail: string | typeof NO_UNKNOWN_PROPERTY_DETAIL = NO_UNKNOWN_PROPERTY_DETAIL;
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
        if (option.long === 'user') {
          scope = 'user';
          if (namesSlice)
            return { kind: 'leave', };
        }
        if (option.long === 'system')
          scope = 'system';
        if ((option.long === 'slice') || (option.long === 'slice-inherit')) {
          namesSlice = true;
          if (scope === 'user')
            return { kind: 'leave', };
        }
        /**
         Property value reading when this long option is `--property`.
         */
        const property = option.long === 'property'
          ? (equals === (-1)
            ? { kind: 'from-next-word' as const, }
            : {
              kind: 'attached' as const,
              value: word.slice(equals + 1,),
            })
          : undefined;
        if (property !== undefined) {
          /**
           What this property value says about where the unit sits.
           */
          const propertyOutcome = propertyReadingOutcome({
            property,
            optionSource: at.sourceText,
            words,
            index,
            wordAt,
          },);
          if (propertyOutcome.kind === 'unreadable') {
            return {
              kind: 'unreadable',
              detail: propertyOutcome.detail,
            };
          }
          if (propertyOutcome.kind === 'slice') {
            namesSlice = true;
            if (scope === 'user')
              return { kind: 'leave', };
          }
          else if ((propertyOutcome.kind === 'unknown') && (unknownPropertyDetail === NO_UNKNOWN_PROPERTY_DETAIL)) {
            unknownPropertyDetail = propertyOutcome.detail;
          }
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
      if (shortWord.property !== undefined) {
        /**
         What this property value says about where the unit sits.
         */
        const propertyOutcome = propertyReadingOutcome({
          property: shortWord.property,
          optionSource: at.sourceText,
          words,
          index,
          wordAt,
        },);
        if (propertyOutcome.kind === 'unreadable') {
          return {
            kind: 'unreadable',
            detail: propertyOutcome.detail,
          };
        }
        if (propertyOutcome.kind === 'slice') {
          namesSlice = true;
          if (scope === 'user')
            return { kind: 'leave', };
        }
        else if ((propertyOutcome.kind === 'unknown') && (unknownPropertyDetail === NO_UNKNOWN_PROPERTY_DETAIL)) {
          unknownPropertyDetail = propertyOutcome.detail;
        }
      }
      index = shortWord.nextIndex;
    }
    if ((scope !== 'user') || printsAndExits
      || namesSlice)
      return { kind: 'leave', };
    if (unknownPropertyDetail !== NO_UNKNOWN_PROPERTY_DETAIL) {
      return {
        kind: 'unreadable',
        detail: unknownPropertyDetail,
      };
    }
    return { kind: 'needs-slice', };
  })();
}

//endregion Call reading

//region Word absence

/**
 Sentinel returned when a command record does not carry a requested word's source.
 */
export const NO_WORD_SOURCE: unique symbol = Symbol('command record does not carry this word source',);

//endregion Word absence
