/**
 Runs a task command after translating Pants `run` words into the `usage_*` variables a task body reads.

 The committed Pants targets carry one compact specification for each task: flags take a value or are boolean, and
 positional arguments are single or variadic. A variadic positional also gets the JSON array its task body reads, while
 its shell-quoted form stays available for shell commands.

 @module
 */

import {
  spawn,
} from 'node:child_process';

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
 */
function shellWord(word: string,): string {
  if ((word !== '') && (/^[A-Za-z0-9_@%+=:,./-]+$/u).test(word,)) return word;
  return `'${word.replaceAll('\'', '\'\\\'\'',)}'`;
}

/**
 Builds the environment one task command sees for its forwarded words.

 @param input - specification, forwarded words and starting environment

 @returns the environment with defaults and parsed words

 @throws Error when a required flag or positional argument is missing or a flag's value is missing
 */
export function forwardedUsageEnvironment({
  spec,
  words,
  environment,
}: ForwardedUsageInput,): Readonly<Record<string, string>> {
  const result: Record<string, string> = {};
  for (const [key, value] of Object.entries(environment,)) {
    if ((value !== undefined) && !key.startsWith('usage_',)) result[key] = value;
  }
  for (const [key, value] of Object.entries(spec.environment ?? {},)) result[key] = value;

  const flagSpecs = new Map(spec.flags.map((flag,) => [flag.name, flag,],),);
  const flagValues = new Map<string, string>();
  for (const flag of spec.flags) {
    if (flag.default !== undefined) flagValues.set(flag.name, flag.default,);
  }

  const positionals: string[] = [];
  let flagsEnded = false;
  for (let index = 0; index < words.length; index += 1) {
    const word = words[index] ?? '';
    if (!flagsEnded && (word === '--')) {
      flagsEnded = true;
      continue;
    }
    if (!flagsEnded && word.startsWith('--',) && (word.length > 2)) {
      const equalsAt = word.indexOf('=',);
      const rawName = equalsAt === (-1) ? word.slice(2,) : word.slice(2, equalsAt,);
      const name = rawName.replaceAll('-', '_',);
      const flag = flagSpecs.get(name,);
      if (flag !== undefined) {
        if (flag.kind === 'boolean') {
          flagValues.set(name, equalsAt === (-1) ? 'true' : word.slice(equalsAt + 1,),);
        }
        else if (equalsAt !== (-1)) {
          flagValues.set(name, word.slice(equalsAt + 1,),);
        }
        else {
          const value = words[index + 1];
          if (value === undefined) throw new Error(`--${rawName} needs a value`,);
          flagValues.set(name, value,);
          index += 1;
        }
        continue;
      }
    }
    positionals.push(word,);
  }

  for (const flag of spec.flags) {
    const value = flagValues.get(flag.name,);
    if (value === undefined) {
      if (flag.required === true) throw new Error(`missing required flag --${flag.name.replaceAll('_', '-',)}`,);
      continue;
    }
    result[`usage_${flag.name}`] = value;
  }

  let position = 0;
  for (const positional of spec.positionals) {
    if (positional.variadic) {
      const remaining = positionals.slice(position,);
      if (positional.required && (remaining.length === 0))
        throw new Error(`missing required argument ${positional.name}`,);
      result[`usage_${positional.name}`] = remaining.map(shellWord,).join(' ',);
      result[`usage_${positional.name}_json`] = JSON.stringify(remaining,);
      position = positionals.length;
      continue;
    }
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
function decodedJson<T>(value: string,): T {
  return JSON.parse(Buffer.from(value, 'base64',).toString('utf8',),) as T;
}

/**
 Runs a command with the environment its forwarded usage words produce.

 @param argv - compact encoded specification and command, then the forwarded words

 @returns the command's exit status
 */
async function runEncodedTask(argv: readonly string[],): Promise<number> {
  const [encodedSpec, encodedCommand] = argv;
  if ((encodedSpec === undefined) || (encodedCommand === undefined))
    throw new Error('expected an encoded specification, an encoded command and its words',);
  const spec = decodedJson<ForwardedUsageSpec>(encodedSpec,);
  const commandArgv = decodedJson<string[]>(encodedCommand,);
  const words = argv.slice(2,);
  const environment = forwardedUsageEnvironment({
    spec,
    words,
    environment: process.env,
  },);
  const [command, ...args] = commandArgv;
  if (command === undefined) throw new Error('the encoded command is empty',);
  const childArgs = spec.appendWordsToCommand === true ? [...args, ...words,] : args;
  return await new Promise<number>(function resolveExit(resolveExitStatus, rejectStart,) {
    const child = spawn(command, childArgs, {
      env: environment,
      stdio: 'inherit',
    },);
    child.once('error', rejectStart,);
    child.once('exit', function reportExit(code, signal,) {
      if (signal !== null) {
        process.kill(process.pid, signal,);
        resolveExitStatus(1,);
      }
      else resolveExitStatus(code ?? 1,);
    },);
  },);
}

if (import.meta.main) {
  try {
    process.exitCode = await runEncodedTask(process.argv.slice(2,),);
  }
  catch (error) {
    console.error(error instanceof Error ? error.message : String(error),);
    process.exitCode = 1;
  }
}

//endregion Entry point
