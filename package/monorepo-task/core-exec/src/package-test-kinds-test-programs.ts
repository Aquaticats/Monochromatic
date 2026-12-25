/**
 A test file, or a script a test task runs, with what it brings along: the test-side files it imports, the modules they
 name and whether anything in reach can start a process.

 @module
 */

import {
  importedPathOf,
  type PackageNames,
} from './package-test-kinds-imports.ts';
import type { Repository, } from './package-test-kinds-repository.ts';
import { packageFolderOf, } from './package-test-kinds-test-files.ts';

/**
 Modules that start a process.
 */
const PROCESS_MODULES: ReadonlySet<string> = new Set([
  'child_process',
  'execa',
  'nano-spawn',
  'node:child_process',
  'tinyexec',
],);

/**
 How the names of the functions that start a process begin, for a test that imports one through its own package.
 */
const PROCESS_STARTERS: readonly string[] = [
  'execFile',
  'runHookCommand',
  'spawn',
];

/**
 Words in a file's path that make it part of the tests rather than of the package's own code.
 */
const TEST_SIDE_WORDS: readonly string[] = [
  'fixture',
  'harness',
  'stand-in',
  'test',
];

/**
 One module specifier with the file that names it.
 */
type NamedSpecifier = {
  /**
   The file.
   */
  readonly from: string;
  /**
   What it imports.
   */
  readonly specifier: string;
};

/**
 One run test file with what it brings along.
 */
export type TestProgram = {
  /**
   The test file.
   */
  readonly file: string;
  /**
   The package whose entry it may name: its own.
   */
  readonly testSide: readonly string[];
  /**
   Every module specifier it and what it imports name.
   */
  readonly specifiers: readonly {
    readonly from: string;
    readonly specifier: string;
  }[];
  /**
   Whether something it imports can start a process.
   */
  readonly startsProcesses: boolean;
};

/**
 What the file one specifier names imports.

 @param repository - the loaded repository

 @param names - each workspace package's folder

 @param importer - the file that names the specifier

 @param specifier - the specifier

 @returns each specifier of the named file, with that file

 @example
 ```ts
 importsOfImported({ repository, names, importer, specifier: './helper.ts' });
 ```
 */
function importsOfImported({
  repository,
  names,
  importer,
  specifier,
}: {
  readonly repository: Repository;
  readonly names: PackageNames;
  readonly importer: string;
  readonly specifier: string;
},): NamedSpecifier[] {
  /**
   The named file.
   */
  const helper = importedPathOf({
    specifier,
    importer,
    paths: repository.paths,
    names,
    packages: repository.packages,
  },);
  return (repository.scripts
    .get(helper,)
    ?.imports
    ?? []).map(function named(inner,): {
      from: string;
      specifier: string;
    } {
      return {
        from: helper,
        specifier: inner,
      };
    },);
}

/**
 A run test file, or a script a test task runs, with the test-side files it imports and every specifier those and the
 workspace helpers name.

 @param repository - the loaded repository

 @param names - each workspace package's folder

 @param file - the test file or driver

 @param isDriver - whether it is a script a test task runs rather than a test file

 @returns the program

 @example
 ```ts
 testProgramOf({ repository, names, file });
 ```
 */
export function testProgramOf({
  repository,
  names,
  file,
  isDriver,
}: {
  readonly repository: Repository;
  readonly names: PackageNames;
  readonly file: string;
  readonly isDriver: boolean;
},): TestProgram {
  /**
   The package the test belongs to.
   */
  const own = packageFolderOf(file,);
  /**
   The test-side files of the package found so far and the specifiers read.
   */
  const state = {
    testSide: new Set([file,],),
    specifiers: [] as NamedSpecifier[],
    queue: [file,],
  };
  while (state.queue
    .length
    > 0) {
    /**
     The next file.
     */
    const path = state.queue
      .pop()
      ?? '';
    for (const specifier of repository.scripts
      .get(path,)
      ?.imports
      ?? []) {
      state.specifiers
        .push({
          from: path,
          specifier,
        },);
      /**
       The file it names.
       */
      const imported = importedPathOf({
        specifier,
        importer: path,
        paths: repository.paths,
        names,
        packages: repository.packages,
      },);
      // A driver is a script a test task runs, so all it imports by path is part of the test.
      if ((imported !== '') && (!state.testSide
        .has(imported,))
        && (isDriver
          ? specifier.startsWith('.',)
          : (packageFolderOf(imported,) === own) && TEST_SIDE_WORDS.some(function isTestSide(word,): boolean {
            return imported.slice(own.length,)
              .includes(word,);
          },))) {
        state.testSide
          .add(imported,);
        state.queue
          .push(imported,);
      }
    }
  }
  /**
   What the modules those files import go on to import, through the re-exports of an index too: two steps, the test
   harness aside. A test often starts its program through a helper of this package or of another.
   */
  const helperSpecifiers = [
    ...state.specifiers,
  ].flatMap(function fromHelper({
    from,
    specifier,
  }: NamedSpecifier,): NamedSpecifier[] {
    if (specifier.startsWith('@monochromatic-dev/test-harness-',)) return [];
    /**
     The helper's file and what it imports.
     */
    const first = importsOfImported({
      repository,
      names,
      importer: from,
      specifier,
    },);
    return [
      ...first,
      ...first.flatMap(function furtherBeside(found: NamedSpecifier,): NamedSpecifier[] {
        return found.specifier
          .startsWith('.',)
          ? importsOfImported({
            repository,
            names,
            importer: found.from,
            specifier: found.specifier,
          },)
          : [];
      },),
    ];
  },);
  return {
    file,
    testSide: [...state.testSide,],
    specifiers: state.specifiers,
    startsProcesses: [
      ...state.specifiers,
      ...helperSpecifiers,
    ].some(function isProcessModule({ specifier, }: NamedSpecifier,): boolean {
      return PROCESS_MODULES.has(specifier,);
    },) || [...state.testSide,].some(function namesStarter(path,): boolean {
      return [...(repository.scripts
        .get(path,)
        ?.identifiers
        ?? []),].some(function isStarter(name,): boolean {
          return PROCESS_STARTERS.some(function begins(start,): boolean {
            return name.startsWith(start,);
          },);
        },);
    },),
  };
}
