/**
 Which machine the TypeScript package tests and Oxlint package lint checks take: a Namespace machine only when a
 hand-started run asks for one, the check chooser runs on a Namespace machine, and every package of the leg can run
 there.

 @module
 */

import {
  describe,
  expect,
  it,
} from '@monochromatic-dev/test-harness-core/ts';

import {
  CHECK_CATALOGUE,
  planOf,
  type DependencyGraph,
  type PlanInput,
  type PushCheck,
} from '../dist/final/node/ci-push-checks-testing.mjs';
import {
  MACHINES_INPUT_GITHUB,
  MACHINES_INPUT_NAMESPACE,
  machinesInputOf,
  namespaceUnmetNeedsOf,
  PACKAGE_TEST_RUNNER_NEEDS,
  packageTestLegGroupOf,
  type TestablePackages,
} from '../dist/final/node/ci-push-checks-package-testing.mjs';

/**
 A runner name as Namespace gives it.
 */
const NAMESPACE_RUNNER = 'nsc-runner-0c9o7upvq14gi';

/**
 A runner name as GitHub gives it, which a fork and the way back variable also produce.
 */
const GITHUB_RUNNER = 'GitHub Actions 1000000001';

/**
 The head commit a plan reads at.
 */
const HEAD = '1111111111111111111111111111111111111111';

/**
 The commit a range starts at.
 */
const BASE = '2222222222222222222222222222222222222222';

/**
 An empty dependency graph, enough for a named package selection.
 */
const GRAPH: DependencyGraph = {
  folderOfName: new Map(),
  declares: new Map(),
};

const { packageTests, } = (function picksChecks() {
  /**
   The package tests check's catalogue entry.
   */
  const packageTestsCheck = CHECK_CATALOGUE.find(function isPackageTests(check: PushCheck,): boolean {
    return check.id === 'package-tests';
  },);
  if (packageTestsCheck === undefined) throw new Error('the catalogue has no package-tests check',);
  return { packageTests: packageTestsCheck, };
})();

/**
 The testable packages of a selection: one entry for each folder, with no task of its own.
 */
function testableOf(folders: readonly string[],): TestablePackages {
  return {
    tested: new Map(folders.map(function targetOf(folder: string,) {
      return [folder, {
        folder,
        unitTestTask: '',
        typeCheckTask: '',
        testTasks: [],
        lintTasks: [],
        taskDependencyFolders: [],
        tsconfigFolders: [],
        outsideReads: [],
      },];
    },),),
    leftOut: new Set(),
    present: new Set(folders,),
    sharedInputs: [],
    jobFiles: [],
  };
}

/**
 The Oxlint check's catalogue entry.
 */
const OXLINT_CHECK: PushCheck = (function picksOxlint() {
  /**
   The Oxlint package check's catalogue entry.
   */
  const found = CHECK_CATALOGUE.find(function isOxlint(check: PushCheck,): boolean {
    return check.id === 'oxlint-packages';
  },);
  if (found === undefined) throw new Error('the catalogue has no oxlint-packages check',);
  return found;
})();

/**
 One manual run's plan over the named packages, asking for the machines the case names.
 */
async function planOfRun({
  machines,
  runnerName,
  packages,
}: {
  readonly machines?: string;
  readonly runnerName: string;
  readonly packages: readonly string[];
},) {
  /**
   The plan's input, with only the two sharded checks and the named packages.
   */
  const input: PlanInput = {
    kind: 'dispatch',
    headCommit: HEAD,
    baseCommit: '',
    dayStart: '',
    checks: [
      OXLINT_CHECK,
      packageTests,
    ],
    graph: GRAPH,
    cargoFolders: new Set(),
    recordOf: function none() {
      return { kind: 'absent', } as const;
    },
    changedPathsFrom: async function none(): Promise<{ readonly start: string; readonly paths: ReadonlySet<string> }> {
      return {
        start: BASE,
        paths: new Set(),
      };
    },
    testablePackages: testableOf(packages,),
    lintedFolders: new Set(packages,),
    namedChecks: [
      'oxlint-packages',
      'package-tests',
    ],
    namedPackages: packages,
    runnerName,
    ...(machines === undefined ? {} : { machines, }),
  };
  const decisions = await planOf(input,);
  return {
    oxlint: decisions.find(function isOxlint(decision,) {
      return decision.id === 'oxlint-packages';
    },),
    packageTests: decisions.find(function isPackageTestsCheck(decision,) {
      return decision.id === 'package-tests';
    },),
  };
}

await describe({
  name: 'the machines field of the TypeScript jobs',
  children: [
    it({
      name: 'reads github, namespace and an empty value, and refuses any other word',
      fn: async () => {
        expect(machinesInputOf({ text: '', },),).toBe(MACHINES_INPUT_GITHUB,);
        expect(machinesInputOf({ text: 'github', },),).toBe(MACHINES_INPUT_GITHUB,);
        expect(machinesInputOf({ text: ' namespace ', },),).toBe(MACHINES_INPUT_NAMESPACE,);
        expect(function refuses() {
          return machinesInputOf({ text: 'namespace-android', },);
        },).toThrow('github or namespace',);
      },
    },),
    it({
      name: 'names the needs a Namespace machine cannot meet, and lets the prepare-runner needs through',
      fn: async () => {
        expect(namespaceUnmetNeedsOf({
          folders: ['package/monorepo-task/core-exec',],
          needs: PACKAGE_TEST_RUNNER_NEEDS,
        },)
          .map(function needOf(need,) {
            return need.need;
          },),).toStrictEqual(['jar', 'scanner',],);
        expect(namespaceUnmetNeedsOf({
          folders: ['package/music-player/design',],
          needs: PACKAGE_TEST_RUNNER_NEEDS,
        },)
          .map(function needOf(need,) {
            return need.need;
          },),).toContain('apt:fontconfig',);
        expect(namespaceUnmetNeedsOf({
          folders: ['package/mvm/cli',],
          needs: PACKAGE_TEST_RUNNER_NEEDS,
        },)
          .map(function needOf(need,) {
            return need.need;
          },),).toStrictEqual(['own-control-group',],);
        for (const [folder, expectedNeed,] of [
          ['package/claude-cpu-cap/daemon', 'hwmon',],
          ['package/pnpm-override/shim-proper-lockfile', 'mount-proc',],
          ['package/agent-wall/cli', 'podman',],
          ['package/terminal-recording/readme-images', 'podman',],
        ] as const) {
          expect(namespaceUnmetNeedsOf({
            folders: [folder,],
            needs: PACKAGE_TEST_RUNNER_NEEDS,
          },)
            .map(function needOf(need,) {
              return need.need;
            },),).toStrictEqual([expectedNeed,],);
        }
        expect(namespaceUnmetNeedsOf({
          folders: ['package/or-throw/core',],
          needs: PACKAGE_TEST_RUNNER_NEEDS,
        },),).toStrictEqual([],);
      },
    },),
  ],
},);

await describe({
  name: 'the TypeScript jobs\' plans',
  children: [
    it({
      name: 'takes Namespace machines only when the run names namespace and the check chooser runs on a Namespace machine',
      fn: async () => {
        /**
         The plan asking for Namespace machines on a Namespace runner.
         */
        const asked = await planOfRun({
          machines: 'namespace',
          runnerName: NAMESPACE_RUNNER,
          packages: ['package/or-throw/core',],
        },);
        expect(asked.packageTests?.matrix,).toBe('[{"shard":1,"shards":1,"namespace":true,"group":"namespace"}]',);
        expect(asked.oxlint?.matrix,).toBe('[{"shard":1,"shards":1,"namespace":true}]',);
        /**
         Every plan that does not ask for them, which is a run without the field, one naming github, a fork and the way
         back variable's GitHub plan runner.
         */
        for (const [machines, runnerName,] of [
          [undefined, NAMESPACE_RUNNER,],
          ['github', NAMESPACE_RUNNER,],
          ['namespace', GITHUB_RUNNER,],
        ] as const) {
          // oxlint-disable-next-line eslint/no-await-in-loop -- each case asks the same plan for one answer in order
          const plan = await planOfRun({
            ...(machines === undefined ? {} : { machines, }),
            runnerName,
            packages: ['package/or-throw/core',],
          },);
          expect(plan.packageTests?.matrix,).toBe('[{"shard":1,"shards":1}]',);
          expect(plan.oxlint?.matrix,).toBe('[{"shard":1,"shards":1}]',);
        }
      },
    },),
    it({
      name: 'keeps a leg on GitHub when any of its packages needs something a Namespace machine cannot meet',
      fn: async () => {
        /**
         The plan naming a package that needs apt, on a Namespace runner asking for Namespace machines.
         */
        const withApt = await planOfRun({
          machines: 'namespace',
          runnerName: NAMESPACE_RUNNER,
          packages: ['package/pi-plugin/bash-poke',],
        },);
        expect(withApt.packageTests?.matrix,).toBe('[{"shard":1,"shards":1,"group":"github"}]',);
        // Linting reads source and runs no package test, so the Oxlint leg can still take a Namespace machine.
        expect(withApt.oxlint?.matrix,).toBe('[{"shard":1,"shards":1,"namespace":true}]',);
        /**
         The plan naming a package that needs jar instead.
         */
        const withJar = await planOfRun({
          machines: 'namespace',
          runnerName: NAMESPACE_RUNNER,
          packages: ['package/monorepo-task/core-exec',],
        },);
        expect(withJar.packageTests?.matrix,).toBe('[{"shard":1,"shards":1,"group":"github"}]',);
        expect(withJar.oxlint?.matrix,).toBe('[{"shard":1,"shards":1,"namespace":true}]',);
      },
    },),
    it({
      name: 'splits a mixed selection into GitHub-only and Namespace legs, each carrying its group',
      fn: async () => {
        /**
         The plan naming one package a Namespace machine can meet and one it cannot.
         */
        const mixed = await planOfRun({
          machines: 'namespace',
          runnerName: NAMESPACE_RUNNER,
          packages: [
            'package/or-throw/core',
            'package/pi-plugin/bash-poke',
          ],
        },);
        expect(mixed.packageTests?.matrix,).toBe('[{"shard":1,"shards":2,"group":"github"},{"shard":2,"shards":2,"namespace":true,"group":"namespace"}]',);
        expect(mixed.oxlint?.matrix,).toBe('[{"shard":1,"shards":1,"namespace":true}]',);
      },
    },),
    it({
      name: 'reads all, github and namespace machine groups from a leg, and refuses any other word',
      fn: async () => {
        expect(packageTestLegGroupOf({ text: '', },),).toBe('all',);
        expect(packageTestLegGroupOf({ text: ' all ', },),).toBe('all',);
        expect(packageTestLegGroupOf({ text: 'github', },),).toBe('github',);
        expect(packageTestLegGroupOf({ text: 'namespace', },),).toBe('namespace',);
        expect(function refuses() {
          return packageTestLegGroupOf({ text: 'both', },);
        },).toThrow('all, github or namespace',);
      },
    },),
  ],
},);
