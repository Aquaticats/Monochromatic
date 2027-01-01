/**
 Which kinds of tests a package's run test files, and those of its sidecars, supply.

 @module
 */

import { posix, } from 'node:path';

import {
  isHardInputName,
  suppliedByRust,
  suppliedByScript,
  type Supplied,
} from './package-test-kinds-file-evidence.ts';
import { commandsOf, } from './package-test-kinds-needs.ts';
import type {
  PackageFolder,
  Repository,
} from './package-test-kinds-repository.ts';
import { kotlinFactsUseSpeedHelper, } from './package-test-kinds-speed-helpers.ts';
import { namedPathsOf, } from './package-test-kinds-tasks.ts';
import { isScript, } from './package-test-kinds-test-files.ts';

export type { Supplied, } from './package-test-kinds-file-evidence.ts';

/**
 Sidecar packages whose tests drive their sibling's program or built file.
 */
const DRIVING_SIDECARS: readonly string[] = [
  'container-tests',
  'e2e',
];

/**
 Sidecar packages whose whole work is large or hostile input.
 */
const INPUT_SIDECARS: readonly string[] = [
  'conformance',
  'fuzz',
];

/**
 What a package's run test files, and those of its sidecars, supply.

 @param repository - the loaded repository

 @param run - the task by run file

 @param entry - the package

 @returns every kind supplied, with the file that supplies it

 @example
 ```ts
 suppliedTo({ repository, run, entry });
 ```
 */
export function suppliedTo({
  repository,
  run,
  entry,
}: {
  readonly repository: Repository;
  readonly run: ReadonlyMap<string, string>;
  readonly entry: PackageFolder;
},): readonly Supplied[] {
  /**
   The run test files of the package and of a sidecar.

   @param folder - the package or sidecar

   @returns its run test files

   @example
   ```ts
   runIn('package/a/b');
   ```
   */
  function runIn(folder: string,): readonly string[] {
    return (repository.packages
      .get(folder,)
      ?.files
      ?? []).filter(function isRunTest(path,): boolean {
        return run.has(path,)
          && repository.testFiles
            .has(path,);
      },);
  }
  /**
   The package's own run test files.
   */
  const own = runIn(entry.folder,);
  /**
   Those of the sidecars that drive it.
   */
  const driving = DRIVING_SIDECARS.flatMap(function ofSidecar(kind,): readonly string[] {
    return runIn(`${entry.folder}.${kind}`,);
  },);
  /**
   What the statement says gives large or hostile input, when every file it names is run.
   */
  const stated = entry.statement
    .largeOrHostileInputTests
    .map(function inFolder(path,): string {
      return posix.join(
        entry.folder,
        path,
      );
    },);
  /**
   Each workspace package's folder by name.
   */
  const { names, } = repository;
  /**
   The package's own folder and those of the sidecars that drive it.
   */
  const driven = [
    entry.folder,
    ...DRIVING_SIDECARS.map(function sidecarFolder(kind,): string {
      return `${entry.folder}.${kind}`;
    },),
  ];
  /**
   The package's commands, read once.
   */
  const commands = commandsOf(entry,);
  /**
   The scripts the test tasks of those folders run, which are not test files themselves.
   */
  const drivers = repository.targets
    .filter(function isTestTask(target,): boolean {
      return driven.includes(target.folder,)
        && target.name
          .split('.',)
          .flatMap(function words(part,): string[] {
            return part.split('_',);
          },)
          .includes('test',);
    },)
    .flatMap(function scriptsOf(target,): readonly string[] {
      return namedPathsOf({ target, },)
        .filter(function isDriverScript(path,): boolean {
          return repository.scripts
            .has(path,)
            && (!repository.testFiles
              .has(path,));
        },);
    },);
  return [
    ...own.map(function ownTest(path,): Supplied {
      return {
        kind: 'own-tests',
        command: '',
        by: path,
      };
    },),
    // Rust: every file compiled into a test, helpers included, may name the built binary or generate inputs.
    ...driven.flatMap(function compiledIn(folder,): readonly string[] {
      return (repository.packages
        .get(folder,)
        ?.files
        ?? []).filter(function isRunRust(path,): boolean {
          return run.has(path,) && path.endsWith('.rs',);
        },);
    },)
      .flatMap(function ofRustFile(path,): readonly Supplied[] {
        return suppliedByRust({
          repository,
          commands,
          path,
        },);
      },),
    ...driven.flatMap(function kotlinIn(folder,): readonly string[] {
      /**
       The files of the package.
       */
      const files = repository.packages
        .get(folder,)
        ?.files
        ?? [];
      return files.filter(function isRunKotlinTest(path,): boolean {
        /**
         The language of the test file, when it is one.
         */
        const language = repository.testFiles
          .get(path,);
        return run.has(path,) && (language === 'kotlin');
      },);
    },)
      .filter(function usesCostHelper(path,): boolean {
        /**
         What the test file declares.
         */
        const facts = repository.kotlin
          .get(path,);
        return (facts !== undefined) && kotlinFactsUseSpeedHelper(facts,);
      },)
      .map(function speedTestOfKotlin(path,): Supplied {
        return {
          kind: 'speed-test',
          command: '',
          by: path,
        };
      },),
    ...[
      ...own,
      ...driving,
      ...drivers,
    ].filter(function isScriptProgram(path,): boolean {
      return isScript(path,);
    },)
      .flatMap(function ofFile(path,): readonly Supplied[] {
        return suppliedByScript({
          repository,
          names,
          entry,
          commands,
          path,
          isDriver: drivers.includes(path,),
        },);
      },),
    ...[
      ...own,
      ...driving,
    ].filter(function isHardByName(path,): boolean {
      return (path.endsWith('.rs',) || path.endsWith('.kt',)) && isHardInputName(path,);
    },)
      .map(function hard(path,): Supplied {
        return {
          kind: 'large-or-hostile-input',
          command: '',
          by: path,
        };
      },),
    ...INPUT_SIDECARS.flatMap(function ofSidecar(kind,): readonly Supplied[] {
      return runIn(`${entry.folder}.${kind}`,)
        .slice(
        0,
        1,
        )
        .map(function sidecarTest(path,): Supplied {
          return {
            kind: 'large-or-hostile-input',
            command: '',
            by: path,
          };
        },);
    },),
    ...((stated.length > 0) && stated.every(function isRunFile(path,): boolean {
      return run.has(path,)
        && entry.files
          .includes(path,);
    },)
      ? [{
        kind: 'large-or-hostile-input',
        command: '',
        by: stated[0] ?? '',
      } satisfies Supplied,]
      : []),
  ];
}
