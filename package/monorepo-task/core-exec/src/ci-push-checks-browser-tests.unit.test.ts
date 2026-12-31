/**
 Cases for the browser tests check: which files it runs and how, what each suite loads, which suites a push selects, how
 a run is judged from what Playwright printed, and what the job builds and runs for a package.

 @module
 */

import {
  readFileSync,
} from 'node:fs';
import { join, } from 'node:path';
import { fileURLToPath, } from 'node:url';

import {
  describe,
  expect,
  it,
} from '@monochromatic-dev/test-harness-core/ts';

import {
  BROWSER_TEST_KIND,
  BROWSER_TESTS_CHECK_ID,
  BROWSER_TESTS_SHARD_TARGET_MILLISECONDS,
  browserRunRedReasonOf,
  browserRunReportOf,
  browserSuiteOf,
  browserSuitesOf,
  browserTestsShardCountOf,
  browserTestsShardFoldersOf,
  browserTestsShardMatrixOf,
  browserTestWordsOf,
  decideBrowserTestsCheck,
  DEFAULT_BROWSER_SUITE_MILLISECONDS,
  END_TO_END_TEST_KIND,
  harnessRoutesOf,
  packageInputsOf,
  pageFoldersOf,
  PLAYWRIGHT_TEST_KINDS,
  playwrightTestRunsOf,
  testBrowserSuites,
} from '../dist/final/node/ci-push-checks-browser-tests-testing.mjs';
import {
  packageTestsOutputLinesOf,
  type PackageNeeds,
  type PackageTestRun,
} from '../dist/final/node/ci-push-checks-package-testing.mjs';
import {
  CHECK_CATALOGUE,
  manifestGraphOf,
  planOf,
  type ChangedPaths,
  type CheckDecision,
} from '../dist/final/node/ci-push-checks-testing.mjs';
import { HARNESS_PAGE_PACKAGES, } from '../dist/final/node/testing-publish-and-cache-steps.mjs';

//region The checkout

/**
 The repository root, which a test file does not run from.
 */
const REPOSITORY_ROOT = fileURLToPath(new URL('../../../../', import.meta.url,),);

/**
 One tracked file's text.

 @param path - repository-relative path

 @returns the text

 @example
 ```ts
 textOf('playwright/test-harness.html');
 ```
 */
function textOf(path: string,): string {
  return readFileSync(
    join(
      REPOSITORY_ROOT,
      path,
    ),
    'utf8',
  );
}

/**
 The script a root task runs, decoded from the command its `BUILD` target carries.

 @param task - the task reference, as `//:name`

 @returns the script

 @example
 ```ts
 rootTaskScriptOf({ task: '//:test.e2e' });
 ```
 */
function rootTaskScriptOf({ task, }: { readonly task: string; },): string {
  /**
   The root `BUILD` file from the target's name on.
   */
  const fromTarget = textOf('BUILD',).slice(textOf('BUILD',).indexOf(`name="${task.slice('//:'.length,)}"`,),);
  /**
   The words of the target's command: the program that forwards arguments, then its argument spec and the words it runs,
   both in base64.
   */
  const command = (fromTarget.split('command="',)[1]?.split('"',)[0] ?? '').split(' ',);
  /**
   Where the forwarding program stands among them.
   */
  const forwarderAt = command.findIndex(function isForwarder(word: string,): boolean {
    return word.endsWith('run-task-with-forwarded-arguments.ts',);
  },);
  /**
   The words the program runs, the script last.
   */
  const words: unknown = JSON.parse(atob(command[forwarderAt + 2] ?? '',),);
  return String((words as readonly unknown[]).at(-1,),);
}

//endregion The checkout

//region A made-up repository

/**
 A harness page importing one built package, and the routes of two.
 */
const HARNESS = {
  page: "<script type='module'>import '/dist/module-page/final/index.mjs';</script>",
  routes: JSON.stringify({
    '/dist/module-page/': 'package/a/page-part/dist/',
    '/dist/module-own/': 'package/a/own-route/dist/',
  },),
};

/**
 One generated target of a `BUILD` file, in the shape the generated files have.

 @param name - the target's name

 @param dependencies - the addresses it runs after

 @returns the target's text

 @example
 ```ts
 targetText({ name: 'build', dependencies: [] });
 ```
 */
function targetText({
  name,
  dependencies,
}: {
  readonly name: string;
  readonly dependencies: readonly string[];
},): string {
  return `adhoc_tool(\n    name="${name}",\n    execution_dependencies=[${dependencies
    .map(function quoted(address: string,): string {
      return `"${address}"`;
    },)
    .join(', ',)}],\n)\n`;
}

/**
 Test files of made-up packages: one that opens the harness page, one that names a route, one that loads its own built
 page, one whose package builds a bundle after another package's build, and one that holds end-to-end tests alone.
 */
const TEST_TEXTS: ReadonlyMap<string, string> = new Map([
  [
    'package/a/opens/src/page.browser.test.ts',
    "await page.goto('/',);",
  ],
  [
    'package/a/routed/src/fixture.browser.test.ts',
    "await page.goto('/sinon-fixture',); await import('/dist/module-own/client/x.js',);",
  ],
  [
    'package/a/built/src/page.browser.test.ts',
    'await page.goto(PAGE_URL,);',
  ],
  [
    'package/a/bundled/src/x.browser.test.ts',
    'await page.goto(PAGE_URL,);',
  ],
  [
    'package/a/ends/src/x.e2e.test.ts',
    'await page.goto(HARNESS_FILE_URL,);',
  ],
],);

/**
 The `BUILD` files of the made-up packages.
 */
const BUILD_FILES: ReadonlyMap<string, string> = new Map([
  [
    'package/a/built',
    targetText({
      name: 'build',
      dependencies: [],
    },),
  ],
  [
    'package/a/bundled',
    targetText({
      name: 'bundle.page',
      dependencies: [
        ':sources.build',
        '//package/a/engine:build',
      ],
    },) + targetText({
      name: 'sources.build',
      dependencies: ['//package/a/inner:build',],
    },),
  ],
  [
    'package/a/ends',
    targetText({
      name: 'build',
      dependencies: [],
    },),
  ],
  [
    'package/a/opens',
    targetText({
      name: 'build',
      dependencies: [],
    },),
  ],
  [
    'package/a/routed',
    targetText({
      name: 'build',
      dependencies: [],
    },),
  ],
  [
    'package/a/engine',
    targetText({
      name: 'build',
      dependencies: [],
    },),
  ],
  [
    'package/a/inner',
    targetText({
      name: 'build',
      dependencies: [],
    },),
  ],
],);

/**
 What the made-up suites load.
 */
const SUITES = browserSuitesOf({
  testTexts: TEST_TEXTS,
  buildFiles: BUILD_FILES,
  tsconfigTexts: new Map([[
    'package/a/built',
    '{"include":["../../beside/core/src/index.ts"]}',
  ],],),
  rootBuildText: '',
  harness: HARNESS,
},);

/**
 A manifest graph in which `package/a/built` depends on `package/a/library`.
 */
const GRAPH = manifestGraphOf([
  {
    path: 'package/a/built/package.json',
    text: JSON.stringify({
      name: '@x/built',
      dependencies: { '@x/library': 'workspace:*', },
    },),
  },
  {
    path: 'package/a/library/package.json',
    text: JSON.stringify({ name: '@x/library', },),
  },
],);

/**
 A commit a range starts at.
 */
const BASE = 'a'.repeat(40,);

/**
 A commit a range ends at.
 */
const HEAD = 'b'.repeat(40,);

/**
 The plan's decision for a push to main that changed some paths.

 @param paths - the changed paths

 @param state - the red state the record carries

 @returns the decision

 @example
 ```ts
 await decisionFor({ paths: ['package/a/library/src/x.ts'] });
 ```
 */
async function decisionFor({
  paths,
  state = 'state=0',
}: {
  readonly paths: readonly string[];
  readonly state?: string;
},) {
  return await decideBrowserTestsCheck({
    record: {
      kind: 'found',
      commit: BASE,
      state,
    },
    kind: 'push-main',
    requestChanged: {
      start: 'whole-tree',
      paths: new Set<string>(),
    },
    changedPathsFrom: async function changed(): Promise<ChangedPaths> {
      return {
        start: BASE,
        paths: new Set(paths,),
      };
    },
    graph: GRAPH,
    suites: SUITES,
    headCommit: HEAD,
    textAt: async function nothing(): Promise<string> {
      return '';
    },
  },);
}

/**
 A stand-in for Git over one committed tree: it lists the tree and answers a batch read of its files, and answers
 everything else as Git does a read that finds nothing.

 @param files - each file's text, by its path

 @returns the runner

 @example
 ```ts
 committedTreeRunnerOf({ files: new Map([['package/a/x/BUILD', '']]) });
 ```
 */
function committedTreeRunnerOf({ files, }: { readonly files: ReadonlyMap<string, string>; },) {
  return async function answer({
    args,
    input = '',
  }: {
    readonly args: readonly string[];
    readonly input?: string;
  },) {
    if (args[0] === 'ls-tree') return {
      code: 0,
      stdout: [...files.keys(),].map(function record(path: string,): string {
        return `${path}\0`;
      },)
        .join('',),
      stderr: '',
    };
    if (args[0] === 'cat-file') return {
      code: 0,
      stdout: input.split('\n',)
        .filter(function isName(name: string,): boolean {
          return name !== '';
        },)
        .map(function blobOf(name: string,): string {
          /**
           The file's text, for a name of the form `<commit>:<path>`.
           */
          const text = files.get(name.slice(name.indexOf(':',) + 1,),);
          return text === undefined ? `${name} missing\n` : `${HEAD} blob ${String(text.length,)}\n${text}\n`;
        },)
        .join('',),
      stderr: '',
    };
    return {
      code: 1,
      stdout: '',
      stderr: '',
    };
  };
}

//endregion A made-up repository

//region A real run's output

/**
 What a run of `//:test.browser -- --reporter=list --retries=0` printed on 2026-12-24 with Playwright 1.66.1 in the
 repository's image, over one file with a failing and a skipped case planted in it, cut after the first failure's detail
 and resumed at the summary.
 */
const CAPTURED_OUTPUT = [
  'Running 15 tests using 4 workers',
  '',
  '  ✓   1 [chromium] › package/test-harness/core/src/text-contrast-fixture-for-browser-tests.browser.test.ts:11:1 › reads black on white and white on black, and says which side is darker (1.8s)',
  '  -   5 [chromium] › package/test-harness/core/src/text-contrast-fixture-for-browser-tests.browser.test.ts:61:8 › temporary capture group (scratch) › TEMPORARY skipped (capture)',
  '  ✓   3 [chromium] › package/test-harness/core/src/text-contrast-fixture-for-browser-tests.browser.test.ts:44:1 › refuses to judge text with nothing opaque behind it (1.8s)',
  '  ✓   2 [chromium] › package/test-harness/core/src/text-contrast-fixture-for-browser-tests.browser.test.ts:24:1 › finds the background outside a shadow root and behind a slot, and mixes a translucent layer (1.8s)',
  '  ✘   4 [chromium] › package/test-harness/core/src/text-contrast-fixture-for-browser-tests.browser.test.ts:57:3 › temporary capture group (scratch) › TEMPORARY fails to capture the output (1 of 1) (1.7s)',
  '  ✓   6 [firefox] › package/test-harness/core/src/text-contrast-fixture-for-browser-tests.browser.test.ts:11:1 › reads black on white and white on black, and says which side is darker (3.5s)',
  '  -  10 [firefox] › package/test-harness/core/src/text-contrast-fixture-for-browser-tests.browser.test.ts:61:8 › temporary capture group (scratch) › TEMPORARY skipped (capture)',
  '  ✓   9 [firefox] › package/test-harness/core/src/text-contrast-fixture-for-browser-tests.browser.test.ts:44:1 › refuses to judge text with nothing opaque behind it (1.5s)',
  '  ✓   7 [firefox] › package/test-harness/core/src/text-contrast-fixture-for-browser-tests.browser.test.ts:24:1 › finds the background outside a shadow root and behind a slot, and mixes a translucent layer (1.6s)',
  '  ✘   8 [firefox] › package/test-harness/core/src/text-contrast-fixture-for-browser-tests.browser.test.ts:57:3 › temporary capture group (scratch) › TEMPORARY fails to capture the output (1 of 1) (4.1s)',
  '  ✓  13 [webkit] › package/test-harness/core/src/text-contrast-fixture-for-browser-tests.browser.test.ts:44:1 › refuses to judge text with nothing opaque behind it (5.6s)',
  '  -  15 [webkit] › package/test-harness/core/src/text-contrast-fixture-for-browser-tests.browser.test.ts:61:8 › temporary capture group (scratch) › TEMPORARY skipped (capture)',
  '  ✓  12 [webkit] › package/test-harness/core/src/text-contrast-fixture-for-browser-tests.browser.test.ts:11:1 › reads black on white and white on black, and says which side is darker (5.7s)',
  '  ✓  14 [webkit] › package/test-harness/core/src/text-contrast-fixture-for-browser-tests.browser.test.ts:24:1 › finds the background outside a shadow root and behind a slot, and mixes a translucent layer (5.7s)',
  '  ✘  11 [webkit] › package/test-harness/core/src/text-contrast-fixture-for-browser-tests.browser.test.ts:57:3 › temporary capture group (scratch) › TEMPORARY fails to capture the output (1 of 1) (5.6s)',
  '',
  '',
  '  1) [chromium] › package/test-harness/core/src/text-contrast-fixture-for-browser-tests.browser.test.ts:57:3 › temporary capture group (scratch) › TEMPORARY fails to capture the output (1 of 1) ',
  '',
  '    Error: expect(received).toBe(expected) // Object.is equality',
  '',
  '    Expected: 2',
  '    Received: 1',
  '',
  '      57 |   test(\'TEMPORARY fails to capture the output (1 of 1)\', async ({ page, },) => {',
  '      58 |     await page.setContent(\'<!doctype html><body>x\',);',
  '    > 59 |     expect(1,).toBe(2,);',
  '         |                ^',
  '      60 |   },);',
  '      61 |   test.skip(\'TEMPORARY skipped (capture)\', async () => {},);',
  '      62 | },);',
  '        at /work/package/test-harness/core/src/text-contrast-fixture-for-browser-tests.browser.test.ts:59:16',
  '',
  '',
  '  3 failed',
  '    [chromium] › package/test-harness/core/src/text-contrast-fixture-for-browser-tests.browser.test.ts:57:3 › temporary capture group (scratch) › TEMPORARY fails to capture the output (1 of 1) ',
  '    [firefox] › package/test-harness/core/src/text-contrast-fixture-for-browser-tests.browser.test.ts:57:3 › temporary capture group (scratch) › TEMPORARY fails to capture the output (1 of 1) ',
  '    [webkit] › package/test-harness/core/src/text-contrast-fixture-for-browser-tests.browser.test.ts:57:3 › temporary capture group (scratch) › TEMPORARY fails to capture the output (1 of 1) ',
  '  3 skipped',
  '  9 passed (2.3m)',
].join('\n',);

/**
 The file that run was given.
 */
const CAPTURED_FILE = 'package/test-harness/core/src/text-contrast-fixture-for-browser-tests.browser.test.ts';

/**
 A run's output in which one case of one file passed in each browser, in the captured run's line shapes.

 @param projects - the browsers listed

 @param file - the file listed

 @returns the output

 @example
 ```ts
 passingOutputOf({ projects: ['chromium'], file: 'package/a/x/src/y.browser.test.ts' });
 ```
 */
function passingOutputOf({
  projects,
  file = CAPTURED_FILE,
}: {
  readonly projects: readonly string[];
  readonly file?: string;
},): string {
  return [
    ...projects.map(function lineOf(
      project: string,
      at: number,
    ): string {
      return `  ✓  ${String(at + 1,)} [${project}] › ${file}:11:1 › reads black on white (1.8s)`;
    },),
    '',
    `  ${String(projects.length,)} passed (3.0s)`,
  ].join('\n',);
}

/**
 Why a run of the captured file with this status and output is red.

 @param output - what it printed

 @param status - its exit status

 @returns the reason, empty for a pass

 @example
 ```ts
 reasonOf({ output: passingOutputOf({ projects: BROWSER_TEST_KIND.projects }) });
 ```
 */
function reasonOf({
  output,
  status = 0,
  projects = BROWSER_TEST_KIND.projects,
}: {
  readonly output: string;
  readonly status?: number;
  readonly projects?: readonly string[];
},): string {
  return browserRunRedReasonOf({
    run: {
      status,
      output,
    },
    report: browserRunReportOf({ output, },),
    files: [CAPTURED_FILE,],
    projects,
  },);
}

//endregion A real run's output

//region Running the packages of a shard

/**
 What a run of one shard with stand-in tools did.

 @param suites - each package's test files and page folders

 @param failing - the task or folder whose build or run fails

 @returns what was done, in order, and what became of each package

 @example
 ```ts
 await shardRunOf({ suites: { 'package/a/built': { files: ['x'], pageFolders: [] } }, failing: '' });
 ```
 */
async function shardRunOf({
  suites,
  failing,
}: {
  readonly suites: Readonly<Record<string, {
    readonly files: readonly string[];
    readonly pageFolders: readonly string[];
  }>>;
  readonly failing: string;
},) {
  /**
   Every step taken, in order.
   */
  const done: string[] = [];
  /**
   Every line the step printed on standard error.
   */
  const errors: string[] = [];
  /**
   What became of each package.
   */
  const outcomes = await testBrowserSuites({
    folders: Object.keys(suites,),
    cwd: '/nowhere',
    suiteOf: async function suite({ folder, }: { readonly folder: string; },) {
      return suites[folder] ?? {
        files: [],
        pageFolders: [],
      };
    },
    needsOf: async function needs({ folder, }: { readonly folder: string; },): Promise<PackageNeeds> {
      return {
        ownOutput: false,
        generatedSource: false,
        dependencyFolders: folder === 'package/a/built' ? ['package/a/library',] : [],
      };
    },
    runBuild: async function build({ folder, }: { readonly folder: string; },) {
      done.push(`build ${folder}`,);
      return {
        status: folder === failing ? 1 : 0,
        stdout: folder === failing ? 'Error: the build broke\n' : '',
      };
    },
    targetsOf: async function targets({ folder, }: { readonly folder: string; },) {
      return new Map((folder === 'package/a/bundled' ? ['bundle.page',] : ['build',]).map(function target(name: string,) {
        return [
          name,
          {
            kind: 'adhoc_tool',
            dependencies: [],
            inputs: [],
            runnable: '',
            args: [],
            text: '',
            runsCompilerWrapper: false,
            invokes: [],
            programs: [],
          },
        ] as const;
      },),);
    },
    runNeeded: async function needed({ step, }: { readonly step: { readonly target: string; }; },): Promise<PackageTestRun> {
      done.push(`task ${step.target}`,);
      return {
        status: 0,
        output: '',
      };
    },
    runTests: async function tests({
      kind,
      files,
    }: {
      readonly kind: { readonly task: string; readonly projects: readonly string[]; };
      readonly files: readonly string[];
    },): Promise<PackageTestRun> {
      done.push(`${kind.task} ${files.join(' ',)}`,);
      return files.includes(failing,)
        ? {
          status: 1,
          output: CAPTURED_OUTPUT,
        }
        : {
          status: 0,
          output: passingOutputOf({
            projects: kind.projects,
            file: files[0] ?? '',
          },),
        };
    },
    print: function quiet(): void {
      // The lines of a passing package are not asserted here.
    },
    printError: function collect(line: string,): void {
      errors.push(line,);
    },
  },);
  return {
    done,
    errors,
    outcomes,
  };
}

//endregion Running the packages of a shard

await describe({
  name: '',
  children: [
    describe({
      name: 'what a suite loads',
      children: [
        it({
          name: 'gives a suite that opens the harness page the packages the page imports, and no other suite',
          fn: async () => {
            expect(pageFoldersOf({
              sources: ["await page.goto('/',);",],
              harness: HARNESS,
            },),).toEqual(['package/a/page-part',],);
            expect(pageFoldersOf({
              sources: ["await page.goto('/test-harness.html');",],
              harness: HARNESS,
            },),).toEqual(['package/a/page-part',],);
            expect(pageFoldersOf({
              sources: ["await page.goto('/sinon-fixture',);",],
              harness: HARNESS,
            },),).toEqual([],);
          },
        },),
        it({
          name: 'gives a suite that names a route the package that route serves',
          fn: async () => {
            expect(pageFoldersOf({
              sources: ["await import('/dist/module-own/x.js',);",],
              harness: HARNESS,
            },),).toEqual(['package/a/own-route',],);
          },
        },),
        it({
          name: 'reads no route from a tree without a route table, and refuses a table it cannot use',
          fn: async () => {
            expect(harnessRoutesOf('',),).toEqual([],);
            expect(function reading() {
              return harnessRoutesOf('"text"',);
            },).toThrow('is not a table',);
            expect(function reading() {
              return harnessRoutesOf('{"/dist/x/":"elsewhere/dist/"}',);
            },).toThrow('outside every package',);
          },
        },),
        it({
          name: 'holds every package with a test file of either kind, with what its build and bundle targets run first and what its tsconfig names',
          fn: async () => {
            expect([...SUITES.tested
              .keys(),],).toEqual([
                'package/a/built',
                'package/a/bundled',
                'package/a/ends',
                'package/a/opens',
                'package/a/routed',
              ],);
            expect(SUITES.tested
              .get('package/a/bundled',)
              ?.taskDependencyFolders,).toEqual([
                'package/a/engine',
                'package/a/inner',
              ],);
            expect(SUITES.tested
              .get('package/a/opens',)
              ?.taskDependencyFolders,).toEqual(['package/a/page-part',],);
            expect(SUITES.tested
              .get('package/a/built',)
              ?.tsconfigFolders,).toEqual(['package/beside/core',],);
          },
        },),
        it({
          name: 'reads this checkout: the logger suites get the two packages the harness page imports',
          fn: async () => {
            /**
             The logger package's suite as the job reads it.
             */
            const suite = await browserSuiteOf({
              folder: 'package/logger/core',
              cwd: REPOSITORY_ROOT,
            },);
            expect(suite.files
              .length,).toBeGreaterThan(0,);
            expect(suite.pageFolders,).toEqual([
              'package/fs-path/core',
              'package/logger/core',
            ],);
          },
        },),
        it({
          name: 'reads this checkout: a package that holds end-to-end tests alone is a suite, with its files found by their names',
          fn: async () => {
            /**
             The DOM package's suite as the job reads it.
             */
            const suite = await browserSuiteOf({
              folder: 'package/dom/core',
              cwd: REPOSITORY_ROOT,
            },);
            expect(suite.files,).toContain('package/dom/core/src/prompt.e2e.test.ts',);
            expect(suite.files
              .every(function isEndToEnd(file: string,): boolean {
                return file.endsWith(END_TO_END_TEST_KIND.suffix,);
              },),).toBe(true,);
            expect(suite.pageFolders,).toEqual([],);
          },
        },),
        it({
          name: 'finds in the commit under test the suite of a package that holds end-to-end tests alone, which the check chooser selects from',
          fn: async () => {
            /**
             What the check chooser reads of a commit that holds the made-up package with end-to-end tests alone.
             */
            const inputs = await packageInputsOf({
              commit: HEAD,
              runner: committedTreeRunnerOf({ files: new Map([
                [
                  'package/a/ends/BUILD',
                  targetText({
                    name: 'build',
                    dependencies: [],
                  },),
                ],
                [
                  'package/a/ends/src/x.e2e.test.ts',
                  'await page.goto(HARNESS_FILE_URL,);',
                ],
              ],), },),
              namedChecks: '',
              manifests: [],
            },);
            expect([...inputs.browserSuites
              .tested
              .keys(),],).toEqual(['package/a/ends',],);
          },
        },),
        it({
          name: 'agrees with the list the npm publish builds before the browser tests of a package',
          fn: async () => {
            expect(pageFoldersOf({
              sources: ["await page.goto('/',);",],
              harness: {
                page: textOf('playwright/test-harness.html',),
                routes: textOf('playwright/harness-routes.json',),
              },
            },),).toEqual([...HARNESS_PAGE_PACKAGES,].toSorted(),);
          },
        },),
        it({
          name: 'names for each kind of file the suffix and the browsers its configuration runs, and the root task that runs it',
          fn: async () => {
            for (const kind of PLAYWRIGHT_TEST_KINDS) {
              /**
               The configuration's own text.
               */
              const config = textOf(kind.config,);
              expect(config,).toContain(`suffix: '${kind.suffix}'`,);
              /**
               The names of its projects.
               */
              const names = config.slice(config.indexOf('projects:',),)
                .split('\n',)
                .filter(function namesOne(line: string,): boolean {
                  return line.trim()
                    .startsWith("name: '",);
                },)
                .map(function nameOf(line: string,): string {
                  return line.split("'",)[1] ?? '';
                },);
              expect(names,).toEqual([...kind.projects,],);
              expect(rootTaskScriptOf({ task: kind.task, },),).toContain(`runPlaywright('${kind.config}')`,);
            }
          },
        },),
        it({
          name: 'splits the files of a suite by their names into one run a kind, and leaves out a kind it holds no file of',
          fn: async () => {
            /**
             The runs of a suite that holds one file of each kind, named in the other order.
             */
            const both = playwrightTestRunsOf({ files: [
              'package/a/x/src/y.e2e.test.ts',
              'package/a/x/src/y.browser.test.ts',
            ], },);
            expect(both.map(function filesOf(run: { readonly files: readonly string[]; },): readonly string[] {
              return run.files;
            },),).toEqual([
              ['package/a/x/src/y.browser.test.ts',],
              ['package/a/x/src/y.e2e.test.ts',],
            ],);
            expect(playwrightTestRunsOf({ files: ['package/a/x/src/y.e2e.test.ts',], },),).toHaveLength(1,);
            expect(playwrightTestRunsOf({ files: [], },),).toEqual([],);
          },
        },),
      ],
    },),
    describe({
      name: 'which suites a push selects',
      children: [
        it({
          name: 'selects the suite of a changed package, and a suite that depends on a changed one',
          fn: async () => {
            expect((await decisionFor({ paths: ['package/a/opens/src/page.ts',], },)).packages,)
              .toBe('package/a/opens',);
            expect((await decisionFor({ paths: ['package/a/library/src/index.ts',], },)).packages,)
              .toBe('package/a/built',);
          },
        },),
        it({
          name: 'selects the suites whose pages load a changed package the manifests do not name',
          fn: async () => {
            expect((await decisionFor({ paths: ['package/a/page-part/src/index.ts',], },)).packages,)
              .toBe('package/a/opens',);
            expect((await decisionFor({ paths: ['package/a/engine/src/index.ts',], },)).packages,)
              .toBe('package/a/bundled',);
          },
        },),
        it({
          name: 'tries one suite of each kind, the earlier folder at equal measured time, when a program the job runs changed',
          fn: async () => {
            /**
             The changed program the job runs.
             */
            const program = 'package/monorepo-task/core-exec/src/ci-push-checks-browser-tests-changed.ts';
            /**
             The check's answer when the plan read the job's files.
             */
            const decision = await decideBrowserTestsCheck({
              record: {
                kind: 'found',
                commit: BASE,
                state: 'state=0',
              },
              kind: 'push-main',
              requestChanged: {
                start: 'whole-tree',
                paths: new Set<string>(),
              },
              changedPathsFrom: async function changed(): Promise<ChangedPaths> {
                return {
                  start: BASE,
                  paths: new Set([program,],),
                };
              },
              graph: GRAPH,
              suites: SUITES,
              headCommit: HEAD,
              textAt: async function nothing(): Promise<string> {
                return '';
              },
              jobFilesFrom: async function jobFiles(): Promise<readonly string[]> {
                return [program,];
              },
            },);
            expect(decision.run,).toBe(true,);
            expect(decision.packages,).toBe('package/a/built package/a/ends',);
            expect(decision.reason,).toContain('a program that runs the browser tests changed:',);
            expect(decision.reason,).toContain(program,);
            expect(decision.reason,).toContain('the sample adds 2 package(s)',);
          },
        },),
        it({
          name: 'selects every suite on a change to the harness server, its page or its routes',
          fn: async () => {
            for (const path of [
              'playwright/serve.ts',
              'playwright/test-harness.html',
              'playwright/harness-routes.json',
              'playwright.Dockerfile',
              'playwright.browser.config.ts',
              'playwright.e2e.config.ts',
              'package/monorepo-task/core-exec/src/ci-push-checks-browser-tests-run.ts',
              'package/container-limit/core/src/index.ts',
              'package/test-harness/core-matrix/src/pnpm-store-mount.ts',
            ]) {
              // oxlint-disable-next-line eslint/no-await-in-loop -- one case of the same decision at a time.
              expect((await decisionFor({ paths: [path,], },)).packages
                .split(' ',)
                .length,).toBe(SUITES.tested
                  .size,);
            }
          },
        },),
        it({
          name: 'does not run for a change no suite loads, and keeps a red package until it passes',
          fn: async () => {
            expect((await decisionFor({ paths: ['package/unrelated/core/src/index.ts',], },)).run,).toBe(false,);
            expect((await decisionFor({
              paths: ['package/unrelated/core/src/index.ts',],
              state: 'state=1:package/a/opens',
            },)).packages,).toBe('package/a/opens',);
          },
        },),
        it({
          name: 'fails without running anything when the record store cannot be read',
          fn: async () => {
            /**
             The decision for a store that could not be read.
             */
            const decision = await decideBrowserTestsCheck({
              record: {
                kind: 'unreadable',
                message: 'no answer',
              },
              kind: 'push-main',
              requestChanged: {
                start: 'whole-tree',
                paths: new Set<string>(),
              },
              changedPathsFrom: async function changed(): Promise<ChangedPaths> {
                return {
                  start: BASE,
                  paths: new Set<string>(),
                };
              },
              graph: GRAPH,
              suites: SUITES,
              headCommit: HEAD,
              textAt: async function nothing(): Promise<string> {
                return '';
              },
            },);
            expect([
              decision.run,
              decision.fail,
            ],).toEqual([
              false,
              true,
            ],);
          },
        },),
        it({
          name: 'fails a manual run that names a package with no browser test, by its folder',
          fn: async () => {
            let caught: unknown;
            try {
              await planOf({
                kind: 'dispatch',
                headCommit: HEAD,
                baseCommit: '',
                dayStart: '',
                checks: CHECK_CATALOGUE,
                graph: GRAPH,
                cargoFolders: new Set<string>(),
                recordOf: function absent() {
                  return { kind: 'absent', } as const;
                },
                changedPathsFrom: async function changed(): Promise<ChangedPaths> {
                  return {
                    start: BASE,
                    paths: new Set<string>(),
                  };
                },
                browserSuites: SUITES,
                namedChecks: [BROWSER_TESTS_CHECK_ID,],
                namedPackages: ['package/a/library',],
              },);
            }
            catch (error) {
              caught = error;
            }
            expect(String(caught,),).toContain('none of the named checks can check: package/a/library.',);
          },
        },),
        it({
          name: 'looks only at the packages a manual run names, in one shard, and records nothing',
          fn: async () => {
            /**
             The plan of a manual run that names two packages.
             */
            const decisions = await planOf({
              kind: 'dispatch',
              headCommit: HEAD,
              baseCommit: '',
              dayStart: '',
              checks: CHECK_CATALOGUE,
              graph: GRAPH,
              cargoFolders: new Set<string>(),
              recordOf: function absent() {
                return { kind: 'absent', } as const;
              },
              changedPathsFrom: async function changed(): Promise<ChangedPaths> {
                return {
                  start: BASE,
                  paths: new Set<string>(),
                };
              },
              browserSuites: SUITES,
              namedChecks: [BROWSER_TESTS_CHECK_ID,],
              namedPackages: [
                'package/a/opens',
                'package/a/built',
              ],
            },);
            /**
             The browser tests check's own decision.
             */
            const decision = decisions.find(function isIt(candidate: CheckDecision,): boolean {
              return candidate.id === BROWSER_TESTS_CHECK_ID;
            },);
            expect(decision?.packages,).toBe('package/a/built package/a/opens',);
            expect(decision?.record,).toBe('never',);
            expect(decision?.matrix,).toBe('[{"shard":1,"shards":1}]',);
          },
        },),
      ],
    },),
    describe({
      name: 'judging a run',
      children: [
        it({
          name: 'reads the failed tests, the files, the browsers and the passed count of a real run',
          fn: async () => {
            /**
             What the captured run says.
             */
            const report = browserRunReportOf({ output: CAPTURED_OUTPUT, },);
            expect([...report.projects,].toSorted(),).toEqual([...BROWSER_TEST_KIND.projects,].toSorted(),);
            expect([...report.files,],).toEqual([CAPTURED_FILE,],);
            expect(report.passed,).toBe(report.projects
              .size
              * report.failed
                .length,);
            expect(report.failed,).toHaveLength(BROWSER_TEST_KIND.projects.length,);
            expect(report.failed[1],).toBe(
              `[firefox] › ${CAPTURED_FILE}:57:3 › temporary capture group (scratch) › TEMPORARY fails to capture the output (1 of 1)`,
            );
          },
        },),
        it({
          name: 'passes a run whose files ran in every browser with a test passed and none failed',
          fn: async () => {
            expect(reasonOf({ output: passingOutputOf({ projects: BROWSER_TEST_KIND.projects, },), },),).toBe('',);
          },
        },),
        it({
          name: 'reads a failed test before the exit status, and names the status of a run with no failed test',
          fn: async () => {
            expect(reasonOf({
              output: CAPTURED_OUTPUT,
              status: 1,
            },),).toBe(`${String(BROWSER_TEST_KIND.projects.length,)} browser test(s) failed`,);
            expect(reasonOf({
              output: 'Error: Cannot find module\n',
              status: 1,
            },),).toBe('its browser test run ended with exit status 1',);
          },
        },),
        it({
          name: 'refuses a run that ran no target, listed no test of a file or of a browser, or passed none',
          fn: async () => {
            expect(reasonOf({ output: 'No codegen files/targets matched\n', },),)
              .toBe('its browser test run ran no target',);
            expect(reasonOf({ output: '  1 passed (1s)\n', },),)
              .toContain(`listed no test of ${CAPTURED_FILE}`,);
            expect(reasonOf({ output: passingOutputOf({ projects: ['chromium', 'firefox',], },), },),)
              .toBe('its browser test run listed no test in webkit',);
            /**
             A run whose tests were all skipped.
             */
            const skipped = passingOutputOf({ projects: BROWSER_TEST_KIND.projects, },)
              .replaceAll(
              '✓',
              '-',
              )
              .replace(
              `${String(BROWSER_TEST_KIND.projects.length,)} passed (3.0s)`,
              `${String(BROWSER_TEST_KIND.projects.length,)} skipped`,
              );
            expect(reasonOf({ output: skipped, },),).toBe('its browser test run passed no test',);
          },
        },),
        it({
          name: 'says a stopped run was stopped',
          fn: async () => {
            expect(browserRunRedReasonOf({
              run: {
                status: 1,
                output: '',
                stoppedAfterMilliseconds: 2_000,
              },
              report: browserRunReportOf({ output: '', },),
              files: [CAPTURED_FILE,],
              projects: BROWSER_TEST_KIND.projects,
            },),).toBe('its browser tests were stopped after running for 2 s',);
          },
        },),
      ],
    },),
    describe({
      name: 'running the packages of a shard',
      children: [
        it({
          name: 'builds what the pages load and what the package imports before the package, then its bundles, then runs its files',
          fn: async () => {
            /**
             The run of a suite with a page package and an imported package, and of one with a bundle.
             */
            const {
              done,
              outcomes,
            } = await shardRunOf({
              suites: {
                'package/a/built': {
                  files: ['package/a/built/src/page.browser.test.ts',],
                  pageFolders: ['package/a/page-part',],
                },
                'package/a/bundled': {
                  files: ['package/a/bundled/src/x.browser.test.ts',],
                  pageFolders: [],
                },
              },
              failing: '',
            },);
            expect(done,).toEqual([
              'build package/a/page-part',
              'build package/a/library',
              'build package/a/built',
              '//:test.browser package/a/built/src/page.browser.test.ts',
              'task //package/a/bundled:bundle:page',
              '//:test.browser package/a/bundled/src/x.browser.test.ts',
            ],);
            expect(outcomes.map(function verdictOf(outcome,): string {
              return outcome.verdict;
            },),).toEqual([
              'passed',
              'passed',
            ],);
          },
        },),
        it({
          name: 'builds a package the pages load once, also when the package under test imports its built output',
          fn: async () => {
            /**
             The run of a suite whose pages load the package it imports.
             */
            const { done, } = await shardRunOf({
              suites: {
                'package/a/built': {
                  files: ['package/a/built/src/page.browser.test.ts',],
                  pageFolders: ['package/a/library',],
                },
              },
              failing: '',
            },);
            expect(done,).toEqual([
              'build package/a/library',
              'build package/a/built',
              '//:test.browser package/a/built/src/page.browser.test.ts',
            ],);
          },
        },),
        it({
          name: 'names the package and each failed test in its error line, and keeps the command that runs its files again',
          fn: async () => {
            /**
             The run of one suite whose tests fail.
             */
            const {
              errors,
              outcomes,
            } = await shardRunOf({
              suites: {
                'package/a/opens': {
                  files: [CAPTURED_FILE,],
                  pageFolders: [],
                },
              },
              failing: CAPTURED_FILE,
            },);
            expect(errors.join('\n',),).toContain('::error::package/a/opens is red: 3 browser test(s) failed: [chromium]',);
            expect(errors.join('\n',),).toContain('TEMPORARY fails to capture the output',);
            expect(outcomes[0]?.redTasks,).toEqual([`//:test.browser -- ${CAPTURED_FILE}`,],);
            expect(packageTestsOutputLinesOf({
              outcomes,
              shardToken: '',
            },),).toEqual([
              'record-state=state=1:package/a/opens',
              `repeat=${JSON.stringify([`pants --no-pantsd run //:test.browser -- ${CAPTURED_FILE}`,],)}`,
            ],);
          },
        },),
        it({
          name: 'runs no test after a build that failed, names that build, and goes on with the next package',
          fn: async () => {
            /**
             The run of two suites, the first of which imports a package whose build fails.
             */
            const {
              done,
              outcomes,
            } = await shardRunOf({
              suites: {
                'package/a/built': {
                  files: ['package/a/built/src/page.browser.test.ts',],
                  pageFolders: [],
                },
                'package/a/opens': {
                  files: ['package/a/opens/src/page.browser.test.ts',],
                  pageFolders: [],
                },
              },
              failing: 'package/a/library',
            },);
            expect(done,).toEqual([
              'build package/a/library',
              'build package/a/opens',
              '//:test.browser package/a/opens/src/page.browser.test.ts',
            ],);
            expect(outcomes[0]?.redTasks,).toEqual(['//package/a/library:build',],);
            expect(outcomes[1]?.verdict,).toBe('passed',);
          },
        },),
        it({
          name: 'is red for a selected package that holds no test file of either kind',
          fn: async () => {
            /**
             The run of a package with no browser test.
             */
            const { outcomes, } = await shardRunOf({
              suites: {
                'package/a/gone': {
                  files: [],
                  pageFolders: [],
                },
              },
              failing: '',
            },);
            expect(outcomes[0]?.verdict,).toBe('failed',);
            expect(outcomes[0]?.reason,).toContain('holds no *.browser.test.ts or *.e2e.test.ts file',);
          },
        },),
        it({
          name: 'judges an end-to-end run by the two browsers of its configuration, which would not do for a browser run',
          fn: async () => {
            /**
             What a passing run of one file in the end-to-end browsers prints.
             */
            const output = passingOutputOf({ projects: END_TO_END_TEST_KIND.projects, },);
            expect(reasonOf({
              output,
              projects: END_TO_END_TEST_KIND.projects,
            },),).toBe('',);
            expect(reasonOf({ output, },),).toBe('its browser test run listed no test in webkit',);
          },
        },),
        it({
          name: 'runs the browser files and the end-to-end files of one package each through their own task, after one build',
          fn: async () => {
            /**
             The package's browser test file.
             */
            const browserFile = 'package/a/built/src/page.browser.test.ts';
            /**
             The package's end-to-end test file.
             */
            const endFile = 'package/a/built/src/page.e2e.test.ts';
            /**
             The run of a suite that holds both and passes.
             */
            const {
              done,
              outcomes,
            } = await shardRunOf({
              suites: {
                'package/a/built': {
                  files: [
                    browserFile,
                    endFile,
                  ],
                  pageFolders: [],
                },
              },
              failing: '',
            },);
            expect(done,).toEqual([
              'build package/a/library',
              'build package/a/built',
              `//:test.browser ${browserFile}`,
              `//:test.e2e ${endFile}`,
            ],);
            expect(outcomes[0]?.verdict,).toBe('passed',);
          },
        },),
        it({
          name: 'names the task of the run that failed, and runs the other kind\'s files all the same',
          fn: async () => {
            /**
             The end-to-end file that fails.
             */
            const endFile = 'package/a/opens/src/page.e2e.test.ts';
            /**
             The package's browser test file, which passes.
             */
            const browserFile = 'package/a/opens/src/page.browser.test.ts';
            /**
             The run of the suite.
             */
            const {
              done,
              outcomes,
            } = await shardRunOf({
              suites: {
                'package/a/opens': {
                  files: [
                    browserFile,
                    endFile,
                  ],
                  pageFolders: [],
                },
              },
              failing: endFile,
            },);
            expect(done.slice(-2,),).toEqual([
              `//:test.browser ${browserFile}`,
              `//:test.e2e ${endFile}`,
            ],);
            expect(outcomes[0]?.verdict,).toBe('failed',);
            expect(outcomes[0]?.redTasks,).toEqual([`//:test.e2e -- ${endFile}`,],);
          },
        },),
        it({
          name: 'writes the task line that runs some files with what Playwright is told first',
          fn: async () => {
            expect(browserTestWordsOf({
              task: BROWSER_TEST_KIND.task,
              files: ['package/a/x/src/y.browser.test.ts',],
              flags: ['--retries=0',],
            },),).toEqual([
              '//:test.browser',
              '--',
              '--retries=0',
              'package/a/x/src/y.browser.test.ts',
            ],);
          },
        },),
      ],
    },),
    describe({
      name: 'sharding',
      children: [
        it({
          name: 'starts no more shards than packages, and gives every package to exactly one shard',
          fn: async () => {
            /**
             More unmeasured suites than one shard's time holds.
             */
            const folders = Array.from(
              { length: 2 * Math.ceil(BROWSER_TESTS_SHARD_TARGET_MILLISECONDS / DEFAULT_BROWSER_SUITE_MILLISECONDS,), },
              function folderAt(
                _value: unknown,
                at: number,
              ): string {
                return `package/a/s${String(at,)}`;
              },
            );
            /**
             The plan's package list.
             */
            const packages = folders.join(' ',);
            /**
             How many shards it needs.
             */
            const shards = browserTestsShardCountOf({ packages, },);
            expect(shards,).toBeGreaterThan(1,);
            /**
             The matrix the workflow reads.
             */
            const matrix: unknown = JSON.parse(browserTestsShardMatrixOf({ packages, },),);
            expect(matrix,).toHaveLength(shards,);
            /**
             Every folder any shard takes.
             */
            const taken = Array.from(
              { length: shards, },
              function shardAt(
                _value: unknown,
                at: number,
              ): readonly string[] {
                return browserTestsShardFoldersOf({
                  packages,
                  shard: {
                    index: at + 1,
                    total: shards,
                  },
                },);
              },
            )
              .flat();
            expect(taken.toSorted(),).toEqual(folders.toSorted(),);
            expect(browserTestsShardCountOf({ packages: 'package/a/s0', },),).toBe(1,);
          },
        },),
      ],
    },),
  ],
},);
