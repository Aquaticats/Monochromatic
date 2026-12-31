/**
 Controls for the closure rule check's own shared inputs: each kept path selects every Rust package, each path taken off
 the list selects none or only its own package, a change of the tool lock is read by its rows, and the three measured
 ranges of `main` select what the narrowing says they do.

 @module
 */

import {
  describe,
  expect,
  it,
} from '@monochromatic-dev/test-harness-core/ts';
import { EXCLUDE_GAMES, } from '../dist/final/node/ci-push-checks-ignored-range-testing.mjs';
import { spawnSync, } from 'node:child_process';
import { readFileSync, } from 'node:fs';
import { join, } from 'node:path';
import { fileURLToPath, } from 'node:url';

import {
  allClosurePackages,
  CLOSURE_RUST_SHARED_INPUT_PATTERNS,
  CLOSURE_RUST_TOOL_LOCK_ROWS,
  closureToolLockRowsOf,
  selectClosurePackages,
} from '../dist/final/node/ci-push-checks-closure-testing.mjs';
import { jobProgramFilesOf, } from '../dist/final/node/ci-push-checks-package-testing.mjs';
import {
  CHECK_CATALOGUE,
  manifestGraphOf,
  planOf,
  type DependencyGraph,
  type PushCheck,
} from '../dist/final/node/ci-push-checks-testing.mjs';
import measuredRanges from './ci-push-checks-closure-measured-ranges/fixture.json' with { type: 'json', };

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
 A graph with no declarations, which the selection cases do not need.
 */
const NO_DECLARATIONS: DependencyGraph = {
  folderOfName: new Map(),
  declares: new Map(),
};

/**
 The three Rust packages the selection cases use.
 */
const CARGO_FOLDERS: ReadonlySet<string> = new Set([
  'package/a/core',
  'package/b/core',
  'package/c/core',
]);

/**
 The closure rule check of the catalogue.
 */
function closureCheck(): PushCheck {
  const check = CHECK_CATALOGUE.find(function isClosure(candidate,): boolean {
    return candidate.id === 'closure-rust';
  },);
  if (check === undefined) throw new Error('the catalogue holds no closure-rust check',);
  return check;
}

/**
 One range of changed paths from the recorded commit.

 @param paths - the changed paths

 @returns the range

 @example
 ```ts
 pushRangeOf({ paths: ['package/a/core/src/lib.rs'] });
 ```
 */
function pushRangeOf({ paths, }: { readonly paths: readonly string[]; },): {
  readonly start: string;
  readonly paths: ReadonlySet<string>;
} {
  return {
    start: RECORDED,
    paths: new Set(paths,),
  };
}

/**
 The closure rule selection for one changed path.

 @param path - the changed path

 @param jobFiles - the files the job runs, when they were read

 @returns whether every Rust package is selected and the selected folders

 @example
 ```ts
 selectionOfPath({ path: 'package/linter/monochromatic-lint-closure/src/lib.rs' });
 ```
 */
function selectionOfPath({
  path,
  jobFiles,
}: {
  readonly path: string;
  readonly jobFiles?: readonly string[];
},): {
  readonly all: boolean;
  readonly packages: readonly string[];
} {
  return selectClosurePackages({
    changed: pushRangeOf({ paths: [path,], },),
    graph: NO_DECLARATIONS,
    cargoFolders: CARGO_FOLDERS,
    redPackages: [],
    ...(jobFiles === undefined ? {} : { jobFiles, }),
  },);
}

/**
 The tool lock text with the given versions of its rows.

 @param versions - row name to version, over the rows the closure job reads

 @returns the lock text, a stand-in for `chromapm.lock.json`

 @example
 ```ts
 lockTextOf({ rust: 'nightly-2026-12-25' });
 ```
 */
function lockTextOf(versions: Readonly<Record<string, string>>,): string {
  const tools: Record<string, { readonly version: string }> = {
    rust: { version: 'nightly-2026-12-25', },
    zig: { version: '0.17.1', },
    'cargo:cargo-dylint': { version: '6.7.0', },
    'cargo:dylint-link': { version: '6.7.0', },
    'cargo:monochromatic-lint': { version: '0.5.2-alpha.36', },
    'cargo-binstall': { version: '1.31.0', },
    other: { version: '1.0.0', },
  };
  for (const [name, version,] of Object.entries(versions,)) {
    tools[name] = { version, };
  }
  return JSON.stringify({ tools, },);
}

/**
 The plan's decision for the closure rule check after a push to main.

 @param paths - the paths the push changed since the recorded commit

 @param lockBefore - the tool lock at the recorded commit

 @param lockAfter - the tool lock at the commit under test

 @param jobFiles - the files the job runs, when they were read

 @returns the decision

 @example
 ```ts
 await closureDecisionAfter({ paths: ['chromapm.lock.json'] });
 ```
 */
async function closureDecisionAfter({
  paths,
  lockBefore = lockTextOf({},),
  lockAfter = lockTextOf({},),
  jobFiles,
}: {
  readonly paths: readonly string[];
  readonly lockBefore?: string;
  readonly lockAfter?: string;
  readonly jobFiles?: readonly string[];
},) {
  const decisions = await planOf({
    kind: 'push-main',
    headCommit: HEAD,
    baseCommit: '',
    dayStart: '',
    checks: [closureCheck(),],
    graph: NO_DECLARATIONS,
    cargoFolders: CARGO_FOLDERS,
    recordOf: function recordOf() {
      return {
        kind: 'found',
        commit: RECORDED,
        state: 'state=0',
      };
    },
    changedPathsFrom: async function changed() {
      return pushRangeOf({ paths, },);
    },
    textAt: async function textAt({ commit, path, },): Promise<string> {
      if (path !== 'chromapm.lock.json') return '';
      return commit === RECORDED ? lockBefore : lockAfter;
    },
    ...(jobFiles === undefined
      ? {}
      : {
        jobFilesReaders: new Map([
          [
            'closure-rust',
            async function jobFilesOfCheck() {
              return jobFiles;
            },
          ],
        ],),
      }),
  },);
  return decisions[0];
}

//endregion Fixtures

//region This checkout

/**
 The root of this checkout.
 */
const REPOSITORY_ROOT = fileURLToPath(new URL('../../../../', import.meta.url,),);

/**
 One Git command run in this checkout.

 @param args - its arguments

 @returns what it wrote

 @example
 ```ts
 gitOf(['ls-files', 'BUILD']);
 ```
 */
function gitOf(args: readonly string[],): string {
  const answer = spawnSync(
    'git',
    [...args,],
    {
      cwd: REPOSITORY_ROOT,
      encoding: 'utf8',
      maxBuffer: Number.MAX_SAFE_INTEGER,
    },
  );
  if (answer.status !== 0) throw new Error(`git ${args.join(' ',)} failed: ${answer.stderr}`,);
  return answer.stdout;
}

/**
 Every tracked path of this checkout.
 */
const TRACKED = gitOf(['ls-files', '--', EXCLUDE_GAMES,],).trim()
  .split('\n',);

/**
 The manifests of this checkout, whose `Cargo.toml` files give the crates and the dependency graph.
 */
const MANIFESTS = TRACKED
  .filter(function isManifest(path: string,): boolean {
    return path.startsWith('package/',)
      && (path.endsWith('/Cargo.toml',) || path.endsWith('/package.json',));
  },)
  .map(function manifestOf(path: string,) {
    return {
      path,
      text: readFileSync(
        join(
          REPOSITORY_ROOT,
          path,
        ),
        'utf8',
      ),
    };
  },);

/**
 The dependency graph of this checkout's manifests.
 */
const GRAPH = manifestGraphOf(MANIFESTS,);

/**
 Every folder this checkout holds a crate in.
 */
const REAL_CARGO_FOLDERS: ReadonlySet<string> = new Set(TRACKED
  .filter(function isCargoManifest(path: string,): boolean {
    return path.endsWith('/Cargo.toml',) && path.startsWith('package/',);
  },)
  .map(function folderOf(path: string,): string {
    return path.slice(0, -'/Cargo.toml'.length,);
  },),);

/**
 Reads repository files of this checkout for the job's import closure, leaving out a file the checkout lacks.

 @param paths - repository-relative paths

 @returns each file's text

 @example
 ```ts
 await checkoutTextsOf(['.github/workflows/push-checks.yml']);
 ```
 */
async function checkoutTextsOf(paths: readonly string[],): Promise<ReadonlyMap<string, string>> {
  const texts = new Map<string, string>();
  for (const path of paths) {
    try {
      texts.set(
        path,
        readFileSync(
          join(
            REPOSITORY_ROOT,
            path,
          ),
          'utf8',
        ),
      );
    }
    catch (error) {
      void String(error,);
    }
  }
  return texts;
}

//endregion This checkout

await describe({
  name: '',
  children: [
    describe({
      name: 'the closure rule\'s own shared inputs',
      children: [
        it({
          name: 'selects every Rust package for a changed path of each kept kind',
          fn: async () => {
            for (const path of [
              '.github/workflows/push-checks.yml',
              '.github/actions/rust-toolchain-setup/action.yml',
              '.github/actions/repo-tools-setup/action.yml',
              '.cargo/config.toml',
              '.gitignore',
              'BUILD',
              'monochromatic-lint.config.jsonc',
              'package/linter/monochromatic-lint-closure/.cargo/config.toml',
              'package/linter/monochromatic-lint-closure/Cargo.lock',
              'package/linter/monochromatic-lint-closure/Cargo.toml',
              'package/linter/monochromatic-lint-closure/rust-toolchain.toml',
              'package/linter/monochromatic-lint-closure/src/capture.rs',
              'package/linter/monochromatic-lint-closure/src/declaration.rs',
              'package/linter/monochromatic-lint-closure/src/diagnostic.rs',
              'package/linter/monochromatic-lint-closure/src/lib.rs',
              'package/linter/monochromatic-lint-closure/src/message.rs',
              'package/linter/monochromatic-lint-closure/src/own_source.rs',
              'package/linter/monochromatic-lint-closure/src/placement.rs',
              'package/linter/monochromatic-lint-closure/src/static_bound.rs',
              'package/linter/monochromatic-lint-closure/src/a_source_added_later.rs',
              'package/monorepo-task/core-exec/src/ci-push-checks-closure-changed.ts',
            ]) {
              const selection = selectionOfPath({ path, },);
              expect([path, selection.all, selection.packages,],).toStrictEqual([
                path,
                true,
                ['package/a/core', 'package/b/core', 'package/c/core',],
              ],);
            }
            /**
             The job program of the invented job.
             */
            const jobProgram = 'package/monorepo-task/core-exec/src/job-program.ts';
            expect(selectionOfPath({
              path: jobProgram,
              jobFiles: [jobProgram,],
            },),).toStrictEqual({
              all: false,
              packages: ['package/a/core',],
              note: `a program that runs the closure check changed: ${jobProgram}; the sample adds 1 crate(s)`,
            },);
          },
        },),
        it({
          name: 'selects no package for a path taken off the list that no program reads',
          fn: async () => {
            for (const path of [
              '.browserslistrc',
              '.pnpmfile.mjs',
              '.pnpmfile.policies.json',
              'browserslist-data.lock.json',
              'bunfig.toml',
              'chromapm.plan.jsonc',
              'clippy.toml',
              'dprint.json',
              'file-enforcer.config.jsonc',
              'monochromatic-git-policy-cli.config.jsonc',
              'node.config.json',
              'oxlint.config.ts',
              'package.json',
              'pants.toml',
              'playwright.browser.config.ts',
              'playwright.Dockerfile',
              'playwright.e2e.config.ts',
              'pnpm-lock.yaml',
              'pnpm-workspace.yaml',
              'rust-catalog.toml',
              'rustfmt.toml',
              'sandbox-deps.json',
              'socket.json',
              'speed_test_entries.json',
              'tsconfig.json',
              'unit_test_exempt_packages.json',
              '.github/actions/monochromatic-lint.config.jsonc',
              '.github/actions/pants-setup/action.yml',
              '.github/workflows/cargo-publish.yml',
              'package/linter/monochromatic-lint-closure/BUILD',
              'package/linter/monochromatic-lint-closure/README.md',
              'package/linter/monochromatic-lint-closure/bin/cargo-with-lock-toolchain.ts',
              'package/monorepo-task/core-exec/README.md',
              'package/monorepo-task/core-exec/package.json',
              'package/monorepo-task/core-exec/src/ci-push-checks-rust-tests-runner-needs.data.ts',
            ]) {
              const selection = selectionOfPath({
                path,
                jobFiles: ['package/monorepo-task/core-exec/src/job-program.ts',],
              },);
              expect([path, selection.all, selection.packages,],).toStrictEqual([
                path,
                false,
                [],
              ],);
            }
          },
        },),
        it({
          name: 'selects only the library package for a change of the programs its tests lint',
          fn: async () => {
            const library = 'package/linter/monochromatic-lint-closure';
            expect(selectClosurePackages({
              changed: pushRangeOf({ paths: [`${library}/tests/ui/kept_by_callee.rs`,], },),
              graph: NO_DECLARATIONS,
              cargoFolders: new Set([library, 'package/a/core',],),
              redPackages: [],
            },),).toStrictEqual({
              all: false,
              packages: [library,],
            },);
          },
        },),
        it({
          name: 'keeps a file of the task folder a shared input when the job files were not read',
          fn: async () => {
            expect(selectionOfPath({ path: 'package/monorepo-task/core-exec/README.md', },),).toStrictEqual({
              all: true,
              packages: ['package/a/core', 'package/b/core', 'package/c/core',],
              reason: 'shared input package/monorepo-task/core-exec/README.md changed, so it checks every Rust package',
            },);
          },
        },),
        it({
          name: 'reads the tool lock by the rows the closure job reads, not by another tool\'s row',
          fn: async () => {
            const before = lockTextOf({},);
            const rustChanged = await closureDecisionAfter({
              paths: ['chromapm.lock.json',],
              lockBefore: before,
              lockAfter: lockTextOf({ rust: 'nightly-2026-12-26', },),
            },);
            expect(rustChanged?.run,).toBe(true,);
            expect(rustChanged?.packages,).toBe('package/a/core package/b/core package/c/core',);
            expect(rustChanged?.reason,).toContain('chromapm.lock.json changed the row(s) rust',);
            const linterChanged = await closureDecisionAfter({
              paths: ['chromapm.lock.json',],
              lockBefore: before,
              lockAfter: lockTextOf({ 'cargo:monochromatic-lint': '0.5.2-alpha.37', },),
            },);
            expect(linterChanged?.run,).toBe(true,);
            expect(linterChanged?.packages,).toBe('package/a/core package/b/core package/c/core',);
            const otherChanged = await closureDecisionAfter({
              paths: ['chromapm.lock.json',],
              lockBefore: before,
              lockAfter: lockTextOf({ other: '2.0.0', },),
            },);
            expect(otherChanged?.run,).toBe(false,);
            expect(otherChanged?.packages,).toBe('',);
            const unreadable = await closureDecisionAfter({
              paths: ['chromapm.lock.json',],
              lockBefore: '{ not json',
              lockAfter: before,
            },);
            expect(unreadable?.run,).toBe(true,);
            expect(unreadable?.packages,).toBe('package/a/core package/b/core package/c/core',);
            for (const row of CLOSURE_RUST_TOOL_LOCK_ROWS) {
              const changedRows = lockTextOf({ [row]: 'changed', },);
              expect(closureToolLockRowsOf(before,),).not.toBe(closureToolLockRowsOf(changedRows,),);
            }
          },
        },),
        it({
          name: 'names only paths a tracked file matches',
          fn: async () => {
            for (const pattern of CLOSURE_RUST_SHARED_INPUT_PATTERNS) {
              const folder = pattern.endsWith('/',);
              const found = TRACKED.some(function isPatterned(path: string,): boolean {
                return folder ? path.startsWith(pattern,) : path === pattern;
              },);
              expect([pattern, found,],).toStrictEqual([pattern, true,],);
            }
          },
        },),
      ],
    },),
    describe({
      name: 'the three measured ranges',
      children: [
        it({
          name: 'checks the job\'s own program changed in run 51843381525, which selected every measured package',
          fn: async () => {
            /**
             The files the closure job runs in this checkout.
             */
            const jobFiles = await jobProgramFilesOf({
              job: 'closure-rust',
              buildTextOf: function empty() {
                return '';
              },
              textsOf: checkoutTextsOf,
              folderOfName: GRAPH.folderOfName,
            },);
            const range = measuredRanges['51843381525'];
            expect(range,).toContain('package/monorepo-task/core-exec/src/repo-tools-setup.ts',);
            const selection = selectClosurePackages({
              changed: pushRangeOf({ paths: range, },),
              graph: GRAPH,
              cargoFolders: REAL_CARGO_FOLDERS,
              redPackages: [],
              jobFiles,
              toolLockChanged: false,
            },);
            expect(selection.all,).toBe(true,);
            expect(selection.packages,).toStrictEqual(allClosurePackages({ cargoFolders: REAL_CARGO_FOLDERS, },),);
          },
        },),
        it({
          name: 'checks only the changed Rust packages and their users in run 51848198654',
          fn: async () => {
            /**
             The files the closure job runs in this checkout.
             */
            const jobFiles = await jobProgramFilesOf({
              job: 'closure-rust',
              buildTextOf: function empty() {
                return '';
              },
              textsOf: checkoutTextsOf,
              folderOfName: GRAPH.folderOfName,
            },);
            const range = measuredRanges['51848198654'];
            expect(range,).toContain('pnpm-lock.yaml',);
            const selection = selectClosurePackages({
              changed: pushRangeOf({ paths: range, },),
              graph: GRAPH,
              cargoFolders: REAL_CARGO_FOLDERS,
              redPackages: [],
              jobFiles,
              toolLockChanged: false,
            },);
            expect(selection.all,).toBe(false,);
            // The range is recorded and the crates that use a changed one are read from this checkout, so a crate that starts
            // to use one of these joins them.
            for (const folder of [
              'package/browser-selector/desktop-app',
              'package/hidden-kwin-session/starting-a-program-in-a-test-rust',
              'package/music-player/desktop-app',
              'package/music-player/truepeak-core',
            ]) expect(selection.packages,).toContain(folder,);
            expect(selection.packages.length,).toBeLessThan(allClosurePackages({ cargoFolders: REAL_CARGO_FOLDERS, },).length / 2,);
          },
        },),
        it({
          name: 'checks every package in run 51858781061, whose range changed the rule library\'s own lock',
          fn: async () => {
            /**
             The files the closure job runs in this checkout.
             */
            const jobFiles = await jobProgramFilesOf({
              job: 'closure-rust',
              buildTextOf: function empty() {
                return '';
              },
              textsOf: checkoutTextsOf,
              folderOfName: GRAPH.folderOfName,
            },);
            const range = measuredRanges['51858781061'];
            expect(range,).toContain('package/linter/monochromatic-lint-closure/Cargo.lock',);
            const selection = selectClosurePackages({
              changed: pushRangeOf({ paths: range, },),
              graph: GRAPH,
              cargoFolders: REAL_CARGO_FOLDERS,
              redPackages: [],
              jobFiles,
              toolLockChanged: false,
            },);
            expect(selection.all,).toBe(true,);
            expect(selection.packages,).toStrictEqual(allClosurePackages({ cargoFolders: REAL_CARGO_FOLDERS, },),);
          },
        },),
      ],
    },),
  ],
},);
