/**
 The push checks' Android job installs no workspace package, and its app's `test.unit` task runs
 `root-unit-test-discovery.ts`, which runs the app's own TypeScript tests. So nothing either of them imports, at any
 depth, may be named by a package: Node would not find it there.

 @module
 */

import {
  describe,
  expect,
  it,
} from '@monochromatic-dev/test-harness-core/ts';
import {
  glob,
  readFile,
} from 'node:fs/promises';

import { importSpecifiersOf, } from './ci-push-checks-oxlint-import-specifiers.ts';
import { importClosureOf, } from './ci-push-checks-package-tests-job-files.ts';

/**
 The repository's root, where the paths here start.
 */
const REPOSITORY = new URL('../../../../', import.meta.url,);

/**
 The program the task runs.
 */
const DISCOVERY = 'package/monorepo-task/core-exec/src/root-unit-test-discovery.ts';

/**
 Reads the files of this checkout, leaving out what it does not hold.

 @param paths - repository-relative paths

 @returns each text by path

 @example
 ```ts
 await textsOf(['pants.toml']);
 ```
 */
async function textsOf(paths: readonly string[],): Promise<ReadonlyMap<string, string>> {
  /**
   Each path with its text.
   */
  const entries = await Promise.all(paths.map(async function textOf(path: string,): Promise<readonly [string, string,]> {
    return [
      path,
      await readFile(
        new URL(
          path,
          REPOSITORY,
        ),
        'utf8',
      ),
    ];
  },),);
  return new Map(entries,);
}

await describe({
  name: 'the script tests of the Android job',
  children: [
    it({
      name: 'import nothing by a package name, neither in the program that finds them nor in themselves',
      fn: async () => {
        /**
         The app's own test files.
         */
        const tests = await Array.fromAsync(glob(
          'package/music-player/android-app/bin/**/*.unit.test.ts',
          { cwd: REPOSITORY, },
        ),);
        /**
         They, the program that runs them, and every file either imports by a relative path.
         */
        const files = await importClosureOf({
          entries: [
            DISCOVERY,
            ...tests,
          ],
          textsOf,
          folderOfName: new Map(),
        },);
        /**
         Their texts.
         */
        const texts = await textsOf(files,);
        /**
         Each import of them that Node resolves through installed packages.
         */
        const byName = files.flatMap(function importsByName(file: string,): readonly string[] {
          return importSpecifiersOf({ text: texts.get(file,) ?? '', },)
            .filter(function needsAnInstall(specifier: string,): boolean {
              return (!specifier.startsWith('.',)) && (!specifier.startsWith('node:',));
            },)
            .map(function said(specifier: string,): string {
              return `${file} imports ${specifier}`;
            },);
        },);
        expect(byName,).toEqual([],);
        // The list above was read from something: the app's tests, and the program's one import from another package.
        expect(tests.length,).toBeGreaterThan(0,);
        expect(files,).toContain('package/test-harness/core/src/list-files-with-git.ts',);
      },
    },),
  ],
},);
