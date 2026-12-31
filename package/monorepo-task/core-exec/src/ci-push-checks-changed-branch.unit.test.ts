/**
 The manual run's `changed` packages input: the changed paths from the merge base with `main`, the packages a push of the
 branch selects, the refusal of `changed` beside a package folder, and the two cases of 2026-12-27.

 @module
 */

import {
  chmod,
  mkdir,
  mkdtemp,
  rm,
  writeFile,
} from 'node:fs/promises';
import { join, } from 'node:path';

import {
  describe,
  expect,
  it,
} from '@monochromatic-dev/test-harness-core/ts';
import { scratchRoot, } from '@monochromatic-dev/test-harness-core/ts/scratch-root.ts';
import { fixtureGitEnvironment, } from '@monochromatic-dev/test-harness-core/ts/git-fixture-environment-for-tests.ts';

import {
  CHECK_CATALOGUE,
  manifestGraphOf,
  planOf,
  type ChangedPaths,
  type CheckDecision,
  type ProgramRunner,
  type PushCheck,
} from '../dist/final/node/ci-push-checks-testing.mjs';
import {
  changedRangeFromMainOf,
  packagesInputOf,
  testedPackagesOf,
} from '../dist/final/node/ci-push-checks-package-testing.mjs';
import { testedCratesOf, } from '../dist/final/node/ci-push-checks-rust-tests-testing.mjs';
import { gitIn, } from './ci-push-checks-chooser-fixture.ts';

//region Fixtures

/**
 The merge base every stand-in range starts at.
 */
const BASE = 'a'.repeat(40,);
/**
 The head every stand-in range ends at.
 */
const HEAD = 'b'.repeat(40,);
/**
 A recorded commit whose pass must not be reused on a branch check.
 */
const RECORDED = 'c'.repeat(40,);
/**
 The crate-release planner source the two core-exec tests read.
 */
const PLANNER_SOURCE = 'package/crate-release/cli/src/publish-plan.ts';
/**
 The release registry the chromapm shadow README test reads.
 */
const RELEASE_REGISTRY = 'package/crate-release/cli/releasable-crates.json';

/**
 One fixture repository and its folder.
 */
type Fixture = {
  readonly folder: string;
  readonly checkout: string;
};

/**
 Creates a fixture repository, its own home and runtime folder, removed when the test ends.

 @returns the fixture; declare it with `await using`

 @example
 ```ts
 await using fixture = await createFixture();
 ```
 */
async function createFixture(): Promise<Fixture & AsyncDisposable> {
  const folder = await mkdtemp(join(scratchRoot(), 'ci-push-checks-changed-',),);
  await chmod(folder, 0o700,);
  const checkout = join(folder, 'checkout',);
  await mkdir(checkout,);
  await mkdir(join(folder, 'home',),);
  await mkdir(join(folder, 'runtime',),);
  await gitInFixture({
    fixture: {
      folder,
      checkout,
    },
    args: ['init', '--quiet', '--initial-branch=main', '.',],
  },);
  return {
    folder,
    checkout,
    async [Symbol.asyncDispose](): Promise<void> {
      await rm(folder, { recursive: true, force: true, },);
    },
  };
}

/**
 Runs one Git command in a fixture with the shared fixture environment.

 @param fixture - the fixture repository

 @param args - the Git arguments after the program's own name

 @returns the Git command's answer

 @example
 ```ts
 await gitInFixture({ fixture, args: ['status'] });
 ```
 */
function gitInFixture({
  fixture,
  args,
}: {
  readonly fixture: Fixture;
  readonly args: readonly string[];
},): ReturnType<typeof gitIn> {
  return gitIn({
    folder: fixture.folder,
    checkout: fixture.checkout,
    args,
    environment: {
      ...fixtureGitEnvironment({ runtimeDirectory: join(fixture.folder, 'runtime',), },),
      HOME: join(fixture.folder, 'home',),
    },
  },);
}

/**
 Makes one commit whose tree is the parent's tree with the given files written.

 @param fixture - the fixture repository

 @param parent - the parent commit, or an empty string for a root commit

 @param files - files to write, by repository-relative path

 @param ref - the ref to point at the new commit

 @returns the new commit

 @example
 ```ts
 await commitFiles({ fixture, parent: '', files: { 'a.txt': 'a' }, ref: 'refs/remotes/origin/main' });
 ```
 */
async function commitFiles({
  fixture,
  parent,
  files,
  ref,
}: {
  readonly fixture: Fixture;
  readonly parent: string;
  readonly files: Readonly<Record<string, string>>;
  readonly ref: string;
},): Promise<string> {
  await gitInFixture({
    fixture,
    args: parent === ''
      ? ['read-tree', '--empty',]
      : ['read-tree', parent,],
  },);
  const entries = Object.entries(files,);
  await Promise.all(entries.map(async function writeEntry([path, text,],): Promise<void> {
    await mkdir(join(fixture.checkout, path, '..',), { recursive: true, },);
    await writeFile(join(fixture.checkout, path,), text, 'utf8',);
  },),);
  if (entries.length > 0) {
    await gitInFixture({
      fixture,
      args: ['add', '--', ...entries.map(function pathOf([path,],): string {
        return path;
      },),],
    },);
  }
  const tree = (await gitInFixture({
    fixture,
    args: ['write-tree',],
  },)).stdout.trim();
  const commit = (await gitInFixture({
    fixture,
    args: [
      'commit-tree',
      tree,
      ...(parent === '' ? [] : ['-p', parent,]),
      '-m',
      'fixture',
    ],
  },)).stdout.trim();
  await gitInFixture({
    fixture,
    args: ['update-ref', ref, commit,],
  },);
  return commit;
}

/**
 Runs Git in a fixture through the program runner the check chooser gives every read.

 @param fixture - the fixture repository

 @returns the runner

 @example
 ```ts
 const runner = runnerIn({ fixture });
 ```
 */
function runnerIn(fixture: Fixture,): ProgramRunner {
  return async function run(request: Parameters<ProgramRunner>[0],) {
    if (request.program !== 'git') throw new Error(`unexpected program ${request.program}`,);
    const result = await gitInFixture({
      fixture,
      args: request.args,
    },);
    return {
      code: result.status,
      stdout: result.stdout,
      stderr: result.stderr,
    };
  };
}

/**
 The check with the given id from the real catalogue.

 @param id - the check's id

 @returns the check

 @example
 ```ts
 checkOf('package-tests');
 ```
 */
function checkOf(id: string,): PushCheck {
  const check = CHECK_CATALOGUE.find(function isCheck(candidate: PushCheck,): boolean {
    return candidate.id === id;
  },);
  if (check === undefined) throw new Error(`the catalogue holds no ${id} check`,);
  return check;
}

/**
 What the package tests check can test in the fixture: core-exec reads the crate-release planner source and registry
 through the root `BUILD`.

 @returns the testable packages

 @example
 ```ts
 packagesFixture();
 ```
 */
function packagesFixture() {
  return testedPackagesOf({
    buildFiles: new Map([
      [
        'package/monorepo-task/core-exec',
        'adhoc_tool(\n    name="test.unit",\n    runnable="//:node",\n    args=["-e", ""],\n)\n',
      ],
    ],),
    tsconfigTexts: new Map(),
    rootBuildText: `files(\n    name="external_inputs_package_monorepo-task_core-exec",\n    sources=[\n        "${PLANNER_SOURCE}",\n        "${RELEASE_REGISTRY}",\n    ],\n)\n`,
    otherChecksTasks: [],
    exemptions: [],
  },);
}

/**
 What the Rust tests check can test in the fixture: the chromapm crate's test reads the release registry.

 @returns the testable crates

 @example
 ```ts
 cratesFixture();
 ```
 */
function cratesFixture() {
  const manifests = [
    {
      path: 'package/chromapm/cli/Cargo.toml',
      text: '[package]\nname = "monochromatic-chromapm"\n',
    },
  ];
  const graph = manifestGraphOf(manifests,);
  return testedCratesOf({
    buildFiles: new Map([
      [
        'package/chromapm/cli',
        'adhoc_tool(\n    name="test",\n    runnable="//:cargo",\n    args=["nextest", "run"],\n)\n',
      ],
    ],),
    rootBuildText: '',
    cargoFolders: new Set(['package/chromapm/cli',],),
    cargoGraph: graph,
    graph,
    otherChecks: [],
    exemptions: [],
  },);
}

/**
 One changed-paths plan with the fixture testable packages and crates, and a record store that must not be asked.

 @param request - the checks, named checks and changed paths

 @returns the decisions, whether the record store was asked, and the anchors the range reader was asked for

 @example
 ```ts
 await changedPlanOf({ checks: [checkOf('package-tests')], changedPaths: [PLANNER_SOURCE] });
 ```
 */
async function changedPlanOf({
  checks,
  namedChecks = [],
  changedPaths,
}: {
  readonly checks: readonly PushCheck[];
  readonly namedChecks?: readonly string[];
  readonly changedPaths: readonly string[];
},): Promise<{
  readonly decisions: readonly CheckDecision[];
  readonly recordAsked: boolean;
  readonly anchors: readonly string[];
}> {
  const seen = {
    recordAsked: false,
    anchors: [] as string[],
  };
  const decisions = await planOf({
    kind: 'dispatch',
    headCommit: HEAD,
    baseCommit: '',
    changedFrom: BASE,
    dayStart: '',
    checks,
    graph: manifestGraphOf([],),
    cargoFolders: new Set(['package/chromapm/cli',],),
    recordOf: function recorded(): {
      readonly kind: 'found';
      readonly commit: string;
      readonly state: string
    } {
      seen.recordAsked = true;
      return {
        kind: 'found',
        commit: RECORDED,
        state: 'state=1:package/monorepo-task/core-exec',
      };
    },
    changedPathsFrom: async function changed(start: string,): Promise<ChangedPaths> {
      seen.anchors.push(start,);
      return {
        start,
        paths: new Set(changedPaths,),
      };
    },
    testablePackages: packagesFixture(),
    testableCrates: cratesFixture(),
    namedChecks,
    namedPackages: [],
  },);
  return {
    decisions,
    recordAsked: seen.recordAsked,
    anchors: seen.anchors,
  };
}

//endregion Fixtures

await describe({
  name: '',
  children: [
    describe({
      name: packagesInputOf.name,
      children: [
        it({
          name: 'reads the one word changed and refuses it beside a package folder in a plain sentence',
          fn: async () => {
            expect(packagesInputOf({ text: 'changed', },),).toStrictEqual({
              changed: true,
              packages: [],
            },);
            expect(packagesInputOf({ text: 'package/a/core package/b/core', },),).toStrictEqual({
              changed: false,
              packages: ['package/a/core', 'package/b/core',],
            },);
            expect(() => packagesInputOf({ text: `changed package/a/core`, },),)
              .toThrow('names changed together with package folders',);
          },
        },),
      ],
    },),
    describe({
      name: changedRangeFromMainOf.name,
      children: [
        it({
          name: 'reads the branch changes from its merge base with main and not the main commits after it',
          fn: async () => {
            await using fixture = await createFixture();
            const main = await commitFiles({
              fixture,
              parent: '',
              files: { 'doc/base.md': '# base\n', },
              ref: 'refs/heads/main',
            },);
            const branch = await commitFiles({
              fixture,
              parent: main,
              files: {
                [PLANNER_SOURCE]: 'export const planner = 1;\n',
                [RELEASE_REGISTRY]: '{}\n',
              },
              ref: 'refs/heads/feature',
            },);
            const mainMoved = await commitFiles({
              fixture,
              parent: main,
              files: { 'package/main-only/core/src/main.ts': 'export const main = 1;\n', },
              ref: 'refs/remotes/origin/main',
            },);
            expect(mainMoved,).not.toBe(branch,);
            const range = await changedRangeFromMainOf({
              runner: runnerIn(fixture,),
              headCommit: branch,
            },);
            expect(range.start,).toBe(main,);
            expect([...range.paths,].toSorted(),).toStrictEqual([PLANNER_SOURCE, RELEASE_REGISTRY,].toSorted(),);
          },
        },),
        it({
          name: 'reads no changed path for a branch with no changes, also when it stands behind main',
          fn: async () => {
            await using fixture = await createFixture();
            const main = await commitFiles({
              fixture,
              parent: '',
              files: { 'doc/base.md': '# base\n', },
              ref: 'refs/heads/main',
            },);
            await commitFiles({
              fixture,
              parent: main,
              files: { 'package/main-only/core/src/main.ts': 'export const main = 1;\n', },
              ref: 'refs/remotes/origin/main',
            },);
            const range = await changedRangeFromMainOf({
              runner: runnerIn(fixture,),
              headCommit: main,
            },);
            expect(range.start,).toBe(main,);
            expect(range.paths.size,).toBe(0,);
          },
        },),
      ],
    },),
    describe({
      name: 'a manual run with changed',
      children: [
        it({
          name: 'selects core-exec on the crate-release planner source as the 08:26 case did',
          fn: async () => {
            const { decisions, recordAsked, anchors, } = await changedPlanOf({
              checks: [checkOf('package-tests',),],
              changedPaths: [PLANNER_SOURCE,],
            },);
            expect(recordAsked,).toBe(false,);
            expect(anchors,).toStrictEqual([BASE,],);
            const [decision,] = decisions;
            expect(decision?.run,).toBe(true,);
            expect((decision?.packages ?? '').split(' ',),).toContain('package/monorepo-task/core-exec',);
            expect(decision?.record,).toBe('never',);
            expect(decision?.reason,).toContain(`since ${BASE.slice(0, 7,)}`,);
          },
        },),
        it({
          name: 'selects chromapm on the release registry as the 12:17 case did',
          fn: async () => {
            expect(cratesFixture().tested
              .get('package/chromapm/cli',)
              ?.outsideReads,).toContain(RELEASE_REGISTRY,);
            const { decisions, recordAsked, anchors, } = await changedPlanOf({
              checks: [checkOf('rust-tests',),],
              changedPaths: [RELEASE_REGISTRY,],
            },);
            expect(recordAsked,).toBe(false,);
            expect(anchors,).toStrictEqual([BASE,],);
            const [decision,] = decisions;
            expect(decision?.run,).toBe(true,);
            expect((decision?.packages ?? '').split(' ',),).toContain('package/chromapm/cli',);
            expect(decision?.record,).toBe('never',);
          },
        },),
        it({
          name: 'starts no changed check on a branch without changes, while an always-run push check still starts',
          fn: async () => {
            const { decisions, } = await changedPlanOf({
              checks: [
                checkOf('package-tests',),
                checkOf('rust-tests',),
                checkOf('lint',),
              ],
              changedPaths: [],
            },);
            expect(decisions[0]?.run,).toBe(false,);
            expect(decisions[0]?.packages,).toBe('',);
            expect(decisions[0]?.record,).toBe('never',);
            expect(decisions[1]?.run,).toBe(false,);
            expect(decisions[1]?.packages,).toBe('',);
            expect(decisions[2]?.run,).toBe(true,);
          },
        },),
        it({
          name: 'names only the checks the run names, and starts the checks a push would start when it names none',
          fn: async () => {
            const named = await changedPlanOf({
              checks: [
                checkOf('package-tests',),
                checkOf('rust-tests',),
              ],
              namedChecks: ['rust-tests',],
              changedPaths: [RELEASE_REGISTRY,],
            },);
            expect(named.decisions[0]?.run,).toBe(false,);
            expect(named.decisions[0]?.reason,).toBe('the manual run names other checks',);
            expect(named.decisions[1]?.run,).toBe(true,);
            const every = await changedPlanOf({
              checks: [
                checkOf('package-tests',),
                checkOf('rust-tests',),
                checkOf('container-tests',),
                checkOf('fuzz',),
              ],
              changedPaths: [RELEASE_REGISTRY,],
            },);
            expect(every.decisions[0]?.run,).toBe(true,);
            expect(every.decisions[1]?.run,).toBe(true,);
            expect(every.decisions[2]?.run,).toBe(false,);
            expect(every.decisions[3]?.run,).toBe(false,);
          },
        },),
      ],
    },),
  ],
},);
