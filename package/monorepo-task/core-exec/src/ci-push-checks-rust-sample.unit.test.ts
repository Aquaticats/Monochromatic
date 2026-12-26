/**
 Controls for the crate samples of the closure rule, Rust lint and Rust tests checks: one crate for each way a job
 treats crates with the least measured time, a changed job file, composite action or workflow line selecting the sample,
 shared settings still selecting every crate, and the plan's answers over the recorded range of run 51912606032.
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
  type DependencyGraph,
  type PushCheck,
} from '../dist/final/node/ci-push-checks-testing.mjs';
import {
  jobProgramFilesOf,
  sampleWaysOf,
  type PackageTestTarget,
} from '../dist/final/node/ci-push-checks-package-testing.mjs';
import {
  CLOSURE_RUST_SHARED_INPUT_PATTERNS,
  preparedClosureCratesOf,
  sampleClosureCratesOf,
  selectClosurePackages,
} from '../dist/final/node/ci-push-checks-closure-testing.mjs';
import {
  decideRustLintCheck,
  RUST_LINT_SHARED_INPUT_PATTERNS,
  sampleRustLintCratesOf,
} from '../dist/final/node/ci-push-checks-rust-lint-testing.mjs';
import {
  decideRustTestsCheck,
  sampleRustTestsCratesOf,
  type TestableCrates,
} from '../dist/final/node/ci-push-checks-rust-tests-testing.mjs';
import range from './ci-push-checks-rust-lint-recorded-range/fixture.json' with { type: 'json', };

const BASE = 'a'.repeat(40,);
const HEAD = 'b'.repeat(40,);
const NO_GRAPH: DependencyGraph = {
  folderOfName: new Map(),
  declares: new Map(),
};
const CRATES = [
  'package/async-prompt/cli',
  'package/catalog-specifier/core-rust',
  'package/ide/app',
  'package/logger/core',
  'package/system-monitor/app',
];
const WINDOW_BUILD = 'adhoc_tool(\n    name="test.wayland",\n)\n';

function rangeOf(paths: readonly string[],): ChangedPaths {
  return {
    start: BASE,
    paths: new Set(paths,),
  };
}

function targetOf(folder: string, windowTest = false,): PackageTestTarget {
  return {
    folder,
    unitTestTask: '',
    typeCheckTask: '',
    windowTestTask: windowTest ? `//${folder}:test.wayland` : '',
    testTasks: [],
    taskDependencyFolders: [],
    tsconfigFolders: [],
    outsideReads: [],
  };
}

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

function checkOf(id: string,): PushCheck {
  const check = CHECK_CATALOGUE.find((candidate,) => candidate.id === id);
  if (check === undefined) throw new Error(`the catalogue holds no ${id}`,);
  return check;
}

async function checkoutTextsOf(paths: readonly string[],): Promise<ReadonlyMap<string, string>> {
  return new Map(paths.flatMap(function textOf(path: string,) {
    try {
      return [[path, readFileSync(join(REPOSITORY_ROOT, path,), 'utf8'),],] as const;
    }
    catch (error) {
      void String(error,);
      return [];
    }
  },),);
}

const REPOSITORY_ROOT = fileURLToPath(new URL('../../../../', import.meta.url,),);

await describe({
  name: '',
  children: [
    describe({
      name: 'one crate for each way with the least time',
      children: [
        it({
          name: 'chooses the least-time crate of each closure way, reporting a missing way',
          fn: async () => {
            const times = new Map([
              ['package/a/core', 5,],
              ['package/b/core', 1,],
              ['package/ide/app', 9,],
              ['package/system-monitor/app', 3,],
            ],);
            const sample = sampleClosureCratesOf({
              folders: times.keys(),
              preparedFolders: new Set(['package/ide/app',],),
              millisecondsOf: (folder,) => times.get(folder,) ?? 0,
            },);
            expect(sample.ways.get('plain',),).toBe('package/b/core',);
            expect(sample.ways.get('system-packages',),).toBe('package/system-monitor/app',);
            expect(sample.ways.get('prepared',),).toBe('package/ide/app',);
            expect(sample.missing,).toStrictEqual([],);
            expect(await preparedClosureCratesOf({
              folders: ['package/ide/app', 'package/b/core',],
              headCommit: HEAD,
              textAt: async ({ path, },) => path.startsWith('package/ide/',) ? '{"ide-runtime-artifacts": true}' : '',
            },),).toStrictEqual(new Set(['package/ide/app',],),);
          },
        },),
        it({
          name: 'chooses the least-time crate of each Rust lint way, the Windows target among them',
          fn: async () => {
            expect(sampleRustLintCratesOf({
              folders: CRATES,
              buildTextOf: (folder,) => folder === 'package/ide/app' ? 'adhoc_tool(\n    name="lint.clippy.windows",\n)\n' : '',
            },).ways.get('windows-target',),).toBe('package/ide/app',);
            expect(sampleRustLintCratesOf({ folders: CRATES, },).ways.get('build-prerequisite',),).toBe('package/ide/app',);
            expect(sampleRustLintCratesOf({ folders: CRATES, },).ways.get('plain',),).not.toBe('package/ide/app',);
          },
        },),
        it({
          name: 'chooses the least-time crate of each Rust tests way, the window test and each need kind among them',
          fn: async () => {
            const sample = sampleRustTestsCratesOf({
              tested: testableOf(CRATES,).tested,
              needs: [
                {
                  folder: 'package/async-prompt/cli',
                  needs: ['apt:fish', 'tool:zig', 'crates:package/logger/core',],
                  reason: 'fixture',
                },
              ],
            },);
            expect(sample.ways.get('window-test',),).toBe('package/ide/app',);
            expect(sample.ways.get('build-prerequisite',),).toBe('package/ide/app',);
            expect(sample.ways.get('apt:',),).toBe('package/async-prompt/cli',);
            expect(sample.ways.get('tool:',),).toBe('package/async-prompt/cli',);
            expect(sample.ways.get('crates:',),).toBe('package/async-prompt/cli',);
            expect(sample.sample,).toContain('package/async-prompt/cli',);
          },
        },),
        it({
          name: 'reports how one generic sample ties and keeps every way once',
          fn: async () => {
            expect(sampleWaysOf({
              folders: ['package/b/core', 'package/a/core',],
              allWays: ['plain', 'used',],
              waysOf: () => ['plain', 'used',],
              millisecondsOf: () => 10,
            },).sample,).toStrictEqual(['package/a/core',],);
          },
        },),
      ],
    },),
    describe({
      name: 'a changed job file, composite action or workflow line',
      children: [
        it({
          name: 'checks the closure sample for a changed job file and action, and every crate for the toolchain action',
          fn: async () => {
            const jobProgram = 'package/monorepo-task/core-exec/src/ci-push-checks-closure-changed.ts';
            const action = '.github/actions/repo-tools-setup/action.yml';
            for (const path of [jobProgram, action,]) {
              // oxlint-disable-next-line eslint/no-await-in-loop -- one path is one case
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
              expect(selected.packages.length,).toBeLessThan(CRATES.length,);
            }
            expect(selectClosurePackages({
              changed: rangeOf(['.github/actions/rust-toolchain-setup/action.yml',],),
              graph: NO_GRAPH,
              cargoFolders: new Set(CRATES,),
              redPackages: [],
              jobFiles: ['.github/actions/rust-toolchain-setup/action.yml',],
            },).all,).toBe(true,);
            expect(CLOSURE_RUST_SHARED_INPUT_PATTERNS,).not.toContain(action,);
          },
        },),
        it({
          name: 'lints the Rust sample for a changed job file, action or workflow line, and every crate for settings',
          fn: async () => {
            const jobProgram = 'package/monorepo-task/core-exec/src/ci-push-checks-rust-lint-job-run.ts';
            const action = '.github/actions/repo-tools-setup/action.yml';
            const workflow = '.github/workflows/push-checks.yml';
            const ownChange = 'jobs:\n  rust-lint:\n    steps:\n      - name: Run\n        run: echo changed\n';
            const otherChange = 'jobs:\n  rust-lint:\n    steps:\n      - name: Run\n        run: echo one\n  other:\n    steps:\n      - name: Run\n        run: echo changed\n';
            const cases = [
              {
                paths: [jobProgram,],
                jobFiles: [jobProgram,],
                textAt: async () => '',
              },
              {
                paths: [action,],
                jobFiles: [action,],
                textAt: async () => '',
              },
              {
                paths: [workflow,],
                jobFiles: ['.github/actions/pants-setup/action.yml',],
                textAt: async ({ commit, path, }: { readonly commit: string; readonly path: string }) => path !== workflow
                  ? ''
                  : commit === BASE
                    ? 'jobs:\n  rust-lint:\n    steps:\n      - name: Run\n        run: echo one\n'
                    : ownChange,
              },
            ];
            for (const one of cases) {
              // oxlint-disable-next-line eslint/no-await-in-loop -- one case at a time keeps its failure readable
              const decision = await decideRustLintCheck({
                record: { kind: 'found', commit: BASE, state: 'state=0', },
                kind: 'push-main',
                requestChanged: { start: '', paths: new Set(), },
                changedPathsFrom: async () => rangeOf(one.paths,),
                graph: NO_GRAPH,
                cargoFolders: new Set(CRATES,),
                headCommit: HEAD,
                textAt: one.textAt,
                jobFilesFrom: async () => one.jobFiles,
                buildTextOf: () => '',
              },);
              expect(decision.run,).toBe(true,);
              expect(decision.packages,).not.toContain('package/ide/app package/logger/core',);
              expect(decision.reason,).toContain('a program that runs the Rust lint check changed',);
              expect(decision.reason,).toContain('; the sample adds ',);
            }
            const unrelated = await decideRustLintCheck({
              record: { kind: 'found', commit: BASE, state: 'state=0', },
              kind: 'push-main',
              requestChanged: { start: '', paths: new Set(), },
              changedPathsFrom: async () => rangeOf([workflow,],),
              graph: NO_GRAPH,
              cargoFolders: new Set(CRATES,),
              headCommit: HEAD,
              textAt: async ({ commit, path, }) => path !== workflow
                ? ''
                : commit === BASE
                  ? 'jobs:\n  rust-lint:\n    steps:\n      - name: Run\n        run: echo one\n'
                  : otherChange,
              jobFilesFrom: async () => ['.github/actions/pants-setup/action.yml',],
            },);
            expect(unrelated.run,).toBe(false,);
            for (const setting of ['clippy.toml', 'rustfmt.toml', '.cargo/config.toml', '.github/actions/rust-toolchain-setup/action.yml',]) {
              // oxlint-disable-next-line eslint/no-await-in-loop -- one setting is one case
              expect((await decideRustLintCheck({
                record: { kind: 'found', commit: BASE, state: 'state=0', },
                kind: 'push-main',
                requestChanged: { start: '', paths: new Set(), },
                changedPathsFrom: async () => rangeOf([setting,],),
                graph: NO_GRAPH,
                cargoFolders: new Set(CRATES,),
                headCommit: HEAD,
                textAt: async () => '',
              },)).packages.split(' '),).toHaveLength(CRATES.length,);
            }
            expect(RUST_LINT_SHARED_INPUT_PATTERNS,).not.toContain(action,);
          },
        },),
        it({
          name: 'tests the Rust sample for a changed job file, action or workflow line, and every crate for shared settings',
          fn: async () => {
            const jobProgram = 'package/monorepo-task/core-exec/src/ci-push-checks-rust-tests-changed.ts';
            const action = '.github/actions/repo-tools-setup/action.yml';
            const workflow = '.github/workflows/push-checks.yml';
            const one = await decideRustTestsCheck({
              record: { kind: 'found', commit: BASE, state: 'state=0', },
              kind: 'push-main',
              requestChanged: { start: '', paths: new Set(), },
              changedPathsFrom: async () => rangeOf([jobProgram,],),
              testable: testableOf(CRATES,),
              headCommit: HEAD,
              textAt: async () => '',
              jobFilesFrom: async () => [jobProgram, action,],
            },);
            expect(one.run,).toBe(true,);
            expect(one.reason,).toContain('a program that runs the Rust tests changed',);
            expect(one.reason,).toContain('; the sample adds ',);
            expect(one.packages,).toContain('package/ide/app',);
            const actionDecision = await decideRustTestsCheck({
              record: { kind: 'found', commit: BASE, state: 'state=0', },
              kind: 'push-main',
              requestChanged: { start: '', paths: new Set(), },
              changedPathsFrom: async () => rangeOf([action,],),
              testable: testableOf(CRATES,),
              headCommit: HEAD,
              textAt: async () => '',
              jobFilesFrom: async () => [action,],
            },);
            expect(actionDecision.run,).toBe(true,);
            expect(actionDecision.reason,).toContain(action,);
            const workflowDecision = await decideRustTestsCheck({
              record: { kind: 'found', commit: BASE, state: 'state=0', },
              kind: 'push-main',
              requestChanged: { start: '', paths: new Set(), },
              changedPathsFrom: async () => rangeOf([workflow,],),
              testable: testableOf(CRATES,),
              headCommit: HEAD,
              textAt: async ({ commit, path, }) => path !== workflow
                ? ''
                : commit === BASE
                  ? 'jobs:\n  rust-tests:\n    steps:\n      - name: Run\n        run: echo one\n'
                  : 'jobs:\n  rust-tests:\n    steps:\n      - name: Run\n        run: echo two\n',
              jobFilesFrom: async () => ['.github/actions/pants-setup/action.yml',],
            },);
            expect(workflowDecision.run,).toBe(true,);
            expect(workflowDecision.reason,).toContain(workflow,);
            const toolchain = await decideRustTestsCheck({
              record: { kind: 'found', commit: BASE, state: 'state=0', },
              kind: 'push-main',
              requestChanged: { start: '', paths: new Set(), },
              changedPathsFrom: async () => rangeOf(['.github/actions/rust-toolchain-setup/action.yml',],),
              testable: testableOf(CRATES,),
              headCommit: HEAD,
              textAt: async () => '',
            },);
            expect(toolchain.packages.split(' '),).toHaveLength(CRATES.length,);
            expect(sampleRustTestsCratesOf({ tested: testableOf(CRATES,).tested, },).sample.length,).toBeGreaterThan(1,);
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
            const checks = ['closure-rust', 'rust-lint', 'rust-tests',].map(checkOf,);
            const jobFiles = new Map<string, readonly string[]>([
              ['closure-rust', ['package/monorepo-task/core-exec/src/ci-push-checks-types.ts', 'package/monorepo-task/core-exec/src/rust-ubuntu-packages.ts',],],
              ['rust-lint', ['package/monorepo-task/core-exec/src/ci-push-checks-job-steps.ts', 'package/monorepo-task/core-exec/src/rust-ubuntu-packages.ts',],],
              ['rust-tests', ['package/monorepo-task/core-exec/src/ci-push-checks-job-files-as-shared-inputs.ts', 'package/monorepo-task/core-exec/src/rust-ubuntu-packages.ts',],],
            ],);
            const config = readFileSync(join(REPOSITORY_ROOT, 'monochromatic-lint.config.jsonc',), 'utf8',);
            const decisions = await planOf({
              kind: 'push-main',
              headCommit: range.head,
              baseCommit: '',
              dayStart: '',
              checks,
              graph: NO_GRAPH,
              cargoFolders: new Set(CRATES,),
              testableCrates: testableOf(CRATES,),
              recordOf: () => ({ kind: 'found', commit: range.start, state: 'state=0', }),
              changedPathsFrom: async () => ({
                start: range.start,
                paths: new Set(range.paths,),
              }),
              textAt: async ({ commit, path, }) => {
                if (path === 'package/monorepo-task/core-exec/src/rust-ubuntu-packages.ts') {
                  return commit === range.start ? range.rustUbuntu.before : range.rustUbuntu.after;
                }
                if (path === 'monochromatic-lint.config.jsonc') return config;
                return '';
              },
              jobFilesReaders: new Map([...jobFiles,].map(([id, files,]) => [
                id,
                async () => files,
              ] as const,)),
              rootImpactReaders: new Map([[
                'closure-rust',
                async () => ({ all: false, reason: '', reached: [], listed: [], })
              ],]),
              buildTextOf: () => '',
            },);
            const byId = new Map(decisions.map((decision,) => [decision.id, decision,] as const,));
            const expected = new Map<string, readonly string[]>([
              ['closure-rust', sampleClosureCratesOf({ folders: CRATES, },).sample,],
              ['rust-lint', sampleRustLintCratesOf({ folders: CRATES, },).sample,],
              ['rust-tests', sampleRustTestsCratesOf({ tested: testableOf(CRATES,).tested, },).sample,],
            ],);
            for (const id of ['closure-rust', 'rust-lint', 'rust-tests',]) {
              const decision = byId.get(id,);
              if (decision === undefined) throw new Error(`the plan holds no ${id}`,);
              expect(decision.run,).toBe(true,);
              expect(decision.packages,).toContain('package/system-monitor/app',);
              expect(decision.packages,).not.toBe([...CRATES,].toSorted((a, b,) => a.localeCompare(b,),).join(' ',),);
              expect(decision.reason,).toContain('; the sample adds ',);
              for (const folder of expected.get(id,) ?? []) expect(decision.packages,).toContain(folder,);
            }
            expect(await jobProgramFilesOf({
              job: 'rust-lint',
              buildTextOf: () => '',
              textsOf: checkoutTextsOf,
              folderOfName: new Map(),
            },),).toContain('.github/actions/repo-tools-setup/action.yml',);
          },
        },),
      ],
    },),
  ],
},);
