/** Exercise root test aggregate discovery through its real process boundary. @module */

import {
  describe,
  expect,
  it,
} from '@monochromatic-dev/test-harness-core/ts';

import { runRootTestAggregateFixture, } from './root-test-aggregate-fixture.ts';

/**
 Every suite the aggregate must reach, once the package fanout and root discovery agree on ownership.
 */
const ALL_SUITES = [
  'browser',
  'e2e',
  'fallback-unit',
  'owned-suite',
] as const;

/**
 The fixture package that declares its own `test` task.
 */
const OWNED_PACKAGE = 'package/fixture/owned';

/**
 Valid TOML spellings of a package's own `test` task that the root aggregate must read as ownership.
 */
const OWNED_TASK_FILE_SPELLINGS = [
  {
    name: 'an inline table',
    toml: 'tasks.test = { run = "node owned-suite.ts" }\n',
  },
  {
    name: 'a table header carrying a comment',
    toml: '[tasks.test] # owns this package\'s suites\nrun = "node owned-suite.ts"\n',
  },
] as const;

await describe({
  name: 'root test aggregate',
  concurrency: 1,
  timeout: 180_000,
  children: [
    ...OWNED_TASK_FILE_SPELLINGS.map(function spellingCase(spelling,) {
      return it({
        name: `keeps ownership of its unit files when mise.toml writes the test task as ${spelling.name}`,
        fn: async (): Promise<void> => {
          /** The routing decision must match the spelling, not only the two literal header lines. */
          const result = await runRootTestAggregateFixture({ ownedMiseToml: spelling.toml, },);
          expect(result.exitCode,).toBe(0,);
          expect(result.events,).toEqual([...ALL_SUITES,],);
        },
      },);
    },),
    it({
      name: 'claims no ownership when a [tasks.test] line appears only inside a string',
      fn: async (): Promise<void> => {
        /** A string mention declares no task, so root discovery must keep the package's unit files. */
        const result = await runRootTestAggregateFixture({
          ownedMiseToml: '[vars]\nnote = """\n[tasks.test]\n"""\n',
          task: 'test:unit',
        },);
        expect(result.exitCode,).toBe(0,);
        expect(result.events,).toEqual(['fallback-unit', 'owned-unit',],);
      },
    },),
    it({
      name: 'fails the aggregate naming the package when its mise.toml does not parse',
      fn: async (): Promise<void> => {
        /** An unreadable task file must not silently route the package's suites to the root aggregate. */
        const result = await runRootTestAggregateFixture({
          ownedMiseToml: '[tasks.test\nrun = "node owned-suite.ts"\n',
        },);
        expect(result.exitCode,).toBe(1,);
        expect(result.output,).toContain(`${OWNED_PACKAGE}/mise.toml is not valid TOML`,);
        expect(result.events,).not.toContain('owned-unit',);
        expect(result.events,).not.toContain('owned-suite',);
      },
    },),
    it({
      name: 'reaches a package that declares its own test task, and root discovery leaves its unit files to that package',
      fn: async (): Promise<void> => {
        /** One fresh repository per case keeps discovery state out of the next case. */
        const result = await runRootTestAggregateFixture({},);
        expect(result.exitCode,).toBe(0,);
        expect(result.events,).toEqual([...ALL_SUITES,],);
      },
    },),
    it({
      name: 'names the failing package and still runs every other suite',
      fn: async (): Promise<void> => {
        /** A package suite failure is reported by package identity, not by a bare status. */
        const result = await runRootTestAggregateFixture({ ownedTestFails: true, },);
        expect(result.exitCode,).toBe(1,);
        expect(result.events,).toEqual([...ALL_SUITES,],);
        expect(result.output,).toContain('fixture owned-suite failed',);
        expect(result.output,).toContain('package fanout failed: //package/fixture/owned:test',);
        expect(result.output,).toContain('test suites failed: test:packages',);
      },
    },),
    it({
      name: 'keeps running the package suites after a root suite fails',
      fn: async (): Promise<void> => {
        /** Independent evidence for every failed suite requires the later phase to run. */
        const result = await runRootTestAggregateFixture({ browserFails: true, },);
        expect(result.exitCode,).toBe(1,);
        expect(result.events,).toEqual([...ALL_SUITES,],);
        expect(result.output,).toContain('fixture browser failed',);
        expect(result.output,).toContain('test suites failed: test:browser',);
      },
    },),
  ],
},);
