/**
 What the push-checks plan answers, exercised through the built testing seam.

 The decision is pure: every arm here gives the plan its own record answers, its own ranges and its own check table, so
 what a run would ask GitHub and Git is stated in the arm rather than fetched. The workflow-path pin, which reads the
 replaced workflows themselves, is its own file beside this one; the entry, which runs the real Git and a stand-in `gh`
 in a fixture repository, is the third.

 @module
 */

import {
  describe,
  expect,
  it,
} from '@monochromatic-dev/test-harness-core/ts';

import {
  anyPathMatches,
  cargoDependenciesOf,
  carryTokenOf,
  cargoFolderOf,
  CHECK_CATALOGUE,
  coverageOf,
  coveredFoldersOf,
  decideCheck,
  folderOfPath,
  folderOfPattern,
  isFolderPath,
  manifestGraphOf,
  nameOfPackageManifest,
  NOTHING_FOUND,
  outputLinesOf,
  pathMatches,
  planOf,
  present,
  recordInstructionOf,
  recordedOf,
  recordEntriesInJobsOf,
  recordsInJobsOf,
  recordStepNameOf,
  runKindOf,
  runsOf,
  type ChangedPaths,
  type CheckDecision,
  type DependencyGraph,
  type ManifestFile,
  type ProgramRunner,
  type PushCheck,
  type RecordState,
  SHARED_INPUT_PATTERNS,
  stepsOf,
  WHOLE_TREE_START,
} from '../dist/final/node/ci-push-checks-testing.mjs';

//region Fixtures: one small graph and one commit identifier

/**
 The commit this plan is written for, spelled as GitHub spells it.
 */
const HEAD = 'f'.repeat(40,);
/**
 The commit an earlier run recorded for every check that has one.
 */
const RECORDED = 'a'.repeat(40,);
/**
 An older commit no run of this workflow ever recorded.
 */
const OLDER = 'b'.repeat(40,);
/**
 The base commit a pull request is compared against.
 */
const BASE = 'c'.repeat(40,);
/**
 The epoch second a carried pass in the fixtures names, as `passedAt` writes it.
 */
const CARRIED_PASSED_AT = 1_797_463_945;

//endregion Fixtures: one small graph and one commit identifier

//region Fixtures: the manifests one graph is built from

/**
 One `package.json`'s text, which declares the workspace entries a consumer follows.
 */
function packageManifestOf({
  name,
  dependencies,
}: {
  readonly name: string;
  readonly dependencies: Readonly<Record<string, string>>;
},): string {
  return JSON.stringify({
    name,
    dependencies,
  },);
}

/**
 Every manifest of the fixture graph: one package that depends on two others, one crate that names a folder by path, and
 one catalogue line that must be ignored because it names no folder.
 */
const MANIFESTS: readonly ManifestFile[] = [
  {
    path: 'package/consumer/core/package.json',
    text: packageManifestOf({
      name: '@monochromatic-dev/consumer-core',
      dependencies: {
        '@monochromatic-dev/logger-core': 'workspace:*',
        'string-dedent': 'catalog:',
      },
    },),
  },
  {
    path: 'package/consumer/core.fuzz/package.json',
    text: packageManifestOf({
      name: '@monochromatic-dev/consumer-core-fuzz',
      dependencies: { '@monochromatic-dev/consumer-core': 'workspace:*', },
    },),
  },
  {
    path: 'package/logger/core/package.json',
    text: packageManifestOf({
      name: '@monochromatic-dev/logger-core',
      dependencies: { 'string-dedent': 'catalog:', },
    },),
  },
  {
    path: 'package/git-policy/cli/Cargo.toml',
    text: [
      '[package]',
      'name = "monochromatic-git-policy-cli"',
      '',
      '[lib]',
      'path = "src/lib.rs"',
      '',
      '[dependencies]',
      'monochromatic-jsonc-edit = { path = "../../jsonc-edit/core-rust", version = "=0.1.0" }',
      '',
      '[dependencies.serde]',
      'version = "1"',
      '',
    ].join('\n',),
  },
  {
    path: 'package/jsonc-edit/core-rust/Cargo.toml',
    text: [
      '[package]',
      'name = "monochromatic-jsonc-edit"',
      '',
      '[[bin]]',
      'path = "src/main.rs"',
      '',
    ].join('\n',),
  },
];
/**
 The graph the fixture manifests describe.
 */
const GRAPH: DependencyGraph = manifestGraphOf(MANIFESTS,);

//endregion Fixtures: the manifests one graph is built from

//region Fixtures: one check and one range

/**
 A check whose subject is the consumer package and whose reads are that folder alone.
 */
const CONSUMER_CHECK: PushCheck = {
  id: 'build-consumer-core',
  title: 'build the consumer package',
  tier: 'heavy',
  platform: 'linux',
  job: 'heavy-linux',
  marker: 'fixture-v1',
  reads: ['package/consumer/core/',],
  wholeTree: false,
  alwaysRun: false,
};
/**
 A check that reads every tracked path, like the container ledger's unit test.
 */
const WHOLE_TREE_CHECK: PushCheck = {
  ...CONSUMER_CHECK,
  id: 'unit-container-limit-core',
  reads: [],
  wholeTree: true,
  alwaysRun: true,
};
/**
 A check that runs on macOS, which a push never starts.
 */
const MACOS_CHECK: PushCheck = {
  ...CONSUMER_CHECK,
  id: 'semantic-bridge-macos',
  platform: 'macos',
  job: 'semantic-bridge-macos',
};

/**
 One check of the catalogue by its id, which a record arm names.

 @param id - the check's own id

 @returns the check

 @example
 ```ts
 checkOfCatalogue('lint');
 ```
 */
function checkOfCatalogue(id: string,): PushCheck {
  for (const check of CHECK_CATALOGUE) {
    if (check.id === id) return check;
  }
  throw new Error(`the catalogue holds no check named ${id}`,);
}

/**
 One range, holding the paths a case names.

 @param options - the commit the range starts at and the paths that changed in it

 @returns the range the plan reads

 @example
 ```ts
 rangeOf({ start: RECORDED, paths: ['package/logger/core/src/wait.ts'] });
 ```
 */
function rangeOf({
  start,
  paths,
}: {
  readonly start: string;
  readonly paths: readonly string[];
},): ChangedPaths {
  return {
    start,
    paths: new Set(paths,),
  };
}

//endregion Fixtures: one check and one range

await describe({
  name: '',
  children: [
    //region Matching the paths a check reads

    describe({
      name: pathMatches.name,
      children: [
        it({
          name: 'reads everything under a folder named with a trailing separator, and nothing beside it',
          fn: async () => {
            expect(pathMatches({
              path: 'package/logger/core/src/wait.ts',
              pattern: 'package/logger/core/',
            },),).toBe(true,);
            expect(pathMatches({
              path: 'package/logger/core.fuzz/src/run.ts',
              pattern: 'package/logger/core/',
            },),).toBe(false,);
          },
        },),
        it({
          name: 'crosses folders with a star pair, stops at one folder with a single star, and matches one byte with a question mark',
          fn: async () => {
            expect(pathMatches({
              path: 'doc/decision/logger-fuzzing.md',
              pattern: 'doc/**',
            },),).toBe(true,);
            expect(pathMatches({
              path: 'doc/decision/logger-fuzzing.md',
              pattern: 'doc/*.md',
            },),).toBe(false,);
            expect(pathMatches({
              path: 'doc/decision/logger-fuzzing.md',
              pattern: 'doc/*/*.md',
            },),).toBe(true,);
            expect(pathMatches({
              path: 'notes.ts',
              pattern: 'notes.?s',
            },),).toBe(true,);
            expect(pathMatches({
              path: 'notes.ts',
              pattern: 'notes.???',
            },),).toBe(false,);
          },
        },),
        it({
          name: 'reads a suffix pattern anywhere in the tree, as the lint step does',
          fn: async () => {
            expect(pathMatches({
              path: 'package/music-player/design/questions/x.md',
              pattern: '**/*.mdx',
            },),).toBe(false,);
            expect(pathMatches({
              path: 'package/music-player/design/questions/x.mdx',
              pattern: '**/*.mdx',
            },),).toBe(true,);
          },
        },),
        it({
          name: 'reads nothing for a pattern whose literal text differs by one byte',
          fn: async () => {
            expect(pathMatches({
              path: 'package/logger/core/src/wait.ts',
              pattern: 'package/logger/corex/',
            },),).toBe(false,);
          },
        },),
      ],
    },),

    describe({
      name: anyPathMatches.name,
      children: [
        it({
          name: 'is true when any one pattern reads the path, and false when none does',
          fn: async () => {
            expect(anyPathMatches({
              path: 'notes.ts',
              patterns: ['package/logger/core/', 'notes.ts',],
            },),).toBe(true,);
            expect(anyPathMatches({
              path: 'README.md',
              patterns: ['package/logger/core/', 'notes.ts',],
            },),).toBe(false,);
          },
        },),
      ],
    },),

    //endregion Matching the paths a check reads

    //region The folder a path belongs to

    describe({
      name: folderOfPath.name,
      children: [
        it({
          name: 'names the three leading parts of a package path and finds nothing for a path outside package',
          fn: async () => {
            expect(folderOfPath('package/logger/core/src/wait.ts',),).toStrictEqual(present('package/logger/core',),);
            expect(folderOfPath('doc/decision/logger-fuzzing.md',),).toStrictEqual(NOTHING_FOUND,);
            expect(folderOfPath('package/logger',),).toStrictEqual(NOTHING_FOUND,);
          },
        },),
      ],
    },),

    describe({
      name: isFolderPath.name,
      children: [
        it({
          name: 'accepts exactly three parts under package and refuses a path inside one',
          fn: async () => {
            expect(isFolderPath('package/logger/core',),).toBe(true,);
            expect(isFolderPath('package/logger/core/src',),).toBe(false,);
          },
        },),
      ],
    },),

    describe({
      name: folderOfPattern.name,
      children: [
        it({
          name: 'names the folder a pattern reads, with or without its trailing separator',
          fn: async () => {
            expect(folderOfPattern('package/logger/core/',),).toStrictEqual(present('package/logger/core',),);
            expect(folderOfPattern('package/logger/core',),).toStrictEqual(present('package/logger/core',),);
            expect(folderOfPattern('**/*.rs',),).toStrictEqual(NOTHING_FOUND,);
          },
        },),
      ],
    },),

    //endregion The folder a path belongs to

    //region The dependency graph

    describe({
      name: nameOfPackageManifest.name,
      children: [
        it({
          name: 'reads the declared name, and answers nothing for a manifest that declares none',
          fn: async () => {
            expect(nameOfPackageManifest('{"name":"@monochromatic-dev/logger-core"}',),)
              .toBe('@monochromatic-dev/logger-core',);
            expect(nameOfPackageManifest('{}',),).toBe('',);
          },
        },),
      ],
    },),

    describe({
      name: cargoDependenciesOf.name,
      children: [
        it({
          name: 'follows a path entry in a dependency table and ignores a crate file path in [lib] or [[bin]]',
          fn: async () => {
            expect(cargoDependenciesOf({ text: MANIFESTS[3]?.text ?? '', },),).toStrictEqual(['../../jsonc-edit/core-rust',],);
            expect(cargoDependenciesOf({ text: MANIFESTS[4]?.text ?? '', },),).toStrictEqual([],);
          },
        },),
      ],
    },),

    describe({
      name: cargoFolderOf.name,
      children: [
        it({
          name: 'resolves a path entry against the crate folder that declares it, and finds nothing outside package',
          fn: async () => {
            expect(cargoFolderOf({
              from: 'package/git-policy/cli',
              entry: '../../jsonc-edit/core-rust',
            },),).toBe('package/jsonc-edit/core-rust',);
            expect(cargoFolderOf({
              from: 'package/git-policy/cli',
              entry: '../../../third-party/crate',
            },),).toBe('',);
          },
        },),
      ],
    },),

    describe({
      name: manifestGraphOf.name,
      children: [
        it({
          name: 'follows workspace entries to their folders and leaves a catalog entry alone',
          fn: async () => {
            expect(GRAPH.declares.get('package/consumer/core',),).toStrictEqual(['package/logger/core',],);
            expect(GRAPH.folderOfName.get('@monochromatic-dev/logger-core',),).toBe('package/logger/core',);
          },
        },),
        it({
          name: 'refuses two folders that declare one workspace name',
          fn: async () => {
            /**
             What building the graph from two such manifests answered.
             */
            let caught: unknown;
            try {
              manifestGraphOf([
                {
                  path: 'package/a/one/package.json',
                  text: packageManifestOf({
                    name: '@monochromatic-dev/same-name',
                    dependencies: {},
                  },),
                },
                {
                  path: 'package/a/two/package.json',
                  text: packageManifestOf({
                    name: '@monochromatic-dev/same-name',
                    dependencies: {},
                  },),
                },
              ],);
            }
            catch (error) {
              caught = error;
            }
            expect((caught as Error).message,).toContain('Two folders declare the workspace name',);
          },
        },),
        it({
          name: 'resolves a crate\'s path entry from the folder its manifest sits in, which may lie below the package folder',
          fn: async () => {
            /**
             A package whose crate sits one folder down, as the Android app's native library does.
             */
            const graph = manifestGraphOf([
              {
                path: 'package/a/app/rust/Cargo.toml',
                text: '[dependencies]\nshared = { path = "../../shared" }\n',
              },
            ],);
            expect(graph.declares.get('package/a/app',),).toStrictEqual(['package/a/shared',],);
          },
        },),
      ],
    },),

    describe({
      name: coveredFoldersOf.name,
      children: [
        it({
          name: 'closes over the declared folders of a subject and its dependencies',
          fn: async () => {
            expect(coveredFoldersOf({
              subjects: ['package/consumer/core.fuzz',],
              graph: GRAPH,
            },),).toStrictEqual([
              'package/consumer/core.fuzz',
              'package/consumer/core',
              'package/logger/core',
            ],);
          },
        },),
      ],
    },),

    //endregion The dependency graph

    //region What a check reads out of a range

    describe({
      name: coverageOf.name,
      children: [
        it({
          name: 'selects a check whose dependency changed, and counts the paths it reads',
          fn: async () => {
            expect(coverageOf({
              check: CONSUMER_CHECK,
              changed: rangeOf({
                start: RECORDED,
                paths: ['package/logger/core/src/wait.ts', 'README.md',],
              },),
              graph: GRAPH,
            },),).toStrictEqual({
              start: RECORDED,
              matched: ['package/logger/core/src/wait.ts',],
              changeCount: 1,
            },);
          },
        },),
        it({
          name: 'counts nothing when the range changes only paths the check does not read',
          fn: async () => {
            expect(coverageOf({
              check: CONSUMER_CHECK,
              changed: rangeOf({
                start: RECORDED,
                paths: ['doc/decision/logger-fuzzing.md',],
              },),
              graph: GRAPH,
            },).changeCount,).toBe(0,);
          },
        },),
        it({
          name: 'selects a whole-tree check for any change at all',
          fn: async () => {
            expect(coverageOf({
              check: WHOLE_TREE_CHECK,
              changed: rangeOf({
                start: RECORDED,
                paths: ['doc/decision/logger-fuzzing.md',],
              },),
              graph: GRAPH,
            },).changeCount,).toBe(1,);
          },
        },),
      ],
    },),

    //endregion What a check reads out of a range

    //region The record store's own answers

    describe({
      name: recordedOf.name,
      children: [
        it({
          name: 'reads one check id and its marker out of a record step name, and nothing out of any other step',
          fn: async () => {
            expect(recordedOf('record lint fixture-v1',),).toStrictEqual([
              { id: 'lint', marker: 'fixture-v1', },
            ],);
            expect(recordedOf('Checkout',),).toStrictEqual([],);
            expect(recordedOf('record lint',),).toStrictEqual([],);
            expect(recordedOf('record lint marker with spaces',),).toStrictEqual([],);
            expect(recordedOf(`record lint fixture-v1 passed=${'a'.repeat(40,)} passedAt=1797463945`,),).toStrictEqual([{
              id: 'lint',
              marker: 'fixture-v1',
              passed: 'a'.repeat(40,),
              passedAt: 1_797_463_945,
            },],);
            expect(recordedOf('record lint fixture-v1 passed=not-a-commit',),).toStrictEqual([],);
            expect(recordedOf('record lint fixture-v1 unknown=token',),).toStrictEqual([],);
            expect(recordedOf('record lint fixture-v1 state=0 part=2/4',),).toStrictEqual([{
              id: 'lint',
              marker: 'fixture-v1',
              state: 'state=0',
              part: { index: 2, total: 4, },
            },],);
            expect(recordedOf('record lint fixture-v1 part=0/4',),).toStrictEqual([],);
          },
        },),
      ],
    },),

    describe({
      name: recordsInJobsOf.name,
      children: [
        it({
          name: 'takes a check recorded only by a successful step under its own marker and id',
          fn: async () => {
            expect(recordsInJobsOf({
              jobs: [
                [
                  { name: 'record lint fixture-v1', succeeded: true, },
                  { name: 'record build-consumer-core fixture-v1', succeeded: false, },
                  { name: 'record unit-container-limit-core older-v1', succeeded: true, },
                  { name: 'record unit-container-limit-core fixture-v1', succeeded: true, },
                ],
              ],
              checks: [CONSUMER_CHECK, WHOLE_TREE_CHECK,],
            },),).toStrictEqual(new Set(['unit-container-limit-core',],),);
          },
        },),
      ],
    },),

    describe({
      name: 'the record store',
      children: [
        it({
          name: 'reads no record from a step that ran a check, and no record from a record step that failed',
          fn: async () => {
            expect(recordsInJobsOf({
              jobs: [
                [
                  { name: 'pnpr config drift', succeeded: true, },
                  { name: 'Unit fast subset', succeeded: true, },
                  { name: 'record pnpr-config-drift ci-push-checks-pnpr-config-v1', succeeded: false, },
                ],
              ],
              checks: [checkOfCatalogue('pnpr-config-drift',), checkOfCatalogue('unit-logger-core',),],
            },),).toStrictEqual(new Set<string>(),);
          },
        },),
        it({
          name: 'reads a record from the record step of a check the run did not need, which the plan job writes',
          fn: async () => {
            expect([...recordsInJobsOf({
              jobs: [
                [
                  { name: `record lint ${checkOfCatalogue('lint',).marker}`, succeeded: true, },
                  { name: 'record pnpr-config-drift ci-push-checks-pnpr-config-v1', succeeded: true, },
                ],
              ],
              checks: [checkOfCatalogue('pnpr-config-drift',), checkOfCatalogue('lint',),],
            },),],).toStrictEqual(['lint', 'pnpr-config-drift',],);
          },
        },),
        it({
          name: 'reads a record whichever job holds its step, the plan job, the quick job, or the old quick job of an older run',
          fn: async () => {
            const lintMarker = checkOfCatalogue('lint',).marker;
            // The split workflow: the carry step stands in the plan job and the actual pass in the quick job.
            expect([...recordsInJobsOf({
              jobs: [
                [{ name: `record lint ${lintMarker} passed=${OLDER} passedAt=1797463945`, succeeded: true, },],
                [{ name: `record lint ${lintMarker}`, succeeded: true, },],
              ],
              checks: [checkOfCatalogue('lint',),],
            },),],).toStrictEqual(['lint',],);
            // An older run: the carry and the actual pass both stand in the same old quick job.
            expect(recordEntriesInJobsOf({
              jobs: [[
                { name: `record lint ${lintMarker} passed=${OLDER} passedAt=1797463945`, succeeded: true, },
                { name: `record lint ${lintMarker}`, succeeded: true, },
              ],],
              checks: [checkOfCatalogue('lint',),],
            },).get('lint',),).toStrictEqual({},);
            expect(recordEntriesInJobsOf({
              jobs: [[
                { name: `record lint ${lintMarker} passed=${OLDER} passedAt=1797463945`, succeeded: true, },
              ],],
              checks: [checkOfCatalogue('lint',),],
            },).get('lint',),).toStrictEqual({ passed: OLDER, passedAt: CARRIED_PASSED_AT, },);
          },
        },),
      ],
    },),
    describe({
      name: recordEntriesInJobsOf.name,
      children: [
        it({
          name: 'keeps an actual pass at this head over the carry of an older pass, whichever step the run lists first',
          fn: async () => {
            /**
             The marks the run records for the consumer check.
             */
            const entries = recordEntriesInJobsOf({
              jobs: [
                [
                  { name: `record build-consumer-core fixture-v1 passed=${OLDER} passedAt=1797463945`, succeeded: true, },
                  { name: 'record build-consumer-core fixture-v1', succeeded: true, },
                ],
              ],
              checks: [CONSUMER_CHECK,],
            },);
            expect(entries.get('build-consumer-core',),).toStrictEqual({},);
            /**
             The same run with the actual pass listed first.
             */
            const reversed = recordEntriesInJobsOf({
              jobs: [
                [
                  { name: 'record build-consumer-core fixture-v1', succeeded: true, },
                  { name: `record build-consumer-core fixture-v1 passed=${OLDER} passedAt=1797463945`, succeeded: true, },
                ],
              ],
              checks: [CONSUMER_CHECK,],
            },);
            expect(reversed.get('build-consumer-core',),).toStrictEqual({},);
          },
        },),
      ],
    },),

    describe({
      name: runsOf.name,
      children: [
        it({
          name: 'reads the run list\'s identifiers, heads and creation moments, and refuses an answer that holds no list',
          fn: async () => {
            expect(runsOf({
              workflow_runs: [{ id: 7, head_sha: OLDER, created_at: '2026-12-06T17:07:59Z', },],
            },),).toStrictEqual([
              { id: 7, headSha: OLDER, createdAt: new Date('2026-12-06T17:07:59Z',), },
            ],);
            /**
             What reading a run whose moment GitHub did not spell out leaves, which the plan cannot deepen the history
             for and so may not read a record from.
             */
            expect(runsOf({
              workflow_runs: [
                { id: 7, head_sha: OLDER, created_at: 'not a moment', },
                { id: 8, head_sha: HEAD, created_at: '2026-12-06T17:07:59Z', },
              ],
            },),).toStrictEqual([
              { id: 8, headSha: HEAD, createdAt: new Date('2026-12-06T17:07:59Z',), },
            ],);
            /**
             What reading an answer without a run list threw.
             */
            let caught: unknown;
            try {
              runsOf({},);
            }
            catch (error) {
              caught = error;
            }
            expect((caught as Error).message,).toContain('holds no workflow_runs array',);
          },
        },),
      ],
    },),

    describe({
      name: stepsOf.name,
      children: [
        it({
          name: 'reads each step\'s name and whether it succeeded, and reaches the steps of every job',
          fn: async () => {
            expect(stepsOf({
              jobs: [
                { steps: [{ name: 'record lint fixture-v1', conclusion: 'success', },], },
                { steps: [{ name: 'record lint fixture-v1', conclusion: 'skipped', },], },
              ],
            },),).toStrictEqual([
              [{ name: 'record lint fixture-v1', succeeded: true, },],
              [{ name: 'record lint fixture-v1', succeeded: false, },],
            ],);
          },
        },),
      ],
    },),

    //endregion The record store's own answers

    //region The rule for one check

    describe({
      name: recordInstructionOf.name,
      children: [
        it({
          name: 'records a passing check and an unneeded one on a push to main, and records nothing for any other run',
          fn: async () => {
            expect(recordInstructionOf({ kind: 'push-main', run: true, },),).toBe('on-success',);
            expect(recordInstructionOf({ kind: 'push-main', run: false, },),).toBe('always',);
            expect(recordInstructionOf({ kind: 'request', run: true, },),).toBe('never',);
            expect(recordInstructionOf({ kind: 'schedule', run: false, },),).toBe('never',);
          },
        },),
      ],
    },),

    describe({
      name: carryTokenOf.name,
      children: [
        it({
          name: 'carries a pass at the head for a check this push did not need, and the observed pass for one that runs',
          fn: async () => {
            /**
             The observed pass of a check that has one.
             */
            const found: RecordState = {
              kind: 'found',
              commit: OLDER,
              observedAt: new Date('2026-12-16T12:00:00Z',),
            };
            expect(carryTokenOf({
              check: CONSUMER_CHECK,
              kind: 'push-main',
              decision: {
                id: 'build-consumer-core',
                run: false,
                start: OLDER,
                reason: '',
                record: 'always',
                fail: false,
              },
              record: found,
              headCommit: HEAD,
            },),).toBe(`passed=${HEAD}`,);
            expect(carryTokenOf({
              check: CONSUMER_CHECK,
              kind: 'push-main',
              decision: {
                id: 'build-consumer-core',
                run: true,
                start: OLDER,
                reason: '',
                record: 'on-success',
                fail: false,
              },
              record: found,
              headCommit: HEAD,
            },),).toBe(`passed=${OLDER} passedAt=${String(Date.parse('2026-12-16T12:00:00Z') / 1_000,)}`,);
          },
        },),
        it({
          name: 'carries a deferred macOS check at its older pass and the Oxlint state with it',
          fn: async () => {
            expect(carryTokenOf({
              check: MACOS_CHECK,
              kind: 'push-main',
              decision: {
                id: 'semantic-bridge-macos',
                run: false,
                start: OLDER,
                reason: '',
                record: 'never',
                fail: false,
              },
              record: { kind: 'found', commit: OLDER, },
              headCommit: HEAD,
            },),).toBe(`passed=${OLDER}`,);
            expect(carryTokenOf({
              check: checkOfCatalogue('oxlint-packages',),
              kind: 'push-main',
              decision: {
                id: 'oxlint-packages',
                run: true,
                start: OLDER,
                reason: '',
                record: 'on-success',
                fail: false,
              },
              record: { kind: 'found', commit: OLDER, state: 'state=1:package/red/core', },
              headCommit: HEAD,
            },),).toBe(`state=1:package/red/core passed=${OLDER}`,);
          },
        },),
        it({
          name: 'carries nothing when no pass is known, when the record could not be read, for a failed check, or outside a push to main',
          fn: async () => {
            /**
             A decision the check would run under.
             */
            const decision = {
              id: 'build-consumer-core',
              run: true,
              start: OLDER,
              reason: '',
              record: 'on-success' as const,
              fail: false,
            };
            expect(carryTokenOf({
              check: CONSUMER_CHECK,
              kind: 'push-main',
              decision,
              record: { kind: 'absent', },
              headCommit: HEAD,
            },),).toBe('',);
            expect(carryTokenOf({
              check: CONSUMER_CHECK,
              kind: 'push-main',
              decision,
              record: { kind: 'unreadable', message: 'gone', },
              headCommit: HEAD,
            },),).toBe('',);
            expect(carryTokenOf({
              check: CONSUMER_CHECK,
              kind: 'push-main',
              decision: { ...decision, run: false, fail: true, record: 'never', },
              record: { kind: 'found', commit: OLDER, },
              headCommit: HEAD,
            },),).toBe('',);
            expect(carryTokenOf({
              check: CONSUMER_CHECK,
              kind: 'request',
              decision: { ...decision, record: 'never', },
              record: { kind: 'found', commit: OLDER, },
              headCommit: HEAD,
            },),).toBe('',);
          },
        },),
      ],
    },),

    describe({
      name: decideCheck.name,
      children: [
        it({
          name: 'runs a check whose dependency changed since its own record',
          fn: async () => {
            expect(decideCheck({
              check: CONSUMER_CHECK,
              kind: 'push-main',
              evidence: {
                record: { kind: 'found', commit: RECORDED, },
                coverage: {
                  start: RECORDED,
                  matched: ['package/logger/core/src/wait.ts',],
                  changeCount: 1,
                },
              },
            },),).toStrictEqual({
              id: 'build-consumer-core',
              run: true,
              start: RECORDED,
              reason: 'reads package/logger/core/src/wait.ts since aaaaaaa',
              record: 'on-success',
              fail: false,
            },);
          },
        },),
        it({
          name: 'records an unneeded check as passing at this head, so it never ages out of the window read',
          fn: async () => {
            expect(decideCheck({
              check: CONSUMER_CHECK,
              kind: 'push-main',
              evidence: {
                record: { kind: 'found', commit: RECORDED, },
                coverage: {
                  start: RECORDED,
                  matched: [],
                  changeCount: 0,
                },
              },
            },),).toStrictEqual({
              id: 'build-consumer-core',
              run: false,
              start: RECORDED,
              reason: 'nothing it reads changed since aaaaaaa',
              record: 'always',
              fail: false,
            },);
          },
        },),
        it({
          name: 'reads the whole tree for a check with no record',
          fn: async () => {
            expect(decideCheck({
              check: CONSUMER_CHECK,
              kind: 'push-main',
              evidence: { record: { kind: 'absent', }, },
            },),).toStrictEqual({
              id: 'build-consumer-core',
              run: true,
              start: WHOLE_TREE_START,
              reason: 'no record of a passed run, so the check reads the whole tree',
              record: 'on-success',
              fail: false,
            },);
          },
        },),
        it({
          name: 'reads the whole tree for a quick check whose record could not be read, and fails a heavy check instead of running it',
          fn: async () => {
            /**
             What the store said when its read failed.
             */
            const unreadable: RecordState = { kind: 'unreadable', message: 'the run list could not be read', };
            expect(decideCheck({
              check: { ...CONSUMER_CHECK, tier: 'quick', },
              kind: 'push-main',
              evidence: { record: unreadable, },
            },),).toStrictEqual({
              id: 'build-consumer-core',
              run: true,
              start: WHOLE_TREE_START,
              reason: 'its last passed commit could not be read, so it reads the whole tree: the run list could not be read',
              record: 'on-success',
              fail: false,
            },);
            expect(decideCheck({
              check: CONSUMER_CHECK,
              kind: 'push-main',
              evidence: { record: unreadable, },
            },),).toStrictEqual({
              id: 'build-consumer-core',
              run: false,
              start: WHOLE_TREE_START,
              reason: 'its last passed commit could not be read, so it must not run blind: the run list could not be read',
              record: 'never',
              fail: true,
            },);
          },
        },),
        it({
          name: 'starts an always-run check even when its range changes nothing',
          fn: async () => {
            expect(decideCheck({
              check: WHOLE_TREE_CHECK,
              kind: 'push-main',
              evidence: {
                record: { kind: 'found', commit: RECORDED, },
                coverage: {
                  start: RECORDED,
                  matched: [],
                  changeCount: 0,
                },
              },
            },).run,).toBe(true,);
          },
        },),
        it({
          name: 'keeps a red check selected, because its record still names an older commit',
          fn: async () => {
            expect(decideCheck({
              check: CONSUMER_CHECK,
              kind: 'push-main',
              evidence: {
                record: { kind: 'found', commit: OLDER, },
                coverage: {
                  start: OLDER,
                  matched: ['package/consumer/core/src/run.ts',],
                  changeCount: 1,
                },
              },
            },).run,).toBe(true,);
          },
        },),
        it({
          name: 'compares a pull request against its merge base and records nothing',
          fn: async () => {
            expect(decideCheck({
              check: CONSUMER_CHECK,
              kind: 'request',
              evidence: {
                record: { kind: 'absent', },
                coverage: {
                  start: BASE,
                  matched: ['package/consumer/core/src/run.ts',],
                  changeCount: 1,
                },
              },
            },),).toStrictEqual({
              id: 'build-consumer-core',
              run: true,
              start: BASE,
              reason: `reads package/consumer/core/src/run.ts against the merge base ${BASE.slice(0, 7,)}`,
              record: 'never',
              fail: false,
            },);
          },
        },),
        it({
          name: 'runs every check of a manual dispatch over the whole tree and records nothing',
          fn: async () => {
            expect(decideCheck({
              check: MACOS_CHECK,
              kind: 'dispatch',
              evidence: { record: { kind: 'absent', }, },
            },),).toStrictEqual({
              id: 'semantic-bridge-macos',
              run: true,
              start: WHOLE_TREE_START,
              reason: 'a manual dispatch runs every check',
              record: 'never',
              fail: false,
            },);
          },
        },),
        it({
          name: 'runs the whole Linux profile on the daily run and defers a macOS check that changed nothing',
          fn: async () => {
            expect(decideCheck({
              check: CONSUMER_CHECK,
              kind: 'schedule',
              evidence: { record: { kind: 'absent', }, },
            },).run,).toBe(true,);
            expect(decideCheck({
              check: MACOS_CHECK,
              kind: 'schedule',
              evidence: {
                record: { kind: 'found', commit: RECORDED, },
                coverage: {
                  start: RECORDED,
                  matched: [],
                  changeCount: 0,
                },
              },
            },),).toStrictEqual({
              id: 'semantic-bridge-macos',
              run: false,
              start: RECORDED,
              reason: 'nothing it reads changed since the last daily run, at aaaaaaa',
              record: 'never',
              fail: false,
            },);
          },
        },),
        it({
          name: 'defers a macOS check on a push, keeping its older anchor for the daily run, and records nothing when it changed',
          fn: async () => {
            expect(decideCheck({
              check: MACOS_CHECK,
              kind: 'push-main',
              evidence: {
                record: { kind: 'found', commit: RECORDED, },
                coverage: {
                  start: RECORDED,
                  matched: ['package/consumer/core/src/run.ts',],
                  changeCount: 1,
                },
              },
            },),).toStrictEqual({
              id: 'semantic-bridge-macos',
              run: false,
              start: RECORDED,
              reason: 'macOS and Windows jobs run on the daily schedule only, and the daily run starts it for package/consumer/core/src/run.ts',
              record: 'never',
              fail: false,
            },);
            expect(decideCheck({
              check: MACOS_CHECK,
              kind: 'push-main',
              evidence: {
                record: { kind: 'found', commit: RECORDED, },
                coverage: {
                  start: RECORDED,
                  matched: [],
                  changeCount: 0,
                },
              },
            },).record,).toBe('always',);
          },
        },),
        it({
          name: 'fails a macOS check whose record could not be read on a push, instead of letting the daily run guess',
          fn: async () => {
            expect(decideCheck({
              check: MACOS_CHECK,
              kind: 'push-main',
              evidence: {
                record: { kind: 'unreadable', message: 'the run list could not be read', },
              },
            },).fail,).toBe(true,);
          },
        },),
        it({
          name: 'reads the whole tree for a pull request with no usable base',
          fn: async () => {
            expect(decideCheck({
              check: CONSUMER_CHECK,
              kind: 'request',
              evidence: { record: { kind: 'absent', }, },
            },).start,).toBe(WHOLE_TREE_START,);
          },
        },),
      ],
    },),

    //endregion The rule for one check

    //region The kind of run

    describe({
      name: runKindOf.name,
      children: [
        it({
          name: 'tells a push to main from any other push, a request, the daily run and a dispatch',
          fn: async () => {
            expect(runKindOf({ event: 'push', ref: 'refs/heads/main', },),).toBe('push-main',);
            expect(runKindOf({ event: 'push', ref: 'refs/heads/fix/x', },),).toBe('push-other',);
            expect(runKindOf({ event: 'pull_request', ref: 'refs/pull/1/merge', },),).toBe('request',);
            expect(runKindOf({ event: 'merge_group', ref: 'refs/heads/gh-readonly-queue/main/x', },),).toBe('request',);
            expect(runKindOf({ event: 'schedule', ref: 'refs/heads/main', },),).toBe('schedule',);
            expect(runKindOf({ event: 'workflow_dispatch', ref: 'refs/heads/main', },),).toBe('dispatch',);
          },
        },),
      ],
    },),

    //endregion The kind of run

    //region The plan and its lines

    describe({
      name: planOf.name,
      children: [
        it({
          name: 'reads one range per anchor and answers every check of the catalogue in its own order',
          fn: async () => {
            /**
             Every anchor a range was read for, in the order the plan asked.
             */
            const asked: string[] = [];
            /**
             What the plan decided for the two fixture checks.
             */
            const decisions = await planOf({
              kind: 'push-main',
              headCommit: HEAD,
              baseCommit: '',
              dayStart: '',
              checks: [CONSUMER_CHECK, WHOLE_TREE_CHECK,],
              graph: GRAPH,
              cargoFolders: new Set<string>(),
              recordOf: function recordOf(): RecordState {
                return { kind: 'found', commit: RECORDED, };
              },
              changedPathsFrom: async function changed(start: string,) {
                asked.push(start,);
                return rangeOf({
                  start,
                  paths: ['package/logger/core/src/wait.ts',],
                },);
              },
            },);
            expect(decisions.map(function idOf(decision: CheckDecision,): string {
              return decision.id;
            },),).toStrictEqual(['build-consumer-core', 'unit-container-limit-core',],);
            expect(asked,).toStrictEqual([RECORDED,],);
            expect(decisions[0]?.run,).toBe(true,);
            expect(decisions[0]?.start,).toBe(RECORDED,);
          },
        },),
        it({
          name: 'starts the semantic-bridge checks when the ownership-marker package changes',
          fn: async () => {
            /**
             The three semantic-bridge checks from the real catalogue.
             */
            const semanticBridgeChecks = CHECK_CATALOGUE.filter(function isSemanticBridge(check: PushCheck,): boolean {
              return check.id.startsWith('semantic-bridge-',);
            },);
            /**
             What the plan decided when only the ownership-marker package changed.
             */
            const decisions = await planOf({
              kind: 'push-main',
              headCommit: HEAD,
              baseCommit: '',
              dayStart: '',
              checks: semanticBridgeChecks,
              graph: GRAPH,
              cargoFolders: new Set<string>(),
              recordOf: function recordOf(): RecordState {
                return { kind: 'found', commit: RECORDED, };
              },
              changedPathsFrom: async function changed(start: string,) {
                return rangeOf({
                  start,
                  paths: ['package/ownership-marker/foreign-borrowed/src/index.ts',],
                },);
              },
            },);
            /**
             Decision for one named check.
             */
            function decisionOf(id: string,): CheckDecision {
              const found = decisions.find(function matches(decision: CheckDecision,): boolean {
                return decision.id === id;
              },);
              if (found === undefined)
                throw new Error(`the plan held no ${id} decision`,);
              return found;
            }
            expect(decisionOf('semantic-bridge-linux',).run,).toBe(true,);
            expect(decisionOf('semantic-bridge-macos',).reason,)
              .toContain('package/ownership-marker/foreign-borrowed/src/index.ts',);
            expect(decisionOf('semantic-bridge-windows',).reason,)
              .toContain('package/ownership-marker/foreign-borrowed/src/index.ts',);
          },
        },),
        it({
          name: 'reads a request\'s cumulative comparison once for every check of it',
          fn: async () => {
            /**
             Every anchor a range was read for.
             */
            const asked: string[] = [];
            /**
             What the plan decided for a pull request whose base holds one changed path.
             */
            const decisions = await planOf({
              kind: 'request',
              headCommit: HEAD,
              baseCommit: BASE,
              dayStart: '',
              checks: [CONSUMER_CHECK, WHOLE_TREE_CHECK,],
              graph: GRAPH,
              cargoFolders: new Set<string>(),
              recordOf: function recordOf(): RecordState {
                return { kind: 'absent', };
              },
              changedPathsFrom: async function changed(start: string,) {
                asked.push(start,);
                return rangeOf({
                  start: BASE,
                  paths: ['package/consumer/core/src/run.ts',],
                },);
              },
            },);
            expect(asked,).toStrictEqual([BASE,],);
            expect(decisions.map(function startOf(decision: CheckDecision,): string {
              return decision.start;
            },),).toStrictEqual([BASE, BASE,],);
            expect(decisions.map(function recordOfDecision(decision: CheckDecision,): string {
              return decision.record;
            },),).toStrictEqual(['never', 'never',],);
          },
        },),
        it({
          name: 'starts a deferred macOS check on the daily run only where something it reads changed since the last one',
          fn: async () => {
            /**
             What the daily run decided for a macOS check whose dependency changed since the daily run before it.
             */
            const decisions = await planOf({
              kind: 'schedule',
              headCommit: HEAD,
              baseCommit: '',
              dayStart: OLDER,
              checks: [MACOS_CHECK,],
              graph: GRAPH,
              cargoFolders: new Set<string>(),
              recordOf: function recordOf(): RecordState {
                return { kind: 'found', commit: RECORDED, };
              },
              changedPathsFrom: async function changed(start: string,) {
                return rangeOf({
                  start,
                  paths: ['package/logger/core/src/wait.ts',],
                },);
              },
            },);
            expect(decisions[0]?.run,).toBe(true,);
            expect(decisions[0]?.start,).toBe(OLDER,);
          },
        },),
      ],
    },),

    describe({
      name: outputLinesOf.name,
      children: [
        it({
          name: 'writes the run\'s own facts and each check\'s five answers, one per line',
          fn: async () => {
            /**
             What the lines say for one check that runs and one that must fail.
             */
            const lines = outputLinesOf({
              event: 'push',
              headCommit: HEAD,
              decisions: [
                {
                  id: 'build-consumer-core',
                  run: true,
                  start: RECORDED,
                  reason: 'reads a path since aaaaaaa',
                  record: 'on-success',
                  fail: false,
                },
                {
                  id: 'semantic-bridge-macos',
                  run: false,
                  start: WHOLE_TREE_START,
                  reason: 'the daily run owns it',
                  record: 'never',
                  fail: true,
                },
              ],
              recordsDetail: '1 run(s) read',
            },);
            expect(lines,).toStrictEqual([
              'event=push',
              `head=${HEAD}`,
              'records=1 run(s) read',
              'checks-run=build-consumer-core',
              'checks-failed=semantic-bridge-macos',
              'check-build-consumer-core-runs=true',
              `check-build-consumer-core-since=${RECORDED}`,
              'check-build-consumer-core-record=on-success',
              'check-build-consumer-core-carry=',
              'check-build-consumer-core-fail=false',
              'check-build-consumer-core-reason=reads a path since aaaaaaa',
              'check-semantic-bridge-macos-runs=false',
              `check-semantic-bridge-macos-since=${WHOLE_TREE_START}`,
              'check-semantic-bridge-macos-record=never',
              'check-semantic-bridge-macos-carry=',
              'check-semantic-bridge-macos-fail=true',
              'check-semantic-bridge-macos-reason=the daily run owns it',
            ],);
            expect(lines.some(function holdsNewline(line: string,): boolean {
              return line.includes('\n',);
            },),).toBe(false,);
          },
        },),
      ],
    },),

    //endregion The plan and its lines

    //region The catalogue's own invariants

    describe({
      name: 'CHECK_CATALOGUE',
      children: [
        it({
          name: 'names each check once, gives each one a marker and a record step name, and marks every check with the catalogue masthead',
          fn: async () => {
            /**
             Every check id, which must be unique.
             */
            const ids = CHECK_CATALOGUE.map(function idOf(check: PushCheck,): string {
              return check.id;
            },);
            expect(new Set(ids,).size,).toBe(ids.length,);
            /**
             Every record step name, which must be unique because it is what the store is read by.
             */
            const steps = CHECK_CATALOGUE.map(function stepOf(check: PushCheck,): string {
              return recordStepNameOf({ check, },);
            },);
            expect(new Set(steps,).size,).toBe(steps.length,);
            for (const check of CHECK_CATALOGUE) {
              expect(recordStepNameOf({ check, },),).toBe(`record ${check.id} ${check.marker}`,);
              expect(check.marker.startsWith('ci-push-checks-',),).toBe(true,);
            }
          },
        },),
        it({
          name: 'runs the container-limit unit task on every push and leaves every other fast-subset task to its range',
          fn: async () => {
            /**
             The checks the plan always starts.
             */
            const always = CHECK_CATALOGUE
              .filter(function alwaysRuns(check: PushCheck,): boolean {
                return check.alwaysRun;
              },)
              .map(function idOf(check: PushCheck,): string {
                return check.id;
              },);
            expect(always.includes('unit-container-limit-core',),).toBe(true,);
            expect(always.filter(function isUnitTask(id: string,): boolean {
              return id.startsWith('unit-',);
            },),).toStrictEqual(['unit-container-limit-core',],);
          },
        },),
        it({
          name: 'names the twelve tasks of the fast subsets, and the shared inputs that select every check',
          fn: async () => {
            /**
             The checks that select among the fast subsets, which are the build and unit tasks by name.
             */
            const fastSubset = CHECK_CATALOGUE.filter(function isFastSubset(check: PushCheck,): boolean {
              return check.id.startsWith('build-',) || check.id.startsWith('unit-',);
            },);
            expect(fastSubset.length,).toBe(12,);
            expect(fastSubset.every(function hasTask(check: PushCheck,): boolean {
              return check.task !== undefined;
            },),).toBe(true,);
            expect(SHARED_INPUT_PATTERNS,).toContain('package/monorepo-task/',);
            expect(SHARED_INPUT_PATTERNS,).toContain('.github/workflows/',);
            expect(SHARED_INPUT_PATTERNS,).toContain('chromapm.lock.json',);
          },
        },),
        it({
          name: 'starts the tests of the git-policy-cli tools when a push changes what they read',
          fn: async () => {
            const check = checkOfCatalogue('unit-git-policy-cli',);
            expect(check.task,).toBe('//package/git-policy/cli:test:unit',);
            for (const path of [
              'package/git-policy/cli/Cargo.toml',
              'package/git-policy/cli.container-tests/src/lib.rs',
              'package/git-policy/cli.e2e/src/lib.rs',
              'package/git-policy/cli.fuzz/BUILD',
              'package/git-policy/cli.mutation/src/lib.rs',
              'package/mutation-test/cli-cargo-mutants/Cargo.toml',
              'package/linter/monochromatic-lint.fuzz/bin/build-image.ts',
              'package/crate-release/cli/releasable-crates.json',
              'doc/planning/cli-git-source-layout-groups.json',
              'doc/planning/cli-git-zfs-account-companion-cost.md',
            ]) {
              expect(coverageOf({
                check,
                changed: rangeOf({ start: RECORDED, paths: [path,], }),
                graph: GRAPH,
              },).changeCount,).toBeGreaterThan(0,);
            }
            expect(coverageOf({
              check,
              changed: rangeOf({ start: RECORDED, paths: ['package/unrelated/core/src/index.ts',], }),
              graph: GRAPH,
            },).changeCount,).toBe(0,);
          },
        },),
        it({
          name: 'starts the rust-cli-fy suite when a push changes the crate or the crate it calls for its fs-id fixture',
          fn: async () => {
            const check = checkOfCatalogue('rust-cli-fy',);
            expect(check.task,).toBe('//package/fy/cli-rust:test',);
            expect(check.reads,).toStrictEqual(['package/fy/cli-rust/',],);
            expect(check.job,).toBe('heavy-linux',);
            expect(check.platform,).toBe('linux',);
            expect(check.wholeTree,).toBe(false,);
            expect(check.alwaysRun,).toBe(false,);
            const graph = manifestGraphOf([
              {
                path: 'package/fy/cli-rust/Cargo.toml',
                text: [
                  '[package]',
                  'name = "monochromatic-rust-cli-fy"',
                  '',
                  '[dev-dependencies]',
                  'monochromatic-fs-id = { path = "../../fs-id/core-rust", version = "=0.1.0" }',
                ].join('\n',),
              },
              {
                path: 'package/fs-id/core-rust/Cargo.toml',
                text: [
                  '[package]',
                  'name = "monochromatic-fs-id"',
                ].join('\n',),
              },
            ],);
            for (const path of [
              'package/fy/cli-rust/src/main.rs',
              'package/fy/cli-rust/tests/support/mod.rs',
              'package/fs-id/core-rust/src/lib.rs',
              'package/fs-id/core-rust/Cargo.lock',
            ]) {
              expect(coverageOf({
                check,
                changed: rangeOf({ start: RECORDED, paths: [path,], }),
                graph,
              },).changeCount,).toBeGreaterThan(0,);
            }
            expect(coverageOf({
              check,
              changed: rangeOf({ start: RECORDED, paths: ['package/unrelated/core/src/index.ts',], }),
              graph,
            },).changeCount,).toBe(0,);
          },
        },),
        it({
          name: 'starts the bash-poke terminal suite when a push changes the package it reads',
          fn: async () => {
            const check = checkOfCatalogue('bash-poke-tui',);
            expect(check.task,).toBe('//package/pi-plugin/bash-poke:test:tui',);
            expect(check.reads,).toStrictEqual(['package/pi-plugin/bash-poke/',],);
            expect(check.job,).toBe('heavy-linux',);
            expect(check.wholeTree,).toBe(false,);
            expect(check.alwaysRun,).toBe(false,);
            for (const path of [
              'package/pi-plugin/bash-poke/src/tui.expensive.unit.test.ts',
              'package/pi-plugin/bash-poke/package.json',
              'package/pi-plugin/bash-poke/README.md',
            ]) {
              expect(coverageOf({
                check,
                changed: rangeOf({ start: RECORDED, paths: [path,], }),
                graph: GRAPH,
              },).changeCount,).toBeGreaterThan(0,);
            }
            expect(coverageOf({
              check,
              changed: rangeOf({ start: RECORDED, paths: ['package/unrelated/core/src/index.ts',], }),
              graph: GRAPH,
            },).changeCount,).toBe(0,);
          },
        },),
        it({
          name: 'starts the real-tsrs integration suite when a push changes what it reads',
          fn: async () => {
            const check = checkOfCatalogue('tsrs-filter',);
            expect(check.task,).toBe('//package/monorepo-task/core-exec:test:tsrs-filter',);
            expect(check.reads,).toStrictEqual(['package/monorepo-task/core-exec/',],);
            expect(check.job,).toBe('heavy-linux',);
            expect(check.wholeTree,).toBe(false,);
            expect(check.alwaysRun,).toBe(false,);
            for (const path of [
              'package/monorepo-task/core-exec/src/tsrs-filter.expensive.unit.test.ts',
              'package/monorepo-task/core-exec/BUILD',
              'tsconfig.json',
            ]) {
              expect(coverageOf({
                check,
                changed: rangeOf({ start: RECORDED, paths: [path,], }),
                graph: GRAPH,
              },).changeCount,).toBeGreaterThan(0,);
            }
            expect(coverageOf({
              check,
              changed: rangeOf({ start: RECORDED, paths: ['package/unrelated/core/src/index.ts',], }),
              graph: GRAPH,
            },).changeCount,).toBe(0,);
          },
        },),
        it({
          name: 'starts the cargo-shadow Rust test suite when a push changes the package, its shadow-identity copies or the files its source guards read',
          fn: async () => {
            const check = checkOfCatalogue('cargo-shadow-suite',);
            expect(check.task,).toBe('//package/cargo-shadow/cli:test:push-check',);
            expect(check.reads,).toStrictEqual([
              'package/cargo-shadow/cli/',
              'package/pnpm-shadow/cli/src/shadow_identity/',
              'package/pnpm-shadow/cli/src/shadow_identity.rs',
              'package/pnpm-shadow/cli/src/shadow_identity_tests.rs',
              'package/pnpm-shadow/cli/tests/shadow_identity_copies.rs',
              'package/search-shadow/cli/src/shadow_identity/',
              'package/search-shadow/cli/src/shadow_identity.rs',
              'package/search-shadow/cli/src/shadow_identity_tests.rs',
              'package/search-shadow/cli/tests/shadow_identity_copies.rs',
              'package/test-harness/core-expect/src/disk-work.ts',
              'package/test-harness/core/src/allowances-beside-the-once-rule.ts',
              'package/test-harness/core/src/count-disk-work-for-a-test-in-another-language.ts',
              'package/test-harness/core/src/count-disk-work-in-a-trace.ts',
              'package/test-harness/core/src/count-disk-work-of-a-run.ts',
              'package/test-harness/core/src/disk-work-of-system-calls.data.ts',
              'package/test-harness/core/src/expect-disk-work-of-a-run.ts',
              'package/test-harness/core/src/read-one-line-of-strace.ts',
              'package/test-harness/core/src/scratch-root.ts',
              'package/git-policy/cli.container-tests/src/bin/run_test_container.rs',
              'package/git-policy/cli.container-tests/src/bin/build_test_image.rs',
              'package/git-policy/cli.mutation/src/bin/run_git_container_campaign.rs',
              'package/git-policy/cli.mutation/src/bin/check_planted_controls.rs',
              'package/git-policy/cli.container-tests/src/bin/run_fuzz_container.rs',
              'package/git-policy/cli.container-tests/src/bin/run_fuzz_controls.rs',
              'package/linter/monochromatic-lint/bin/mutate-container.ts',
              'package/linter/monochromatic-lint/bin/mutate-processors.ts',
              'package/linter/monochromatic-lint.fuzz/bin/container.ts',
              'package/linter/monochromatic-lint.fuzz/bin/planted-controls.ts',
              'package/forbidden-strings/cli/bin/test-container.ts',
              'package/forbidden-strings/cli/bin/guard-container.ts',
              'package/forbidden-strings/cli/bin/observe-guards-container.ts',
              'package/forbidden-strings/cli/bin/mutate-container.ts',
              'package/forbidden-strings/cli.fuzz/bin/smoke-container.ts',
              'package/forbidden-strings/core/bin/mutate-container.ts',
            ],);
            expect(check.job,).toBe('heavy-linux',);
            expect(check.wholeTree,).toBe(false,);
            expect(check.alwaysRun,).toBe(false,);
            for (const path of [
              'package/cargo-shadow/cli/src/lib.rs',
              'package/cargo-shadow/cli/README.md',
              'package/pnpm-shadow/cli/src/shadow_identity/arrival_marker.rs',
              'package/pnpm-shadow/cli/src/shadow_identity.rs',
              'package/pnpm-shadow/cli/src/shadow_identity_tests.rs',
              'package/pnpm-shadow/cli/tests/shadow_identity_copies.rs',
              'package/search-shadow/cli/src/shadow_identity/arrival_marker.rs',
              'package/search-shadow/cli/src/shadow_identity.rs',
              'package/search-shadow/cli/src/shadow_identity_tests.rs',
              'package/search-shadow/cli/tests/shadow_identity_copies.rs',
              'package/test-harness/core/src/count-disk-work-for-a-test-in-another-language.ts',
              'package/git-policy/cli.container-tests/src/bin/run_test_container.rs',
              'package/git-policy/cli.container-tests/src/bin/run_fuzz_container.rs',
              'package/linter/monochromatic-lint/bin/mutate-container.ts',
              'package/linter/monochromatic-lint.fuzz/bin/planted-controls.ts',
              'package/forbidden-strings/cli/bin/guard-container.ts',
              'package/forbidden-strings/cli.fuzz/bin/smoke-container.ts',
              'package/forbidden-strings/core/bin/mutate-container.ts',
            ]) {
              expect(coverageOf({
                check,
                changed: rangeOf({ start: RECORDED, paths: [path,], }),
                graph: GRAPH,
              },).changeCount,).toBeGreaterThan(0,);
            }
            for (const path of [
              'package/unrelated/core/src/index.ts',
              'package/logger/core/src/run.ts',
              'package/git-policy/cli/src/other.ts',
              'package/pnpm-shadow/cli/src/other.rs',
            ]) {
              expect(coverageOf({
                check,
                changed: rangeOf({ start: RECORDED, paths: [path,], }),
                graph: GRAPH,
              },).changeCount,).toBe(0,);
            }
          },
        },),
        it({
          name: 'keeps every check of another operating system out of the push jobs the plan selects',
          fn: async () => {
            for (const check of CHECK_CATALOGUE) {
              if (check.platform === 'linux') continue;
              expect(decideCheck({
                check,
                kind: 'push-main',
                evidence: {
                  record: { kind: 'found', commit: RECORDED, },
                  coverage: {
                    start: RECORDED,
                    matched: [],
                    changeCount: 0,
                  },
                },
              },).run,).toBe(false,);
            }
          },
        },),
      ],
    },),

    //endregion The catalogue's own invariants

    //region The runner the entry is built on

    describe({
      name: 'runProgram',
      children: [
        it({
          name: 'finds the stand-in program it is given and answers it with the status Git would report',
          fn: async () => {
            /**
             The runner under test, imported here so the seam's own export is what is exercised.
             */
            const { runProgram, } = await import('../dist/final/node/ci-push-checks-testing.mjs',);
            /**
             What the runner answered for a program that exits 3 having written to both streams.
             */
            const answer = await runProgram({
              program: 'sh',
              args: ['-c', 'echo out; echo err >&2; exit 3',],
            },);
            expect(answer.code,).toBe(3,);
            expect(answer.stdout.trim(),).toBe('out',);
            expect(answer.stderr.trim(),).toBe('err',);
          },
        },),
        it({
          name: 'answers a program that exits zero with its own text and status zero',
          fn: async () => {
            /**
             The runner under test.
             */
            const runner: ProgramRunner = (await import('../dist/final/node/ci-push-checks-testing.mjs',)).runProgram;
            /**
             What the runner answered for a program that writes one word.
             */
            const answer = await runner({
              program: 'sh',
              args: ['-c', 'echo hello',],
            },);
            expect(answer,).toStrictEqual({
              code: 0,
              stdout: 'hello\n',
              stderr: '',
            },);
          },
        },),
        it({
          name: 'answers a program that ends before it reads its input with that program\'s own status, never a broken pipe',
          fn: async () => {
            /**
             The runner under test.
             */
            const { runProgram, } = await import('../dist/final/node/ci-push-checks-testing.mjs',);
            /**
             Four times Linux's default pipe capacity of 65,536 bytes (pipe(7)), so the write is still under way when the
             program has already ended and the pipe refuses the rest: the EPIPE that ended the plan in run 47671491057.
             */
            const inputBeyondOnePipe = 'x'.repeat(4 * 65_536,);
            /**
             What the runner answered for a program that writes one line to its error stream and ends unread.
             */
            const answer = await runProgram({
              program: 'sh',
              args: ['-c', 'echo gone >&2; exit 4',],
              input: inputBeyondOnePipe,
            },);
            expect(answer.code,).toBe(4,);
            expect(answer.stderr.trim(),).toBe('gone',);
          },
        },),
      ],
    },),

    //endregion The runner the entry is built on
  ],
},);
