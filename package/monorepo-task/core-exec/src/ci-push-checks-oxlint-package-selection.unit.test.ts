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
  mergeOxlintRecordStates,
  OXLINT_ALL_PACKAGES,
  OXLINT_MEASURED_FULL_SELECTION_MILLISECONDS,
  OXLINT_MEASURED_PACKAGE_MILLISECONDS,
  OXLINT_MEASURED_SETUP_MILLISECONDS,
  OXLINT_PACKAGES_CHECK_ID,
  OXLINT_PACKAGES_MARKER,
  OXLINT_SHARD_TARGET_MILLISECONDS,
  NOTHING_FOUND,
  outputLinesOf,
  oxlintShardMatrixOf,
  OxlintShardError,
  parseOxlintShard,
  present,
  type PushCheck,
  planOf,
  recordEntriesInJobsOf,
  recordedOf,
  type RecordState,
  selectOxlintPackages,
  shardCountOf,
  shardFoldersOf,
  shardOfText,
  shardTokenOf,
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
    ['@monochromatic-dev/example-core', 'package/example/core',],
    ['@monochromatic-dev/consumer-core', 'package/consumer/core',],
    ['@monochromatic-dev/app-core', 'package/app/core',],
  ],),
  declares: new Map<string, readonly string[]>([
    ['package/example/core', [],],
    ['package/consumer/core', ['package/example/core',],],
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
      name: 'the Oxlint shards',
      children: [
        it({
          name: 'parses a shard value, defaults an unset one to the only shard, and refuses a malformed value',
          fn: async () => {
            expect(shardOfText({ text: '2/4', },),).toStrictEqual(present({ index: 2, total: 4, },),);
            expect(shardOfText({ text: '0/4', },),).toStrictEqual(NOTHING_FOUND,);
            expect(shardOfText({ text: '5/4', },),).toStrictEqual(NOTHING_FOUND,);
            expect(shardOfText({ text: '1', },),).toStrictEqual(NOTHING_FOUND,);
            expect(parseOxlintShard({ text: '', },),).toStrictEqual({ index: 1, total: 1, },);
            expect(parseOxlintShard({ text: '1/4', },),).toStrictEqual({ index: 1, total: 4, },);
            let caught: unknown;
            try {
              parseOxlintShard({ text: 'none', },);
            }
            catch (error) {
              caught = error;
            }
            expect(caught,).toBeInstanceOf(OxlintShardError,);
            expect((caught as Error).message,).toContain('SHARD is not <index>/<total>: none',);
          },
        },),
        it({
          name: 'sizes the shards for every package from the measured total and one shard for a small selection',
          fn: async () => {
            const workBudget = OXLINT_SHARD_TARGET_MILLISECONDS - OXLINT_MEASURED_SETUP_MILLISECONDS;
            expect(shardCountOf({ packages: OXLINT_ALL_PACKAGES, },),)
              .toBe(Math.ceil(OXLINT_MEASURED_FULL_SELECTION_MILLISECONDS / workBudget,),);
            expect(shardCountOf({ packages: 'package/a/core package/b/core', },),).toBe(1,);
            const many = Array.from(
              { length: Math.ceil(workBudget / OXLINT_MEASURED_PACKAGE_MILLISECONDS,) + 1, },
              function folderAt(_value: unknown, index: number,): string {
                return `package/a/p${String(index,)}`;
              },
            ).join(' ',);
            expect(shardCountOf({ packages: many, },),).toBe(2,);
            expect(oxlintShardMatrixOf({ packages: 'package/a/core', },),)
              .toBe('[{"shard":1,"shards":1}]',);
          },
        },),
        it({
          name: 'assigns sorted folders round-robin and writes a part token only when there is more than one shard',
          fn: async () => {
            expect(shardFoldersOf({
              folders: ['package/a/one', 'package/a/two', 'package/a/three',],
              shard: { index: 1, total: 2, },
            },),).toStrictEqual(['package/a/one', 'package/a/three',],);
            expect(shardFoldersOf({
              folders: ['package/a/one', 'package/a/two',],
              shard: { index: 2, total: 2, },
            },),).toStrictEqual(['package/a/two',],);
            expect(shardTokenOf({ shard: { index: 1, total: 1, }, },),).toBe('',);
            expect(shardTokenOf({ shard: { index: 2, total: 4, }, },),).toBe('part=2/4',);
          },
        }),
        it({
          name: 'merges shard state tokens into one sorted union and keeps a malformed token so the plan lints every package',
          fn: async () => {
            expect(mergeOxlintRecordStates({ states: ['state=0', 'state=1:package/a/core',], },),)
              .toBe('state=1:package/a/core',);
            expect(mergeOxlintRecordStates({ states: ['state=2:package/b/core,package/a/core', 'state=1:package/c/core',], },),)
              .toBe('state=3:package/a/core,package/b/core,package/c/core',);
            expect(mergeOxlintRecordStates({ states: ['state=broken',], },),).toBe('state=broken',);
          },
        }),
      ],
    },),
    describe({
      name: selectOxlintPackages.name,
      children: [
        it({
          name: 'selects the changed package, every dependent whose lint reads it, and the packages still red',
          fn: async () => {
            expect(selectOxlintPackages({
              changed: rangeOf({ paths: ['package/example/core/src/wait.ts',], },),
              graph: GRAPH,
              redPackages: ['package/red/core',],
            },),).toStrictEqual({
              all: false,
              packages: ['package/app/core', 'package/consumer/core', 'package/example/core', 'package/red/core',],
            },);
          },
        },),
        it({
          name: 'keeps only changed packages that declare the task, keeps a red one that lost it and lets go one that left the tree',
          fn: async () => {
            expect(selectOxlintPackages({
              changed: rangeOf({ paths: ['package/example/core/src/wait.ts',], },),
              graph: GRAPH,
              redPackages: [
                'package/red/core',
                'package/gone/core',
              ],
              lintable: {
                linted: new Set(['package/example/core',],),
                present: new Set([
                  'package/example/core',
                  'package/app/core',
                  'package/red/core',
                ],),
              },
            },),).toStrictEqual({
              all: false,
              packages: [
                'package/example/core',
                'package/red/core',
              ],
            },);
          },
        },),
        it({
          name: 'selects the root\'s own files when one of them changes and keeps them when they were red',
          fn: async () => {
            for (const path of ['.changeset/changelog.ts', 'playwright/serve.ts',]) {
              expect(selectOxlintPackages({
                changed: rangeOf({ paths: [path,], },),
                graph: GRAPH,
                redPackages: [],
              },),).toStrictEqual({
                all: false,
                packages: ['.',],
              },);
            }
            expect(selectOxlintPackages({
              changed: rangeOf({ paths: ['doc/decision/example.ts',], },),
              graph: GRAPH,
              redPackages: [],
            },),).toStrictEqual({
              all: false,
              packages: [],
            },);
            expect(selectOxlintPackages({
              changed: rangeOf({ paths: ['doc/decision/example.md',], },),
              graph: GRAPH,
              redPackages: ['.',],
              lintable: {
                linted: new Set<string>(),
                present: new Set<string>(),
              },
            },),).toStrictEqual({
              all: false,
              packages: ['.',],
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
          name: 'selects every package on a change to any input the check chooser shares between all checks, a workflow or an action alone included',
          fn: async () => {
            for (const path of [
              '.github/workflows/push-checks.yml',
              '.github/actions/pants-setup/action.yml',
              'package/monorepo-task/core-exec/src/pants-task-invocation.ts',
              'package.json',
              'chromapm.lock.json',
            ]) {
              expect(selectOxlintPackages({
                changed: {
                  start: 'a'.repeat(40,),
                  paths: new Set([path,],),
                },
                graph: {
                  folderOfName: new Map(),
                  declares: new Map(),
                },
                redPackages: [],
              },).all,).toBe(true,);
            }
          },
        },),
        it({
          name: 'leaves a package manifest whose only change is version out of the shared inputs and out of its own package',
          fn: async () => {
            expect(selectOxlintPackages({
              changed: rangeOf({ paths: [
                'package/config/oxlint/package.json',
                'package/example/core/package.json',
                'package/example/core/src/wait.ts',
              ], },),
              graph: GRAPH,
              redPackages: [],
              versionOnlyManifestPaths: new Set([
                'package/config/oxlint/package.json',
                'package/example/core/package.json',
              ],),
            },),).toStrictEqual({
              all: false,
              packages: ['package/app/core', 'package/consumer/core', 'package/example/core',],
            },);
            expect(selectOxlintPackages({
              changed: rangeOf({ paths: ['package.json',], },),
              graph: GRAPH,
              redPackages: [],
              versionOnlyManifestPaths: new Set(['package.json',],),
            },),).toStrictEqual({
              all: false,
              packages: [],
            },);
          },
        },),
        it({
          name: 'selects every package when the configuration, rules or a shared lint input changes, or the range is the whole tree',
          fn: async () => {
            for (const path of ['oxlint.config.ts', 'package/config/oxlint/src/index.ts', 'package/oxlint-plugin/tsdoc/src/index.ts', 'package/monorepo-task/core-exec/src/oxlint-fix-until-stable.ts', 'package/monorepo-task/core-exec/src/ci-push-checks-oxlint-changed.ts',]) {
              expect(selectOxlintPackages({
                changed: rangeOf({ paths: [path,], },),
                graph: GRAPH,
                redPackages: [],
              },),).toStrictEqual({
                all: true,
                packages: [],
                reason: `shared input ${path} changed, so it lints every package`,
              },);
            }
            expect(selectOxlintPackages({
              changed: rangeOf({ paths: ['pnpm-lock.yaml',], },),
              graph: GRAPH,
              redPackages: [],
            },).all,).toBe(true,);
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
                return rangeOf({ paths: ['package/example/core/src/wait.ts',], },);
              },
              graph: GRAPH,
            },);
            expect(decision.run,).toBe(true,);
            expect(decision.start,).toBe(RECORDED,);
            expect(decision.packages,).toBe('package/app/core package/consumer/core package/example/core package/red/core',);
            expect(decision.record,).toBe('on-success',);
          },
        },),
        it({
          name: 'reads changed package manifests by their content and leaves a version-only manifest out of the range',
          fn: async () => {
            const texts: Readonly<Record<string, string>> = {
              [`${RECORDED}:package/config/oxlint/package.json`]: '{"name":"@monochromatic-dev/config-oxlint","version":"1.0.0"}',
              [`${HEAD}:package/config/oxlint/package.json`]: '{"name":"@monochromatic-dev/config-oxlint","version":"1.0.1"}',
              [`${RECORDED}:package/example/core/package.json`]: '{"name":"@example/core","version":"1.0.0","description":"before"}',
              [`${HEAD}:package/example/core/package.json`]: '{"name":"@example/core","version":"1.0.1","description":"after"}',
            };
            const decision = await decideOxlintCheck({
              record: {
                kind: 'found',
                commit: RECORDED,
                state: 'state=0',
              },
              kind: 'push-main',
              requestChanged: rangeOf({ paths: [], },),
              changedPathsFrom: async function changed() {
                return rangeOf({ paths: [
                  'package/config/oxlint/package.json',
                  'package/example/core/package.json',
                ], },);
              },
              graph: GRAPH,
              headCommit: HEAD,
              textAt: async function read({ commit, path, },) {
                const text = texts[`${commit}:${path}`];
                if (text === undefined) throw new Error(`unexpected read of ${commit}:${path}`,);
                return text;
              },
            },);
            expect(decision.run,).toBe(true,);
            expect(decision.packages,).toBe('package/app/core package/consumer/core package/example/core',);
            const onlyVersion = await decideOxlintCheck({
              record: {
                kind: 'found',
                commit: RECORDED,
                state: 'state=0',
              },
              kind: 'push-main',
              requestChanged: rangeOf({ paths: [], },),
              changedPathsFrom: async function changed() {
                return rangeOf({ paths: ['package/config/oxlint/package.json',], },);
              },
              graph: GRAPH,
              headCommit: HEAD,
              textAt: async function read({ commit, path, },) {
                const text = texts[`${commit}:${path}`];
                if (text === undefined) throw new Error(`unexpected read of ${commit}:${path}`,);
                return text;
              },
            },);
            expect(onlyVersion.run,).toBe(false,);
            expect(onlyVersion.packages,).toBe('',);
            const notRead = await decideOxlintCheck({
              record: {
                kind: 'found',
                commit: RECORDED,
                state: 'state=0',
              },
              kind: 'push-main',
              requestChanged: rangeOf({ paths: [], },),
              changedPathsFrom: async function changed() {
                return rangeOf({ paths: ['package/config/oxlint/package.json',], },);
              },
              graph: GRAPH,
            },);
            expect(notRead.run,).toBe(true,);
            expect(notRead.packages,).toBe(OXLINT_ALL_PACKAGES,);
          },
        },),
        it({
          name: 'reads a red root mark from the record state and lints the root again',
          fn: async () => {
            const decision = await decideOxlintCheck({
              record: {
                kind: 'found',
                commit: RECORDED,
                state: 'state=1:.',
              },
              kind: 'push-main',
              requestChanged: rangeOf({ paths: [], },),
              changedPathsFrom: async function changed() {
                return rangeOf({ paths: ['doc/decision/example.md',], },);
              },
              graph: GRAPH,
            },);
            expect(decision.run,).toBe(true,);
            expect(decision.packages,).toBe('.',);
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
              cargoFolders: new Set<string>(),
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
                  paths: new Set(['package/example/core/src/wait.ts',],),
                };
              },
            },);
            expect(decisions[0]?.packages,).toBe('package/app/core package/consumer/core package/example/core package/red/core',);
            expect(outputLinesOf({
              event: 'push',
              headCommit: HEAD,
              decisions,
              recordsDetail: '1 run(s) read',
              bounded: false,
            },),).toContain('check-oxlint-packages-packages=package/app/core package/consumer/core package/example/core package/red/core',);
            expect(outputLinesOf({
              event: 'push',
              headCommit: HEAD,
              decisions,
              recordsDetail: '1 run(s) read',
              bounded: false,
            },),).toContain('check-oxlint-packages-matrix=[{"shard":1,"shards":1,"slot":0}]',);
            expect(recordedOf(`record oxlint-packages ${OXLINT_PACKAGES_MARKER} state=1:package/red/core`,),)
              .toStrictEqual([{
                id: 'oxlint-packages',
                marker: OXLINT_PACKAGES_MARKER,
                state: 'state=1:package/red/core',
              },],);
            expect(recordedOf(`record oxlint-packages ${OXLINT_PACKAGES_MARKER} state=0 part=2/4`,),)
              .toStrictEqual([{
                id: 'oxlint-packages',
                marker: OXLINT_PACKAGES_MARKER,
                state: 'state=0',
                part: { index: 2, total: 4, },
              },],);
            expect(recordedOf(`record oxlint-packages ${OXLINT_PACKAGES_MARKER} state=0 part=5/4`,),)
              .toStrictEqual([],);
            expect(recordEntriesInJobsOf({
              jobs: stepsOf({
                jobs: [{
                  steps: [
                    { name: `record oxlint-packages ${OXLINT_PACKAGES_MARKER} state=1:package/red/core`, conclusion: 'success', },
                    { name: `record oxlint-packages ${OXLINT_PACKAGES_MARKER} state=0`, conclusion: 'failure', },
                  ],
                },],
              },),
              checks: [oxlintCheck(),],
            },),).toStrictEqual(new Map([['oxlint-packages', { state: 'state=1:package/red/core', },],],),);
          },
        },),
        it({
          name: 'joins a complete sharded record into the union of its red packages and ignores one with a missing shard',
          fn: async () => {
            const complete = recordEntriesInJobsOf({
              jobs: stepsOf({
                jobs: [
                  { steps: [{ name: `record oxlint-packages ${OXLINT_PACKAGES_MARKER} state=1:package/a/core part=1/2`, conclusion: 'success', },], },
                  { steps: [{ name: `record oxlint-packages ${OXLINT_PACKAGES_MARKER} state=1:package/b/core part=2/2`, conclusion: 'success', },], },
                ],
              },),
              checks: [oxlintCheck(),],
            },);
            expect(complete,).toStrictEqual(new Map([['oxlint-packages', { state: 'state=2:package/a/core,package/b/core', },],],),);
            const incomplete = recordEntriesInJobsOf({
              jobs: stepsOf({
                jobs: [
                  { steps: [{ name: `record oxlint-packages ${OXLINT_PACKAGES_MARKER} state=0 part=1/2`, conclusion: 'success', },], },
                ],
              },),
              checks: [oxlintCheck(),],
            },);
            expect(incomplete.size,).toBe(0,);
            const carried = recordEntriesInJobsOf({
              jobs: stepsOf({
                jobs: [
                  { steps: [{ name: `record oxlint-packages ${OXLINT_PACKAGES_MARKER} state=1:package/red/core passed=${RECORDED}`, conclusion: 'success', },], },
                  { steps: [{ name: `record oxlint-packages ${OXLINT_PACKAGES_MARKER} state=0 part=1/2`, conclusion: 'success', },], },
                ],
              },),
              checks: [oxlintCheck(),],
            },);
            expect(carried.get('oxlint-packages',),).toStrictEqual({
              state: 'state=1:package/red/core',
              passed: RECORDED,
            },);
          },
        },),
      ],
    },),
  ],
},);
