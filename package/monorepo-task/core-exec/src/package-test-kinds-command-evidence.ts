/**
 What a script test proves about a package: the commands it starts and whether it uses the built file users get.

 The evidence is what the test does, as far as it can be read without running it: a comment satisfies nothing. What this
 cannot see is whether the program a test names is reached at run time, or whether the test asserts anything.

 @module
 */

import { posix, } from 'node:path';

import {
  importedPathOf,
  type PackageNames,
} from './package-test-kinds-imports.ts';
import type { PackageCommand, } from './package-test-kinds-needs.ts';
import type {
  PackageFolder,
  Repository,
} from './package-test-kinds-repository.ts';
import type { TestProgram, } from './package-test-kinds-test-programs.ts';

/**
 The function that starts a committed Claude Code hook as its manifest does, and so starts the built file users get.
 */
const MANIFEST_RUNNER = 'runAsTheManifestDoes';

/**
 Entry names too common to name a command by themselves, so their folder has to be named with them.
 */
const COMMON_ENTRY_NAMES: ReadonlySet<string> = new Set([
  'index',
  'main',
],);

/**
 Whether a string literal names a command's entry file.

 @param literal - the literal

 @param entry - the entry's path from the package folder

 @returns true when the literal ends in the file's name, with its folder when the name is a common one

 @example
 ```ts
 namesEntry({ literal: '../dist/final/node/index.mjs', entry: 'dist/final/node/index.mjs' }); // true
 ```
 */
export function namesEntry({
  literal,
  entry,
}: {
  readonly literal: string;
  readonly entry: string;
},): boolean {
  // An absolute path stands for a made-up file unless it is where a container mounts the package.
  if (literal.includes(' ',) || literal.includes('\n',)
    || (literal.startsWith('/',) && (!literal.startsWith('/package/',)))) return false;
  /**
   The entry's file name.
   */
  const name = posix.basename(entry,);
  /**
   The part a literal has to end with. A built binary's bare name is also its command's name, which help texts and
   process searches spell, so it counts only with the folder cargo builds it into.
   */
  const ending = (entry.startsWith('target/',) || COMMON_ENTRY_NAMES.has(posix.basename(
    entry,
    posix.extname(entry,),
  ),))
    ? posix.join(
      posix.basename(posix.dirname(entry,),),
      name,
    )
    : name;
  return (literal === ending) || literal.endsWith(`/${ending}`,);
}

/**
 Whether a path or literal points into a package's built output.

 @param path - a path from the package folder, or a literal

 @returns true when it stands under `dist/` or `bundle/`

 @example
 ```ts
 isBuiltPath('dist/final/node/index.mjs'); // true
 ```
 */
export function isBuiltPath(path: string,): boolean {
  return [
    'dist',
    'bundle',
  ].some(function holds(folder,): boolean {
    return path.startsWith(`${folder}/`,) || path.includes(`/${folder}/`,);
  },);
}

/**
 Whether a test program uses the built file a package's users get: it imports or names a built path of the package, or
 the source file the manifest ships, starts the committed bundle as its manifest does, or imports the package by name.

 @param repository - the loaded repository

 @param names - each workspace package's folder

 @param entry - the package

 @param program - the test program

 @returns true when it does

 @example
 ```ts
 usesBuiltFile({ repository, names, entry, program });
 ```
 */
export function usesBuiltFile({
  repository,
  names,
  entry,
  program,
}: {
  readonly repository: Repository;
  readonly names: PackageNames;
  readonly entry: PackageFolder;
  readonly program: TestProgram;
},): boolean {
  /**
   The source files the manifest ships as they are: a Pi extension or the package's own export that is tracked.
   */
  const shipped = new Set([
    ...(entry.node
      ?.piExtensions
      ?? []),
    ...(entry.node
      ?.exports['.']
      ?? []),
  ].map(function inFolder(path,): string {
    return posix.join(
      entry.folder,
      path,
    );
  },),);
  return program.specifiers
    .some(function importsBuilt({
      from,
      specifier,
    },): boolean {
      if (specifier
        === entry.node
          ?.name) return Object.values(entry.node
            .exports,)
            .flat()
            .some(isBuiltPath,);
      if (specifier.startsWith('.',)) {
        /**
         The path as written, resolved.
         */
        const written = posix.join(
          posix.dirname(from,),
          specifier,
        );
        if (written.startsWith(`${entry.folder}/`,) && isBuiltPath(written.slice(entry.folder
          .length
          + 1,),)) return true;
      }
      return shipped.has(importedPathOf({
        specifier,
        importer: from,
        paths: repository.paths,
        names,
        packages: repository.packages,
      },),);
    },)
    || program.testSide
      .some(function namesBuilt(path,): boolean {
        /**
         The file's facts.
         */
        const facts = repository.scripts
          .get(path,);
        return (facts?.identifiers
          .has(MANIFEST_RUNNER,)
          === true)
          || (facts?.literals
            .some(isBuiltPath,)
            === true);
      },);
}

/**
 The commands a test program starts.

 @param repository - the loaded repository

 @param commands - the package's commands

 @param program - the test program

 @returns the names of the commands it starts

 @example
 ```ts
 startedBy({ repository, commands, program });
 ```
 */
export function startedBy({
  repository,
  commands,
  program,
}: {
  readonly repository: Repository;
  readonly commands: readonly PackageCommand[];
  readonly program: TestProgram;
},): readonly string[] {
  /**
   The facts of the test-side files.
   */
  const facts = program.testSide
    .flatMap(function factsOf(path,) {
      /**
       The file's facts.
       */
      const found = repository.scripts
        .get(path,);
      return found === undefined ? [] : [found,];
    },);
  /**
   Whether it starts a committed bundle as the manifest does, which starts every command of that bundle.
   */
  const runsManifest = facts.some(function calls(one,): boolean {
    return one.identifiers
      .has(MANIFEST_RUNNER,);
  },);
  if ((!program.startsProcesses) && (!runsManifest)) return [];
  /**
   Whether it builds a script's file name from a command's name.
   */
  const buildsFileNames = facts.some(function builds(one,): boolean {
    return one.buildsFileNames;
  },);
  return commands
    .filter(function isStarted(command,): boolean {
      return (program.startsProcesses && buildsFileNames
        && facts.some(function namesCommand(one,): boolean {
          return one.literals
            .includes(command.name,);
        },))
        || command.entries
          .some(function isNamed(path,): boolean {
            return (runsManifest && isBuiltPath(path,))
              || (program.startsProcesses && facts.some(function names(one,): boolean {
                return one.literals
                  .some(function namesPath(literal,): boolean {
                    return namesEntry({
                      literal,
                      entry: path,
                    },);
                  },);
              },));
          },);
    },)
    .map(function nameOf(command,): string {
      return command.name;
    },);
}
