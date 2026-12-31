/**
 Controls for the crate sample profiles of the closure rule, Rust lint and Rust tests checks: one crate for each way a
 job treats crates with the least measured time, a changed job file, composite action or workflow line selecting the
 sample, shared settings still selecting every crate, and the plan's answers over the recorded range of run 51912606032.
 */

import { readFileSync, } from 'node:fs';
import { join, } from 'node:path';
import { fileURLToPath, } from 'node:url';

import {
  describe,
  expect,
  it,
} from '@monochromatic-dev/test-harness-core/ts';

import {
  CHECK_CATALOGUE,
  planOf,
  type ChangedPaths,
  type CheckDecision,
  type DependencyGraph,
  type PushCheck,
  type RecordState,
} from '../dist/final/node/ci-push-checks-testing.mjs';
import {
  jobProgramFilesOf,
  sampleTestRunWaysOf,
  type PackageTestTarget,
} from '../dist/final/node/ci-push-checks-package-testing.mjs';
import {
  CLOSURE_RUST_SHARED_INPUT_PATTERNS,
  closureSampleOf,
  preparedClosureCratesOf,
  preparedClosureFoldersOf,
  selectClosurePackages,
} from '../dist/final/node/ci-push-checks-closure-testing.mjs';
import {
  decideRustLintCheck,
  RUST_LINT_SHARED_INPUT_PATTERNS,
  rustLintSampleOf,
} from '../dist/final/node/ci-push-checks-rust-lint-testing.mjs';
import {
  decideRustTestsCheck,
  FIREFOX_NEED,
  rustTestsSampleOf,
  type TestableCrates,
} from '../dist/final/node/ci-push-checks-rust-tests-testing.mjs';
import range from './ci-push-checks-rust-lint-recorded-range/fixture.json' with { type: 'json', };

/**
 A commit the ranges start at.
 */
const BASE = 'a'.repeat(40,);
/**
 The commit under test.
 */
const HEAD = 'b'.repeat(40,);
/**
 An empty dependency graph.
 */
const NO_GRAPH: DependencyGraph = {
  folderOfName: new Map(),
  declares: new Map(),
};
/**
 The crate folders the invented cases use.
 */
const CRATES = [
  'package/async-prompt/cli',
  'package/catalog-specifier/core-rust',
  'package/common-folder/core-rust',
  'package/ide/app',
  'package/logger/core',
  'package/system-monitor/app',
];
/**
 The repository root.
 */
const REPOSITORY_ROOT = fileURLToPath(new URL('../../../../', import.meta.url,),);

/**
 A range of some paths from a commit.

 @param paths - the changed paths

 @returns the range

 @example
 ```ts
 rangeOf(['package/a/core/src/lib.rs']);
 ```
 */
function rangeOf(paths: readonly string[],): ChangedPaths {
  return {
    start: BASE,
    paths: new Set(paths,),
  };
}

/**
 One package target, with an optional window test.

 @param folder - the crate folder

 @param windowTest - whether it declares a window test

 @returns the target

 @example
 ```ts
 targetOf('package/a/core');
 ```
 */
function targetOf(folder: string, windowTest = false,): PackageTestTarget {
  return {
    folder,
    unitTestTask: '',
    typeCheckTask: '',
    windowTestTask: windowTest ? `//${folder}:test.wayland` : '',
    testTasks: [],
    lintTasks: [],
    taskDependencyFolders: [],
    tsconfigFolders: [],
    outsideReads: [],
  };
}

/**
 The tested crates of the invented cases.

 @param folders - the crate folders

 @returns what can be tested

 @example
 ```ts
 testableOf(CRATES);
 ```
 */
function testableOf(folders: readonly string[],): TestableCrates {
  return {
    tested: new Map(folders.map(function entryOf(folder: string,): readonly [string, PackageTestTarget] {
      return [folder, targetOf(folder, folder.includes('ide',),),] as const;
    },),),
    leftOut: new Set(),
    present: new Set(folders,),
    sharedInputs: [],
    cargoGraph: NO_GRAPH,
  };
}

/**
 One check of the catalogue by its id.

 @param id - the check's id

 @returns the check

 @example
 ```ts
 checkOf('rust-lint');
 ```
 */
function checkOf(id: string,): PushCheck {
  /**
   The check found.
   */
  const check = CHECK_CATALOGUE.find(function isThis(candidate: PushCheck,): boolean {
    return candidate.id === id;
  },);
  if (check === undefined) throw new Error(`the catalogue holds no ${id}`,);
  return check;
}

/**
 The text of the files in this checkout that exist.

 @param paths - the paths to read

 @returns each file's text by its path

 @example
 ```ts
 await checkoutTextsOf(['pants.toml']);
 ```
 */
async function checkoutTextsOf(paths: readonly string[],): Promise<ReadonlyMap<string, string>> {
  return new Map(paths.flatMap(function textOf(path: string,): readonly (readonly [string, string])[] {
    try {
      return [[path, readFileSync(join(REPOSITORY_ROOT, path,), 'utf8',),],];
    }
    catch (error) {
      void String(error,);
      return [];
    }
  },),);
}

await describe({
  name: '',
  children: [
    describe({
      name: 'one crate for each way with the least time',
      children: [
        it({
          name: 'builds the closure profile and reads the prepared crates from their manifests',
          fn: async () => {
            /**
             The measured time of each invented crate.
             */
            const times = new Map([
              ['package/a/core', 5,],
              ['package/b/core', 1,],
              ['package/ide/app', 9,],
              ['package/system-monitor/app', 3,],
            ],);
            /**
             The closure profile with the invented times.
             */
            const profile = {
              ...closureSampleOf({
                folders: times.keys(),
                preparedFolders: new Set(['package/ide/app',],),
              },),
              costOf: function costOf(folder: string,): number {
                return times.get(folder,) ?? 0;
              },
            };
            /**
             The chosen crate by way.
             */
            const sample = sampleTestRunWaysOf({ profile, },);
            expect(sample.ways.get('plain',),).toBe('package/b/core',);
            expect(sample.ways.get('system-packages',),).toBe('package/system-monitor/app',);
            expect(sample.ways.get('prepared',),).toBe('package/ide/app',);
            expect(sample.missing,).toStrictEqual([],);
            expect(preparedClosureFoldersOf({
              texts: new Map([
                ['package/ide/app/monochromatic-lint.prerequisites.jsonc', '{"ide-runtime-artifacts": true}',],
                ['package/terminal/app/monochromatic-lint.prerequisites.jsonc', '{"libghostty-offline-inputs": true}',],
                ['package/a/core/monochromatic-lint.prerequisites.jsonc', '{"pkg-config": ["gtk4"]}',],
              ],),
            },),).toStrictEqual(new Set(['package/ide/app', 'package/terminal/app',],),);
            expect(await preparedClosureCratesOf({
              folders: ['package/ide/app', 'package/b/core',],
              headCommit: HEAD,
              textAt: async function textAt({ path, },): Promise<string> {
                return path.startsWith('package/ide/',) ? '{"ide-runtime-artifacts": true}' : '';
              },
            },),).toStrictEqual(new Set(['package/ide/app',],),);
          },
        },),
        it({
          name: 'takes a crate nobody has measured for dearer than the source navigator, in each of the three samples',
          fn: async () => {
            for (const profile of [
              closureSampleOf({ folders: [], },),
              rustLintSampleOf({ folders: [], },),
              rustTestsSampleOf({ tested: new Map(), },),
            ]) {
              const measured = profile.costOf?.('package/ide/app',) ?? Number.NaN;
              expect(profile.costOf?.('package/demo/not-measured-yet',),).toBeGreaterThan(measured,);
            }
          },
        },),
        it({
          name: 'builds the Rust lint profile and makes a Windows target its own way',
          fn: async () => {
            /**
             The lint profile with one crate declaring the Windows Clippy target.
             */
            const profile = rustLintSampleOf({
              folders: CRATES,
              buildTextOf: function buildText(folder: string,): string {
                return folder === 'package/ide/app' ? 'adhoc_tool(\n    name="lint.clippy.windows",\n)\n' : '';
              },
            },);
            /**
             The chosen crate by way.
             */
            const sample = sampleTestRunWaysOf({ profile, },);
            expect(sample.ways.get('windows-target',),).toBe('package/ide/app',);
            expect(sample.ways.get('build-prerequisite',),).toBe('package/ide/app',);
            expect(sample.ways.get('plain',),).not.toBe('package/ide/app',);
          },
        },),
        it({
          name: 'builds the Rust tests profile and makes each runner need kind its own way',
          fn: async () => {
            /**
             The tests profile with one crate naming three need kinds.
             */
            const profile = rustTestsSampleOf({
              tested: testableOf(CRATES,).tested,
              needs: [
                {
                  folder: 'package/async-prompt/cli',
                  needs: ['apt:fish', 'tool:zig', FIREFOX_NEED, 'crates:package/logger/core',],
                },
              ],
            },);
            /**
             The chosen crate by way.
             */
            const sample = sampleTestRunWaysOf({ profile, },);
            expect(sample.ways.get('window-test',),).toBe('package/ide/app',);
            expect(sample.ways.get('build-prerequisite',),).toBe('package/ide/app',);
            expect(sample.ways.get('apt:',),).toBe('package/async-prompt/cli',);
            expect(sample.ways.get('tool:',),).toBe('package/async-prompt/cli',);
            expect(sample.ways.get(FIREFOX_NEED,),).toBe('package/async-prompt/cli',);
            expect(sample.ways.get('crates:',),).toBe('package/async-prompt/cli',);
          },
        },),
      ],
    },),
    describe({
      name: 'a changed job file, composite action or workflow line',
      children: [
        it({
          name: 'checks the closure sample for a changed job file and action, and every crate for the toolchain',
          fn: async () => {
            /**
             The closure job program the invented ranges change.
             */
            const jobProgram = 'package/monorepo-task/core-exec/src/ci-push-checks-closure-changed.ts';
            /**
             The composite action the job uses.
             */
            const action = '.github/actions/repo-tools-setup/action.yml';
            for (const path of [jobProgram, action,]) {
              /**
               The selection for this changed path.
               */
              const selected = selectClosurePackages({
                changed: rangeOf([path,],),
                graph: NO_GRAPH,
                cargoFolders: new Set(CRATES,),
                redPackages: [],
                jobFiles: [jobProgram, action,],
              },);
              expect(selected.all,).toBe(false,);
              expect(selected.note,).toContain(path,);
              expect(selected.note,).toContain('; the sample adds ',);
              expect(selected.note,).toContain('crate(s)',);
              expect(selected.packages.length,).toBeLessThan(CRATES.length,);
            }
            expect(selectClosurePackages({
              changed: rangeOf(['.github/actions/rust-toolchain-setup/action.yml',],),
              graph: NO_GRAPH,
              cargoFolders: new Set(CRATES,),
              redPackages: [],
              jobFiles: ['.github/actions/rust-toolchain-setup/action.yml',],
            },).all,).toBe(true,);
            expect(selectClosurePackages({
              changed: rangeOf(['package/monorepo-task/core-exec/src/rust-toolchain-setup.ts',],),
              graph: NO_GRAPH,
              cargoFolders: new Set(CRATES,),
              redPackages: [],
              jobFiles: ['package/monorepo-task/core-exec/src/rust-toolchain-setup.ts',],
            },).all,).toBe(true,);
            expect(CLOSURE_RUST_SHARED_INPUT_PATTERNS,).not.toContain(action,);
          },
        },),
        it({
          name: 'lints the Rust sample for a changed job file, action or workflow line, and every crate for settings',
          fn: async () => {
            /**
             The Rust lint job program the invented ranges change.
             */
            const jobProgram = 'package/monorepo-task/core-exec/src/ci-push-checks-rust-lint-job-run.ts';
            /**
             The composite action the job uses.
             */
            const action = '.github/actions/repo-tools-setup/action.yml';
            /**
             The workflow that defines the job.
             */
            const workflow = '.github/workflows/push-checks.yml';
            /**
             The workflow after a change to this job's lines.
             */
            const ownChange = 'jobs:\n  rust-lint:\n    steps:\n      - name: Run\n        run: echo changed\n';
            /**
             The workflow after a change to another job's lines.
             */
            const otherChange = 'jobs:\n  rust-lint:\n    steps:\n      - name: Run\n        run: echo one\n  other:\n    steps:\n      - name: Run\n        run: echo changed\n';
            /**
             The three cases that select the sample.
             */
            const cases = [
              {
                paths: [jobProgram,],
                jobFiles: [jobProgram,],
                textAt: async function noText(): Promise<string> {
                  return '';
                },
              },
              {
                paths: [action,],
                jobFiles: [action,],
                textAt: async function noText(): Promise<string> {
                  return '';
                },
              },
              {
                paths: [workflow,],
                jobFiles: ['.github/actions/pants-setup/action.yml',],
                textAt: async function textAt({ commit, path, }: { readonly commit: string; readonly path: string },): Promise<string> {
                  return path !== workflow
                    ? ''
                    : commit === BASE
                      ? 'jobs:\n  rust-lint:\n    steps:\n      - name: Run\n        run: echo one\n'
                      : ownChange;
                },
              },
            ];
            for (const one of cases) {
              // oxlint-disable-next-line eslint/no-await-in-loop -- one case at a time keeps its failure readable
              const decision = await decideRustLintCheck({
                record: { kind: 'found', commit: BASE, state: 'state=0', },
                kind: 'push-main',
                requestChanged: { start: '', paths: new Set(), },
                changedPathsFrom: async function changed(): Promise<ChangedPaths> {
                  return rangeOf(one.paths,);
                },
                graph: NO_GRAPH,
                cargoFolders: new Set(CRATES,),
                headCommit: HEAD,
                textAt: async function textAtOf(request: { readonly commit: string; readonly path: string },): Promise<string> {
                  return await one.textAt(request,);
                },
                jobFilesFrom: async function jobFiles(): Promise<readonly string[]> {
                  return one.jobFiles;
                },
                buildTextOf: function built(): string {
                  return '';
                },
              },);
              expect(decision.run,).toBe(true,);
              expect(decision.reason,).toContain('a program that runs the Rust lint check changed',);
              expect(decision.reason,).toContain('; the sample adds ',);
              expect(decision.reason,).toContain('crate(s)',);
            }
            /**
             The decision for a workflow change outside this job's lines.
             */
            const unrelated = await decideRustLintCheck({
              record: { kind: 'found', commit: BASE, state: 'state=0', },
              kind: 'push-main',
              requestChanged: { start: '', paths: new Set(), },
              changedPathsFrom: async function changed(): Promise<ChangedPaths> {
                return rangeOf([workflow,],);
              },
              graph: NO_GRAPH,
              cargoFolders: new Set(CRATES,),
              headCommit: HEAD,
              textAt: async function textAt({ commit, path, }: { readonly commit: string; readonly path: string },): Promise<string> {
                return path !== workflow
                  ? ''
                  : commit === BASE
                    ? 'jobs:\n  rust-lint:\n    steps:\n      - name: Run\n        run: echo one\n'
                    : otherChange;
              },
              jobFilesFrom: async function jobFiles(): Promise<readonly string[]> {
                return ['.github/actions/pants-setup/action.yml',];
              },
            },);
            expect(unrelated.run,).toBe(false,);
            for (const setting of ['clippy.toml', 'rustfmt.toml', '.cargo/config.toml', '.github/actions/rust-toolchain-setup/action.yml',]) {
              /**
               The decision for this shared setting.
               */
              // oxlint-disable-next-line eslint/no-await-in-loop -- one setting is one case
              const decision = await decideRustLintCheck({
                record: { kind: 'found', commit: BASE, state: 'state=0', },
                kind: 'push-main',
                requestChanged: { start: '', paths: new Set(), },
                changedPathsFrom: async function changed(): Promise<ChangedPaths> {
                  return rangeOf([setting,],);
                },
                graph: NO_GRAPH,
                cargoFolders: new Set(CRATES,),
                headCommit: HEAD,
                textAt: async function noText(): Promise<string> {
                  return '';
                },
              },);
              expect(decision.packages.split(' '),).toHaveLength(CRATES.length,);
            }
            expect(RUST_LINT_SHARED_INPUT_PATTERNS,).not.toContain(action,);
          },
        },),
        it({
          name: 'tests the Rust sample for a changed job file, action or workflow line, and every crate for shared settings',
          fn: async () => {
            /**
             The Rust tests job program the invented ranges change.
             */
            const jobProgram = 'package/monorepo-task/core-exec/src/ci-push-checks-rust-tests-changed.ts';
            /**
             The composite action the job uses.
             */
            const action = '.github/actions/repo-tools-setup/action.yml';
            /**
             The workflow that defines the job.
             */
            const workflow = '.github/workflows/push-checks.yml';
            /**
             The decision for a changed job program.
             */
            const one = await decideRustTestsCheck({
              record: { kind: 'found', commit: BASE, state: 'state=0', },
              kind: 'push-main',
              requestChanged: { start: '', paths: new Set(), },
              changedPathsFrom: async function changed(): Promise<ChangedPaths> {
                return rangeOf([jobProgram,],);
              },
              testable: testableOf(CRATES,),
              headCommit: HEAD,
              textAt: async function noText(): Promise<string> {
                return '';
              },
              jobFilesFrom: async function jobFiles(): Promise<readonly string[]> {
                return [jobProgram, action,];
              },
            },);
            expect(one.run,).toBe(true,);
            expect(one.reason,).toContain('a program that runs the Rust tests changed',);
            expect(one.reason,).toContain('; the sample adds ',);
            expect(one.reason,).toContain('crate(s)',);
            expect(one.packages,).toContain('package/ide/app',);
            await Promise.all([
              'package/monorepo-task/core-exec/src/cargo-nextest-wrapper.ts',
              'package/monorepo-task/core-exec/src/cargo-nextest-wrapper-ends-a-hanging-test.toml',
            ].map(async function startsTheSample(found: string,): Promise<void> {
              /**
               The decision for a changed file the job finds on its search path and no program of it imports.
               */
              const foundDecision = await decideRustTestsCheck({
                record: { kind: 'found', commit: BASE, state: 'state=0', },
                kind: 'push-main',
                requestChanged: { start: '', paths: new Set(), },
                changedPathsFrom: async function changed(): Promise<ChangedPaths> {
                  return rangeOf([found,],);
                },
                testable: testableOf(CRATES,),
                headCommit: HEAD,
                textAt: async function noText(): Promise<string> {
                  return '';
                },
                jobFilesFrom: async function jobFiles(): Promise<readonly string[]> {
                  return [jobProgram, action,];
                },
              },);
              expect(foundDecision.run,).toBe(true,);
              expect(foundDecision.reason,).toContain(found,);
              expect(foundDecision.reason,).toContain('; the sample adds ',);
            },),);
            /**
             The decision for a changed composite action.
             */
            const actionDecision = await decideRustTestsCheck({
              record: { kind: 'found', commit: BASE, state: 'state=0', },
              kind: 'push-main',
              requestChanged: { start: '', paths: new Set(), },
              changedPathsFrom: async function changed(): Promise<ChangedPaths> {
                return rangeOf([action,],);
              },
              testable: testableOf(CRATES,),
              headCommit: HEAD,
              textAt: async function noText(): Promise<string> {
                return '';
              },
              jobFilesFrom: async function jobFiles(): Promise<readonly string[]> {
                return [action,];
              },
            },);
            expect(actionDecision.run,).toBe(true,);
            expect(actionDecision.reason,).toContain(action,);
            /**
             The decision for a changed workflow line of this job.
             */
            const workflowDecision = await decideRustTestsCheck({
              record: { kind: 'found', commit: BASE, state: 'state=0', },
              kind: 'push-main',
              requestChanged: { start: '', paths: new Set(), },
              changedPathsFrom: async function changed(): Promise<ChangedPaths> {
                return rangeOf([workflow,],);
              },
              testable: testableOf(CRATES,),
              headCommit: HEAD,
              textAt: async function textAt({ commit, path, }: { readonly commit: string; readonly path: string },): Promise<string> {
                return path !== workflow
                  ? ''
                  : commit === BASE
                    ? 'jobs:\n  rust-tests:\n    steps:\n      - name: Run\n        run: echo one\n'
                    : 'jobs:\n  rust-tests:\n    steps:\n      - name: Run\n        run: echo two\n';
              },
              jobFilesFrom: async function jobFiles(): Promise<readonly string[]> {
                return ['.github/actions/pants-setup/action.yml',];
              },
            },);
            expect(workflowDecision.run,).toBe(true,);
            expect(workflowDecision.reason,).toContain(workflow,);
            /**
             The decision for a changed toolchain action.
             */
            const toolchain = await decideRustTestsCheck({
              record: { kind: 'found', commit: BASE, state: 'state=0', },
              kind: 'push-main',
              requestChanged: { start: '', paths: new Set(), },
              changedPathsFrom: async function changed(): Promise<ChangedPaths> {
                return rangeOf(['.github/actions/rust-toolchain-setup/action.yml',],);
              },
              testable: testableOf(CRATES,),
              headCommit: HEAD,
              textAt: async function noText(): Promise<string> {
                return '';
              },
            },);
            expect(toolchain.packages.split(' '),).toHaveLength(CRATES.length,);
          },
        },),
      ],
    },),
    describe({
      name: 'the plan over the recorded range of run 51912606032',
      children: [
        it({
          name: 'answers the sample for the three Rust jobs and keeps the rust-ubuntu entry selections',
          fn: async () => {
            /**
             The three checks whose plan answers are held here.
             */
            const checks = ['closure-rust', 'rust-lint', 'rust-tests',].map(checkOf,);
            /**
             The invented job file lists of the three checks.
             */
            const jobFiles = new Map<string, readonly string[]>([
              ['closure-rust', ['package/monorepo-task/core-exec/src/ci-push-checks-types.ts', 'package/monorepo-task/core-exec/src/rust-ubuntu-packages.ts',],],
              ['rust-lint', ['package/monorepo-task/core-exec/src/ci-push-checks-job-steps.ts', 'package/monorepo-task/core-exec/src/rust-ubuntu-packages.ts',],],
              ['rust-tests', ['package/monorepo-task/core-exec/src/ci-push-checks-job-files-as-shared-inputs.ts', 'package/monorepo-task/core-exec/src/rust-ubuntu-packages.ts',],],
            ],);
            /**
             The lint configuration text the check chooser reads.
             */
            const config = readFileSync(join(REPOSITORY_ROOT, 'monochromatic-lint.config.jsonc',), 'utf8',);
            /**
             The plan's answers.
             */
            const decisions = await planOf({
              kind: 'push-main',
              headCommit: range.head,
              baseCommit: '',
              dayStart: '',
              checks,
              graph: NO_GRAPH,
              cargoFolders: new Set(CRATES,),
              testableCrates: testableOf(CRATES,),
              recordOf: function recordOf(): RecordState {
                return { kind: 'found', commit: range.start, state: 'state=0', };
              },
              changedPathsFrom: async function changed(): Promise<ChangedPaths> {
                return {
                  start: range.start,
                  paths: new Set(range.paths,),
                };
              },
              textAt: async function textAt({ commit, path, }: { readonly commit: string; readonly path: string },): Promise<string> {
                if (path === 'package/monorepo-task/core-exec/src/rust-ubuntu-packages.ts') {
                  return commit === range.start ? range.rustUbuntu.before : range.rustUbuntu.after;
                }
                if (path === 'monochromatic-lint.config.jsonc') return config;
                return '';
              },
              jobFilesReaders: new Map([...jobFiles,].map(function entryOf([id, files,]: readonly [string, readonly string[]],): readonly [string, () => Promise<readonly string[]>] {
                return [
                  id,
                  async function read(): Promise<readonly string[]> {
                    return files;
                  },
                ] as const;
              },),),
              rootImpactReaders: new Map([[
                'closure-rust',
                async function impact(): Promise<{ readonly all: boolean; readonly reason: string; readonly reached: readonly string[]; readonly listed: readonly string[] }> {
                  return { all: false, reason: '', reached: [], listed: [], };
                },
              ],]),
              buildTextOf: function built(): string {
                return '';
              },
            },);
            /**
             Each check's decision by id.
             */
            const byId = new Map(decisions.map(function entryOf(decision: CheckDecision,): readonly [string, CheckDecision] {
              return [decision.id, decision,] as const;
            },),);
            /**
             What each check's profile chooses.
             */
            const samples = new Map([
              ['closure-rust', sampleTestRunWaysOf({ profile: closureSampleOf({ folders: CRATES, },), }),],
              ['rust-lint', sampleTestRunWaysOf({ profile: rustLintSampleOf({ folders: CRATES, },), }),],
              ['rust-tests', sampleTestRunWaysOf({ profile: rustTestsSampleOf({ tested: testableOf(CRATES,).tested, },), }),],
            ],);
            for (const id of ['closure-rust', 'rust-lint', 'rust-tests',]) {
              /**
               The decision for this check.
               */
              const decision = byId.get(id,);
              if (decision === undefined) throw new Error(`the plan holds no ${id}`,);
              expect(decision.run,).toBe(true,);
              expect(decision.packages,).toContain('package/system-monitor/app',);
              expect(decision.reason,).toContain('; the sample adds ',);
              expect(decision.reason,).toContain('crate(s)',);
              for (const folder of samples.get(id,)
                ?.ways.values() ?? []) expect(decision.packages,).toContain(folder,);
            }
            expect(await jobProgramFilesOf({
              job: 'rust-lint',
              buildTextOf: function built(): string {
                return '';
              },
              textsOf: checkoutTextsOf,
              folderOfName: new Map(),
            },),).toContain('.github/actions/repo-tools-setup/action.yml',);
          },
        },),
      ],
    },),
  ],
},);
