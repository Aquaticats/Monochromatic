/**
 The command that prints the loops between the files, the target folders and the groups of the wrapper's crate, each use
 followed to the file that defines the item it names.

 The untangling of the move's one folder loop is planned from this command's output and its rounds are counted against it
 (`doc/planning/cli-git-source-layout-target-tree.md`,
 "Round 9's real size:
 the folder loop,
 and the group level the move must create"), so the command prints counts first and the largest loops first, and it names
 for every pair of target folders that use each other the uses of each direction and the word that ends it: `ROW` when a
 move of the fewest files ends the pair, `CODE` when a loop between files does.

 ```
 # package/git-policy/cli, from the repository's top level
 pants --no-pantsd export-codegen //package/git-policy/cli:split.loops
 pants --no-pantsd export-codegen //package/git-policy/cli:split.loops -- --json /a/path/the-loops.json
 ```
 */
import { writeFile, } from 'node:fs/promises';
import { resolve, } from 'node:path';

import {
  gateOptions,
  textOption,
} from './native-gate-arguments.ts';
import { NativeGateError, } from './native-gate-error.ts';
import {
  gateRefusalExitCode,
  printLine,
  runGateMain,
} from './native-gate-main.ts';
import { linesOf, } from './the-crate-split-loops-printed.ts';
import {
  type LoopsReading,
  readLoops,
} from './the-crate-split-loops-reading.ts';

/**
 The option that points the reading at another copy of the tree, which the unit test's fixtures use.
 */
const repositoryOption = '--repository';

/**
 The option that writes the whole reading as data.
 */
const jsonOption = '--json';

/**
 How the command is called, which a refusal prints.
 */
const usage = `usage: split:loops [${repositoryOption} <path>] [${jsonOption} <file>]`;

/**
 Read the tree, print the loops, and write the whole reading as data when the command line names a file.

 @returns zero when no loop of any kind stands and one otherwise

 @throws NativeGateError when the command line names an option this command does not take

 @example
 ```ts
 process.exitCode = await runGateMain({ main });
 ```
 */
async function main(): Promise<number> {
  /**
   The command line.
   */
  const options = gateOptions({
    argv: process.argv
      .slice(2,),
    knownOptions: [
      repositoryOption,
      jsonOption,
    ],
  },);
  if (options.positionals
    .length
    > 0)
    throw new NativeGateError(`split:loops takes no positional words. ${usage}`,);
  /**
   The repository whose tree is read, which is this checkout unless the caller names another.
   */
  const root = resolve(textOption({
    options,
    name: repositoryOption,
    fallback: resolve(
      import.meta.dirname,
      '..',
      '..',
      '..',
      '..',
    ),
  },),);
  /**
   The reading the loops are printed from.
   */
  const reading: LoopsReading = await readLoops({ root, },);
  for (const line of linesOf({ reading, },)) printLine(line,);
  /**
   The file the whole reading is written to, when the command line names one.
   */
  const jsonFile = options.values
    .get(jsonOption,);
  if (jsonFile !== undefined) {
    /**
     Where that file is written.
     */
    const written = resolve(jsonFile,);
    await writeFile(
      written,
      `${JSON.stringify(
        reading,
        null,
        2,
      )}\n`,
      'utf8',
    );
    printLine(`the whole reading as data: ${written}`,);
  }
  return reading.anyLoop ? gateRefusalExitCode : 0;
}

if (import.meta.main)
  process.exitCode = await runGateMain({ main, },);
