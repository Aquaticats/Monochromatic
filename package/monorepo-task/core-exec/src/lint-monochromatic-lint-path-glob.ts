/**
 Expands unmatched input globs and collects the traversal patterns one `lint:monochromatic-lint` invocation applies.

 The linter reads supported source from an unmatched glob expanded against its literal root, under Git's ignore sources
 and its `--ignore-pattern` and `--ignore-path` exclusions. This module follows those intakes and keeps only `.rs` files,
 because only those can select a Cargo package for the closure check that reads the offline cache.
 */

import spawn, { SubprocessError, } from 'nano-spawn';
import {
  glob,
  readFile,
  stat,
} from 'node:fs/promises';
import {
  isAbsolute,
  resolve,
} from 'node:path';

import {
  gitListingOf,
  hasGlob,
  isIgnoredByPattern,
  isRustPath,
  rustFilesInDirectory,
} from './lint-monochromatic-lint-path-walk.ts';

/**
 Expands one unmatched input glob into the absolute `.rs` files it matches.

 @param input - the unmatched input word

 @param noIgnore - whether the linter disabled its standard traversal filters

 @param patterns - exclusion globs the walk applies

 @param cwd - working directory the pattern and exclusions are relative to

 @returns absolute `.rs` paths matching the pattern

 @example
 ```ts
 await globRustFiles({ input: 'package/*.rs', noIgnore: false, patterns: [], cwd: '/repo' });
 ```
 */
async function globRustFiles({
  input,
  noIgnore,
  patterns,
  cwd,
}: {
  readonly input: string;
  readonly noIgnore: boolean;
  readonly patterns: readonly string[];
  readonly cwd: string;
},): Promise<readonly string[]> {
  if (!noIgnore) {
    try {
      return (await gitListingOf({
        directory: cwd,
        pathspec: `:(glob)${input}`,
      },))
        .filter(function selected(path,) {
          return isRustPath(path,)
            && (!isIgnoredByPattern({
              file: resolve(
                cwd,
                path,
              ),
              cwd,
              patterns,
            },));
        },)
        .map(function absolutePath(path,) {
          return resolve(
            cwd,
            path,
          );
        },);
    }
    catch (error) {
      if (!(error instanceof SubprocessError)) throw error;
    }
  }
  /**
   Paths Node's glob found for the pattern, before the linter's exclusions apply.
   */
  const matched = await Array.fromAsync(glob(
    input,
    {
      cwd,
      exclude: noIgnore ? [] : [
        '**/node_modules/**',
        ...patterns,
      ],
    },
  ),);
  return matched
    .filter(function selected(path,) {
      return isRustPath(path,)
        && (!isIgnoredByPattern({
          file: resolve(
            cwd,
            path,
          ),
          cwd,
          patterns,
        },));
    },)
    .map(function absolutePath(path,) {
      return resolve(
        cwd,
        path,
      );
    },);
}

/**
 Reads the patterns of one `--ignore-path` file, one per line.

 @param path - absolute ignore-file path

 @returns its non-empty, non-comment lines, or an empty list when the file cannot be read

 @example
 ```ts
 await ignoreFilePatterns('/repo/.ignore');
 ```
 */
async function ignoreFilePatterns(path: string,): Promise<readonly string[]> {
  try {
    return (await readFile(
      path,
      'utf8',
    ))
      .split('\n',)
      .map(function trimmed(line,) {
        return line.trim();
      },)
      .filter(function pattern(line,) {
        return (line !== '') && (!line.startsWith('#',));
      },);
  }
  catch (error) {
    if (Error.isError(error,)) return [];
    throw error;
  }
}

/**
 Collects the exclusion patterns the linter's walk applies under Git ignore sources.

 @param noIgnore - whether the linter disabled its standard traversal filters

 @param ignorePatterns - command-line exclusion globs

 @param ignorePaths - command-line ignore files, resolved against the working directory

 @param cwd - working directory the paths resolve against

 @returns the exclusion globs, including the walker's own `node_modules` exclusion

 @example
 ```ts
 await traversalPatternsOf({ noIgnore: false, ignorePatterns: [], ignorePaths: [], cwd: '/repo' });
 ```
 */
async function traversalPatternsOf({
  noIgnore,
  ignorePatterns,
  ignorePaths,
  cwd,
}: {
  readonly noIgnore: boolean;
  readonly ignorePatterns: readonly string[];
  readonly ignorePaths: readonly string[];
  readonly cwd: string;
},): Promise<readonly string[]> {
  if (noIgnore) return [];
  /**
   Ignore files read together, each as its own list of patterns.
   */
  const fromFiles = await Promise.all(ignorePaths.map(async function filePatterns(path,) {
    return await ignoreFilePatterns(resolve(
      cwd,
      path,
    ),);
  },),);
  return [
    '**/node_modules/**',
    ...ignorePatterns,
    ...fromFiles.flat(),
  ];
}

/**
 Resolves one input word to the Rust files the linter would select from it.

 @param input - the input word

 @param noIgnore - whether the linter disabled its standard traversal filters

 @param patterns - exclusion globs the walk applies

 @param cwd - working directory the input and patterns resolve against

 @returns absolute Rust file paths the input selects

 @example
 ```ts
 await rustFilesOfInput({ input: 'doc/planning/x.md', noIgnore: false, patterns: [], cwd: '/repo' });
 ```
 */
async function rustFilesOfInput({
  input,
  noIgnore,
  patterns,
  cwd,
}: {
  readonly input: string;
  readonly noIgnore: boolean;
  readonly patterns: readonly string[];
  readonly cwd: string;
},): Promise<readonly string[]> {
  /**
   The input resolved against the working directory, as the linter resolves it.
   */
  const absolute = isAbsolute(input,) ? input : resolve(
    cwd,
    input,
  );
  try {
    /**
     The input's metadata, which decides whether it is a file, a directory, or absent.
     */
    const inputStat = await stat(absolute,);
    if (inputStat.isFile()) return isRustPath(absolute,) ? [absolute,] : [];
    if (inputStat.isDirectory()) {
      return await rustFilesInDirectory({
        directory: absolute,
        noIgnore,
        patterns,
        cwd,
      },);
    }
    return [];
  }
  catch (error) {
    if (!Error.isError(error,)) throw error;
  }
  if (!hasGlob(input,)) return [];
  return await globRustFiles({
    input,
    noIgnore,
    patterns,
    cwd,
  },);
}

/**
 Finds every Rust file a `lint:monochromatic-lint` invocation selects from its path arguments.

 @param inputs - path words after the options

 @param noIgnore - whether the linter disabled its standard traversal filters

 @param ignorePatterns - command-line exclusion globs

 @param ignorePaths - command-line ignore files

 @param cwd - working directory the linter runs in

 @returns absolute `.rs` file paths the linter is about to read

 @example
 ```ts
 await rustFilesForInputs({ inputs: ['package/wg/cli-quicker-exempt'], noIgnore: false, ignorePatterns: [], ignorePaths: [], cwd: '/repo' });
 ```
 */
export async function rustFilesForInputs({
  inputs,
  noIgnore,
  ignorePatterns,
  ignorePaths,
  cwd,
}: {
  readonly inputs: readonly string[];
  readonly noIgnore: boolean;
  readonly ignorePatterns: readonly string[];
  readonly ignorePaths: readonly string[];
  readonly cwd: string;
},): Promise<readonly string[]> {
  /**
   The exclusions the linter's walk applies, read once for every input.
   */
  const patterns = await traversalPatternsOf({
    noIgnore,
    ignorePatterns,
    ignorePaths,
    cwd,
  },);
  return (await Promise.all(inputs.map(async function inputFiles(input,) {
    return await rustFilesOfInput({
      input,
      noIgnore,
      patterns,
      cwd,
    },);
  },),)).flat();
}
