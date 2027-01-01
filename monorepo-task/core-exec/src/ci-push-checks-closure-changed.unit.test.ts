/**
 Runs `ci-push-checks-closure-changed.ts` as the closure rule job does, with a stand-in `rustup`, `cargo` and
 `monochromatic-lint`, and reads which Cargo target folder each program it started was given.

 `cargo dylint` builds the rule's library under the target folder of the package it checks, so the packages of one job
 share a build only when the warm run and every package get one folder. The stand-ins show which folder each program was
 given; that `cargo dylint` then builds there is its own behaviour (`library_package_target_directory` in
 `dylint-6.7.0/src/library_packages/mod.rs`), which only a run with the real programs shows.

 @module
 */

import {
  existsSync,
} from 'node:fs';
import {
  availableParallelism,
  totalmem,
} from 'node:os';
import { join, } from 'node:path';

import {
  describe,
  expect,
  it,
} from '@monochromatic-dev/test-harness-core/ts';

import {
  closureBuildEnvironmentOf,
  closureBuildFamilyOf,
} from '../dist/final/node/ci-push-checks-closure-testing.mjs';
import { cratesAtOnceOf, } from '../dist/final/node/ci-push-checks-rust-lint-testing.mjs';
import {
  FAKE_RECORD_DIRECTORY_VARIABLE,
} from './github-actions-step-fixture-fake-tools.ts';
import { readIfPresent, } from './github-actions-step-fixture-process.ts';
import {
  createStepFixture,
  type StepFixture,
} from './github-actions-step-fixture.ts';

/**
 The step program under test, which the workflow runs from source.
 */
const PROGRAM = join(
  import.meta.dirname,
  'ci-push-checks-closure-changed.ts',
);

/**
 File, in the record folder, with one JSON line per program the step started.
 */
const CALLS_FILE = 'closure-calls.jsonl';

/**
 A made-up lock: the step reads from it only the toolchain it hands to Cargo.
 */
const LOCK = { tools: { rust: { version: 'nightly-2000-01-01', }, }, };

/**
 The package list the check chooser would write, two packages so that a folder can be shared between them.
 */
const PACKAGES = 'package/a/core package/b/core';

/**
 One program the step started.
 */
type Call = {
  /**
   Program name and its first argument, such as `cargo dylint`.
   */
  readonly program: string;
  /**
   The `CARGO_TARGET_DIR` it was given, or an empty string when it got none.
   */
  readonly target: string;
};

/**
 Source of a stand-in program that records its name, its first argument and the target folder it was given, and ends 0.

 @param name - the name the stand-in records

 @returns the script source

 @example
 ```ts
 standInSource('cargo');
 ```
 */
function standInSource(name: string,): string {
  return `
const fs = require('node:fs');
const path = require('node:path');
const target = process.env.CARGO_TARGET_DIR ?? '';
if (target !== '') fs.mkdirSync(target, { recursive: true });
fs.appendFileSync(
  path.join(process.env.${FAKE_RECORD_DIRECTORY_VARIABLE}, '${CALLS_FILE}'),
  JSON.stringify({ program: '${name} ' + (process.argv[2] ?? ''), target }) + '\\n',
);
`;
}

/**
 Runs the step over {@link PACKAGES} and returns each program it started.

 @param fixture - the disposable runner

 @param env - variables added to the step's own

 @returns the step's status, what it printed to standard error and the programs it started, in order

 @example
 ```ts
 const { calls } = await runStepWith({ fixture, env: {} });
 ```
 */
async function runStepWith({
  fixture,
  env,
}: {
  readonly fixture: StepFixture;
  readonly env: Readonly<Record<string, string>>;
},): Promise<{
  readonly status: number;
  readonly stderr: string;
  readonly calls: readonly Call[];
}> {
  await Promise.all([
    fixture.writeLock(LOCK,),
    fixture.writeProgram({
      name: 'rustup',
      source: standInSource('rustup',),
    },),
    fixture.writeProgram({
      name: 'cargo',
      source: standInSource('cargo',),
    },),
    fixture.writeProgram({
      name: 'monochromatic-lint',
      source: standInSource('monochromatic-lint',),
    },),
  ],);
  /**
   What the step left behind.
   */
  const run = await fixture.run({
    command: [
      process.execPath,
      PROGRAM,
    ],
    env: {
      PACKAGES,
      SHARD: '1/1',
      ...env,
    },
  },);
  /**
   The recorded lines, or an empty string when no program ran.
   */
  const recorded = await readIfPresent(join(
    fixture.records,
    CALLS_FILE,
  ),);
  return {
    status: run.status,
    stderr: run.stderr,
    calls: recorded
      .split('\n',)
      .filter(function hasText(line: string,): boolean {
        return line !== '';
      },)
      .map(function parse(line: string,): Call {
        return JSON.parse(line,) as Call;
      },),
  };
}

/**
 The programs a step over {@link PACKAGES} starts: the warm run, then a fetch and a lint for each package.
 */
const PROGRAMS_OF_TWO_PACKAGES: readonly string[] = [
  'cargo dylint',
  'cargo fetch',
  'monochromatic-lint package/a/core',
  'cargo fetch',
  'monochromatic-lint package/b/core',
];

/**
 The Cargo target folder one family builds into on a machine that checks some families at once.

 @param family - the folder below `package/` that holds the family

 @param atOnce - how many families the machine checks at once

 @returns the folder

 @example
 ```ts
 folderOfFamily({ family: 'package/a', atOnce: 1 });
 ```
 */
function folderOfFamily({
  family,
  atOnce,
}: {
  readonly family: string;
  readonly atOnce: number;
},): string {
  return closureBuildEnvironmentOf({
    runnerTemp: '/runner',
    family: closureBuildFamilyOf({
      family,
      atOnce,
    },),
  },)
    .CARGO_TARGET_DIR
    ?? '';
}

await describe({
  name: closureBuildFamilyOf.name,
  children: [
    it({
      name: 'gives families that run one after another one folder, and families that run at once a folder each',
      fn: async () => {
        expect(folderOfFamily({
          family: 'package/a',
          atOnce: 1,
        },),).toBe(folderOfFamily({
          family: 'package/b',
          atOnce: 1,
        },),);
        expect(folderOfFamily({
          family: 'package/a',
          atOnce: 2,
        },),).not
          .toBe(folderOfFamily({
            family: 'package/b',
            atOnce: 2,
          },),);
      },
    },),
  ],
},);

await describe({
  name: 'the closure rule step',
  children: [
    it({
      name: 'builds inside the runner\'s temporary folder, in one folder for all where one family is checked at a time',
      fn: async () => {
        await using fixture = await createStepFixture();
        /**
         The run as the job makes it, where the runner names its temporary folder.
         */
        const {
          status,
          stderr,
          calls,
        } = await runStepWith({
          fixture,
          env: {},
        },);
        expect(stderr,).toBe('',);
        expect(status,).toBe(0,);
        expect(calls.map(function programOf(call: Call,): string {
          return call.program;
        },)
          .toSorted(),).toStrictEqual([...PROGRAMS_OF_TWO_PACKAGES,].toSorted(),);
        /**
         The target folder one named program was given.
         */
        function targetOfProgram(program: string,): string {
          return calls.find(function isProgram(call: Call,): boolean {
            return call.program === program;
          },)?.target
            ?? '';
        }
        /**
         Every folder a program was given, each kept once.
         */
        const targets = [...new Set(calls.map(function targetOfCall(call: Call,): string {
          return call.target;
        },),),];
        /**
         Whether this machine checks one family at a time, so that both packages build into one folder.
         */
        const oneForAll = cratesAtOnceOf({
          processors: availableParallelism(),
          totalMemoryBytes: totalmem(),
        },) === 1;
        expect(targets,).toHaveLength(oneForAll ? 1 : 2,);
        for (const target of targets) expect(target.startsWith(`${fixture.runnerTemp}/closure-rule-target`),).toBe(true,);
        expect(targetOfProgram('cargo dylint'),).toBe(targetOfProgram('monochromatic-lint package/a/core'),);
        expect(targetOfProgram('monochromatic-lint package/a/core') === targetOfProgram('monochromatic-lint package/b/core'),)
          .toBe(oneForAll,);
        // A family's own folder goes when its packages are done; the job's one folder stays for the next family.
        for (const target of oneForAll ? [] : targets) expect(existsSync(target,),).toBe(false,);
      },
    },),
    it({
      name: 'names no target folder where there is no runner, so Cargo keeps the folders a person\'s builds use',
      fn: async () => {
        await using fixture = await createStepFixture();
        /**
         The run as a person makes it by hand.
         */
        const {
          status,
          calls,
        } = await runStepWith({
          fixture,
          env: { RUNNER_TEMP: '', },
        },);
        expect(status,).toBe(0,);
        expect(calls.map(function programOf(call: Call,): string {
          return call.program;
        },)
          .toSorted(),).toStrictEqual([...PROGRAMS_OF_TWO_PACKAGES,].toSorted(),);
        expect(calls.map(function targetOf(call: Call,): string {
          return call.target;
        },),).toStrictEqual(PROGRAMS_OF_TWO_PACKAGES.map(function none(): string {
          return '';
        },),);
      },
    },),
  ],
},);
