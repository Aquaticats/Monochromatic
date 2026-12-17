/**
 Controls for the per-package state the Oxlint check's record step carries and the package selection the plan derives
 from it.

 Every case calls the built seam with its own graph and ranges, so no case needs a checkout, a linter or a network.

 @module
 */

import {
  describe,
  expect,
  it,
} from '@monochromatic-dev/test-harness-core/ts';

import {
  CHECK_CATALOGUE,
  decideOxlintCheck,
  decodeOxlintRecordState,
  encodeOxlintRecordState,
  type DependencyGraph,
  OXLINT_ALL_PACKAGES,
  NOTHING_FOUND,
  outputLinesOf,
  OXLINT_PACKAGES_CHECK_ID,
  present,
  type PushCheck,
  planOf,
  recordEntriesInJobsOf,
  recordedOf,
  type RecordState,
  selectOxlintPackages,
  stepsOf,
  type ChangedPaths,
} from '../dist/final/node/ci-push-checks-testing.mjs';

//region Fixtures

/**
 The commit a record names.
 */
const RECORDED = 'a'.repeat(40,);
/**
 The commit this plan validates.
 */
const HEAD = 'f'.repeat(40,);

/**
 A graph where `consumer` depends on `logger`, and `app` depends on `consumer`.
 */
const GRAPH: DependencyGraph = {
  folderOfName: new Map<string, string>([
    ['@monochromatic-dev/logger-core', 'package/logger/core',],
    ['@monochromatic-dev/consumer-core', 'package/consumer/core',],
    ['@monochromatic-dev/app-core', 'package/app/core',],
  ],),
  declares: new Map<string, readonly string[]>([
    ['package/logger/core', [],],
    ['package/consumer/core', ['package/logger/core',],],
    ['package/app/core', ['package/consumer/core',],],
  ],),
};

/**
 One range of changed paths.

 @param options - the range's start and paths

 @returns the range
 */
function rangeOf({
  start = RECORDED,
  paths,
}: {
  readonly start?: string;
  readonly paths: readonly string[];
},): ChangedPaths {
  return {
    start,
    paths: new Set(paths,),
  };
}

/**
 The Oxlint check of the catalogue.
 */
function oxlintCheck(): PushCheck {
  const check = CHECK_CATALOGUE.find(function isOxlint(candidate,): boolean {
    return candidate.id === OXLINT_PACKAGES_CHECK_ID;
  },);
  if (check === undefined) throw new Error('the catalogue holds no oxlint-packages check',);
  return check;
}

//endregion Fixtures

await describe({
  name: '',
  children: [
    describe({
      name: 'the Oxlint record state',
      children: [
        it({
          name: 'encodes no red package as state=0 and a non-empty list sorted and counted, and decodes both back',
          fn: async () => {
            expect(encodeOxlintRecordState([],),).toBe('state=0',);
            expect(encodeOxlintRecordState(['package/b/core', 'package/a/core', 'package/a/core',],),)
              .toBe('state=2:package/a/core,package/b/core',);
            expect(
              decodeOxlintRecordState(present('state=0',),),
            ).toStrictEqual({
              present: true,
              value: [],
            },);
            expect(
              decodeOxlintRecordState(present('state=2:package/b/core,package/a/core',),),
            ).toStrictEqual({
              present: true,
              value: ['package/a/core', 'package/b/core',],
            },);
          },
        },),
        it({
          name: 'refuses a missing, truncated, miscounted or malformed state token, so the check lints every package',
          fn: async () => {
            const invalid = [
              NOTHING_FOUND,
              present('red=0',),
              present('state=',),
              present('state=2:package/a/core',),
              present('state=0:package/a/core',),
              present('state=1:not-a-package',),
              present('state=1:package/a/b/c',),
              present('state=2:package/a/core,package/a/core',),
              present('state=x:package/a/core',),
            ];
            for (const state of invalid) {
              const decoded = decodeOxlintRecordState(state,);
              expect(decoded.present,).toBe(false,);
              expect((decoded as { readonly reason?: string }).reason,).toBeTruthy();
            }
          },
        },),
      ],
    },),
    describe({
      name: selectOxlintPackages.name,
      children: [
        it({
          name: 'selects the changed package, every dependent whose lint reads it, and the packages still red',
          fn: async () => {
            expect(selectOxlintPackages({
              changed: rangeOf({ paths: ['package/logger/core/src/wait.ts',], },),
              graph: GRAPH,
              redPackages: ['package/red/core',],
            },),).toStrictEqual({
              all: false,
              packages: ['package/app/core', 'package/consumer/core', 'package/logger/core', 'package/red/core',],
            },);
          },
        },),
        it({
          name: 'leaves a package whose own lint reads nothing changed alone',
          fn: async () => {
            expect(selectOxlintPackages({
              changed: rangeOf({ paths: ['doc/decision/example.md',], },),
              graph: GRAPH,
              redPackages: [],
            },),).toStrictEqual({
              all: false,
              packages: [],
            },);
          },
        },),
        it({
          name: 'selects every package when the configuration, rules or a shared lint input changes, or the range is the whole tree',
          fn: async () => {
            for (const path of ['oxlint.config.ts', 'package/config/oxlint/src/index.ts', 'package/oxlint-plugin/tsdoc/src/index.ts', 'pnpm-lock.yaml', 'package/monorepo-task/core-exec/src/oxlint-wrapper.ts', 'package/monorepo-task/core-exec/src/ci-push-checks-oxlint-changed.ts',]) {
              expect(selectOxlintPackages({
                changed: rangeOf({ paths: [path,], },),
                graph: GRAPH,
                redPackages: [],
              },),).toStrictEqual({
                all: true,
                packages: [],
              },);
            }
            expect(selectOxlintPackages({
              changed: rangeOf({
                start: 'whole-tree',
                paths: [],
              },),
              graph: GRAPH,
              redPackages: [],
            },).all,).toBe(true,);
          },
        },),
      ],
    },),
    describe({
      name: decideOxlintCheck.name,
      children: [
        it({
          name: 'lints a changed package and its dependents since the record commit, keeping a red package that changed nothing',
          fn: async () => {
            const record: RecordState = {
              kind: 'found',
              commit: RECORDED,
              state: 'state=1:package/red/core',
            };
            const decision = await decideOxlintCheck({
              record,
              kind: 'push-main',
              requestChanged: rangeOf({ paths: [], },),
              changedPathsFrom: async function changed() {
                return rangeOf({ paths: ['package/logger/core/src/wait.ts',], },);
              },
              graph: GRAPH,
            },);
            expect(decision.run,).toBe(true,);
            expect(decision.start,).toBe(RECORDED,);
            expect(decision.packages,).toBe('package/app/core package/consumer/core package/logger/core package/red/core',);
            expect(decision.record,).toBe('on-success',);
          },
        },),
        it({
          name: 'does not look at a passing package again when nothing it reads changed and no package is red',
          fn: async () => {
            const decision = await decideOxlintCheck({
              record: {
                kind: 'found',
                commit: RECORDED,
                state: 'state=0',
              },
              kind: 'push-main',
              requestChanged: rangeOf({ paths: [], },),
              changedPathsFrom: async function changed() {
                return rangeOf({ paths: ['README.md',], },);
              },
              graph: GRAPH,
            },);
            expect(decision.run,).toBe(false,);
            expect(decision.record,).toBe('always',);
            expect(decision.packages,).toBe('',);
          },
        },),
        it({
          name: 'lints every package when the record is lost, unreadable or malformed, and never refuses to run blind',
          fn: async () => {
            const records: RecordState[] = [
              { kind: 'absent', },
              { kind: 'unreadable', message: 'the run list could not be read', },
              { kind: 'found', commit: RECORDED, state: 'state=2:package/a/core', },
              { kind: 'found', commit: RECORDED, },
            ];
            await Promise.all(records.map(async function decide(record,) {
              const decision = await decideOxlintCheck({
                record,
                kind: 'push-main',
                requestChanged: rangeOf({ paths: [], },),
                changedPathsFrom: async function changed() {
                  throw new Error('the whole-tree case must not need a diff',);
                },
                graph: GRAPH,
              },);
              expect(decision.run,).toBe(true,);
              expect(decision.start,).toBe('whole-tree',);
              expect(decision.packages,).toBe(OXLINT_ALL_PACKAGES,);
              expect(decision.fail,).toBe(false,);
            },),);
          },
        },),
        it({
          name: 'selects every package on the daily run and a manual dispatch, and records nothing outside a push to main',
          fn: async () => {
            await Promise.all((['schedule', 'dispatch',] as const).map(async function decide(kind,) {
              const decision = await decideOxlintCheck({
                record: { kind: 'absent', },
                kind,
                requestChanged: rangeOf({ paths: [], },),
                changedPathsFrom: async function changed() {
                  return rangeOf({ paths: [], },);
                },
                graph: GRAPH,
              },);
              expect(decision.run,).toBe(true,);
              expect(decision.packages,).toBe(OXLINT_ALL_PACKAGES,);
              expect(decision.record,).toBe('never',);
            },),);
          },
        },),
      ],
    },),
    describe({
      name: 'the plan and the record reader',
      children: [
        it({
          name: 'writes the selected packages as an extra plan line and carries a record step state token through the store reader',
          fn: async () => {
            const decisions = await planOf({
              kind: 'push-main',
              headCommit: HEAD,
              baseCommit: '',
              dayStart: '',
              checks: [oxlintCheck(),],
              graph: GRAPH,
              recordOf: function recordOf() {
                return {
                  kind: 'found',
                  commit: RECORDED,
                  state: 'state=1:package/red/core',
                };
              },
              changedPathsFrom: async function changed(start: string,) {
                return {
                  start,
                  paths: new Set(['package/logger/core/src/wait.ts',],),
                };
              },
            },);
            expect(decisions[0]?.packages,).toBe('package/app/core package/consumer/core package/logger/core package/red/core',);
            expect(outputLinesOf({
              event: 'push',
              headCommit: HEAD,
              decisions,
              recordsDetail: '1 run(s) read',
            },),).toContain('check-oxlint-packages-packages=package/app/core package/consumer/core package/logger/core package/red/core',);
            expect(recordedOf('record oxlint-packages ci-push-checks-oxlint-packages-v3 state=1:package/red/core',),)
              .toStrictEqual([{
                id: 'oxlint-packages',
                marker: 'ci-push-checks-oxlint-packages-v3',
                state: 'state=1:package/red/core',
              },],);
            expect(recordEntriesInJobsOf({
              jobs: stepsOf({
                jobs: [{
                  steps: [
                    { name: 'record oxlint-packages ci-push-checks-oxlint-packages-v3 state=1:package/red/core', conclusion: 'success', },
                    { name: 'record oxlint-packages ci-push-checks-oxlint-packages-v3 state=0', conclusion: 'failure', },
                  ],
                },],
              },),
              checks: [oxlintCheck(),],
            },),).toStrictEqual(new Map([['oxlint-packages', { state: 'state=1:package/red/core', },],],),);
          },
        },),
      ],
    },),
  ],
},);
