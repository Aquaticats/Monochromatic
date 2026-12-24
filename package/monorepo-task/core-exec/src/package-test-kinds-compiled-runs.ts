/**
 Which Rust and Kotlin test files the targets compile and run.

 A Rust file is run when a target that tests its crate selects a crate root that reaches it. A Kotlin test is run when a
 Gradle test task, unfiltered or filtered to its class, or the instrumented runner, runs in its project.

 @module
 */

import { posix, } from 'node:path';

import type { CargoManifest, } from './package-test-kinds-manifests.ts';
import type { Repository, } from './package-test-kinds-repository.ts';
import { compiledRustFiles, } from './package-test-kinds-rust.ts';
import type { TaskTarget, } from './package-test-kinds-tasks.ts';

//region Cargo

/**
 What one `cargo test` or `cargo nextest` invocation selects.
 */
type CargoInvocation = {
  /**
   The `--manifest-path` it names, empty when it names none.
   */
  readonly manifestPath: string;
  /**
   Whether it selects the library.
   */
  readonly library: boolean;
  /**
   Whether it selects every binary.
   */
  readonly binaries: boolean;
  /**
   The binaries it names.
   */
  readonly binaryNames: readonly string[];
  /**
   The integration tests it names.
   */
  readonly testNames: readonly string[];
  /**
   Whether it names no selection, or one that takes everything.
   */
  readonly everything: boolean;
};

/**
 Where the testing words of one group begin, or -1 when the group tests nothing.

 @param group - one program's words

 @param before - the group before it, for a script that names `cargo` apart from its arguments

 @returns the index of the first word after the subcommand

 @example
 ```ts
 testingStartOf({ group: ['cargo', 'nextest', 'run'], before: [] }); // 3
 ```
 */
function testingStartOf({
  group,
  before,
}: {
  readonly group: readonly string[];
  readonly before: readonly string[];
},): number {
  /**
   Where `nextest run` or `nextest archive` stands.
   */
  const nextestAt = group.findIndex(function isNextestRun(word, at,): boolean {
    return (word === 'nextest') && ((group[at + 1] === 'run') || (group[at + 1] === 'archive'));
  },);
  if (nextestAt !== (-1)) return nextestAt + 2;
  /**
   Where `cargo test` stands.
   */
  const testAt = group.findIndex(function isCargoTest(word, at,): boolean {
    return (word === 'test') && ((group[at - 1] === 'cargo') || ((at === 0) && (before.at(-1,) === 'cargo')));
  },);
  return testAt === (-1) ? (-1) : testAt + 1;
}

/**
 The test invocations one target makes.

 @param target - the target

 @returns each invocation

 @example
 ```ts
 cargoInvocationsOf({ target });
 ```
 */
function cargoInvocationsOf({ target, }: { readonly target: TaskTarget; },): readonly CargoInvocation[] {
  return target.groups
    .flatMap(function invocationOf(group, index,): CargoInvocation[] {
      /**
       Where the selection words begin.
       */
      const start = testingStartOf({
        group,
        before: target.groups[index - 1] ?? [],
      },);
      if (start === (-1)) return [];
      /**
       The words after the subcommand.
       */
      const words = group.slice(start,);
      /**
       The words that follow each use of a switch.

       @param name - the switch

       @returns its values

       @example
       ```ts
       valuesOf('--test');
       ```
       */
      function valuesOf(name: string,): readonly string[] {
        return words.flatMap(function valueAfter(word, at,): string[] {
          if (word !== name) return [];
          /**
           The value, when one follows.
           */
          const value = words[at + 1];
          return value === undefined ? [] : [value,];
        },);
      }
      /**
       The selections by name.
       */
      const binaryNames = valuesOf('--bin',);
      /**
       The integration tests by name.
       */
      const testNames = valuesOf('--test',);
      /**
       Whether the library is selected.
       */
      const library = words.includes('--lib',);
      /**
       Whether every binary is selected.
       */
      const binaries = words.includes('--bins',);
      return [{
        manifestPath: group[group.indexOf('--manifest-path',) + 1] !== undefined && group.includes('--manifest-path',)
          ? group[group.indexOf('--manifest-path',) + 1] ?? ''
          : '',
        library,
        binaries,
        binaryNames,
        testNames,
        everything: words.includes('--all-targets',) || words.includes('--tests',)
          || (!(library || binaries) && (binaryNames.length === 0)
            && (testNames.length === 0)),
      },];
    },);
}

/**
 The crate roots one invocation compiles.

 @param folder - the crate's folder

 @param manifest - its manifest

 @param invocation - what it selects

 @param files - every Rust source under the packages

 @returns the roots that exist

 @example
 ```ts
 rootsOf({ folder, manifest, invocation, files });
 ```
 */
function rootsOf({
  folder,
  manifest,
  invocation,
  files,
}: {
  readonly folder: string;
  readonly manifest: CargoManifest;
  readonly invocation: CargoInvocation;
  readonly files: readonly string[];
},): readonly string[] {
  /**
   A path of the crate from the repository root.
   */
  function inCrate(path: string,): string {
    return posix.join(
      folder,
      path,
    );
  }
  /**
   The roots cargo finds by itself in one folder, each with the name it gives the target.

   @param inside - the folder, as `tests`

   @returns each name with its root

   @example
   ```ts
   found('tests');
   ```
   */
  function found(inside: string,): readonly {
    name: string;
    path: string;
  }[] {
    /**
     The folder with its trailing slash.
     */
    const prefix = `${inCrate(inside,)}/`;
    return files.flatMap(function rootAt(path,): {
      name: string;
      path: string;
    }[] {
      if (!path.startsWith(prefix,)) return [];
      /**
       The path below the folder.
       */
      const rest = path.slice(prefix.length,)
        .split('/',);
      if (rest.length === 1) return [{
        name: posix.basename(
          path,
          '.rs',
        ),
        path,
      },];
      return (rest.length === 2) && (rest[1] === 'main.rs')
        ? [{
          name: rest[0] ?? '',
          path,
        },]
        : [];
    },);
  }
  /**
   Every binary root by name.
   */
  const binaries = [
    ...manifest.binaries
      .map(function declared(target,): {
        name: string;
        path: string;
      } {
        return {
          name: target.name,
          path: inCrate(target.path === ''
            ? (files.includes(inCrate(`src/bin/${target.name}.rs`,),) ? `src/bin/${target.name}.rs` : 'src/main.rs')
            : target.path,),
        };
      },),
    ...(manifest.findsBinaries
      ? [
        ...found('src/bin',),
        {
          name: manifest.name,
          path: inCrate('src/main.rs',),
        },
      ]
      : []),
  ];
  /**
   Every integration test root by name.
   */
  const tests = [
    ...manifest.tests
      .map(function declared(target,): {
        name: string;
        path: string;
      } {
        return {
          name: target.name,
          path: inCrate(target.path === '' ? `tests/${target.name}.rs` : target.path,),
        };
      },),
    ...(manifest.findsTests ? found('tests',) : []),
  ];
  /**
   The library's root.
   */
  const library = inCrate(manifest.libraryPath === '' ? 'src/lib.rs' : manifest.libraryPath,);
  return [
    ...((invocation.everything || invocation.library) ? [library,] : []),
    ...binaries.filter(function selected(target,): boolean {
      return invocation.everything || invocation.binaries || invocation.binaryNames
        .includes(target.name,);
    },)
      .map(function pathOf(target,): string {
        return target.path;
      },),
    ...tests.filter(function selected(target,): boolean {
      return invocation.everything || invocation.testNames
        .includes(target.name,);
    },)
      .map(function pathOf(target,): string {
        return target.path;
      },),
  ];
}

/**
 The crate folders one invocation tests: the one its manifest path names, else the target's own or every crate below it.

 @param repository - the loaded repository

 @param target - the target

 @param invocation - the invocation

 @returns the folders

 @example
 ```ts
 testedCratesOf({ repository, target, invocation });
 ```
 */
function testedCratesOf({
  repository,
  target,
  invocation,
}: {
  readonly repository: Repository;
  readonly target: TaskTarget;
  readonly invocation: CargoInvocation;
},): readonly string[] {
  if (invocation.manifestPath !== '') return [
    posix.dirname(posix.join(
      target.folder,
      invocation.manifestPath,
    ),),
    posix.dirname(invocation.manifestPath,),
  ].filter(function isCrate(folder,): boolean {
    return repository.crates
      .has(folder,);
  },)
    .slice(
      0,
      1,
    );
  if (repository.crates
    .has(target.folder,)) return [target.folder,];
  return [...repository.crates
    .keys(),].filter(function isBelow(folder,): boolean {
    return folder.startsWith(`${target.folder}/`,);
  },);
}

/**
 The Rust files the targets compile into tests, each with a target that does, and the files a test reads as data from a
 folder of `tests/` it names.

 @param repository - the loaded repository

 @returns the task by file

 @example
 ```ts
 rustFilesRun({ repository });
 ```
 */
export function rustFilesRun({ repository, }: { readonly repository: Repository; },): ReadonlyMap<string, string> {
  /**
   Every Rust source under the packages.
   */
  const files = [...repository.rust
    .keys(),];
  /**
   The task by file.
   */
  const run = new Map<string, string>();
  /**
   The crate selections already walked: many targets test one crate the same way.
   */
  const walked = new Set<string>();
  for (const target of repository.targets) {
    for (const invocation of cargoInvocationsOf({ target, },)) {
      for (const folder of testedCratesOf({
        repository,
        target,
        invocation,
      },)) {
        /**
         The crate's manifest.
         */
        const manifest = repository.crates
          .get(folder,);
        /**
         What tells this selection from another.
         */
        const selection = JSON.stringify([
          folder,
          {
            ...invocation,
            manifestPath: '',
          },
        ],);
        if ((manifest === undefined) || walked.has(selection,)) continue;
        walked.add(selection,);
        /**
         The files the selected roots reach.
         */
        const compiled = compiledRustFiles({
          roots: rootsOf({
            folder,
            manifest,
            invocation,
            files,
          },),
          factsOf: repository.rust,
        },);
        /**
         The folders of `tests/` those files name.
         */
        const dataFolders = [...compiled,].flatMap(function namedBy(path,): string[] {
          return (repository.rust
            .get(path,)
            ?.strings ?? []).filter(function isTestFolder(text,): boolean {
              return text.startsWith('tests/',);
            },)
            .map(function inCrate(text,): string {
              return `${posix.join(
                folder,
                text,
              )}/`;
            },);
        },);
        for (const path of [
          ...compiled,
          ...(dataFolders.length === 0 ? [] : files.filter(function isData(path,): boolean {
            return dataFolders.some(function holds(dataFolder,): boolean {
              return path.startsWith(dataFolder,);
            },);
          },)),
        ]) {
          if (!run.has(path,)) run.set(
            path,
            `//${target.folder}:${target.name}`,
          );
        }
      }
    }
  }
  return run;
}

//endregion Cargo

//region Gradle

/**
 The Gradle tasks that run a project's host unit tests.
 */
const HOST_TEST_TASKS: ReadonlySet<string> = new Set([
  'test',
  'testDebugUnitTest',
  'testReleaseUnitTest',
  'check',
  'build',
],);

/**
 The class a `--tests` filter names: its first part ending as a test class's name does.

 @param filter - the filter

 @returns the class name, or the whole filter when no part ends so

 @example
 ```ts
 filteredClassOf('*.ATest.method'); // 'ATest'
 ```
 */
function filteredClassOf(filter: string,): string {
  return filter.split('.',)
    .find(function isClass(part,): boolean {
      return part.endsWith('Test',) || part.endsWith('Tests',);
    },) ?? filter;
}

/**
 The Kotlin test files the targets run, each with a target that does.

 @param repository - the loaded repository

 @returns the task by file

 @example
 ```ts
 kotlinFilesRun({ repository });
 ```
 */
export function kotlinFilesRun({ repository, }: { readonly repository: Repository; },): ReadonlyMap<string, string> {
  /**
   Every Kotlin test file.
   */
  const files = [...repository.testFiles,].filter(function isKotlin([, language,],): boolean {
    return language === 'kotlin';
  },)
    .map(function pathOf([path,],): string {
      return path;
    },);
  /**
   The task by file.
   */
  const run = new Map<string, string>();
  for (const target of repository.targets) {
    for (const group of target.groups) {
      /**
       Where the Gradle wrapper stands.
       */
      const gradleAt = group.findIndex(function isGradle(word,): boolean {
        return posix.basename(word,) === 'gradlew';
      },);
      /**
       Whether this group starts the instrumented runner.
       */
      const instrumented = group.some(function isRunner(word,): boolean {
        return word.endsWith('instrumented-runner.ts',);
      },);
      if ((gradleAt === (-1)) && (!instrumented)) continue;
      /**
       The words after the wrapper.
       */
      const words = gradleAt === (-1) ? [] : group.slice(gradleAt + 1,);
      /**
       The classes the filters name.
       */
      const classes = words.flatMap(function classAfter(word, at,): string[] {
        return word === '--tests' ? [filteredClassOf(words[at + 1] ?? '',),] : [];
      },);
      /**
       Whether a host unit test task runs.
       */
      const hostTests = words.some(function isHostTest(word,): boolean {
        return HOST_TEST_TASKS.has(word.slice(word.lastIndexOf(':',) + 1,),);
      },);
      for (const path of files) {
        /**
         Whether this group runs the file.
         */
        const runs = path.startsWith(`${target.folder}/`,)
          && (path.includes('/src/androidTest/',)
            ? instrumented
            : hostTests && ((classes.length === 0) || classes.includes(posix.basename(
              path,
              '.kt',
            ),)));
        if (runs && (!run.has(path,))) run.set(
          path,
          `//${target.folder}:${target.name}`,
        );
      }
    }
  }
  return run;
}

//endregion Gradle
