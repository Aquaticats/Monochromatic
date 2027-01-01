/**
 Chooses the Cargo.lock directories a `lint:monochromatic-lint` run must fetch before the closure check reads crates
 from the offline cache.

 No path argument makes the linter walk the working directory, so every tracked lock is asked for. A path is narrowed
 to the `.rs` files the linter would read; each Rust file's nearest `Cargo.toml` and nearest `Cargo.lock` name the
 package whose lock is fetched. Modes that read no file, and a command line the linter refuses, select none.
 */

import {
  dirname,
  join,
  relative,
} from 'node:path';
import { stat, } from 'node:fs/promises';

import { rustFilesForInputs, } from './lint-monochromatic-lint-path-glob.ts';

/**
 What the lint command line says about the files the linter is about to read.
 */
type LintInvocation = {
  readonly paths: readonly string[];
  readonly skipsLinting: boolean;
  readonly noIgnore: boolean;
  readonly ignorePatterns: readonly string[];
  readonly ignorePaths: readonly string[];
};

/**
 The lock directories to fetch, or `fetchAll` when the run walks the whole tree and asks for every tracked lock.
 */
export type RustLockSelection = {
  readonly fetchAll: boolean;
  readonly directories: readonly string[];
};

/**
 Options that consume the following argument when the value is not attached with `=`.
 */
const ARGUMENT_OPTIONS: ReadonlySet<string> = new Set([
  '--config',
  '--stdin-filename',
  '--max-warnings',
  '--print-config',
  '--concurrency',
  '--ignore-pattern',
  '--ignore-path',
  '--report-unused-disable-directives-severity',
],);

/**
 Options that make the linter print or write without reading a file for linting, or ask for help or its version.
 */
const MODE_OPTIONS: ReadonlySet<string> = new Set([
  '--rules',
  '--init',
  '--print-config',
  '--stdin',
  '--help',
  '-h',
  '--version',
  '-V',
],);

/**
 Options that turn a linter behaviour on without taking a following value.
 */
const FLAG_OPTIONS: ReadonlySet<string> = new Set([
  '--fix',
  '--fix-content',
  '--quiet',
  '--silent',
  '--no-ignore',
  '--no-error-on-unmatched-pattern',
  '--debug',
  '--report-unused-disable-directives',
],);

/**
 Reads the option name out of one argument, dropping an attached value.

 @param argument - command-line word that starts with `-`

 @returns the option name without its value

 @example
 ```ts
 optionNameOf('--max-warnings=0'); // '--max-warnings'
 ```
 */
function optionNameOf(argument: string,): string {
  return argument.includes('=',) ? argument.slice(
    0,
    argument.indexOf('=',),
  ) : argument;
}

/**
 Reads the attached value of one option argument.

 @param argument - command-line word that starts with `-`

 @returns the text after `=`, or an empty text when the value is the next argument

 @example
 ```ts
 attachedValueOf('--ignore-pattern=generated'); // 'generated'
 ```
 */
function attachedValueOf(argument: string,): string {
  return argument.includes('=',) ? argument.slice(argument.indexOf('=',) + 1,) : '';
}

/**
 Parses the linter's claim about its inputs: positional paths, whether it lints at all, and its traversal overrides.

 @param args - words after the task name

 @returns the positional paths and the options that widen or narrow them

 @example
 ```ts
 parseLintArguments(['--max-warnings', '0', 'package/wg/cli-quicker-exempt']);
 ```
 */
function parseLintArguments(args: readonly string[],): LintInvocation {
  /**
   The state being filled while the words are read in order.
   */
  const parsed = {
    paths: [] as string[],
    skipsLinting: false,
    noIgnore: false,
    ignorePatterns: [] as string[],
    ignorePaths: [] as string[],
    awaiting: '',
    afterSeparator: false,
  };
  for (const argument of args) {
    if (parsed.awaiting !== '') {
      if (parsed.awaiting === '--ignore-pattern') parsed.ignorePatterns
        .push(argument,);
      if (parsed.awaiting === '--ignore-path') parsed.ignorePaths
        .push(argument,);
      parsed.awaiting = '';
      continue;
    }
    if (parsed.afterSeparator) {
      parsed.paths
        .push(argument,);
      continue;
    }
    if (argument === '--') {
      parsed.afterSeparator = true;
      continue;
    }
    if ((!argument.startsWith('-',)) || (argument === '-')) {
      parsed.paths
        .push(argument,);
      continue;
    }
    /**
     The option name, without any attached value.
     */
    const name = optionNameOf(argument,);
    if (MODE_OPTIONS.has(name,)) parsed.skipsLinting = true;
    if (name === '--no-ignore') parsed.noIgnore = true;
    if (ARGUMENT_OPTIONS.has(name,)) {
      if (attachedValueOf(argument,) !== '') {
        if (name === '--ignore-pattern') parsed.ignorePatterns
          .push(attachedValueOf(argument,),);
        if (name === '--ignore-path') parsed.ignorePaths
          .push(attachedValueOf(argument,),);
      }
      else parsed.awaiting = name;
      continue;
    }
    if ((!MODE_OPTIONS.has(name,)) && (!FLAG_OPTIONS.has(name,))) parsed.skipsLinting = true;
  }
  return parsed;
}

/**
 Checks one Cargo path by stat, following the closure check's own `is_file` test.

 @param path - absolute path to a manifest or lock file

 @returns true when the path exists and is a regular file

 @example
 ```ts
 await isRegularFile('/repo/package/wg/cli-quicker-exempt/Cargo.toml');
 ```
 */
async function isRegularFile(path: string,): Promise<boolean> {
  try {
    return (await stat(path,)).isFile();
  }
  catch (error) {
    if (Error.isError(error,)) return false;
    throw error;
  }
}

/**
 Finds the nearest ancestor directory holding a named file, nearest first.

 @param directory - directory to start the upward walk from

 @param fileName - file whose directory is wanted

 @returns the directory holding the file, or an empty text when no ancestor holds it

 @example
 ```ts
 await directoryHolding({ directory: '/repo/package/wg/cli-quicker-exempt/src', fileName: 'Cargo.toml' });
 ```
 */
async function directoryHolding({
  directory,
  fileName,
}: {
  readonly directory: string;
  readonly fileName: string;
},): Promise<string> {
  if (await isRegularFile(join(
    directory,
    fileName,
  ),)) return directory;
  /**
   The next directory up, or this one again at the filesystem root.
   */
  const parent = dirname(directory,);
  return parent === directory ? '' : await directoryHolding({
    directory: parent,
    fileName,
  },);
}

/**
 Maps one selected Rust file to the lock directory of the Cargo package that owns it.

 @param file - absolute Rust file path

 @param cwd - working directory whose relative form the lock directory is returned in

 @returns the lock directory, or an empty text for a file no closure check owns

 @example
 ```ts
 await lockDirectoryOfRustFile({ file: '/repo/package/wg/cli-quicker-exempt/src/main.rs', cwd: '/repo' });
 ```
 */
async function lockDirectoryOfRustFile({
  file,
  cwd,
}: {
  readonly file: string;
  readonly cwd: string;
},): Promise<string> {
  /**
   The owning package's directory, found by the nearest ancestor manifest.
   */
  const packageDirectory = await directoryHolding({
    directory: dirname(file,),
    fileName: 'Cargo.toml',
  },);
  if (packageDirectory === '') return '';
  /**
   The lock's own directory, which cargo resolves the package's manifest against.
   */
  const lockDirectory = await directoryHolding({
    directory: packageDirectory,
    fileName: 'Cargo.lock',
  },);
  if (lockDirectory === '') return '';
  /**
   The lock directory as the fetch task names it relative to the working directory.
   */
  const shown = relative(
    cwd,
    lockDirectory,
  );
  if (shown === '') return '.';
  return shown.startsWith('..',) ? lockDirectory : shown;
}

/**
 Selects the lock directories to fetch for one `lint:monochromatic-lint` invocation.

 @param args - the linter's arguments

 @param cwd - working directory the linter runs in

 @returns every tracked lock when no path is given, otherwise the distinct lock directories its Rust inputs need

 @example
 ```ts
 const selection = await rustLockDirectoriesForLint({ args: ['package/wg/cli-quicker-exempt'], cwd: process.cwd() });
 ```
 */
export async function rustLockDirectoriesForLint({
  args,
  cwd,
}: {
  readonly args: readonly string[];
  readonly cwd: string;
},): Promise<RustLockSelection> {
  /**
   The parsed command line, whose mode and paths decide what the linter reads.
   */
  const invocation = parseLintArguments(args,);
  if (invocation.skipsLinting) return {
    fetchAll: false,
    directories: [],
  };
  if (invocation.paths
    .length
    === 0) return {
      fetchAll: true,
      directories: [],
    };
  /**
   Every Rust file the inputs select and the linter is about to read.
   */
  const files = await rustFilesForInputs({
    inputs: invocation.paths,
    noIgnore: invocation.noIgnore,
    ignorePatterns: invocation.ignorePatterns,
    ignorePaths: invocation.ignorePaths,
    cwd,
  },);
  /**
   The distinct lock directories those files need, sorted for a stable fetch order.
   */
  const directories = [...new Set(
    (await Promise.all(files.map(async function lockDirectory(file,) {
      return await lockDirectoryOfRustFile({
        file,
        cwd,
      },);
    },))).filter(function nonEmpty(directory,) {
      return directory !== '';
    },),
  ),].toSorted(function byText(
    left: string,
    right: string,
  ): number {
    return left.localeCompare(right,);
  },);
  return {
    fetchAll: false,
    directories,
  };
}
