/**
 Runs a task command after translating Pants `run` words into the `usage_*` variables a task body reads.

 The committed Pants targets carry one compact specification for each task: flags take a value or are boolean, and
 positional arguments are single or variadic. A variadic positional also gets the JSON array its task body reads, while
 its shell-quoted form stays available for shell commands.

 @module
 */

/* oxlint-disable no-restricted-syntax/no-nullish-union -- process environment values include undefined. */
/* oxlint-disable no-restricted-syntax/no-regex -- the shell-safe word character set is one anchored pattern over one word. */
/* oxlint-disable stylistic/argument-per-line -- wrapper keeps short call arguments compact beside their names. */
/* oxlint-disable stylistic/chain-per-line -- wrapper keeps short member chains compact beside their names. */
/* oxlint-disable typescript/no-unsafe-type-assertion -- the encoded JSON is the wrapper's own command shape. */

import {
  spawn,
} from 'node:child_process';
import {
  once,
} from 'node:events';

import {
  caughtValueText,
} from '@monochromatic-dev/caught-value-core/ts';

//region Shapes

/**
 One flag accepted by a task.
 */
type FlagSpec = {
  readonly name: string;
  readonly kind: 'boolean' | 'value';
  readonly default?: string;
  readonly required?: boolean;
};

/**
 One positional argument accepted by a task.
 */
type PositionalSpec = {
  readonly name: string;
  readonly variadic: boolean;
  readonly required: boolean;
  readonly default?: string;
};

/**
 The argument contract of one task command.
 */
export type ForwardedUsageSpec = {
  readonly flags: readonly FlagSpec[];
  readonly positionals: readonly PositionalSpec[];
  readonly environment?: Readonly<Record<string, string>>;
  readonly appendWordsToCommand?: boolean;
};

/**
 Arguments to turn into the process environment.
 */
type ForwardedUsageInput = {
  readonly spec: ForwardedUsageSpec;
  readonly words: readonly string[];
  readonly environment: Readonly<Record<string, string | undefined>>;
};

//endregion Shapes

//region Environment mapping

/**
 Quotes one word the way the task bodies' shell-word parser reads it back.

 @param word - one argument word

 @returns a shell-safe word

 @example
 ```ts
 shellWord('one path'); // "'one path'"
 ```
 */
function shellWord(word: string,): string {
  if ((word !== '') && (/^[A-Za-z0-9_@%+=:,./-]+$/u).test(word,)) return word;
  /**
   Single quote character wrapped around a shell word.
   */
  const quote = "'";
  /**
   Shell-safe way to write a single quote inside a single-quoted word.
   */
  const escapedQuote = `${quote}\\${quote}${quote}`;
  return `${quote}${word.replaceAll(quote, escapedQuote,)}${quote}`;
}

/**
 Builds the environment one task command sees for its forwarded words.

 @param input - specification, forwarded words and starting environment

 @returns the environment with defaults and parsed words

 @throws Error when a required flag or positional argument is missing or a flag's value is missing

 @example
 ```ts
 forwardedUsageEnvironment({ spec, words: ['--budget', '3000'], environment: {} });
 ```
 */
export function forwardedUsageEnvironment(input: ForwardedUsageInput,): Readonly<Record<string, string>> {
  /**
   The specification, forwarded words and starting environment.
   */
  const {
    spec,
    words,
    environment,
  } = input;
  /**
   Environment the command will see.
   */
  const result: Record<string, string> = {};
  for (const [key, value] of Object.entries(environment,)) {
    if ((value !== undefined) && (!key.startsWith('usage_',))) result[key] = value;
  }
  for (const [key, value] of Object.entries(spec.environment ?? {},)) result[key] = value;

  /**
   Flag declaration lookup by normalized name.
   */
  const flagSpecs = new Map(spec.flags.map(function pairFlag(flag: FlagSpec,): readonly [
    string,
    FlagSpec,
  ] {
    return [
      flag.name,
      flag,
    ];
  },),);
  /**
   Values collected for declared flags.
   */
  const flagValues = new Map<string, string>();
  for (const flag of spec.flags) {
    if (flag.default !== undefined) flagValues.set(flag.name, flag.default,);
  }

  /**
   Positional words read from the forwarded list.
   */
  const positionals: string[] = [];
  /**
   Whether a literal separator ended flag parsing.
   */
  let flagsEnded = false;
  for (let index = 0; index < words.length; index += 1) {
    /**
     Current forwarded word.
     */
    const word = words[index] ?? '';
    if (!flagsEnded) {
      if (word === '--') {
        flagsEnded = true;
        continue;
      }
      if ((word.startsWith('--',)) && (word.length > 2)) {
        /**
         Where a value joins its flag.
         */
        const equalsAt = word.indexOf('=',);
        /**
         Flag name as typed without leading dashes.
         */
        const rawName = equalsAt === (-1) ? word.slice(2,) : word.slice(2, equalsAt,);
        /**
         Normalized flag name.
         */
        const name = rawName.replaceAll('-', '_',);
        /**
         Declared flag matching the typed word.
         */
        const flag = flagSpecs.get(name,);
        if (flag !== undefined) {
          if (flag.kind === 'boolean') {
            flagValues.set(name, equalsAt === (-1) ? 'true' : word.slice(equalsAt + 1,),);
          }
          else if (equalsAt !== (-1)) {
            flagValues.set(name, word.slice(equalsAt + 1,),);
          }
          else {
            /**
             Value word after a separate flag.
             */
            const value = words[index + 1];
            if (value === undefined) throw new Error(`--${rawName} needs a value`,);
            flagValues.set(name, value,);
            index += 1;
          }
          continue;
        }
      }
    }
    positionals.push(word,);
  }

  for (const flag of spec.flags) {
    /**
     Value of one declared flag.
     */
    const value = flagValues.get(flag.name,);
    if (value === undefined) {
      if (flag.required === true) throw new Error(`missing required flag --${flag.name.replaceAll('_', '-',)}`,);
      continue;
    }
    result[`usage_${flag.name}`] = value;
  }

  /**
   Next positional word to assign.
   */
  let position = 0;
  for (const positional of spec.positionals) {
    if (positional.variadic) {
      /**
       Remaining positional words consumed by a variadic argument.
       */
      const remaining = positionals.slice(position,);
      if (positional.required && (remaining.length === 0))
        throw new Error(`missing required argument ${positional.name}`,);
      result[`usage_${positional.name}`] = remaining.map(shellWord,).join(' ',);
      result[`usage_${positional.name}_json`] = JSON.stringify(remaining,);
      position = positionals.length;
      continue;
    }
    /**
     Word assigned to a single positional argument.
     */
    const value = positionals[position];
    if (value !== undefined) {
      result[`usage_${positional.name}`] = value;
      position += 1;
    }
    else if (positional.default !== undefined) result[`usage_${positional.name}`] = positional.default;
    else if (positional.required) throw new Error(`missing required argument ${positional.name}`,);
  }

  if (position < positionals.length) throw new Error(`unexpected argument ${positionals[position]}`,);
  return result;
}

//endregion Environment mapping

//region Entry point

/**
 Decodes one base64 JSON value from the command line.

 @param value - base64 UTF-8 JSON

 @returns the parsed value
 */
function decodedJson(value: string,): unknown {
  return JSON.parse(Buffer.from(value, 'base64',).toString('utf8',),);
}

/**
 Runs a command with the environment its forwarded usage words produce.

 @param argv - compact encoded specification and command, then the forwarded words

 @returns the command's exit status

 @example
 ```ts
 await runEncodedTask([encodedSpec, encodedCommand, '--budget', '3000']);
 ```
 */
async function runEncodedTask(argv: readonly string[],): Promise<number> {
  /**
   Encoded specification and command pair.
   */
  const [encodedSpec, encodedCommand] = argv;
  if ((encodedSpec === undefined) || (encodedCommand === undefined))
    throw new Error('expected an encoded specification, an encoded command and its words',);
  /**
   Decoded task argument specification.
   */
  const spec = decodedJson(encodedSpec,) as ForwardedUsageSpec;
  /**
   Decoded command argument vector.
   */
  const commandArgv = decodedJson(encodedCommand,) as string[];
  /**
   Forwarded words after the two encoded values.
   */
  const words = argv.slice(2,);
  /**
   Environment the command will see.
   */
  const environment = forwardedUsageEnvironment({
    spec,
    words,
    environment: process.env,
  },);
  /**
   Program and its fixed argument vector.
   */
  const [command, ...args] = commandArgv;
  if (command === undefined) throw new Error('the encoded command is empty',);
  /**
   Argument vector including appended words when the specification asks for them.
   */
  const childArgs = spec.appendWordsToCommand === true
    ? [
      ...args,
      ...words,
    ]
    : args;
  /**
   Running task child process.
   */
  const child = spawn(command, childArgs, {
    env: environment,
    stdio: 'inherit',
  },);
  /**
   Exit code and signal of the child.
   */
  const exit = await once(
    child,
    'exit',
  ) as [
    number | null,
    NodeJS.Signals | null,
  ];
  /**
   Exit code and termination signal of the child.
   */
  const [code, signal] = exit;
  if (signal !== null) {
    process.kill(process.pid, signal,);
    return 1;
  }
  return code ?? 1;
}

if (import.meta.main) {
  try {
    process.exitCode = await runEncodedTask(process.argv.slice(2,),);
  }
  catch (error) {
    console.error(caughtValueText(error,),);
    process.exitCode = 1;
  }
}

//endregion Entry point
