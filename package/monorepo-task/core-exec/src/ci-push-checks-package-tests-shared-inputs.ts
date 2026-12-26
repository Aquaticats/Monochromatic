/**
 The inputs that select every package's tests, and the inputs the check reads by their content instead. A change to a
 workflow or a composite action selects only the packages that declare they read it, and the rest of the plan's shared
 inputs select by what each package declares and depends on.

 @module
 */

import {
  PACKAGE_TESTS_INPUTS_READ_BY_CONTENT,
  PACKAGE_TESTS_SHARED_INPUT_PATTERNS,
  PNPM_LOCK_PATH,
  TOOL_LOCK_PATH,
} from './ci-push-checks-package-tests-inputs.data.ts';
import type { TestablePackages, } from './ci-push-checks-package-tests-targets.ts';
import { CHECK_CATALOGUE_DATA_PATH, } from './ci-push-checks-what-a-catalogue-change-reaches.ts';

export {
  PACKAGE_TESTS_INPUTS_READ_BY_CONTENT,
  PACKAGE_TESTS_SHARED_INPUT_PATTERNS,
  PNPM_LOCK_PATH,
  TOOL_LOCK_PATH,
} from './ci-push-checks-package-tests-inputs.data.ts';

/**
 The entries of the tool lock that run a test: the Node that runs it, the pnpm that installs for it and the Pants that
 starts it. The other tools the lock pins run no TypeScript test, and the lock changes many times a day.
 */
const TOOLS_THAT_RUN_TESTS: readonly string[] = [
  'node',
  'pnpm',
  'pants',
];

/**
 The inputs every test declares that the browser tests check reads by their content rather than selecting every package:
 the two lock files. The package tests check reads more of its inputs by content and passes its own set instead.
 */
export const INPUTS_READ_BY_CONTENT: ReadonlySet<string> = new Set([
  PNPM_LOCK_PATH,
  TOOL_LOCK_PATH,
],);

/**
 Every input that selects every package's tests for one range: the check's shared paths, the files the job runs without
 the check catalogue when its change was read by content, and, for a check that keeps them, the inputs the root `BUILD`
 gives every test that are not read by their content.

 @param sharedInputPatterns - the paths that select every package

 @param testable - what the check can test, with the root's inputs and the job's files

 @param catalogueWasRead - whether the range's change of the check catalogue was read by content

 @param rootInputsShared - whether the inputs the root `BUILD` gives every test select every package, as the browser tests
   check keeps them

 @returns the path patterns

 @example
 ```ts
 sharedPatternsOfPackageTests({ sharedInputPatterns: ['BUILD'], testable, catalogueWasRead: false, rootInputsShared: false });
 ```
 */
export function sharedPatternsOfPackageTests({
  sharedInputPatterns,
  testable,
  catalogueWasRead,
  rootInputsShared = false,
}: {
  readonly sharedInputPatterns: readonly string[];
  readonly testable: Pick<TestablePackages, 'sharedInputs' | 'jobFiles'>;
  readonly catalogueWasRead: boolean;
  readonly rootInputsShared?: boolean;
},): readonly string[] {
  return [
    ...sharedInputPatterns,
    ...(rootInputsShared
      ? testable.sharedInputs
        .filter(function isNotReadByContent(input: string,): boolean {
          return !INPUTS_READ_BY_CONTENT.has(input,);
        },)
      : []),
    ...testable.jobFiles
      .filter(function isStillShared(path: string,): boolean {
        return (!catalogueWasRead) || (path !== CHECK_CATALOGUE_DATA_PATH);
      },),
  ];
}

/**
 The entries of the tool lock that run a test, as one text, or nothing when the lock cannot be read.

 @param text - the tool lock's text

 @returns the entries as JSON text, or an empty string for a text that is no tool lock

 @example
 ```ts
 testToolsOf('{"tools":{"node":{"version":"26.0.0"}}}');
 ```
 */
export function testToolsOf(text: string,): string {
  return toolRowsOf({
    text,
    names: TOOLS_THAT_RUN_TESTS,
  },);
}

/**
 Some rows of the tool lock, as one text, or nothing when the lock cannot be read. A tool the lock names with its source,
 as `cargo:zig`, is read by either spelling.

 @param text - the tool lock's text

 @param names - the rows' names

 @returns the rows as JSON text, or an empty string for a text that is no tool lock

 @example
 ```ts
 toolRowsOf({ text: '{"tools":{"rust":{"version":"nightly-2026-12-24"}}}', names: ['rust'] });
 ```
 */
export function toolRowsOf({
  text,
  names,
}: {
  readonly text: string;
  readonly names: readonly string[];
},): string {
  try {
    /**
     The lock as a value.
     */
    const lock: unknown = JSON.parse(text,);
    if (((typeof lock) !== 'object') || (lock === null)
      || (!('tools' in lock))) return '';
    /**
     The lock's tool rows.
     */
    const { tools, } = lock;
    if (((typeof tools) !== 'object') || (tools === null)) return '';
    /**
     Each named row under either spelling.
     */
    const rows = names.map(function rowOf(name: string,): unknown {
      /**
       The row under the tool's own name.
       */
      const own: unknown = Reflect.get(
        tools,
        name,
      );
      if (own !== undefined) return own;
      /**
       The row under the name with its source.
       */
      const sourced: unknown = Reflect.get(
        tools,
        `cargo:${name}`,
      );
      return sourced ?? null;
    },);
    return JSON.stringify(rows,);
  }
  catch (error) {
    // A lock that is not JSON reads as no tool lock, which the caller answers by testing every package.
    void String(error,);
    return '';
  }
}
