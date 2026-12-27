/**
 Argument readers of the direct Amazon changes.

 @module
 */


import {
  isRecord,
  isUnknownArray,
} from '@monochromatic-dev/type-guard-core/ts';

import type { Ec2TagSpecification, } from './aws-direct-ec2-writes.ts';
import {
  NO_OPTION_WORDS,
  wordsAfterOption,
} from './read-aws-options.ts';

/**
 What the direct path can do with one change.
 */
export type DirectWrite =
  | { readonly kind: 'not-known'; }
    | { readonly kind: 'not-understood'; }
    | {
      readonly kind: 'run';
      readonly run: () => Promise<unknown>;
    };


//region Arguments

/**
 Sentinel meaning a parsed argument is not understood.
 */
export const NOT_UNDERSTOOD: unique symbol = Symbol('direct Amazon change argument was not understood');

/**
 One required word after an option.

 @param args - words after the operation

 @param option - option name

 @returns the word, or the sentinel
 */
function oneWord({
  args,
  option,
}: {
  readonly args: readonly string[];
  readonly option: string;
},): string | typeof NOT_UNDERSTOOD {
  /**
   Words after the option.
   */
  const words = wordsAfterOption({
    args,
    option,
  },);
  if ((words === NO_OPTION_WORDS) || (words.length !== 1))
    return NOT_UNDERSTOOD;
  return words[0] ?? NOT_UNDERSTOOD;
}

/**
 A JSON option value parsed.

 @param args - words after the operation

 @param option - option name

 @returns the parsed value, or the sentinel
 
 @example
 ```ts
 jsonOption({ args: [], option: '--type' });
 ```
 */
export function jsonOption({
  args,
  option,
}: {
  readonly args: readonly string[];
  readonly option: string;
},): unknown {
  /**
   Word after the option.
   */
  const word = oneWord({
    args,
    option,
  },);
  if (word === NOT_UNDERSTOOD)
    return NOT_UNDERSTOOD;
  try {
    return JSON.parse(word,);
  }
  catch (error: unknown) {
    return Error.isError(error,) ? NOT_UNDERSTOOD : NOT_UNDERSTOOD;
  }
}

/**
 Tag specifications parsed from one JSON option.

 @param args - words after the operation

 @param option - option name

 @returns the specifications, or the sentinel
 
 @example
 ```ts
 tagSpecificationsOption({ args: [], option: '--tag-specifications' });
 ```
 */
export function tagSpecificationsOption({
  args,
  option,
}: {
  readonly args: readonly string[];
  readonly option: string;
},): readonly Ec2TagSpecification[] | typeof NOT_UNDERSTOOD {
  /**
   Parsed value.
   */
  const parsed = jsonOption({
    args,
    option,
  },);
  if ((parsed === NOT_UNDERSTOOD) || (!isUnknownArray(parsed,)))
    return NOT_UNDERSTOOD;
  /**
   Specifications collected.
   */
  const specifications: Ec2TagSpecification[] = [];
  for (const entry of parsed) {
    if ((!isRecord(entry,)) || ((typeof entry.ResourceType) !== 'string'))
      return NOT_UNDERSTOOD;
    /**
     Tags of this specification.
     */
    const tags: {
      readonly Key: string;
      readonly Value: string
    }[] = [];
    for (const tag of isUnknownArray(entry.Tags,) ? entry.Tags : []) {
      if ((!isRecord(tag,)) || ((typeof tag.Key) !== 'string')
        || ((typeof tag.Value) !== 'string'))
        return NOT_UNDERSTOOD;
      tags.push({
        Key: tag.Key,
        Value: tag.Value,
      },);
    }
    specifications.push({
      ResourceType: entry.ResourceType,
      Tags: tags,
    },);
  }
  return specifications;
}

/**
 The one word of a required option or the sentinel.

 @param args - words after the operation

 @param option - option name

 @returns the word or sentinel
 
 @example
 ```ts
 requiredWord({ args: ['--name', 'dev'], option: '--name' });
 ```
 */
export function requiredWord({
  args,
  option,
}: {
  readonly args: readonly string[];
  readonly option: string;
},): string | typeof NOT_UNDERSTOOD {
  return oneWord({
    args,
    option,
  },);
}
