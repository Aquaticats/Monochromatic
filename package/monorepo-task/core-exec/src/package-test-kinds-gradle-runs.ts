/**
 Which Kotlin test files the targets run: a Gradle test task, unfiltered or filtered to a class, or the instrumented
 runner, run in their project.

 @module
 */

import { posix, } from 'node:path';

import type { Repository, } from './package-test-kinds-repository.ts';
import type { TestLanguage, } from './package-test-kinds-test-files.ts';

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
    },)
    ?? filter;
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
  const files = [...repository.testFiles,].filter(function isKotlin([, language,]: readonly [
    string,
    TestLanguage,
  ],): boolean {
    return language === 'kotlin';
  },)
    .map(function pathOf([path,]: readonly [
      string,
      TestLanguage,
    ],): string {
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
      const classes = words.flatMap(function classAfter(
        word,
        at,
      ): string[] {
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
