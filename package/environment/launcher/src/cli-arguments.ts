/**
 Parses the launcher command line.

 @module
 */

import type {
  ShellName,
} from './shell-output.ts';

//region Constants

/**
 Usage text shown for help and malformed invocations.
 */
export const USAGE: string =
  'usage: launcher exec -- <program> [arguments...]\n'
    + '       launcher shell --shell <bash|fish>\n';

/**
 Exit status for malformed command-line usage.
 */
export const USAGE_EXIT_CODE: number = 2;

//endregion Constants

//region Types

/**
 One parsed launcher command.
 */
export type LauncherCommand =
  | {
    readonly kind: 'exec';
    readonly program: string;
    readonly args: readonly string[];
  }
    | {
      readonly kind: 'shell';
      readonly shell: ShellName;
    }
    | {
      readonly kind: 'help';
    };

//endregion Types

//region Error

/**
 Raised when the launcher command line does not match its usage.
 */
export class LauncherUsageError extends Error {
  /**
   Creates one usage failure.

   @param message - message naming the malformed command line

   @example
   ```ts
   throw new LauncherUsageError({ message: 'exec requires --' });
   ```
   */
  public constructor({ message, }: { readonly message: string; },) {
    super(message,);
    this.name = 'LauncherUsageError';
  }
}

//endregion Error

//region Parsing

/**
 Checks a shell option value and builds the parsed option.

 @param value - shell name read from the option

 @param consumed - number of argument words the option consumed

 @returns shell name and consumed word count

 @throws LauncherUsageError when the shell name is not bash or fish

 @example
 ```ts
 const parsed = checkedShellName({ value: 'bash', consumed: 2 });
 ```
 */
function checkedShellName(
  {
    value,
    consumed,
  }: {
    readonly value: string;
    readonly consumed: number;
  },
): {
  readonly shell: ShellName;
  readonly consumed: number;
} {
  if ((value !== 'bash') && (value !== 'fish')) {
    throw new LauncherUsageError({
      message: `unsupported shell ${JSON.stringify(value,)}; use bash or fish`,
    },);
  }
  return {
    shell: value,
    consumed,
  };
}

/**
 Reads the shell name from a `--shell` option word.

 @param word - option word being parsed

 @param next - argument word after the option when one exists

 @returns shell name and number of words consumed

 @throws LauncherUsageError when the option names no supported shell

 @example
 ```ts
 const parsed = parseShellName({ word: '--shell', next: 'bash' });
 ```
 */
function parseShellName(
  {
    word,
    next,
  }: {
    readonly word: string;
    readonly next?: string;
  },
): {
  readonly shell: ShellName;
  readonly consumed: number;
} {
  if (word.startsWith('--shell=',)) {
    return checkedShellName({
      value: word.slice('--shell='.length,),
      consumed: 1,
    },);
  }
  if (word === '--shell') {
    if (next === undefined) {
      throw new LauncherUsageError({
        message: 'shell requires a value after --shell: bash or fish',
      },);
    }
    return checkedShellName({
      value: next,
      consumed: 2,
    },);
  }
  throw new LauncherUsageError({
    message: `shell takes --shell <bash|fish>, not ${JSON.stringify(word,)}`,
  },);
}

/**
 Parses the launcher argument vector into one command.

 @param argv - words after the executable name

 @returns parsed command

 @throws LauncherUsageError when the command line is malformed

 @example
 ```ts
 const command = parseLauncherArguments({ argv: ['exec', '--', 'node', '--version'] });
 ```
 */
export function parseLauncherArguments(
  { argv, }: { readonly argv: readonly string[]; },
): LauncherCommand {
  /**
   Command word and the words after it.
   */
  const [command, ...rest] = argv;
  if (command === undefined) {
    throw new LauncherUsageError({
      message: 'no command given; expected exec or shell',
    },);
  }
  if ((command === '--help') || (command === '-h')) {
    if (rest.length > 0) {
      throw new LauncherUsageError({
        message: 'help takes no other words',
      },);
    }
    return { kind: 'help', };
  }
  if (command === 'exec') {
    if (rest[0] !== '--') {
      throw new LauncherUsageError({
        message: 'exec requires -- before the program name',
      },);
    }
    /**
     Program word and the arguments after it.
     */
    const [, program, ...args] = rest;
    if (program === undefined) {
      throw new LauncherUsageError({
        message: 'exec requires a program name after --',
      },);
    }
    return {
      kind: 'exec',
      program,
      args,
    };
  }
  if (command === 'shell') {
    if (rest.length === 0) {
      throw new LauncherUsageError({
        message: 'shell requires --shell <bash|fish>',
      },);
    }
    /**
     First shell option word and the word after it when present.
     */
    const [word = '', next,] = rest;
    /**
     Parsed shell option with its consumed word count.
     */
    const parsed = parseShellName({
      word,
      ...((next === undefined) ? {} : { next, }),
    },);
    if (rest.length !== parsed.consumed) {
      throw new LauncherUsageError({
        message: 'shell takes only --shell <bash|fish>',
      },);
    }
    return {
      kind: 'shell',
      shell: parsed.shell,
    };
  }
  throw new LauncherUsageError({
    message: `unknown command ${JSON.stringify(command,)}; expected exec or shell`,
  },);
}

//endregion Parsing
