/**
 Parsing the command line of the command that takes a red run's built bundles.

 Imports only `node:` modules and sibling files that do, because the command may run on a runner's own Node.

 @module
 */

import { parseArgs, } from 'node:util';

import { isRunIdentifier, } from './take-plugin-bundles-programs.ts';

//region Types

/**
 The parsed command line's run selection, or a refusal already printed.
 */
export type NamedRun = {
  /**
   Whether a run number was named, the newest failed run was asked for, or parsing refused.
   */
  readonly kind: 'named' | 'newest' | 'refused';
  /**
   The run number named on the command line, when it was.
   */
  readonly runIdentifier: string;
  /**
   Whether a run of another commit may be taken.
   */
  readonly allowAnotherCommit: boolean;
};

/**
 One command-line parse answer, with whether parsing succeeded and why not.
 */
type ParsedCommandLine = {
  /**
   Whether parsing succeeded.
   */
  readonly ok: boolean;
  /**
   What went wrong when `ok` is false.
   */
  readonly reason: string;
  /**
   Whether a run of another commit may be taken.
   */
  readonly allowAnotherCommit: boolean;
  /**
   The positional arguments.
   */
  readonly positionals: readonly string[];
  /**
   The `--run` value, empty when absent.
   */
  readonly optionRun: string;
};

//endregion Types

//region Command line

/**
 Parses the command line's options and positionals.

 @param argv - command-line arguments after the program name

 @returns the parsed fields, or why parsing failed

 @example
 ```ts
 parsedCommandLineOf({ argv: ['123'], });
 ```
 */
function parsedCommandLineOf({ argv, }: { readonly argv: readonly string[]; },): ParsedCommandLine {
  try {
    /**
     The parsed command line.
     */
    const parsed = parseArgs({
      args: [...argv,],
      options: {
        'allow-another-commit': { type: 'boolean', },
        run: { type: 'string', },
      },
      allowPositionals: true,
      strict: true,
    },);
    /**
     The parsed option values.
     */
    const values = parsed.values;
    return {
      ok: true,
      reason: '',
      allowAnotherCommit: values['allow-another-commit'] === true,
      positionals: parsed.positionals,
      optionRun: (typeof values.run) === 'string' ? values.run : '',
    };
  }
  catch (error) {
    return {
      ok: false,
      reason: String(error,),
      allowAnotherCommit: false,
      positionals: [],
      optionRun: '',
    };
  }
}

/**
 Resolves the command line's optional run number and another-commit option.

 @param argv - command-line arguments after the program name

 @param printError - prints a refusal line

 @returns the named run, the newest-run request, or a refusal

 @example
 ```ts
 namedRunOf({ argv: ['123'], printError });
 ```
 */
export function namedRunOf({
  argv,
  printError,
}: {
  readonly argv: readonly string[];
  readonly printError: (line: string,) => void;
},): NamedRun {
  /**
   The parsed command line.
   */
  const parsed = parsedCommandLineOf({ argv, },);
  if (!parsed.ok) {
    printError(`::error::take-plugin-bundles: ${parsed.reason}`,);
    return {
      kind: 'refused',
      runIdentifier: '',
      allowAnotherCommit: false,
    };
  }
  /**
   The positional arguments.
   */
  const positionals = parsed.positionals;
  /**
   The positional run number, empty when none was given.
   */
  const positionalRun = positionals[0] ?? '';
  /**
   The run number named on the command line, when it was.
   */
  const namedRun = positionalRun === '' ? parsed.optionRun : positionalRun;
  if (positionals.length > 1) {
    printError('::error::take-plugin-bundles: give at most one run number, either as an argument or as --run.',);
    return {
      kind: 'refused',
      runIdentifier: '',
      allowAnotherCommit: false,
    };
  }
  if ((positionalRun !== '') && (parsed.optionRun !== '')) {
    printError('::error::take-plugin-bundles: give at most one run number, either as an argument or as --run.',);
    return {
      kind: 'refused',
      runIdentifier: '',
      allowAnotherCommit: false,
    };
  }
  if ((namedRun !== '') && (!isRunIdentifier(namedRun,))) {
    printError(`::error::take-plugin-bundles: run number must be decimal digits, not "${namedRun}".`,);
    return {
      kind: 'refused',
      runIdentifier: '',
      allowAnotherCommit: false,
    };
  }
  if (namedRun === '') {
    return {
      kind: 'newest',
      runIdentifier: '',
      allowAnotherCommit: parsed.allowAnotherCommit,
    };
  }
  return {
    kind: 'named',
    runIdentifier: namedRun,
    allowAnotherCommit: parsed.allowAnotherCommit,
  };
}

//endregion Command line
