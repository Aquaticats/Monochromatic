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

//endregion Types

//region Arguments

/**
 The words after an option, up to the next option.

 @param args - the call's words after service and operation

 @param option - option such as `--quota-code`

 @returns its words, or `undefined` when the option is absent or repeated
 */
export function wordsAfterOption({
  args,
  option,
}: {
  readonly args: readonly string[];
  readonly option: string;
},): readonly string[] | undefined {
  /**
   Where the option stands.
   */
  const start = args.indexOf(option,);
  if (start === (-1))
    return undefined;
  if (args.indexOf(
    option,
    start + 1,
  ) !== (-1))
    return undefined;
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

 @returns the filter, or `undefined` when the word is not one
 */
export function instanceFilterOf(word: string,): AwsInstanceFilter | undefined {
  if (!word.startsWith('Name=',))
    return undefined;
  /**
   Where the values list starts.
   */
  const valuesAt = word.indexOf(',Values=',);
  if (valuesAt === (-1))
    return undefined;
  /**
   The filter's name.
   */
  const name = word.slice(
    'Name='.length,
    valuesAt,
  );
  if (name === '')
    return undefined;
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

 @returns the filter, or `undefined` when the word is not one
 */
export function priceFilterOf(word: string,): AwsPriceFilter | undefined {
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
      return undefined;
    fields.set(
      part.slice(
        0,
        equals,
      ),
      part.slice(equals + 1,),
    );
  }
  for (const key of fields.keys()) {
    if (!['Field', 'Type', 'Value',].includes(key,))
      return undefined;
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
    return undefined;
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
