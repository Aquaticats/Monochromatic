/**
 Parsing the `aws` command words of a read into the options a direct reader
 takes.

 @module
 */

import type {
  AwsInstanceFilter,
  AwsPriceFilter,
} from './aws-direct-read-types.ts';

//region Types

/**
 What one read of a service operation is asked with.

 @example
 ```ts
 const read: AwsRead = { args: ['ec2', 'describe-regions'], region: 'us-east-1' };
 ```
 */
export type AwsRead = {
  readonly args: readonly string[];
  readonly region: string;
  readonly signal?: AbortSignal;
};

/**
 What the direct path can do with one read.

 `not-known` is a call it does not know, `not-understood` is one of its calls
 with arguments it does not translate, and `run` is the reader to ask.
 */
export type DirectRead =
  | {
    readonly kind: 'not-known';
  }
    | {
      readonly kind: 'not-understood';
    }
    | {
      readonly kind: 'run';
      readonly run: () => Promise<unknown>;
    };

//endregion Types

//region Arguments

/**
 Sentinel `wordsAfterOption` answers when the option is absent or repeated.
 */
export const NO_OPTION_WORDS: unique symbol = Symbol('option absent or repeated');

/**
 Sentinel `instanceFilterOf` answers when the word is not a filter.
 */
export const NO_INSTANCE_FILTER: unique symbol = Symbol('a word that is not an Amazon instance filter');

/**
 Sentinel `priceFilterOf` answers when the word is not a filter.
 */
export const NO_PRICE_FILTER: unique symbol = Symbol('a word that is not an Amazon price list filter');

/**
 The words after an option, up to the next option.

 @param args - the call's words after service and operation

 @param option - option such as `--quota-code`

 @returns its words, or the sentinel when the option is absent or repeated

 @example
 ```ts
 wordsAfterOption({ args: ['--quota-code', 'L-1'], option: '--quota-code' });
 ```
 */
export function wordsAfterOption({
  args,
  option,
}: {
  readonly args: readonly string[];
  readonly option: string;
},): readonly string[] | typeof NO_OPTION_WORDS {
  /**
   Where the option stands.
   */
  const start = args.indexOf(option,);
  if (start === (-1))
    return NO_OPTION_WORDS;
  if (args.includes(
    option,
    start + 1,
  ))
    return NO_OPTION_WORDS;
  /**
   Words after the option.
   */
  const rest = args.slice(start + 1,);
  /**
   Where the next option starts.
   */
  const next = rest.findIndex(function isOption(word,) {
    return word.startsWith('--',);
  },);
  return (next === (-1)) ? rest : rest.slice(
    0,
    next,
  );
}

/**
 Whether every word of a call is covered by the named options and their value
 counts.

 @param args - the call's words after service and operation

 @param options - option name and the least and most words it takes

 @returns whether nothing else stands in the words

 @example
 ```ts
 onlyOptions({ args: [], options: [] }); // true
 ```
 */
export function onlyOptions({
  args,
  options,
}: {
  readonly args: readonly string[];
  readonly options: readonly {
    readonly max: number;
    readonly min: number;
    readonly name: string;
  }[];
},): boolean {
  /**
   Position being read.
   */
  // oxlint-disable-next-line no-restricted-syntax/no-function-root-let -- the walk has one position and adds the words each option took
  let at = 0;
  while (at < args.length) {
    /**
     Option word at this position.
     */
    const word = args[at];
    /**
     Definition of that option, when it is one of these.
     */
    const option = options.find(function named(candidate,) {
      return candidate.name === word;
    },);
    if (option === undefined)
      return false;
    at += 1;
    /**
     Words following the option before the next option.
     */
    const following = args.slice(at,)
      .findIndex(function isOption(next,) {
        return next.startsWith('--',);
      },);
    /**
     How many words this option was given.
     */
    const given = (following === (-1)) ? args.length - at : following;
    if ((given < option.min) || (given > option.max))
      return false;
    at += given;
  }
  return true;
}

/**
 Parses one EC2 instance filter of the command line.

 @param word - one `Name=...,Values=...` word

 @returns the filter, or the sentinel when the word is not one

 @example
 ```ts
 instanceFilterOf('Name=tag:mvm,Values=true');
 ```
 */
export function instanceFilterOf(word: string,): AwsInstanceFilter | typeof NO_INSTANCE_FILTER {
  if (!word.startsWith('Name=',))
    return NO_INSTANCE_FILTER;
  /**
   Where the values list starts.
   */
  const valuesAt = word.indexOf(',Values=',);
  if (valuesAt === (-1))
    return NO_INSTANCE_FILTER;
  /**
   The filter's name.
   */
  const name = word.slice(
    'Name='.length,
    valuesAt,
  );
  if (name === '')
    return NO_INSTANCE_FILTER;
  /**
   The filter's values.
   */
  const values = word.slice(valuesAt + ',Values='.length,)
    .split(',',);
  return {
    name,
    values,
  };
}

/**
 Parses one price list filter of the command line.

 @param word - one `Type=...,Field=...,Value=...` word

 @returns the filter, or the sentinel when the word is not one

 @example
 ```ts
 priceFilterOf('Type=TERM_MATCH,Field=regionCode,Value=us-east-1');
 ```
 */
export function priceFilterOf(word: string,): AwsPriceFilter | typeof NO_PRICE_FILTER {
  /**
   Fields parsed so far by key.
   */
  const fields = new Map<string, string>();
  for (const part of word.split(',',)) {
    /**
     Where the first `=` stands.
     */
    const equals = part.indexOf('=',);
    if (equals <= 0)
      return NO_PRICE_FILTER;
    fields.set(
      part.slice(
        0,
        equals,
      ),
      part.slice(equals + 1,),
    );
  }
  for (const key of fields.keys()) {
    if (![
      'Field',
      'Type',
      'Value',
    ].includes(key,))
      return NO_PRICE_FILTER;
  }
  /**
   The filter's field name.
   */
  const field = fields.get('Field',);
  /**
   The filter's value.
   */
  const value = fields.get('Value',);
  if ((field === undefined) || (value === undefined))
    return NO_PRICE_FILTER;
  /**
   The filter's type, when the word names one.
   */
  const type = fields.get('Type',);
  return {
    field,
    ...((type === undefined) ? {} : { type, }),
    value,
  };
}

//endregion Arguments
