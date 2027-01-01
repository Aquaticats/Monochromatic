/**
 The Oxlint and browser tests plan answers when a recorded range changes only a program their job runs: each job selects
 what the push reaches, its own package where it can, and one package for each way it treats packages, by the least cost.
 */

import { spawnSync, } from 'node:child_process';
import { fileURLToPath, } from 'node:url';

import {
  describe,
  expect,
  it,
} from '@monochromatic-dev/test-harness-core/ts';

import {
  BROWSER_SUITE_MILLISECONDS,
  DEFAULT_BROWSER_SUITE_MILLISECONDS,
  PLAYWRIGHT_TEST_KINDS,
} from '../dist/final/node/ci-push-checks-browser-tests-testing.mjs';
import { packageInputsOf, } from '../dist/final/node/ci-push-checks-package-testing.mjs';
import {
  CHECK_CATALOGUE,
  manifestGraphOf,
  manifestsOf,
  planOf,
  runProgram,
  type ChangedPaths,
  type CheckDecision,
  type ManifestFile,
  type PushCheck,
} from '../dist/final/node/ci-push-checks-testing.mjs';

//region The recorded range and this checkout

/**
 The repository root.
 */
const REPOSITORY_ROOT = fileURLToPath(new URL('../../../../', import.meta.url,),);
process.chdir(REPOSITORY_ROOT,);

/**
 One recorded range whose changed paths are all files the Oxlint and browser jobs run.
 */
type JobProgramRange = {
  readonly range: string;
  readonly start: string;
  readonly head: string;
  readonly paths: readonly string[];
  readonly oxlintPackages: string;
  readonly browserPackages: string;
};

/**
 The recorded range `699e520d5fe..826f462ca19` of `main` with the answers this checkout's plan gives it.
 */
const RANGE: JobProgramRange = {
  range: '699e520d5fe..826f462ca19',
  start: '699e520d5fea962cb12d7b1704b4ef4dbdc6ba9b',
  head: '826f462ca190c763e8fed1e9842a5244385264c7',
  paths: [
    'package/monorepo-task/core-exec/README.md',
    'package/monorepo-task/core-exec/src/ci-push-checks-browser-tests-check.ts',
    'package/monorepo-task/core-exec/src/ci-push-checks-closure-check-decision.ts',
    'package/monorepo-task/core-exec/src/ci-push-checks-closure-package-selection.ts',
    'package/monorepo-task/core-exec/src/ci-push-checks-closure-rust-inputs.unit.test.ts',
    'package/monorepo-task/core-exec/src/ci-push-checks-closure-rust.unit.test.ts',
    'package/monorepo-task/core-exec/src/ci-push-checks-closure-tool-lock.ts',
    'package/monorepo-task/core-exec/src/ci-push-checks-container-tests-selection.ts',
    'package/monorepo-task/core-exec/src/ci-push-checks-coverage.ts',
    'package/monorepo-task/core-exec/src/ci-push-checks-fuzz-selection.ts',
    'package/monorepo-task/core-exec/src/ci-push-checks-oxlint-lintable-packages.ts',
    'package/monorepo-task/core-exec/src/ci-push-checks-oxlint-package-selection.ts',
    'package/monorepo-task/core-exec/src/ci-push-checks-oxlint-package-selection.unit.test.ts',
    'package/monorepo-task/core-exec/src/ci-push-checks-oxlint-shared-inputs.ts',
    'package/monorepo-task/core-exec/src/ci-push-checks-package-tests-check.ts',
    'package/monorepo-task/core-exec/src/ci-push-checks-package-tests-json-entry-inputs.ts',
    'package/monorepo-task/core-exec/src/ci-push-checks-package-tests-lock-changes.ts',
    'package/monorepo-task/core-exec/src/ci-push-checks-package-tests-selected-packages.ts',
    'package/monorepo-task/core-exec/src/ci-push-checks-package-tests-shared-inputs.ts',
    'package/monorepo-task/core-exec/src/ci-push-checks-package-tests-workspace-inputs.ts',
    'package/monorepo-task/core-exec/src/ci-push-checks-per-package-lock-impact.ts',
    'package/monorepo-task/core-exec/src/ci-push-checks-per-package-selection.ts',
    'package/monorepo-task/core-exec/src/ci-push-checks-reason-lists.ts',
    'package/monorepo-task/core-exec/src/ci-push-checks-rust-lint-check.ts',
    'package/monorepo-task/core-exec/src/ci-push-checks-rust-tests-check.ts',
    'package/monorepo-task/core-exec/src/ci-push-checks-tool-lock-rows.ts',
    'package/monorepo-task/core-exec/src/ci-push-checks-what-a-root-build-change-reaches.ts',
    'package/monorepo-task/core-exec/src/ci-push-checks-what-a-root-build-change-reaches.unit.test.ts',
    'package/monorepo-task/core-exec/src/ci-push-checks-windows-firewall-job-inputs.ts',
    'package/monorepo-task/core-exec/src/ci-push-checks-windows-firewall-selection.ts',
    'package/monorepo-task/core-exec/src/ci-push-checks-workflow-job-change.unit.test.ts',
  ],
  oxlintPackages: 'package/agent-harness-shared/config-file package/crate-release/cli package/css/core-edit.conformance package/monorepo-task/core-exec package/syllable-break-demo/app',
  browserPackages: 'package/dom/core package/logger/core.fuzz',
};

/**
 The checkout's commit.
 */
const COMMIT = spawnSync(
  'git',
  ['rev-parse', 'HEAD',],
  {
    cwd: REPOSITORY_ROOT,
    encoding: 'utf8',
  },
).stdout
  .trimEnd();

/**
 Runs one program in this checkout.
 */
async function runnerInCheckout(request: Parameters<typeof runProgram>[0],) {
  return await runProgram({
    ...request,
    args: ['-C', REPOSITORY_ROOT, ...request.args,],
  },);
}

/**
 Every manifest of this checkout.
 */
const MANIFESTS = await manifestsOf({
  commit: COMMIT,
  runner: runnerInCheckout,
},);

/**
 What the check chooser reads of this checkout.
 */
const INPUTS = await packageInputsOf({
  commit: COMMIT,
  runner: runnerInCheckout,
  namedChecks: '',
  manifests: MANIFESTS,
},);

/**
 Every folder that holds a crate.
 */
const CARGO_FOLDERS = new Set<string>(MANIFESTS
  .filter(function isCargo(manifest: ManifestFile,): boolean {
    return manifest.path.endsWith('/Cargo.toml',);
  },)
  .map(function folderOf(manifest: ManifestFile,): string {
    return manifest.path.slice(0, -'/Cargo.toml'.length,);
  },),);

/**
 The plan's answers for the two checks of the recorded range.
 */
const DECISIONS = await planOf({
  kind: 'push-main',
  headCommit: COMMIT,
  baseCommit: '',
  dayStart: '',
  checks: CHECK_CATALOGUE.filter(function isSampledCheck(check: PushCheck,): boolean {
    return (check.id === 'oxlint-packages') || (check.id === 'browser-tests');
  },),
  graph: manifestGraphOf(MANIFESTS,),
  cargoFolders: CARGO_FOLDERS,
  recordOf: function recordOf() {
    return {
      kind: 'found',
      commit: RANGE.start,
      state: 'state=0',
      observedAt: new Date(0,),
    };
  },
  changedPathsFrom: async function changed(start: string,): Promise<ChangedPaths> {
    return {
      start,
      paths: new Set(RANGE.paths,),
    };
  },
  ...INPUTS,
},);

/**
 One check's plan answer.

 @param id - the check's id

 @returns the decision, or nothing when the plan left the check out
 */
function decisionOf(id: string,): CheckDecision {
  const found = DECISIONS.find(function isThis(decision: CheckDecision,): boolean {
    return decision.id === id;
  },);
  if (found === undefined) throw new Error(`no decision for ${id}`,);
  return found;
}

//endregion The recorded range and this checkout

await describe({
  name: '',
  children: [
    describe({
      name: 'a recorded range that changes only programs the jobs run',
      children: [
        it({
          name: 'the Oxlint plan selects core-exec and one package of each build way, the cheapest by files',
          fn: async () => {
            /**
             The Oxlint check's answer.
             */
            const decision = decisionOf('oxlint-packages',);
            expect(decision.run,).toBe(true,);
            expect(decision.packages,).toBe(RANGE.oxlintPackages,);
            expect(decision.reason,).toContain('a program that runs the lint changed:',);
            expect(decision.reason,).toContain('the sample adds 3 package(s)',);
            /**
             The selected package folders.
             */
            const selected = (decision.packages ?? '').split(' ',);
            expect(selected,).toContain('package/monorepo-task/core-exec',);
            /**
             The build ways the Oxlint sample derives.
             */
            const allWays = INPUTS.oxlintSample.allWays ?? [];
            /**
             The ways one folder fills.
             */
            const waysOf = INPUTS.oxlintSample.waysOf ?? function noWays(): readonly string[] {
              return [];
            };
            /**
             The cost of one folder.
             */
            const costOf = INPUTS.oxlintSample.costOf ?? function noCost(): number {
              return 0;
            };
            for (const way of allWays) {
              /**
               The lintable packages the job treats this way.
               */
              const ofWay = [...INPUTS.lintedFolders,].filter(function isOfWay(folder: string,): boolean {
                return waysOf(folder,)
                  .includes(way,);
              },);
              /**
               The cheapest folders of this way.
               */
              const cheapest = ofWay.filter(function isCheapest(folder: string,): boolean {
                return costOf(folder,)
                  === Math.min(...ofWay.map(function costOfFolder(candidate: string,): number {
                    return costOf(candidate,);
                  },),);
              },)
                .toSorted();
              expect({
                way,
                chosen: selected.includes(cheapest[0] ?? '',),
                present: ofWay.length,
              },).toStrictEqual({
                way,
                chosen: true,
                present: ofWay.length,
              },);
            }
          },
        },),
        it({
          name: 'the browser tests plan selects one suite of each kind, the one with the least measured time',
          fn: async () => {
            /**
             The browser tests check's answer.
             */
            const decision = decisionOf('browser-tests',);
            expect(decision.run,).toBe(true,);
            expect(decision.packages,).toBe(RANGE.browserPackages,);
            expect(decision.reason,).toContain('a program that runs the browser tests changed:',);
            expect(decision.reason,).toContain('the sample adds 2 package(s)',);
            /**
             The selected suite folders.
             */
            const selected = (decision.packages ?? '').split(' ',);
            for (const kind of PLAYWRIGHT_TEST_KINDS) {
              /**
               The suites that hold a file of this kind.
               */
              const ofKind = [...INPUTS.browserSuites.tested.keys(),].filter(function isOfKind(folder: string,): boolean {
                return INPUTS.browserSuites.suiteKinds
                  ?.get(folder,)
                  ?.includes(kind.task,)
                  ?? false;
              },);
              /**
               The suite with the least measured time of this kind.
               */
              const cheapest = ofKind.toSorted(function byTime(left: string, right: string,): number {
                /**
                 The measured time of the left suite.
                 */
                const leftTime = BROWSER_SUITE_MILLISECONDS.get(left,) ?? DEFAULT_BROWSER_SUITE_MILLISECONDS;
                /**
                 The measured time of the right suite.
                 */
                const rightTime = BROWSER_SUITE_MILLISECONDS.get(right,) ?? DEFAULT_BROWSER_SUITE_MILLISECONDS;
                return (leftTime === rightTime)
                  ? left.localeCompare(right,)
                  : (leftTime - rightTime);
              },)[0] ?? '';
              expect({
                kind: kind.task,
                chosen: selected.includes(cheapest,),
                present: ofKind.length,
              },).toStrictEqual({
                kind: kind.task,
                chosen: true,
                present: ofKind.length,
              },);
            }
          },
        },),
      ],
    },),
  ],
},);
