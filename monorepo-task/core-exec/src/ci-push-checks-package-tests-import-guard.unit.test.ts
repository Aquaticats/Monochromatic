/**
 Guard cases for the package tests check's selection: the edges the file import graph cannot see are kept, each on this
 repository's own files, so losing a task edge, a tsconfig edge, a declared file read, a built path, a program started
 by its path or the changed package itself turns one of them red.

 @module
 */

import {
  readFileSync,
  readdirSync,
} from 'node:fs';
import { join, } from 'node:path';
import { fileURLToPath, } from 'node:url';

import {
  describe,
  expect,
  it,
} from '@monochromatic-dev/test-harness-core/ts';

import {
  declaredReadersOf,
  importGraphOf,
  narrowedFoldersOf,
  OTHER_CHECKS_TASKS,
  PACKAGE_TEST_EXEMPTIONS,
  programStartsOf,
  selectTestedPackages,
  testedPackagesOf,
} from '../dist/final/node/ci-push-checks-package-testing.mjs';

/**
 The repository root, which a test file does not run from.
 */
const REPOSITORY_ROOT = fileURLToPath(new URL('../../../../', import.meta.url,),);

/**
 One tracked file's text, or an empty string when the checkout holds no such file.

 @param path - repository-relative path

 @returns the text

 @example
 ```ts
 textOf('BUILD');
 ```
 */
function textOf(path: string,): string {
  try {
    return readFileSync(
      join(
        REPOSITORY_ROOT,
        path,
      ),
      'utf8',
    );
  }
  catch (error) {
    if ((error as NodeJS.ErrnoException).code === 'ENOENT') return '';
    throw error;
  }
}

/**
 Every package folder of the checkout.
 */
const PACKAGE_FOLDERS: readonly string[] = readdirSync(join(
  REPOSITORY_ROOT,
  'package',
),).flatMap(function foldersOfCategory(category: string,): readonly string[] {
  return readdirSync(
    join(
      REPOSITORY_ROOT,
      'package',
      category,
    ),
    { withFileTypes: true, },
  )
    .filter(function isFolder(entry,): boolean {
      return entry.isDirectory();
    },)
    .map(function folderOfEntry(entry,): string {
      return `package/${category}/${entry.name}`;
    },);
},);

/**
 Each package's `BUILD` text, as the check chooser reads it.
 */
const BUILD_FILES: ReadonlyMap<string, string> = new Map(PACKAGE_FOLDERS
  .map(function entryOf(folder: string,) {
    return [
      folder,
      textOf(`${folder}/BUILD`,),
    ] as const;
  },)
  .filter(function holdsOne(entry,): boolean {
    return entry[1] !== '';
  },),);

/**
 What can be tested in this checkout.
 */
const TESTABLE = testedPackagesOf({
  buildFiles: BUILD_FILES,
  tsconfigTexts: new Map(PACKAGE_FOLDERS.map(function entryOf(folder: string,) {
    return [
      folder,
      textOf(`${folder}/tsconfig.json`,),
    ] as const;
  },),),
  rootBuildText: textOf('BUILD',),
  otherChecksTasks: OTHER_CHECKS_TASKS,
  exemptions: PACKAGE_TEST_EXEMPTIONS,
},);

/**
 An import graph with no file edge, so a case sees only the edges the graph cannot see.
 */
const EMPTY_GRAPH = importGraphOf({
  paths: [],
  texts: new Map(),
  manifests: [],
},);

/**
 The range of one changed path, from a fixed start to a fixed head.

 @param paths - the changed paths

 @returns the range

 @example
 ```ts
 rangeOf(['package/a/core/README.md']);
 ```
 */
function rangeOf(paths: readonly string[],): {
  readonly start: string;
  readonly paths: ReadonlySet<string>;
} {
  return {
    start: 'a'.repeat(40,),
    paths: new Set(paths,),
  };
}

await describe({
  name: '',
  children: [
    describe({
      name: 'edges the import graph cannot see',
      children: [
        it({
          name: 'keeps a task edge from a package whose task runs another package\'s build first',
          fn: async () => {
            expect(declaredReadersOf(TESTABLE.tested,)
              .get('package/desktop-notification/core',),).toContain('package/claude-cpu-cap/daemon',);
          },
        },),
        it({
          name: 'keeps a tsconfig edge from a package whose tsconfig names another package\'s file',
          fn: async () => {
            expect(declaredReadersOf(TESTABLE.tested,)
              .get('package/caught-value/core',),).toContain('package/ide/app',);
          },
        },),
        it({
          name: 'keeps a declared file read when a file another package\'s test declares changes',
          fn: async () => {
            expect((await selectTestedPackages({
              changed: rangeOf(['package/git-policy/cli/README.md',],),
              redPackages: [],
              graph: {
                folderOfName: new Map(),
                declares: new Map(),
              },
              testable: TESTABLE,
              headCommit: 'b'.repeat(40,),
              textAt: async function nothing() {
                return '';
              },
              importGraph: EMPTY_GRAPH,
            },)).packages,).toContain('package/pi-shared/subagent-driver',);
          },
        },),
        it({
          name: 'keeps a built path another package names by its literal URL',
          fn: async () => {
            /**
             The package whose test names the logger's built entry by its path.
             */
            const namingFile = 'package/wg/cli-quicker/src/start-notice-terminal.unit.test.ts';
            /**
             The logger's source entry the built path maps back to.
             */
            const loggerEntry = 'package/logger/core/src/index.ts';
            /**
             The graph of those two files.
             */
            const graph = importGraphOf({
              paths: [namingFile, loggerEntry,],
              texts: new Map([
                [namingFile, textOf(namingFile,),],
                [loggerEntry, textOf(loggerEntry,),],
              ],),
              manifests: [
                {
                  path: 'package/logger/core/package.json',
                  text: textOf('package/logger/core/package.json',),
                },
                {
                  path: 'package/wg/cli-quicker/package.json',
                  text: textOf('package/wg/cli-quicker/package.json',),
                },
              ],
            },);
            expect(graph.literalPathNamingPackagesOf.get(loggerEntry,),).toContain('package/wg/cli-quicker',);
            expect(graph.importersOf.get(loggerEntry,) ?? [],).not.toContain(namingFile,);
          },
        },),
        it({
          name: 'keeps a program another package\'s BUILD file starts by its path',
          fn: async () => {
            /**
             Every program a package's BUILD file starts by path in another package.
             */
            const starts = programStartsOf(BUILD_FILES,);
            expect(starts,).toContainEqual({
              package: 'package/advisor/core',
              program: 'package/monorepo-task/core-exec/src/root-unit-test-discovery.ts',
            },);
          },
        },),
        it({
          name: 'keeps the changed package itself for a README alone',
          fn: async () => {
            expect(narrowedFoldersOf({
              changedPaths: ['package/container-limit/core/README.md',],
              changedFolders: ['package/container-limit/core',],
              importGraph: EMPTY_GRAPH,
              graph: {
                folderOfName: new Map(),
                declares: new Map(),
              },
              tested: TESTABLE.tested,
              readers: [],
              nonFileReached: new Set(),
              manifestFallback: [],
            },),).toContain('package/container-limit/core',);
          },
        },),
      ],
    },),
  ],
},);
