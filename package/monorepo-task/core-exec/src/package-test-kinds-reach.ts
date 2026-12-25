/**
 Which test files some task runs.

 A task is a Pants target that runs something: it names the file, or runs a discovery that finds it (the unit test
 runner, a Playwright config, cargo's targets, Gradle). A documented command of a package's `README.md` owns an
 expensive test, as `expensive-tests-have-owners.unit.test.ts` rules, and a test file another run test imports is run
 with it.

 @module
 */

import { posix, } from 'node:path';

import { rustFilesRun, } from './package-test-kinds-cargo-runs.ts';
import { kotlinFilesRun, } from './package-test-kinds-gradle-runs.ts';
import { importedPathOf, } from './package-test-kinds-imports.ts';
import type { Repository, } from './package-test-kinds-repository.ts';
import {
  namedPathsOf,
  type TaskTarget,
} from './package-test-kinds-tasks.ts';
import {
  packageFolderOf,
  type TestLanguage,
} from './package-test-kinds-test-files.ts';

/**
 The program that finds unit tests by itself.
 */
const DISCOVERY_PROGRAM = 'root-unit-test-discovery';

/**
 Each Playwright config of the root with the file ending it runs.
 */
const PLAYWRIGHT_CONFIGS: Readonly<Record<string, string>> = {
  'playwright.browser.config.ts': '.browser.test.ts',
  'playwright.e2e.config.ts': '.e2e.test.ts',
};

/**
 The part of a test file's name that keeps the unit test runner from running it unasked.
 */
const EXPENSIVE_MARK = '.expensive.';

/**
 The script test files one target runs, by naming them or by a discovery it starts.

 @param target - the target

 @param testFiles - every script test file

 @param ownsTests - whether a folder's task file has a test target, which the root discovery leaves to it

 @returns the files

 @example
 ```ts
 scriptFilesOfTarget({ target, testFiles, ownsTests });
 ```
 */
function scriptFilesOfTarget({
  target,
  testFiles,
  ownsTests,
}: {
  readonly target: TaskTarget;
  readonly testFiles: readonly string[];
  readonly ownsTests: (path: string,) => boolean;
},): readonly string[] {
  /**
   Every word any program of the target is given.
   */
  const words = target.groups
    .flat();
  /**
   The files named exactly or through a glob.
   */
  const named = namedPathsOf({ target, },);
  /**
   The same as a set.
   */
  const byName = new Set(named,);
  /**
   The globs among them.
   */
  const globs = named.filter(function isGlob(path,): boolean {
    return path.includes('*',);
  },);
  /**
   Words that are absolute paths, as a container that mounts the package names its files.
   */
  const mounted = words.filter(function isAbsolute(word,): boolean {
    return word.startsWith('/',);
  },);
  /**
   Names of built modules the words run, without their extension.
   */
  const built = new Set(words.filter(function isBuiltModule(word,): boolean {
    return word.startsWith('dist/',) && word.endsWith('.mjs',);
  },)
    .map(function stemOf(word,): string {
      return posix.basename(
        word,
        '.mjs',
      );
    },),);
  /**
   Whether the target starts the unit test discovery, and with its expensive files.
   */
  const discovers = words.some(function isDiscovery(word,): boolean {
    return posix.basename(word,)
      .startsWith(DISCOVERY_PROGRAM,);
  },);
  /**
   The endings of the Playwright configs it runs.
   */
  const endings = Object.entries(PLAYWRIGHT_CONFIGS,)
    .flatMap(function endingOf([config, ending,]: readonly [
      string,
      string,
    ],): string[] {
      return words.includes(config,) ? [ending,] : [];
    },);
  // Most targets build or lint; one that names nothing and discovers nothing has no file to look for.
  if ((named.length === 0) && (!discovers)
    && (endings.length === 0)
    && (mounted.length === 0)
    && (built.size === 0)
    && (target.listings
      .length
      === 0)) return [];
  return testFiles.filter(function isRun(path,): boolean {
    /**
     Whether the file stands in the target's own folder.
     */
    const inside = path.startsWith(`${target.folder}/`,);
    return byName.has(path,)
      || globs.some(function matches(pattern,): boolean {
        return posix.matchesGlob(
          path,
          pattern,
        );
      },)
      || (inside && mounted.some(function endsAsFile(word,): boolean {
        return word.endsWith(path.slice(target.folder
          .length,),);
      },))
      || (inside && built.has(posix.basename(
        path,
        '.ts',
      ),))
      || target.listings
        .some(function lists(listing,): boolean {
          return (posix.dirname(path,) === posix.join(
            target.folder,
            listing.folder,
          )) && path.endsWith(listing.suffix,);
        },)
      || endings.some(function ends(ending,): boolean {
        return path.endsWith(ending,);
      },)
      || (discovers && path.endsWith('.unit.test.ts',)
        && ((!path.includes(EXPENSIVE_MARK,)) || words.includes('--all',))
        && (target.folder === '' ? !ownsTests(path,) : path.startsWith(`${target.folder}/`,)));
  },);
}

/**
 Every test file a task runs, with the task.

 @param repository - the loaded repository

 @returns the task by file

 @example
 ```ts
 runTestFiles({ repository });
 ```
 */
export function runTestFiles({ repository, }: { readonly repository: Repository; },): ReadonlyMap<string, string> {
  /**
   The script test files.
   */
  const scripts = [...repository.testFiles,].filter(function isScriptTest([, language,]: readonly [
    string,
    TestLanguage,
  ],): boolean {
    return language === 'typescript';
  },)
    .map(function pathOf([path,]: readonly [
      string,
      TestLanguage,
    ],): string {
      return path;
    },);
  /**
   Folders whose task file declares a `test` or `test.unit` target.
   */
  const testing = new Set(repository.targets
    .filter(function isTestTarget(target,): boolean {
      return (target.name === 'test') || (target.name === 'test.unit');
    },)
    .map(function folderOf(target,): string {
      return target.folder;
    },),);
  /**
   Folders that hold a task file.
   */
  const taskFolders = new Set([...repository.paths,].filter(function isTaskFile(path,): boolean {
    return posix.basename(path,) === 'BUILD';
  },)
    .map(function folderOf(path,): string {
      return posix.dirname(path,);
    },),);
  /**
   Whether the nearest task file above a path declares its own tests.

   @param path - a file

   @returns true when the root discovery leaves the file to that folder

   @example
   ```ts
   ownsTests('package/a/b/src/c.unit.test.ts');
   ```
   */
  function ownsTests(path: string,): boolean {
    /**
     The folder being looked at.
     */
    const state = { folder: posix.dirname(path,), };
    while ((state.folder !== '.') && (!taskFolders.has(state.folder,))) state.folder = posix.dirname(state.folder,);
    return testing.has(state.folder,);
  }
  /**
   The task by file, started with what cargo and Gradle run.
   */
  const run = new Map<string, string>([
    ...rustFilesRun({ repository, },),
    ...kotlinFilesRun({ repository, },),
  ],);
  for (const target of repository.targets) {
    for (const path of scriptFilesOfTarget({
      target,
      testFiles: scripts,
      ownsTests,
    },)) {
      if (!run.has(path,)) run.set(
        path,
        `//${target.folder}:${target.name}`,
      );
    }
  }
  for (const path of scripts) {
    /**
     The package the file stands in.
     */
    const folder = packageFolderOf(path,);
    if ((!run.has(path,)) && path.includes(EXPENSIVE_MARK,)
      && (repository.packages
        .get(folder,)
        ?.readme
        .includes(path.slice(folder.length + 1,),)
        === true)) run.set(
          path,
          `${folder}/README.md`,
        );
  }
  /**
   The scripts to follow: the run test files, and the other scripts a target names, each with the task that runs it.
   */
  const followed = new Map<string, string>([
    ...scripts.flatMap(function withTask(path,): [
      string,
      string,
    ][] {
    /**
     The task that runs the file.
     */
      const task = run.get(path,);
      return task === undefined ? [] : [[
        path,
        task,
      ],];
    },),
    ...repository.targets
      .flatMap(function namedScripts(target,): [
        string,
        string,
      ][] {
        return namedPathsOf({ target, },)
          .filter(function isRead(path,): boolean {
            return repository.scripts
              .has(path,);
          },)
          .map(function withTask(path,): [
            string,
            string,
          ] {
            return [
              path,
              `//${target.folder}:${target.name}`,
            ];
          },);
      },),
  ],);
  /**
   The scripts still to follow.
   */
  const queue = [...followed.keys(),];
  while (queue.length > 0) {
    /**
     The next file.
     */
    const path = queue.pop() ?? '';
    /**
     Its facts.
     */
    const facts = repository.scripts
      .get(path,);
    /**
     What it imports, and the test files its literals name: from its own folder or from its package's.
     */
    const reached = [
      ...(facts?.imports ?? []).map(function imported(specifier,): string {
        return importedPathOf({
          specifier,
          importer: path,
          paths: repository.paths,
          names: repository.names,
          packages: repository.packages,
        },);
      },),
      ...(facts?.literals ?? []).flatMap(function named(literal,): string[] {
        return [
          posix.join(
            posix.dirname(path,),
            literal,
          ),
          posix.join(
            packageFolderOf(path,),
            literal,
          ),
        ].filter(function isScriptTest(candidate,): boolean {
          return repository.testFiles
            .get(candidate,)
            === 'typescript';
        },);
      },),
    ];
    for (const next of reached) {
      if ((next === '') || followed.has(next,)) continue;
      /**
       The task that runs the file which reached this one.
       */
      const task = followed.get(path,) ?? '';
      followed.set(
        next,
        task,
      );
      queue.push(next,);
      if ((repository.testFiles
        .get(next,)
        === 'typescript') && (!run.has(next,))) run.set(
          next,
          task,
        );
    }
  }
  return run;
}
