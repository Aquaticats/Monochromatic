/**
 The repository's one list of packages excused from a kind of test, `unit_test_exempt_packages.json`, each with why.
 A Rust crate that cannot have its format check yet is excused there too, and so is one whose code for Windows or macOS
 the Rust lint job does not run Clippy over, one whose Rust tests no push check runs yet, and a task whose tests are
 compiled for release for a reason of its own.

 The unit test runner reads it for a package with no unit test to run, and the package test kinds check reads all of it.
 An entry is keyed by package folder and then by what is excused:

 ```jsonc
 // unit_test_exempt_packages.json
 {
   "package/a/b": {
     "own-tests": "why there is nothing to test",
     "starts-the-command": { "the-command": { "closingBranch": "test/a-branch-that-adds-the-test" } },
     "unrun-test-files": { "app/src/test/**": "why no task runs these" },
     "rust-format-check": "who is changing the crate, so it cannot be formatted yet",
     "rust-tests-not-run": "why no push check runs the crate's Rust tests yet",
     "rust-tests-for-release": { "test.window": "why this task's tests are compiled for release" },
     "rust-windows-clippy": "why Clippy is not run for Windows over the crate's Windows code",
     "rust-macos-clippy": "why Clippy is not run for macOS over the crate's macOS code"
   }
 }
 ```

 This module imports nothing, so the unit test runner can load it anywhere.

 @module
 */

//region Shapes

/**
 The list's file name at the repository root.
 */
export const EXCUSE_LIST = 'unit_test_exempt_packages.json';

/**
 The kinds excused package by package.
 */
export const PACKAGE_EXCUSE_KINDS = [
  'own-tests',
  'uses-the-built-file',
  'runs-in-a-browser',
  'large-or-hostile-input',
  'rust-format-check',
  'rust-tests-not-run',
  'rust-windows-clippy',
  'rust-macos-clippy',
] as const;

/**
 The kinds excused one command, one file pattern or one task at a time.
 */
export const NAMED_EXCUSE_KINDS = [
  'starts-the-command',
  'unrun-test-files',
  'rust-tests-for-release',
] as const;

/**
 One thing one package is excused from.
 */
export type Excuse = {
  /**
   The package folder.
   */
  readonly folder: string;
  /**
   The kind of test, or `unrun-test-files`.
   */
  readonly kind: string;
  /**
   The command, file pattern or task, empty for a kind excused package by package.
   */
  readonly name: string;
  /**
   Why, or which branch closes the gap.
   */
  readonly why: string;
};

/**
 The list as read, with what is wrong with it.
 */
export type ExcuseList = {
  /**
   Each excuse.
   */
  readonly excuses: readonly Excuse[];
  /**
   Each entry that could not be read, in words.
   */
  readonly problems: readonly string[];
};

//endregion Shapes

//region Reading the list

/**
 Whether a parsed value is an object with named fields.

 @param value - the parsed value

 @returns true for a plain object

 @example
 ```ts
 isFields({}); // true
 ```
 */
function isFields(value: unknown,): value is Readonly<Record<string, unknown>> {
  return ((typeof value) === 'object') && (value !== null)
    && (!Array.isArray(value,));
}

/**
 The words of one excuse: a reason, or the branch that closes the gap.

 @param value - the entry's value

 @returns the words, empty when the value is neither

 @example
 ```ts
 wordsOfExcuse({ closingBranch: 'test/a' }); // 'closing on branch test/a'
 ```
 */
function wordsOfExcuse(value: unknown,): string {
  if ((typeof value) === 'string') return value.trim();
  if (isFields(value,) && (Object.keys(value,)
    .join(',',)
    === 'closingBranch')
    && ((typeof value.closingBranch) === 'string')
    && (value.closingBranch !== '')) return `closing on branch ${value.closingBranch}`;
  return '';
}

/**
 Reads the list. An entry that is not understood excuses nothing and is named.

 @param text - the file's text

 @returns the excuses and the problems

 @throws SyntaxError when the text is not JSON

 @example
 ```ts
 excuseListOf({ text: '{"package/a/b":{"own-tests":"placeholder"}}' });
 ```
 */
export function excuseListOf({ text, }: { readonly text: string; },): ExcuseList {
  /**
   The parsed file.
   */
  const parsed: unknown = JSON.parse(text,);
  /**
   What has been read.
   */
  const excuses: Excuse[] = [];
  /**
   What could not be read.
   */
  const problems: string[] = [];
  /**
   Keeps one excuse, or names it when it gives no reason.

   @param folder - the package

   @param kind - the kind it excuses

   @param name - the command or file pattern, empty for a kind excused package by package

   @param value - what the entry says

   @example
   ```ts
   keep({ folder: 'package/a/b', kind: 'own-tests', name: '', value: 'why' });
   ```
   */
  function keep({
    folder,
    kind,
    name,
    value,
  }: {
    readonly folder: string;
    readonly kind: string;
    readonly name: string;
    readonly value: unknown;
  },): void {
    /**
     Its words.
     */
    const why = wordsOfExcuse(value,);
    if (why === '') problems.push(`${folder} ${kind} ${name}: an excuse is a reason in words, or { "closingBranch": "…" }`,);
    else excuses.push({
      folder,
      kind,
      name,
      why,
    },);
  }
  if (!isFields(parsed,)) return {
    excuses,
    problems: ['the list is not an object keyed by package folder',],
  };
  for (const [folder, kinds,] of Object.entries(parsed,)) {
    if (!isFields(kinds,)) {
      problems.push(`${folder}: its entry is not an object keyed by kind`,);
      continue;
    }
    for (const [kind, value,] of Object.entries(kinds,)) {
      if ((PACKAGE_EXCUSE_KINDS as readonly string[]).includes(kind,)) keep({
        folder,
        kind,
        name: '',
        value,
      },);
      else if ((NAMED_EXCUSE_KINDS as readonly string[]).includes(kind,) && isFields(value,)) {
        for (const [name, inner,] of Object.entries(value,)) keep({
          folder,
          kind,
          name,
          value: inner,
        },);
      }
      else problems.push(`${folder} ${kind}: not a kind the check knows, or not keyed by command or file pattern`,);
    }
  }
  return {
    excuses,
    problems,
  };
}

/**
 Why a package has no unit test to run, for the unit test runner.

 @param text - the list's text

 @param folder - the package folder

 @returns the words of its `own-tests` excuse, empty when it has none

 @throws SyntaxError when the text is not JSON

 @example
 ```ts
 ownTestsExcuseOf({ text, folder: 'package/claude-code-plugin/hook-type' });
 ```
 */
export function ownTestsExcuseOf({
  text,
  folder,
}: {
  readonly text: string;
  readonly folder: string;
},): string {
  return excuseListOf({ text, },)
    .excuses
    .find(function isOwnTests(excuse,): boolean {
      return (excuse.folder === folder) && (excuse.kind === 'own-tests');
    },)
    ?.why
    ?? '';
}

//endregion Reading the list
