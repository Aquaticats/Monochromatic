/**
 Exercises how the publish workflow decides what tests a crate before its release, from the built bundle, against the
 tables of the Rust tests check, the publish registry and each crate's own `BUILD` file.

 The suite over the registry is what keeps a release from going out on a test task that runs nothing: `pants
 export-codegen` of a `run_shell_command` target prints that no target matched and ends with status 0.

 @module
 */

import {
  describe,
  expect,
  it,
} from '@monochromatic-dev/test-harness-core/ts';
import { readFile, } from 'node:fs/promises';

import {
  crateLegNeedsOf,
} from '../dist/final/node/ci-push-checks-rust-tests-testing.mjs';
import { cratePublishTestOf, } from '../dist/final/node/testing-crate-release.mjs';

/**
 What one entry of the publish registry tells these tests.
 */
type Entry = {
  readonly crateDir: string;
  readonly notTestedBecause?: string;
};

/**
 The publish registry.
 */
const registry = JSON.parse(await readFile(
  new URL(
    '../../../crate-release/cli/releasable-crates.json',
    import.meta.url,
  ),
  'utf8',
),) as Readonly<Record<string, Entry>>;

/**
 The text of one package's `BUILD` file.

 @param folder - the package folder

 @returns the text

 @example
 ```ts
 await buildFileOf('package/jsonc-edit/core-rust');
 ```
 */
async function buildFileOf(folder: string,): Promise<string> {
  return await readFile(
    new URL(
      `../../../../${folder}/BUILD`,
      import.meta.url,
    ),
    'utf8',
  );
}

/**
 The rule that declares a target in a generated `BUILD` file, such as `adhoc_tool`.

 @param text - the `BUILD` text

 @param name - the target's name

 @returns the rule, empty when the file declares no target of that name

 @example
 ```ts
 ruleOfTarget({ text: 'adhoc_tool(\n    name="test",\n)\n', name: 'test' }); // 'adhoc_tool'
 ```
 */
function ruleOfTarget({
  text,
  name,
}: {
  readonly text: string;
  readonly name: string;
},): string {
  /**
   Where the target's name line stands.
   */
  const at = text.indexOf(`\n    name="${name}",\n`,);
  if (at === (-1)) return '';
  /**
   The line that opens the call, which holds the rule's name before its parenthesis.
   */
  const opening = text.slice(
    0,
    at,
  );
  return opening.slice(
    opening.lastIndexOf('\n',) + 1,
    -1,
  );
}

/**
 A push check of a fixture that runs the tests of an exempted crate under another task name.
 */
const COVERING_CHECK = {
  id: 'other-suite',
  title: 'run the suite elsewhere',
  tier: 'heavy',
  platform: 'linux',
  job: 'heavy-linux',
  marker: 'fixture-other-suite-v1',
  task: '//package/a/cli:test:push-check',
  reads: ['package/a/cli/',],
  wholeTree: false,
  alwaysRun: false,
} as const;

await describe({
  name: '',
  children: [
    describe({
      name: cratePublishTestOf.name,
      children: [
        it({
          name: 'runs a crate\'s own test task where the Rust tests check leaves nothing out',
          fn: async () => {
            expect(cratePublishTestOf({
              folder: 'package/a/cli',
              exemptions: [],
              checks: [],
            },),).toEqual({
              runs: true,
              task: '//package/a/cli:test',
            },);
          },
        },),
        it({
          name: 'runs the task of the check that covers a crate the Rust tests check leaves to it',
          fn: async () => {
            expect(cratePublishTestOf({
              folder: 'package/a/cli',
              exemptions: [{
                task: '//package/a/cli:test',
                reason: 'its push-check task runs the same suite',
                coveredBy: 'other-suite',
              },],
              checks: [COVERING_CHECK,],
            },),).toEqual({
              runs: true,
              task: '//package/a/cli:test:push-check',
            },);
          },
        },),
        it({
          name: 'says why for a crate no hosted runner can test',
          fn: async () => {
            expect(cratePublishTestOf({
              folder: 'package/a/cli',
              exemptions: [{
                task: '//package/a/cli:test',
                reason: 'it runs on Windows',
              },],
              checks: [],
            },),).toEqual({
              runs: false,
              reason: 'it runs on Windows',
            },);
          },
        },),
        it({
          name: 'refuses an exemption that names a check nothing has, rather than call the crate untestable',
          fn: async () => {
            expect(function planMissingCheck() {
              cratePublishTestOf({
                folder: 'package/a/cli',
                exemptions: [{
                  task: '//package/a/cli:test',
                  reason: 'covered',
                  coveredBy: 'gone',
                },],
                checks: [COVERING_CHECK,],
              },);
            },).toThrow('gone',);
          },
        },),
        it({
          name: 'tests cargo-shadow through the task its push check runs, which accepts what a hosted runner cannot do',
          fn: async () => {
            expect(cratePublishTestOf({ folder: 'package/cargo-shadow/cli', },),).toEqual({
              runs: true,
              task: '//package/cargo-shadow/cli:test:push-check',
            },);
          },
        },),
      ],
    },),
    describe({
      name: 'the runner of cargo-shadow',
      children: [
        it({
          name: 'gets a user manager, the namespace setting and the programs its tests drive from the preparing step',
          fn: async () => {
            /**
             What the table says of cargo-shadow.
             */
            const needs = crateLegNeedsOf({ folders: ['package/cargo-shadow/cli',], },);
            expect(needs.userManager,).toBe(true,);
            expect(needs.userNamespaces,).toBe(true,);
            expect(needs.libraries,).toContain('strace',);
            expect(needs.libraries,).toContain('sqlite3',);
          },
        },),
      ],
    },),
    describe({
      name: 'every crate of the publish registry',
      children: Object.entries(registry,)
        .map(function crateCase([crate, entry,],) {
          return it({
            name: entry.notTestedBecause === undefined
              ? `${crate} is tested by a task that export-codegen runs`
              : `${crate} is named untested and has no test target that could run`,
            fn: async () => {
              /**
               The crate's BUILD file.
               */
              const text = await buildFileOf(entry.crateDir,);
              if (entry.notTestedBecause !== undefined) {
                // The reason is no way to skip a suite that exists.
                expect(ruleOfTarget({
                  text,
                  name: 'test',
                },),).toBe('',);
                return;
              }
              /**
               What the publish workflow runs for the crate.
               */
              const plan = cratePublishTestOf({ folder: entry.crateDir, },);
              expect(plan.runs,).toBe(true,);
              if (!plan.runs) return;
              expect(plan.task
                .startsWith(`//${entry.crateDir}:`,),).toBe(true,);
              expect(ruleOfTarget({
                text,
                // A task `a:b` is the Pants target `a.b`.
                name: plan.task
                  .slice(plan.task
                    .indexOf(':',) + 1,)
                  .replaceAll(
                  ':',
                  '.',
                  ),
              },),).toBe('adhoc_tool',);
              // The needs of the runner must be ones the preparing step meets, or the crate could never be released.
              expect(crateLegNeedsOf({ folders: [entry.crateDir,], },)
                .tools,).toContain('nextest',);
            },
          },);
        },),
    },),
  ],
},);
