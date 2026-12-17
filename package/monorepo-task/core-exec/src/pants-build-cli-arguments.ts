/**
 Command-line parsing for the Pants BUILD-file generator.

 @module
 */

import { resolve, } from 'node:path';

//region Command-line values

/**
 Options parsed from the command line.
 */
export type CliOptions = {
  /**
   Package paths named with `--package`.
   */
  readonly packages: readonly string[];
  /**
   Whether every active package was requested.
   */
  readonly all: boolean;
  /**
   Whether BUILD files are written.
   */
  readonly write: boolean;
  /**
   Whether the summary is printed.
   */
  readonly report: boolean;
  /**
   Repository root to read and write.
   */
  readonly root: string;
};

/**
 Print this program's usage line.

 @example
 ```ts
 printUsage();
 ```
 */
export function printUsage(): void {
  console.error('usage: pants-build (--package <path> ... | --all) [--write] [--report] [--root <path>]',);
}

/**
 Parse the command-line arguments.

 @param argv - arguments after the script name

 @returns options or the reason the command line is invalid

 @example
 ```ts
 const options = parseCli(['--package', 'package/a/b', '--write']);
 ```
 */
export function parseCli(argv: readonly string[],): CliOptions | { readonly error: string; } {
  /**
   Parsing state while walking the arguments.
   */
  const state: {
    readonly packages: string[];
    all: boolean;
    write: boolean;
    report: boolean;
    root: string;
    position: number;
  } = {
    packages: [],
    all: false,
    write: false,
    report: false,
    root: process.cwd(),
    position: 0,
  };
  while (state.position < argv.length) {
    /**
     The argument at the current position.
     */
    const argument = argv[state.position];
    if (argument === '--all') {
      state.all = true;
      state.position += 1;
      continue;
    }
    if (argument === '--write') {
      state.write = true;
      state.position += 1;
      continue;
    }
    if (argument === '--report') {
      state.report = true;
      state.position += 1;
      continue;
    }
    if ((argument === '--package') || (argument === '--root')) {
      /**
       The value following the option.
       */
      const value = argv[state.position + 1];
      if (value === undefined) {
        return { error: `${argument} needs a value`, };
      }
      if (argument === '--package') {
        state.packages
          .push(value,);
      }
      else {
        state.root = resolve(value,);
      }
      state.position += 2;
      continue;
    }
    if ((argument !== undefined) && argument.startsWith('--package=',)) {
      state.packages
        .push(argument.slice('--package='.length,),);
      state.position += 1;
      continue;
    }
    if ((argument !== undefined) && argument.startsWith('--root=',)) {
      state.root = resolve(argument.slice('--root='.length,),);
      state.position += 1;
      continue;
    }
    return { error: `unknown argument "${String(argument,)}"`, };
  }
  return {
    packages: state.packages,
    all: state.all,
    write: state.write,
    report: state.report,
    root: state.root,
  };
}

//endregion Command-line values
