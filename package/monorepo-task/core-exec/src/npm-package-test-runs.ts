/**
 Which tasks test an npm package before it is published: every test target its `BUILD` files declare, and the browser and
 end-to-end test files its folders hold, which the root tasks run.

 This module only decides; `test-packed-npm-package.ts` asks Pants for the targets, finds the files and runs the tasks.
 A test target is one named `test` or `fuzz`, alone or followed by a dot, in the package's folder or a sidecar's
 (`<name>.fuzz`, `<name>.conformance`), so a new one is run without anyone adding it here.

 Imports nothing.

 @module
 */

//region Target names

/**
 The first word of a target name that tests something.
 */
const TEST_TARGET_WORDS: readonly string[] = [
  'test',
  'fuzz',
];

/**
 The first word of a target that builds what a sidecar's browser tests load.
 */
const BUNDLE_TARGET_WORD = 'bundle';

/**
 What separates the words of a target name.
 */
const WORD_SEPARATOR = '.';

/**
 How long the fuzz campaign runs each property file, the budget `.github/workflows/push-checks.yml` gives its fuzz smoke.
 */
export const FUZZ_SMOKE_BUDGET_MILLISECONDS = 3_000;

/**
 The packages whose built files `playwright/test-harness.html` imports. A browser test loads that page, and the page
 loads none of them until it can load all of them.
 */
export const HARNESS_PAGE_PACKAGES: readonly string[] = [
  'package/logger/core',
  'package/fs-path/core',
];

/**
 One target Pants listed.
 */
export type ListedTarget = {
  /**
   Address such as `package/logger/core:test.unit`.
   */
  readonly address: string;
  /**
   Target type, `adhoc_tool` or `run_shell_command`.
   */
  readonly target_type: string;
};

/**
 The name part of a target address.

 @param address - Address such as `package/a/b:test.unit`

 @returns What follows the colon

 @example
 ```ts
 targetNameOf('package/a/b:test.unit'); // 'test.unit'
 ```
 */
function targetNameOf(address: string,): string {
  return address.slice(address.indexOf(':',) + 1,);
}

/**
 Whether a target name starts with a word.

 @param name - Target name

 @param word - First word

 @returns True for the word alone or the word followed by a dot

 @example
 ```ts
 startsWithWord({ name: 'test.unit', word: 'test', }); // true
 ```
 */
function startsWithWord(
  {
    name,
    word,
  }: {
    readonly name: string;
    readonly word: string;
  },
): boolean {
  return (name === word) || name.startsWith(`${word}${WORD_SEPARATOR}`,);
}

/**
 Whether a target tests something.

 @param name - Target name, without its package

 @returns True for `test`, `test.*`, `fuzz` and `fuzz.*`

 @example
 ```ts
 isTestTargetName('test.burst-capacity'); // true
 isTestTargetName('buildAndTest'); // false
 ```
 */
export function isTestTargetName(name: string,): boolean {
  return TEST_TARGET_WORDS.some(function isFirstWord(word: string,): boolean {
    return startsWithWord({
      name,
      word,
    },);
  },);
}

//endregion Target names

//region The runs

/**
 Thrown when a package declares no test target, so nothing would stand between it and the publication.

 @example
 ```ts
 throw new NoDeclaredTestError('package/a/b');
 ```
 */
export class NoDeclaredTestError extends Error {
  /**
   Creates the error naming the folder.

   @param folder - Package folder
   */
  constructor(folder: string,) {
    super(`${folder}/BUILD and its sidecars declare no target named test, test.*, fuzz or fuzz.*, so nothing would test the package before it is published. Declare its tests in BUILD.`,);
    this.name = 'NoDeclaredTestError';
  }
}

/**
 The words of one task line: the task and what is forwarded to it.

 @param address - Target address

 @returns The line's words

 @example
 ```ts
 taskWordsOf('package/a/b.fuzz:fuzz'); // ['//package/a/b.fuzz:fuzz', '--', '--budget', '3000']
 ```
 */
function taskWordsOf(address: string,): readonly string[] {
  /**
   The task reference.
   */
  const task = `//${address}`;
  return targetNameOf(address,) === 'fuzz'
    ? [
      task,
      '--',
      '--budget',
      String(FUZZ_SMOKE_BUDGET_MILLISECONDS,),
    ]
    : [task,];
}

/**
 The task lines that test a package, in the order they run: its declared test targets; then, when its folders hold
 browser tests no declared target runs, the builds the harness page and the sidecars need and the root browser task over
 those files; then the root end-to-end task over end-to-end files, likewise.

 @param folder - Package folder such as `package/a/b`

 @param targets - Every runnable target of the package's folder and its sidecars'

 @param browserFiles - Every `*.browser.test.ts` of those folders, from the repository root

 @param e2eFiles - Every `*.e2e.test.ts` of those folders, from the repository root

 @returns One word list per task

 @throws {@link NoDeclaredTestError} When no target of the package or its sidecars is a test target

 @example
 ```ts
 const runs = testRunsOf({ folder: 'package/a/b', targets, browserFiles: [], e2eFiles: [], });
 ```
 */
export function testRunsOf(
  {
    folder,
    targets,
    browserFiles,
    e2eFiles,
  }: {
    readonly folder: string;
    readonly targets: readonly ListedTarget[];
    readonly browserFiles: readonly string[];
    readonly e2eFiles: readonly string[];
  },
): readonly (readonly string[])[] {
  /**
   Names of the declared targets.
   */
  const names = new Set(targets.map(function nameOf({ address, }: ListedTarget,): string {
    return targetNameOf(address,);
  },),);
  /**
   Declared targets that test something.
   */
  const declared = targets.filter(function tests({ address, }: ListedTarget,): boolean {
    return isTestTargetName(targetNameOf(address,),);
  },);
  if (declared.length === 0)
    throw new NoDeclaredTestError(folder,);
  /**
   The root browser task and what it needs, when a browser test file has no target of its own.
   */
  const browserRuns: readonly (readonly string[])[] = ((browserFiles.length === 0) || names.has('test.browser',))
    ? []
    : [
      ...HARNESS_PAGE_PACKAGES
        .filter(function isAnother(other: string,): boolean {
          return other !== folder;
        },)
        .map(function build(other: string,): readonly string[] {
          return [`//${other}:build`,];
        },),
      ...targets
        .filter(function bundles({ address, }: ListedTarget,): boolean {
          return startsWithWord({
            name: targetNameOf(address,),
            word: BUNDLE_TARGET_WORD,
          },);
        },)
        .map(function bundle({ address, }: ListedTarget,): readonly string[] {
          return [`//${address}`,];
        },),
      [
        '//:test.browser',
        '--',
        ...browserFiles,
      ],
    ];
  /**
   The root end-to-end task, when an end-to-end file has no target of its own.
   */
  const e2eRuns: readonly (readonly string[])[] = ((e2eFiles.length === 0) || names.has('test.e2e',))
    ? []
    : [[
      '//:test.e2e',
      '--',
      ...e2eFiles,
    ],];
  return [
    ...declared.map(function words({ address, }: ListedTarget,): readonly string[] {
      return taskWordsOf(address,);
    },),
    ...browserRuns,
    ...e2eRuns,
  ];
}

//endregion The runs
