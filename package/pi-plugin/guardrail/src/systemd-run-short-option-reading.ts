/**
 Reads one short option word of a `systemd-run` call: the letters clustered in it, any
 attached or following required value, and whether the word names a slice or a property.

 @module
 */

import { shellWordCarriesExpansion, } from '@monochromatic-dev/agent-harness-shared-shell-command-analyzer/ts';
import { SHORT_OPTIONS, } from './options-the-systemd-run-table.data.ts';

//region Types

/**
 One property option value's place: attached to its option word or in the next word.
 */
export type PropertyReading =
  | {
    /**
     Value is attached to the option word.
     */
    readonly kind: 'attached';
    /**
     Value after quote removal.
     */
    readonly value: string;
  }
    | {
    /**
     Value is the word after the option word.
     */
      readonly kind: 'from-next-word';
    };

/**
 What walking one short option word came to.
 */
export type ShortWordOutcome =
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
    /**
     Property value this word carries, when the option is `--property` or `-p`.
     */
    readonly property?: PropertyReading;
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
export function readShortOptionWord({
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
        /**
         Property value reading when this required option is `-p`.
         */
        const property = option.long === 'property'
          ? (carriesAttachedValue
            ? {
              kind: 'attached' as const,
              value: word.slice(letterOffset + 1,),
            }
            : { kind: 'from-next-word' as const, })
          : undefined;
        return {
          kind: 'ok',
          nextIndex: carriesAttachedValue ? index + 1 : index + 2,
          namesSlice,
          ...(property === undefined ? {} : { property, }),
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
