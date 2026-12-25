/**
 The inputs that select every package's tests, and the two lock files the check reads by their content instead. A change
 to a workflow or a composite action selects only the packages that declare they read it, and the rest of the plan's
 shared inputs select by what each package declares and depends on.

 @module
 */

import { PNPM_OVERRIDE_FOLDER, } from './ci-push-checks-catalogue.data.ts';
import type { TestablePackages, } from './ci-push-checks-package-tests-targets.ts';
import { CHECK_CATALOGUE_DATA_PATH, } from './ci-push-checks-what-a-catalogue-change-reaches.ts';

/**
 The root `BUILD`, which declares every tool a target runs and the preparation the job runs.
 */
const ROOT_BUILD_PATH = 'BUILD';

/**
 The package of the compiler options every package's `tsconfig.json` extends.
 */
const SHARED_COMPILER_OPTIONS_FOLDER = 'package/config/typescript/';

/**
 The lock of the workspace's dependencies, whose change reaches the packages whose resolved dependencies changed.
 */
export const PNPM_LOCK_PATH = 'pnpm-lock.yaml';

/**
 The lock of the repository's tools.
 */
export const TOOL_LOCK_PATH = 'chromapm.lock.json';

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
 The inputs every test declares that this check reads by their content rather than selecting every package: the two lock
 files.
 */
export const INPUTS_READ_BY_CONTENT: ReadonlySet<string> = new Set([
  PNPM_LOCK_PATH,
  TOOL_LOCK_PATH,
],);

/**
 The inputs that select every package's type check and tests beside those the root `BUILD` declares for every test and
 the files the job itself runs: the root `BUILD`, whose targets the job runs, the folder of the compiler options every
 package's type check reads, which some packages take without declaring the dependency, and the packages that overrides
 put in place of others in every sandbox.
 */
export const PACKAGE_TESTS_SHARED_INPUT_PATTERNS: readonly string[] = [
  ROOT_BUILD_PATH,
  SHARED_COMPILER_OPTIONS_FOLDER,
  PNPM_OVERRIDE_FOLDER,
];

/**
 Every input that selects every package's tests for one range: the check's shared paths, the inputs the root `BUILD` gives
 every test that are not read by their content, and the files the job runs, without the check catalogue when its change
 was read by content.

 @param sharedInputPatterns - the paths that select every package

 @param testable - what the check can test, with the root's inputs and the job's files

 @param catalogueWasRead - whether the range's change of the check catalogue was read by content

 @returns the path patterns

 @example
 ```ts
 sharedPatternsOfPackageTests({ sharedInputPatterns: ['BUILD'], testable, catalogueWasRead: false });
 ```
 */
export function sharedPatternsOfPackageTests({
  sharedInputPatterns,
  testable,
  catalogueWasRead,
}: {
  readonly sharedInputPatterns: readonly string[];
  readonly testable: Pick<TestablePackages, 'sharedInputs' | 'jobFiles'>;
  readonly catalogueWasRead: boolean;
},): readonly string[] {
  return [
    ...sharedInputPatterns,
    ...testable.sharedInputs
      .filter(function isNotReadByContent(input: string,): boolean {
        return !INPUTS_READ_BY_CONTENT.has(input,);
      },),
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
