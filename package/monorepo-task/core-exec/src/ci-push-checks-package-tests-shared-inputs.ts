/**
 The inputs that select every package's tests, and the two lock files the check reads by their content instead.

 @module
 */

import { SHARED_INPUT_PATTERNS, } from './ci-push-checks-catalogue.ts';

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
 The plan's shared inputs that this check reads by their content rather than selecting every package: the two lock files.
 */
export const INPUTS_READ_BY_CONTENT: ReadonlySet<string> = new Set([
  PNPM_LOCK_PATH,
  TOOL_LOCK_PATH,
],);

/**
 The plan's shared inputs that select only the packages that declare they read them: the workflows and composite actions.

 A workflow changes many times a day, and only the suites that pin it can find anything in that change.
 */
const READ_BY_THEIR_DECLARERS: ReadonlySet<string> = new Set([
  '.github/workflows/',
  '.github/actions/',
],);

/**
 The plan's shared inputs that select every package's type check and tests: all of them but the lock files, which are read
 by content, and the workflows and actions, which select the packages that declare them; and the folder of the compiler
 options every package's type check reads, which some packages take without declaring the dependency.

 The files the root `BUILD` declares as inputs of every test join these when a plan is made.
 */
export const PACKAGE_TESTS_SHARED_INPUT_PATTERNS: readonly string[] = [
  ...SHARED_INPUT_PATTERNS.filter(function selectsEveryTest(pattern: string,): boolean {
    return !(INPUTS_READ_BY_CONTENT.has(pattern,) || READ_BY_THEIR_DECLARERS.has(pattern,));
  },),
  SHARED_COMPILER_OPTIONS_FOLDER,
];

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
