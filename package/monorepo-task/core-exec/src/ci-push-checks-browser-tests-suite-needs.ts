/**
 Which packages hold browser or end-to-end tests and what each suite's pages load, read from the test files, the harness
 server's page and routes, and the packages' own `BUILD` files, so a suite added later is built and run without anyone
 naming it.

 The check chooser reads them out of the commit under test to select suites, and the job reads them from its checkout to
 build them. This module runs inside the push-checks quick job, so it imports `node:` builtins and sibling modules only.

 @module
 */

import {
  addressOf,
  closureInputsOf,
  targetsIn,
  type BuildTarget,
} from './ci-push-checks-build-targets.ts';
import { PLAYWRIGHT_TEST_KINDS, } from './ci-push-checks-browser-tests-kinds.ts';
import {
  inputsBeyondSharedBlockOf,
  rootDeclarationsOf,
  type RootDeclarations,
} from './ci-push-checks-package-tests-declared-inputs.ts';
import type {
  PackageTestTarget,
  TestablePackages,
} from './ci-push-checks-package-tests-targets.ts';
import { tsconfigReadsOf, } from './ci-push-checks-package-type-checks.ts';
import { folderOfPath, } from './ci-push-checks-paths.ts';
import { isPackageFolder, } from './ci-push-checks-per-package-record-state.ts';
import { orderedFoldersOf, } from './ci-push-checks-per-package-selection.ts';

//region Constants

/**
 The page the harness server answers `/` with.
 */
export const HARNESS_PAGE_PATH = 'playwright/test-harness.html';

/**
 The URL prefixes the harness server answers from built folders, which `playwright/serve.ts` reads too.
 */
export const HARNESS_ROUTES_PATH = 'playwright/harness-routes.json';

/**
 A test that opens the harness page: a `goto` of its root or of the page by name.
 */
// oxlint-disable-next-line no-restricted-syntax/no-regex -- one call name, a quote and one of two paths, linear over a file.
const OPENS_THE_HARNESS_PAGE = /\bgoto\(\s*(?<quote>['"`])\/(?:test-harness\.html)?\k<quote>/u;

/**
 The first word of the name of a target that builds what a suite's pages load beside the package's own build.
 */
const BUNDLE_TARGET_WORD = 'bundle';

/**
 The targets that build a package whole.
 */
const OWN_BUILD_TARGETS: ReadonlySet<string> = new Set([
  'build',
  'build.js',
],);

//endregion Constants

//region What the harness server gives a page

/**
 The texts of the harness server's page and route table.
 */
export type HarnessFiles = {
  /**
   The page the server answers `/` with.
   */
  readonly page: string;
  /**
   The route table, as JSON text.
   */
  readonly routes: string;
};

/**
 The package folder each URL prefix of the route table reads built files from.

 @param routes - the route table's JSON text, empty for a tree without one

 @returns each prefix with its package folder

 @throws {@link Error} When the text is not a table of prefixes to folders inside a package, because a table read as empty
   would build nothing and leave every page without its files

 @example
 ```ts
 harnessRoutesOf('{"/dist/module-a/":"package/a/core/dist/"}'); // [['/dist/module-a/', 'package/a/core']]
 ```
 */
export function harnessRoutesOf(routes: string,): readonly (readonly [
  prefix: string,
  folder: string,
])[] {
  if (routes === '') return [];
  /**
   The table as a value.
   */
  const table: unknown = JSON.parse(routes,);
  if (((typeof table) !== 'object') || (table === null)) {
    throw new Error(`${HARNESS_ROUTES_PATH} is not a table of URL prefixes to folders`,);
  }
  return Object.entries(table,)
    .map(function routeOf([
      prefix,
      served,
    ]: readonly [
      string,
      unknown,
    ],): readonly [
      string,
      string,
    ] {
      /**
       The package folder the served folder sits in, when the table names a folder of one.
       */
      const folder = folderOfPath((typeof served) === 'string' ? served : '',);
      if (!folder.present) {
        throw new Error(`${HARNESS_ROUTES_PATH} serves ${prefix} from a folder outside every package`,);
      }
      return [
        prefix,
        folder.value,
      ];
    },);
}

/**
 The packages whose built files the harness server gives one suite's pages: those whose URL prefix a test file names,
 and, for a suite that opens the harness page, those the page imports.

 @param sources - the texts of the suite's browser test files

 @param harness - the harness server's page and route table

 @returns the package folders, ordered

 @example
 ```ts
 pageFoldersOf({ sources: ["await page.goto('/');"], harness });
 ```
 */
export function pageFoldersOf({
  sources,
  harness,
}: {
  readonly sources: readonly string[];
  readonly harness: HarnessFiles;
},): readonly string[] {
  /**
   Whether a test of the suite opens the harness page, which imports built files of its own.
   */
  const opensThePage = sources.some(function opens(source: string,): boolean {
    return OPENS_THE_HARNESS_PAGE.test(source,);
  },);
  /**
   Every text whose URLs the suite's browser asks the server for.
   */
  const texts = opensThePage
    ? [
      ...sources,
      harness.page,
    ]
    : sources;
  /**
   The routes some of those texts name.
   */
  const named = harnessRoutesOf(harness.routes,)
    .filter(function isNamed([prefix,]: readonly [
      string,
      string,
    ],): boolean {
      return texts.some(function names(text: string,): boolean {
        return text.includes(prefix,);
      },);
    },);
  return orderedFoldersOf(named.map(function folderOfRoute(route: readonly [
    string,
    string,
  ],): string {
    return route[1];
  },),);
}

//endregion What the harness server gives a page

//region What a suite's package builds

/**
 The names of the targets of one package that build what its suite loads: its whole build and its `bundle` targets.

 @param targets - what the package's `BUILD` file declares

 @returns the names, ordered as the file declares them

 @example
 ```ts
 buildTargetNamesOf(targetsIn(buildText)); // ['build', 'bundle.browser-properties']
 ```
 */
export function buildTargetNamesOf(targets: ReadonlyMap<string, BuildTarget>,): readonly string[] {
  return [...targets.keys(),].filter(function buildsForTheSuite(name: string,): boolean {
    return OWN_BUILD_TARGETS.has(name,) || isBundleTargetName(name,);
  },);
}

/**
 Whether a target builds a bundle for browser tests: `bundle`, or `bundle.` and a name.

 @param name - the target's name

 @returns whether it does

 @example
 ```ts
 isBundleTargetName('bundle.browser-properties'); // true
 ```
 */
export function isBundleTargetName(name: string,): boolean {
  return (name === BUNDLE_TARGET_WORD) || name.startsWith(`${BUNDLE_TARGET_WORD}.`,);
}

/**
 The other packages whose tasks a package's build targets run first, directly or through targets of its own.

 @param folder - the package

 @param targets - what its `BUILD` file declares

 @returns each other package folder

 @example
 ```ts
 buildDependencyFoldersOf({ folder: 'package/a/core.fuzz', targets });
 ```
 */
function buildDependencyFoldersOf({
  folder,
  targets,
}: {
  readonly folder: string;
  readonly targets: ReadonlyMap<string, BuildTarget>;
},): readonly string[] {
  /**
   The other packages found so far.
   */
  const others = new Set<string>();
  /**
   The targets of this package already followed.
   */
  const followed = new Set<string>();
  /**
   The targets of this package still to follow.
   */
  const pending: string[] = [...buildTargetNamesOf(targets,),];
  while (pending.length > 0) {
    /**
     The next target's name.
     */
    const name = pending.pop() ?? '';
    if (followed.has(name,)) continue;
    followed.add(name,);
    for (const address of targets.get(name,)
      ?.dependencies
      ?? []) {
      /**
       Where the address points.
       */
      const pointed = addressOf({
        from: folder,
        address,
      },);
      if (pointed.folder === folder) pending.push(pointed.name,);
      else if (isPackageFolder(pointed.folder,)) others.add(pointed.folder,);
    }
  }
  return [...others,];
}

//endregion What a suite's package builds

//region The suites of one commit

/**
 One suite as the plan's selection reads it: what it loads of other packages, and what its builds declare they read.

 @param folder - the package

 @param sources - the texts of its browser test files

 @param targetsOf - reads the targets of one folder's `BUILD` file

 @param declared - what the root `BUILD` declares

 @param harness - the harness server's page and route table

 @param tsconfigText - the text of the package's `tsconfig.json`, empty when it has none

 @returns the suite in the shape the shared selection reads

 @example
 ```ts
 suiteTargetOf({ folder: 'package/a/core', sources: [], targetsOf, declared, harness, tsconfigText: '' });
 ```
 */
function suiteTargetOf({
  folder,
  sources,
  targetsOf,
  declared,
  harness,
  tsconfigText,
}: {
  readonly folder: string;
  readonly sources: readonly string[];
  readonly targetsOf: (folder: string,) => ReadonlyMap<string, BuildTarget>;
  readonly declared: RootDeclarations;
  readonly harness: HarnessFiles;
  readonly tsconfigText: string;
},): PackageTestTarget {
  /**
   The package's own targets.
   */
  const targets = targetsOf(folder,);
  return {
    folder,
    unitTestTask: '',
    typeCheckTask: '',
    testTasks: [],
    lintTasks: [],
    taskDependencyFolders: orderedFoldersOf([
      ...buildDependencyFoldersOf({
        folder,
        targets,
      },),
      ...pageFoldersOf({
        sources,
        harness,
      },),
    ],)
      .filter(function isOther(other: string,): boolean {
        return other !== folder;
      },),
    tsconfigFolders: tsconfigReadsOf({
      folder,
      text: tsconfigText,
    },),
    outsideReads: inputsBeyondSharedBlockOf({
      folder,
      invalidationSources: closureInputsOf({
        starts: buildTargetNamesOf(targets,)
          .map(function startOf(name: string,) {
            return {
              folder,
              name,
            };
          },),
        targetsOf,
      },),
      declared,
    },),
  };
}

/**
 Every package that holds browser or end-to-end tests, in the shape the shared selection of packages reads.

 @param testTexts - each tracked test file's text of either kind, by its path

 @param buildFiles - each package folder's `BUILD` text

 @param tsconfigTexts - each package folder's `tsconfig.json` text

 @param rootBuildText - the root `BUILD` file's text, which declares the inputs outside the packages

 @param harness - the harness server's page and route table

 @returns the suites by package folder, the folders that hold a `BUILD` file and the inputs every suite reads

 @example
 ```ts
 browserSuitesOf({ testTexts, buildFiles, tsconfigTexts, rootBuildText, harness });
 ```
 */
export function browserSuitesOf({
  testTexts,
  buildFiles,
  tsconfigTexts,
  rootBuildText,
  harness,
}: {
  readonly testTexts: ReadonlyMap<string, string>;
  readonly buildFiles: ReadonlyMap<string, string>;
  readonly tsconfigTexts: ReadonlyMap<string, string>;
  readonly rootBuildText: string;
  readonly harness: HarnessFiles;
},): TestablePackages {
  /**
   What the root `BUILD` declares.
   */
  const declared = rootDeclarationsOf({ rootBuildText, },);
  /**
   The test texts of each package that holds some.
   */
  const sourcesOf = new Map<string, string[]>();
  /**
   The test kinds of each package that holds some.
   */
  const kindsOf = new Map<string, string[]>();
  for (const [path, text,] of testTexts) {
    /**
     The package folder the file sits in, when it sits in one.
     */
    const folder = folderOfPath(path,);
    if (!folder.present) continue;
    /**
     The texts found for that folder so far.
     */
    const held = sourcesOf.get(folder.value,);
    if (held === undefined) sourcesOf.set(
      folder.value,
      [text,],
    );
    else held.push(text,);
    for (const kind of PLAYWRIGHT_TEST_KINDS) {
      if (!path.endsWith(kind.suffix,)) continue;
      kindsOf.set(
        folder.value,
        [
          ...new Set([
            ...(kindsOf.get(folder.value,) ?? []),
            kind.task,
          ],),
        ],
      );
    }
  }
  /**
   Each folder's targets, read once however many suites ask.
   */
  const parsed = new Map<string, ReadonlyMap<string, BuildTarget>>();
  /**
   The targets of one folder's `BUILD` file, the root's under the empty folder.

   @param folder - the folder

   @returns its targets, none for a folder with no `BUILD` file

   @example
   ```ts
   targetsOf('package/a/core');
   ```
   */
  function targetsOf(folder: string,): ReadonlyMap<string, BuildTarget> {
    /**
     The targets an earlier read of this folder gave.
     */
    const held = parsed.get(folder,);
    if (held !== undefined) return held;
    /**
     This folder's targets.
     */
    const targets = targetsIn(folder === '' ? rootBuildText : buildFiles.get(folder,) ?? '',);
    parsed.set(
      folder,
      targets,
    );
    return targets;
  }
  return {
    tested: new Map(orderedFoldersOf(sourcesOf.keys(),)
      .map(function suiteOfFolder(folder: string,): readonly [
        string,
        PackageTestTarget,
      ] {
        return [
          folder,
          suiteTargetOf({
            folder,
            sources: sourcesOf.get(folder,) ?? [],
            targetsOf,
            declared,
            harness,
            tsconfigText: tsconfigTexts.get(folder,) ?? '',
          },),
        ];
      },),),
    // No suite is left to another check: a red package whose browser tests are gone stays red until they are back.
    leftOut: new Set<string>(),
    present: new Set(buildFiles.keys(),),
    sharedInputs: declared.rootInputs,
    suiteKinds: kindsOf,
    jobFiles: [],
  };
}

//endregion The suites of one commit
