/**
 One parser for every command of this package that reads its own options: it accepts only the options the command declares,
 refuses an unknown option, a value option given without its value and a half-given pair in a sentence that names the option
 and the valid form, and reads the values the command uses.

 @module
 */

import {
  resolve,
  sep,
} from 'node:path';
import { parseArgs, } from 'node:util';

/**
 One option a command accepts.
 */
export type OptionSpec = {
  /**
   Whether the option takes a value or is a flag.
   */
  readonly type: 'string' | 'boolean';

  /**
   Whether the option may be given more than once, collecting its values in order.
   */
  readonly multiple?: boolean;

  /**
   Whether an empty value is read by the command itself, which refuses it in its own words.
   */
  readonly allowEmpty?: boolean;
};

/**
 The closed set of options one command accepts, keyed by option name without its leading dashes.
 */
export type OptionSpecs = Readonly<Record<string, OptionSpec>>;

/**
 Two options that must be given together or left out together.
 */
export type OptionPair = {
  /**
   The first option's name without its leading dashes.
   */
  readonly first: string;

  /**
   The second option's name without its leading dashes.
   */
  readonly second: string;

  /**
   The valid form naming both options, written into the refusal.
   */
  readonly form: string;
};

/**
 What one command line parsed to.
 */
export type ParsedCommandLine = {
  /**
   The values the declared options took, keyed by option name.
   */
  readonly values: Readonly<Record<string, unknown>>;

  /**
   The words not tied to an option.
   */
  readonly positionals: readonly string[];
};

/**
 Builds the valid-form list an unknown option's refusal names.

 @param options - the command's closed option set

 @returns each option's valid form, in declaration order

 @example
 ```ts
 const forms = optionFormsOf({ options: { name: { type: 'string' }, }, });
 ```
 */
function optionFormsOf(options: OptionSpecs,): readonly string[] {
  return Object.entries(options,)
    .map(function formOf(entry: readonly [
      string,
      OptionSpec
    ],) {
      return (entry[1]
        .type
        === 'boolean') ? `--${entry[0]}` : `--${entry[0]}=<value>`;
    },);
}

/**
 Names the command's options in a refusal, joined as a reader says them.

 @param options - the command's closed option set

 @returns each option's name, with the last joined by "and"

 @example
 ```ts
 const names = optionNamesOf({ options: { name: { type: 'string' }, model: { type: 'string' }, }, });
 ```
 */
function optionNamesOf(options: OptionSpecs,): string {
  /**
   Every option name with its leading dashes.
   */
  const names = Object.keys(options,)
    .map(function nameOf(name,) {
      return `--${name}`;
    },);
  if (names.length <= 1) {
    return names.join('',);
  }
  /**
   Every option name but the last, joined by commas.
   */
  /**
   Every option name but the last.
   */
  const allButLastNames = names.slice(
    0,
    -1,
  );
  /**
   Those names joined by commas.
   */
  const allButLast = allButLastNames.join(
    ', ',
  );
  return `${allButLast} and ${names.at(-1) ?? ''}`;
}

/**
 Builds the sentence an unknown option is refused with, naming the command, the options it reads and the word it was given.

 @param usage - the command's usage line, whose first word is the command's name

 @param options - the command's closed option set

 @param word - the word the command does not read

 @returns the refusal

 @example
 ```ts
 const sentence = unknownOptionSentenceOf({ usage: 'cmd --name=<value>', options: { name: { type: 'string' }, }, word: '--other=1', });
 ```
 */
function unknownOptionSentenceOf({
  usage,
  options,
  word,
  name,
}: {
  readonly usage: string;
  readonly options: OptionSpecs;
  readonly word: string;
  readonly name: string;
},): string {
  /**
   The command's own name, which is the first word of its usage line.
   */
  /**
   The first word of the usage line.
   */
  const usageWords = usage.split(
    ' ',
    1,
  );
  /**
   The command's name.
   */
  const command = usageWords.at(0,) ?? '';
  return `${command} reads ${optionNamesOf(options,)} and nothing else, and it was given ${word}; --${name} is not an option this command takes.\nUsage: ${usage}`;
}

/**
 Refuses any word the command's option set does not accept, before parsing runs and before the command touches anything.

 @param commandLine - the arguments after the program name

 @param options - the command's closed option set

 @param usage - the command's usage line

 @param errorOf - builds the command's own error

 @param allowPositionals - whether words with no option are allowed

 @param forms - the option forms named in a refusal
 */
function refusedForeignWordsOf({
  commandLine,
  options,
  usage,
  errorOf,
  allowPositionals,
  forms,
}: {
  readonly commandLine: readonly string[];
  readonly options: OptionSpecs;
  readonly usage: string;
  readonly errorOf: (message: string) => Error;
  readonly allowPositionals: boolean;
  readonly forms: readonly string[];
}): void {
  /**
   Whether a `--` separator already ended option parsing and whether the scan is inside it.
   */
  const state = {
    positionalOnly: false,
  };
  for (let index = 0; index < commandLine.length; index += 1) {
    /**
     The word at this position.
     */
    const word = commandLine[index] ?? '';
    if (state.positionalOnly) {
      if (!allowPositionals) {
        throw errorOf(`"${word}" is not an option this command takes; write its options as ${forms.join(', ')}.\nUsage: ${usage}`);
      }
      continue;
    }
    if (word === '--') {
      state.positionalOnly = true;
      continue;
    }
    if (!word.startsWith('--',)) {
      if (word.startsWith('-',) && (word !== '-')) {
        throw errorOf(`${word} is not an option this command takes; valid forms are ${forms.join(', ')}.\nUsage: ${usage}`);
      }
      if (!allowPositionals) {
        throw errorOf(`"${word}" is not an option this command takes; valid forms are ${forms.join(', ')}.\nUsage: ${usage}`);
      }
      continue;
    }
    /**
     Where the option's name ends and a value written with an equals sign begins.
     */
    const equalsAt = word.indexOf('=',);
    /**
     The option's name without its leading dashes.
     */
    const name = (equalsAt === (-1)) ? word.slice(2,) : word.slice(
      2,
      equalsAt,
    );
    /**
     The option's declaration.
     */
    const spec = options[name];
    if (spec === undefined) {
      throw errorOf(unknownOptionSentenceOf({
        usage,
        options,
        word,
        name,
      },),);
    }
    if (spec.type === 'boolean') {
      if (equalsAt !== (-1)) {
        throw errorOf(`--${name} takes no value; write --${name}.\nUsage: ${usage}`);
      }
      continue;
    }
    if (equalsAt !== (-1)) {
      if ((word.slice(equalsAt + 1,) === '') && (spec.allowEmpty !== true)) {
        throw errorOf(`--${name} needs a value, because --${name} is required; write --${name}=<value>.\nUsage: ${usage}`);
      }
      continue;
    }
    /**
     The word after the option, when one follows it.
     */
    const next = commandLine[index + 1];
    if ((next === undefined) || next.startsWith('-',)) {
      throw errorOf(`--${name} needs a value, because --${name} is required; write --${name}=<value>.\nUsage: ${usage}`);
    }
    index += 1;
  }
}

/**
 Says whether one option was given a value.

 @param value - the value the parser read, when any

 @returns whether the option was given

 @example
 ```ts
 const given = optionWasGiven({ value: undefined, });
 ```
 */
function optionWasGiven({ value, }: { readonly value: unknown },): boolean {
  if (Array.isArray(value,)) {
    return value.length > 0;
  }
  return value !== undefined;
}

/**
 Parses a command line against one closed option set and carries every refusal of the options and their pairs.

 @param commandLine - the arguments after the program name

 @param options - the command's closed option set

 @param usage - the command's usage line

 @param errorOf - builds the command's own error

 @param allowPositionals - whether words naming no option are allowed

 @param pairs - option pairs that must be given together or left out together

 @returns the option values and positional words

 @throws the command's error when an option is unknown, lacks its value, takes one it does not use, or a pair is half-given

 @example
 ```ts
 const parsed = parseCommandLine({ commandLine: ['--name=a',], options: { name: { type: 'string' }, }, usage: 'cmd --name=<name>', errorOf: Error, });
 ```
 */
export function parseCommandLine({
  commandLine,
  options,
  usage,
  errorOf,
  allowPositionals = false,
  pairs = [],
}: {
  readonly commandLine: readonly string[];
  readonly options: OptionSpecs;
  readonly usage: string;
  readonly errorOf: (message: string) => Error;
  readonly allowPositionals?: boolean;
  readonly pairs?: readonly OptionPair[];
},): ParsedCommandLine {
  /**
   The valid forms of every option, named in refusals.
   */
  const forms = optionFormsOf(options,);
  refusedForeignWordsOf({
    commandLine,
    options,
    usage,
    errorOf,
    allowPositionals,
    forms,
  },);
  /**
   What Node's own parser read.
   */
  const parsed = parseArgs({
    args: [...commandLine,],
    strict: true,
    allowPositionals,
    options: Object.fromEntries(Object.entries(options,)
      .map(function copy(entry: readonly [
        string,
        OptionSpec
      ],) {
        return [
          entry[0],
          {
            type: entry[1]
              .type,
            ...((entry[1]
              .multiple
              === true) ? { multiple: true, } : {}),
          },
        ];
      },),),
  },);
  /**
   The parsed values copied to a plain record.
   */
  const values: Record<string, unknown> = {};
  for (const [name, value,] of Object.entries(parsed.values,)) {
    values[name] = value;
  }
  for (const pair of pairs) {
    /**
     Whether the first option of the pair was given.
     */
    const firstGiven = optionWasGiven({ value: values[pair.first], },);
    /**
     Whether the second option of the pair was given.
     */
    const secondGiven = optionWasGiven({ value: values[pair.second], },);
    if (firstGiven !== secondGiven) {
      /**
       The option of the pair that was given alone.
       */
      const given = firstGiven ? pair.first : pair.second;
      throw errorOf(`${pair.form} must be given together; --${given} was given without --${firstGiven ? pair.second : pair.first}.\nUsage: ${usage}`);
    }
  }
  return {
    values,
    positionals: parsed.positionals,
  };
}

/**
 Reads a text option's value, or empty text when the line did not carry it.

 @param values - the parsed option values

 @param name - the option's name without its leading dashes

 @returns the option's text, or empty text

 @example
 ```ts
 const folder = textOfOption({ values, name: 'runs-folder', });
 ```
 */
export function textOfOption({
  values,
  name,
}: {
  readonly values: Readonly<Record<string, unknown>>;
  readonly name: string;
}): string {
  /**
   The value the parser read.
   */
  const value = values[name];
  return ((typeof value) === 'string') ? value : '';
}

/**
 Reads a repeated text option's values, in the order they were written.

 @param values - the parsed option values

 @param name - the option's name without its leading dashes

 @returns the option's texts, empty when the line did not carry it

 @example
 ```ts
 const folders = textsOfOption({ values, name: 'run-folder', });
 ```
 */
export function textsOfOption({
  values,
  name,
}: {
  readonly values: Readonly<Record<string, unknown>>;
  readonly name: string;
}): readonly string[] {
  /**
   The value the parser read.
   */
  const value = values[name];
  return Array.isArray(value)
    ? value.filter(function isText(item,): item is string {
      return (typeof item) === 'string';
    },)
    : [];
}

/**
 Reads whether a flag option was given.

 @param values - the parsed option values

 @param name - the option's name without its leading dashes

 @returns whether the option was given

 @example
 ```ts
 const apply = flagOfOption({ values, name: 'apply', });
 ```
 */
export function flagOfOption({
  values,
  name,
}: {
  readonly values: Readonly<Record<string, unknown>>;
  readonly name: string;
}): boolean {
  return values[name] === true;
}

/**
 Resolves a path under a folder, or says it leaves that folder.

 @param folder - the folder the path must stay in

 @param path - the path option's value

 @returns the resolved path when it stays in the folder, or no path when it leaves

 @example
 ```ts
 const inside = pathInsideFolder({ folder: '/worktree', path: 'target', });
 ```
 */
export function pathInsideFolder({
  folder,
  path,
}: {
  readonly folder: string;
  readonly path: string;
}): { readonly path?: string } {
  /**
   The folder's absolute path.
   */
  const base = resolve(folder,);
  /**
   The path resolved under that folder.
   */
  const target = resolve(
    base,
    path,
  );
  return ((target === base) || target.startsWith(`${base}${sep}`,))
    ? { path: target, }
    : {};
}
