/**
 Argument parsing for the `env-local-json` command line.

 `edit <file>` keeps the existing editing form. `exec --keys <names> -- <program>`
 accepts comma-separated or separate key names, repeated `--keys` options, then
 the program and its arguments after the `--` separator.
 `migrate-age-identity` takes no arguments.

 @module
 */

import { isEnvironmentVariableName, } from './write.ts';
import { EnvLocalJsonUsageError, } from './exec-errors.ts';

//region Types

/**
 Parsed `edit` invocation.
 */
export type EditInvocation = {
  /**
   Subcommand discriminator.
   */
  readonly kind: 'edit';

  /**
   Store path to edit interactively.
   */
  readonly file: string;
};

/**
 Parsed `exec` invocation.
 */
export type ExecInvocation = {
  /**
   Subcommand discriminator.
   */
  readonly kind: 'exec';

  /**
   Environment variable names to resolve and redact, in request order.
   */
  readonly keys: readonly string[];

  /**
   Program to start without a shell.
   */
  readonly program: string;

  /**
   Arguments passed to the program.
   */
  readonly args: readonly string[];
};

/**
 Parsed `migrate-age-identity` invocation.
 */
export type MigrateAgeIdentityInvocation = {
  /**
   Subcommand discriminator.
   */
  readonly kind: 'migrate-age-identity';
};

/**
 Parsed invocation of any command.
 */
export type CliInvocation = EditInvocation | ExecInvocation | MigrateAgeIdentityInvocation;

//endregion Types

//region Key parsing

/**
 Adds one comma-separated name list to the requested keys.

 @param keys - keys already requested

 @param raw - one argument value holding comma-separated names

 @returns keys with new names appended in order

 @throws EnvLocalJsonUsageError when a name is not a valid environment variable name

 @example
 ```ts
 const keys = addKeyNames({ keys: [], raw: 'A,B' });
 ```
 */
function addKeyNames({
  keys,
  raw,
}: {
  readonly keys: readonly string[];
  readonly raw: string;
},): readonly string[] {
  /**
   Keys collected so far, copied so caller input is not mutated.
   */
  const next = [...keys,];
  for (const name of raw.split(',',)) {
    if (!isEnvironmentVariableName(name,)) {
      throw new EnvLocalJsonUsageError({
        message: `exec key ${name === '' ? '(empty)' : name} is not an environment variable name`,
      },);
    }
    if (!next.includes(name,)) {
      next.push(name,);
    }
  }
  return next;
}

//endregion Key parsing

//region Subcommand parsing

/**
 Parses the arguments after the `exec` subcommand.

 @param argv - arguments after `exec`

 @returns parsed exec invocation

 @throws EnvLocalJsonUsageError when the option form, keys, or program is invalid

 @example
 ```ts
 const invocation = parseExecArguments({ argv: ['--keys', 'A', '--', 'node'] });
 ```
 */
function parseExecArguments({
  argv,
}: {
  readonly argv: readonly string[];
},): ExecInvocation {
  /**
   Parser cursor and collected key list.
   */
  const state: {
    index: number;
    keys: readonly string[];
    separator: boolean;
  } = {
    index: 0,
    keys: [],
    separator: false,
  };

  while (state.index < argv.length) {
    /**
     Argument at the current cursor.
     */
    const argument = argv[state.index];
    if (argument === undefined) {
      throw new EnvLocalJsonUsageError({
        message: 'exec could not read the argument at its current position',
      },);
    }
    if (argument === '--') {
      state.separator = true;
      state.index += 1;
      break;
    }
    if (argument !== '--keys') {
      throw new EnvLocalJsonUsageError({
        message: `exec does not accept ${argument} before --`,
      },);
    }
    state.index += 1;
    /**
     Whether this --keys occurrence received any name.
     */
    const occurrence = {
      received: false,
    };
    while (state.index < argv.length) {
      /**
       Candidate name token after --keys.
       */
      const token = argv[state.index];
      if (token === undefined) {
        throw new EnvLocalJsonUsageError({
          message: 'exec could not read the key name at its current position',
        },);
      }
      if ((token === '--') || token.startsWith('--',)) {
        break;
      }
      state.keys = addKeyNames({
        keys: state.keys,
        raw: token,
      },);
      occurrence.received = true;
      state.index += 1;
    }
    if (!occurrence.received) {
      throw new EnvLocalJsonUsageError({
        message: 'exec --keys needs at least one key name',
      },);
    }
  }

  if (!state.separator) {
    throw new EnvLocalJsonUsageError({
      message: 'exec needs -- before the program',
    },);
  }
  /**
   Key names collected from every --keys occurrence.
   */
  const { keys, } = state;
  if (keys.length === 0) {
    throw new EnvLocalJsonUsageError({
      message: 'exec needs at least one key name with --keys',
    },);
  }
  /**
   Program path or name after the separator.
   */
  const program = argv[state.index];
  if ((program === undefined) || (program === '')) {
    throw new EnvLocalJsonUsageError({
      message: 'exec needs a program after --',
    },);
  }
  return {
    args: argv.slice(state.index + 1,),
    keys: state.keys,
    kind: 'exec',
    program,
  };
}

/**
 Parses one complete command-line argument vector.

 @param argv - arguments after the executable and script name

 @returns parsed `edit`, `exec` or `migrate-age-identity` invocation

 @throws EnvLocalJsonUsageError when the command or its arguments are invalid

 @example
 ```ts
 const invocation = parseCliArguments({ argv: ['edit', '.env.local.json'] });
 ```
 */
export function parseCliArguments({
  argv,
}: {
  readonly argv: readonly string[];
},): CliInvocation {
  /**
   Subcommand name.
   */
  const [command, ...rest] = argv;
  if (command === undefined) {
    throw new EnvLocalJsonUsageError({
      message: 'a command is required',
    },);
  }
  if (command === 'exec') {
    return parseExecArguments({
      argv: rest,
    },);
  }
  if (command === 'migrate-age-identity') {
    if (rest.length > 0) {
      throw new EnvLocalJsonUsageError({
        message: 'migrate-age-identity expects no arguments',
      },);
    }
    return {
      kind: 'migrate-age-identity',
    };
  }
  if (command !== 'edit') {
    throw new EnvLocalJsonUsageError({
      message: `unknown command ${command}`,
    },);
  }
  if (rest.length !== 1) {
    throw new EnvLocalJsonUsageError({
      message: 'edit expects exactly one store path',
    },);
  }
  /**
   Store path argument after edit.
   */
  const [file,] = rest;
  if ((file === undefined) || (file === '')) {
    throw new EnvLocalJsonUsageError({
      message: 'edit expects a store path',
    },);
  }
  return {
    file,
    kind: 'edit',
  };
}

//endregion Subcommand parsing
