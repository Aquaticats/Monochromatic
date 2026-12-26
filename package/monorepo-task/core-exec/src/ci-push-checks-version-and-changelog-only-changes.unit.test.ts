/**
 Cases for a range that changes only the version lines of `package.json` files and `CHANGELOG.md` files: none of the
 fixed checks and none of the package-by-package kinds starts for them, except a fixed check whose own tests compare a
 package's manifest version with a runtime answer. The last version pull request's recorded range is planned whole.

 @module
 */

import { spawnSync, } from 'node:child_process';
import { readFileSync, } from 'node:fs';
import { join, } from 'node:path';
import { gunzipSync, } from 'node:zlib';

import {
  describe,
  expect,
  it,
} from '@monochromatic-dev/test-harness-core/ts';

import fixture from './ci-push-checks-version-bumps-range/fixture.json' with { type: 'json', };
import {
  CHECK_CATALOGUE,
  coverageOf,
  manifestGraphOf,
  planOf,
  type ChangedPaths,
  type DependencyGraph,
  type RecordState,
} from '../dist/final/node/ci-push-checks-testing.mjs';
import {
  changedPathsWithoutIgnored,
  ignoredPathsOfCheck,
  ignoredRangeChangesOfRange,
  isChangelogPath,
  PACKAGE_VERSION_READING_MANIFESTS_BY_CHECK,
  type IgnoredRangeChanges,
} from '../dist/final/node/ci-push-checks-ignored-range-testing.mjs';
import {
  decideOxlintCheck,
  selectOxlintPackages,
} from '../dist/final/node/ci-push-checks-testing.mjs';
import {
  selectTestedPackages,
  type CommitTextReader,
} from '../dist/final/node/ci-push-checks-package-testing.mjs';
import { decideBrowserTestsCheck, } from '../dist/final/node/ci-push-checks-browser-tests-testing.mjs';
import {
  decideClosureRustCheck,
  selectClosurePackages,
} from '../dist/final/node/ci-push-checks-closure-testing.mjs';
import { selectTestedCrates, } from '../dist/final/node/ci-push-checks-rust-tests-testing.mjs';
import { selectRustLintCrates, } from '../dist/final/node/ci-push-checks-rust-lint-testing.mjs';
import { selectWindowsFirewallCrates, } from '../dist/final/node/ci-push-checks-windows-firewall-testing.mjs';
import { selectContainerTests, } from '../dist/final/node/ci-push-checks-container-tests-testing.mjs';
import { selectFuzzTasks, } from '../dist/final/node/ci-push-checks-fuzz-testing.mjs';

//region Fixtures

/**
 The commit a stand-in range starts at.
 */
const BASE = 'a'.repeat(40,);
/**
 The commit a stand-in range ends at.
 */
const HEAD = 'b'.repeat(40,);
/**
 The package folder most stand-in ranges change.
 */
const PACKAGE_FOLDER = 'package/a/core';
/**
 The version-only manifest of that folder.
 */
const MANIFEST = `${PACKAGE_FOLDER}/package.json`;
/**
 The changelog of that folder.
 */
const CHANGELOG = `${PACKAGE_FOLDER}/CHANGELOG.md`;
/**
 The manifest text before the version bump.
 */
const BEFORE = JSON.stringify({
  name: '@example/core',
  version: '1.0.0',
  description: 'same',
},);
/**
 The manifest text after the version bump.
 */
const AFTER = JSON.stringify({
  name: '@example/core',
  version: '1.0.1',
  description: 'same',
},);
/**
 The manifest text after a change besides the version.
 */
const OTHER_AFTER = JSON.stringify({
  name: '@example/core',
  version: '1.0.1',
  description: 'changed',
},);
/**
 A dependency graph with no declarations.
 */
const NO_GRAPH: DependencyGraph = {
  folderOfName: new Map<string, string>(),
  declares: new Map<string, readonly string[]>(),
};
/**
 The package's test target.
 */
const PACKAGE_TARGET = {
  folder: PACKAGE_FOLDER,
  unitTestTask: `//${PACKAGE_FOLDER}:test:unit`,
  typeCheckTask: `//${PACKAGE_FOLDER}:lint:types`,
  testTasks: [],
  taskDependencyFolders: [],
  tsconfigFolders: [],
  outsideReads: [],
};
/**
 What the package tests and browser tests checks can test.
 */
const PACKAGES = {
  tested: new Map([
    [PACKAGE_FOLDER, PACKAGE_TARGET,],
  ],),
  leftOut: new Set<string>(),
  present: new Set([PACKAGE_FOLDER,],),
  sharedInputs: [],
  jobFiles: [],
};
/**
 What the Rust tests check can test.
 */
const CRATES = {
  tested: PACKAGES.tested,
  leftOut: PACKAGES.leftOut,
  present: PACKAGES.present,
  sharedInputs: PACKAGES.sharedInputs,
  cargoGraph: NO_GRAPH,
};
/**
 One container task.
 */
const CONTAINER_TASK = {
  folder: PACKAGE_FOLDER,
  address: `//${PACKAGE_FOLDER}:test.container`,
  outsideReads: [],
  taskDependencyFolders: [],
};
/**
 One fuzz task.
 */
const FUZZ_TASK = {
  folder: PACKAGE_FOLDER,
  address: `//${PACKAGE_FOLDER}:fuzz`,
  outsideReads: [],
  taskDependencyFolders: [],
};
/**
 One path Git tracks in this checkout's root.
 */
const ROOT = join(
  import.meta.dirname,
  '..',
  '..',
  '..',
  '..',
);
/**
 The stand-in Windows firewall crate.
 */
const WINDOWS_CRATE = 'package/windows-firewall/pop-up-app';
/**
 The recorded version pull request's paths.
 */
const RECORDED_PATHS: readonly string[] = fixture.paths;
/**
 The recorded version pull request's manifest texts, by path.
 */
const RECORDED_MANIFESTS: Readonly<Record<string, {
  readonly before: string;
  readonly after: string;
}>> = JSON.parse(gunzipSync(Buffer.from(fixture.manifestsGzipBase64, 'base64',),)
  .toString('utf8',),) as Readonly<Record<string, {
    readonly before: string;
    readonly after: string;
  }>>;

/**
 One range from the stand-in start commit.

 @param paths - the changed paths

 @returns the range

 @example
 ```ts
 rangeOf(['package/a/core/package.json']);
 ```
 */
function rangeOf(paths: readonly string[],): ChangedPaths {
  return {
    start: BASE,
    paths: new Set(paths,),
  };
}

/**
 A reader answering the two texts given for each path, and an empty string otherwise.

 @param texts - each path's two texts

 @returns the reader

 @example
 ```ts
 textsOf({ 'package/a/core/package.json': { before: BEFORE, after: AFTER } });
 ```
 */
function textsOf(texts: Readonly<Record<string, {
  readonly before: string;
  readonly after: string;
}>>,): CommitTextReader {
  return async function textAt({
    commit,
    path,
  }: {
    readonly commit: string;
    readonly path: string;
  },): Promise<string> {
    const pair = texts[path];
    if (pair === undefined) return '';
    return commit === BASE ? pair.before : pair.after;
  };
}

/**
 The texts of the stand-in version-only change.
 */
const VERSION_TEXTS = {
  [MANIFEST]: {
    before: BEFORE,
    after: AFTER,
  },
};

/**
 The ignored changes of the stand-in version-only and changelog range.

 @returns the ignored changes

 @example
 ```ts
 await ignoredChangesOfStandIn();
 ```
 */
async function ignoredChangesOfStandIn(): Promise<IgnoredRangeChanges> {
  return await ignoredRangeChangesOfRange({
    changed: rangeOf([
      MANIFEST,
      CHANGELOG,
    ],),
    headCommit: HEAD,
    textAt: textsOf(VERSION_TEXTS,),
  },);
}

/**
 The recorded version pull request's text at one commit.

 @param commit - either the recorded start or its head

 @param path - the repository-relative path

 @returns the manifest text, or an empty string for another path

 @example
 ```ts
 await recordedTextAt({ commit: fixture.start, path: 'package/fs-path/core/package.json' });
 ```
 */
async function recordedTextAt({
  commit,
  path,
}: {
  readonly commit: string;
  readonly path: string;
},): Promise<string> {
  const pair = RECORDED_MANIFESTS[path];
  if (pair === undefined) return '';
  return commit === fixture.start ? pair.before : pair.after;
}

/**
 The checked-out tree's dependency graph.
 */
const CHECKOUT_GRAPH: DependencyGraph = (function graphOfCheckout(): DependencyGraph {
  const listed = spawnSync(
    'git',
    [
      'ls-files',
      '-z',
    ],
    {
      cwd: ROOT,
      encoding: 'utf8',
      maxBuffer: Number.MAX_SAFE_INTEGER,
    },
  );
  if (listed.status !== 0) throw new Error(`git ls-files failed: ${listed.stderr}`,);
  const tracked = listed.stdout
    .split('\0',)
    .filter(function isPath(path: string,): boolean {
      return path !== '';
    },);
  return manifestGraphOf(tracked
    .filter(function isManifest(path: string,): boolean {
      return path.startsWith('package/',) && (path.endsWith('/package.json',) || path.endsWith('/Cargo.toml',));
    },)
    .map(function manifestOf(path: string,) {
      return {
        path,
        text: readFileSync(
          join(
            ROOT,
            path,
          ),
          'utf8',
        ),
      };
    },),);
})();

//endregion Fixtures

await describe({
  name: '',
  children: [
    describe({
      name: 'a version-only manifest and a changelog',
      children: [
        it({
          name: 'is ignored by every check except a package version reader, and not by always-running or whole-tree checks',
          fn: async () => {
            const changes = await ignoredChangesOfStandIn();
            expect(changes.versionOnlyManifestPaths,).toStrictEqual(new Set([MANIFEST,],),);
            expect(changes.changelogPaths,).toStrictEqual(new Set([CHANGELOG,],),);
            expect(isChangelogPath('package/fs-path/core/CHANGELOG.md',),).toBe(true,);
            expect(isChangelogPath('CHANGELOG.md',),).toBe(true,);
            expect(isChangelogPath('package/fs-path/core/README.md',),).toBe(false,);
            expect(ignoredPathsOfCheck({
              checkId: 'build-logger-core',
              changes,
            },),).toStrictEqual(new Set([
              MANIFEST,
              CHANGELOG,
            ],),);
            /**
             The fixed check whose tests compare the search-fetch manifest versions.
             */
            const searchFetchChanges: IgnoredRangeChanges = {
              versionOnlyManifestPaths: new Set([
                'package/search-fetch/cli/package.json',
                'package/search-fetch/mcp/package.json',
                'package/search-fetch/core/package.json',
              ],),
              changelogPaths: new Set(['package/search-fetch/mcp/CHANGELOG.md',],),
            };
            expect(PACKAGE_VERSION_READING_MANIFESTS_BY_CHECK.get('env-local-json-host',),).toStrictEqual([
              'package/search-fetch/cli/package.json',
              'package/search-fetch/mcp/package.json',
            ],);
            expect(ignoredPathsOfCheck({
              checkId: 'env-local-json-host',
              changes: searchFetchChanges,
            },),).toStrictEqual(new Set([
              'package/search-fetch/core/package.json',
              'package/search-fetch/mcp/CHANGELOG.md',
            ],),);
            const loggerCheck = CHECK_CATALOGUE.find(function isLoggerCheck(check,) {
              return check.id === 'build-logger-core';
            },);
            if (loggerCheck === undefined) throw new Error('the catalogue lacks build-logger-core',);
            const loggerManifest = 'package/logger/core/package.json';
            const loggerChangelog = 'package/logger/core/CHANGELOG.md';
            const loggerTextAt = textsOf({
              [loggerManifest]: {
                before: BEFORE,
                after: AFTER,
              },
            },);
            expect(coverageOf({
              check: loggerCheck,
              changed: rangeOf([loggerManifest, loggerChangelog,],),
              graph: NO_GRAPH,
              ignoredRangeChanges: await ignoredRangeChangesOfRange({
                changed: rangeOf([loggerManifest, loggerChangelog,],),
                headCommit: HEAD,
                textAt: loggerTextAt,
              },),
            },).changeCount,).toBe(0,);
            expect(coverageOf({
              check: loggerCheck,
              changed: rangeOf([loggerManifest,],),
              graph: NO_GRAPH,
              ignoredRangeChanges: await ignoredRangeChangesOfRange({
                changed: rangeOf([loggerManifest,],),
                headCommit: HEAD,
                textAt: textsOf({
                  [loggerManifest]: {
                    before: BEFORE,
                    after: OTHER_AFTER,
                  },
                },),
              },),
            },).changeCount,).toBe(1,);
            /**
             The repository lint reads every Markdown file, and the scanner reads the whole tree, so both stay
             untouched even when the range only changes the changelog.
             */
            const lintCheck = CHECK_CATALOGUE.find(function isLintCheck(check,) {
              return check.id === 'lint';
            },);
            const forbiddenCheck = CHECK_CATALOGUE.find(function isForbiddenCheck(check,) {
              return check.id === 'forbidden-strings';
            },);
            if ((lintCheck === undefined) || (forbiddenCheck === undefined)) {
              throw new Error('the catalogue lacks lint or forbidden-strings',);
            }
            expect(coverageOf({
              check: lintCheck,
              changed: rangeOf([CHANGELOG,],),
              graph: NO_GRAPH,
              ignoredRangeChanges: changes,
            },).changeCount,).toBe(1,);
            expect(coverageOf({
              check: forbiddenCheck,
              changed: rangeOf([CHANGELOG,],),
              graph: NO_GRAPH,
              ignoredRangeChanges: changes,
            },).changeCount,).toBe(1,);
            expect(changedPathsWithoutIgnored({
              changed: rangeOf([MANIFEST, CHANGELOG, 'package/a/core/src/index.ts',],),
              ignoredPaths: new Set([MANIFEST, CHANGELOG,],),
            },).paths,).toStrictEqual(new Set(['package/a/core/src/index.ts',],),);
          },
        },),
        it({
          name: 'keeps env-local-json-host started by a version-only search-fetch manifest and ignores its core manifest and changelog',
          fn: async () => {
            const envCheck = CHECK_CATALOGUE.find(function isEnvCheck(check,) {
              return check.id === 'env-local-json-host';
            },);
            if (envCheck === undefined) throw new Error('the catalogue lacks env-local-json-host',);
            const mcpManifest = 'package/search-fetch/mcp/package.json';
            const coreManifest = 'package/search-fetch/core/package.json';
            const mcpChangelog = 'package/search-fetch/mcp/CHANGELOG.md';
            const textAt = textsOf({
              [mcpManifest]: {
                before: BEFORE,
                after: AFTER,
              },
              [coreManifest]: {
                before: BEFORE,
                after: AFTER,
              },
            },);
            expect(coverageOf({
              check: envCheck,
              changed: rangeOf([mcpManifest,],),
              graph: NO_GRAPH,
              ignoredRangeChanges: await ignoredRangeChangesOfRange({
                changed: rangeOf([mcpManifest,],),
                headCommit: HEAD,
                textAt,
              },),
            },).changeCount,).toBe(1,);
            expect(coverageOf({
              check: envCheck,
              changed: rangeOf([coreManifest, mcpChangelog,],),
              graph: NO_GRAPH,
              ignoredRangeChanges: await ignoredRangeChangesOfRange({
                changed: rangeOf([coreManifest, mcpChangelog,],),
                headCommit: HEAD,
                textAt,
              },),
            },).changeCount,).toBe(0,);
          },
        },),
        it({
          name: 'starts none of the package-tests or Oxlint checks for a version-only manifest and a changelog',
          fn: async () => {
            const textAt = textsOf(VERSION_TEXTS,);
            const paths = [MANIFEST, CHANGELOG,];
            expect(await selectTestedPackages({
              changed: rangeOf(paths,),
              redPackages: [],
              graph: NO_GRAPH,
              testable: PACKAGES,
              headCommit: HEAD,
              textAt,
            },),).toMatchObject({
              all: false,
              packages: [],
            },);
            expect((await selectTestedPackages({
              changed: rangeOf([`${PACKAGE_FOLDER}/src/index.ts`,],),
              redPackages: [],
              graph: NO_GRAPH,
              testable: PACKAGES,
              headCommit: HEAD,
              textAt,
            },)).packages,).toContain(PACKAGE_FOLDER,);
            expect(selectOxlintPackages({
              changed: rangeOf(paths,),
              graph: NO_GRAPH,
              redPackages: [],
              versionOnlyManifestPaths: new Set([MANIFEST,],),
            },),).toMatchObject({
              all: false,
              packages: [],
            },);
            expect(selectOxlintPackages({
              changed: rangeOf([`${PACKAGE_FOLDER}/src/index.ts`,],),
              graph: NO_GRAPH,
              redPackages: [],
            },).packages,).toContain(PACKAGE_FOLDER,);
            expect((await decideOxlintCheck({
              record: {
                kind: 'found',
                commit: BASE,
                state: 'state=0',
              },
              kind: 'request',
              requestChanged: rangeOf(paths,),
              changedPathsFrom: async function changed() {
                return rangeOf(paths,);
              },
              graph: NO_GRAPH,
              headCommit: HEAD,
              textAt,
            },)).run,).toBe(false,);
          },
        },),
        it({
          name: 'starts no browser tests check for a version-only manifest and a changelog',
          fn: async () => {
            const paths = [MANIFEST, CHANGELOG,];
            const decision = await decideBrowserTestsCheck({
              record: {
                kind: 'found',
                commit: BASE,
                state: 'state=0',
              },
              kind: 'request',
              requestChanged: rangeOf(paths,),
              changedPathsFrom: async function changed() {
                return rangeOf(paths,);
              },
              graph: NO_GRAPH,
              suites: PACKAGES,
              headCommit: HEAD,
              textAt: textsOf(VERSION_TEXTS,),
            },);
            expect(decision.run,).toBe(false,);
          },
        },),
        it({
          name: 'starts no Rust tests, Rust lint or closure check for a version-only manifest and a changelog',
          fn: async () => {
            const textAt = textsOf(VERSION_TEXTS,);
            const paths = [MANIFEST, CHANGELOG,];
            expect(await selectTestedCrates({
              changed: rangeOf(paths,),
              redPackages: [],
              testable: CRATES,
              headCommit: HEAD,
              textAt,
              needs: [],
            },),).toMatchObject({
              all: false,
              packages: [],
            },);
            expect((await selectTestedCrates({
              changed: rangeOf([`${PACKAGE_FOLDER}/src/lib.rs`,],),
              redPackages: [],
              testable: CRATES,
              headCommit: HEAD,
              textAt,
              needs: [],
            },)).packages,).toContain(PACKAGE_FOLDER,);
            expect(await selectRustLintCrates({
              changed: rangeOf(paths,),
              redPackages: [],
              graph: NO_GRAPH,
              cargoFolders: new Set([PACKAGE_FOLDER,],),
              headCommit: HEAD,
              textAt,
            },),).toMatchObject({
              all: false,
              packages: [],
            },);
            expect((await selectRustLintCrates({
              changed: rangeOf([`${PACKAGE_FOLDER}/src/lib.rs`,],),
              redPackages: [],
              graph: NO_GRAPH,
              cargoFolders: new Set([PACKAGE_FOLDER,],),
              headCommit: HEAD,
              textAt,
            },)).packages,).toContain(PACKAGE_FOLDER,);
            const sharedManifest = 'package/monorepo-task/core-exec/package.json';
            const sharedChangelog = 'package/monorepo-task/core-exec/CHANGELOG.md';
            const sharedSelection = selectClosurePackages({
              changed: rangeOf([sharedManifest, sharedChangelog,],),
              graph: NO_GRAPH,
              cargoFolders: new Set([PACKAGE_FOLDER,],),
              redPackages: [],
              ignoredPaths: new Set([sharedManifest,],),
            },);
            expect(sharedSelection.all,).toBe(false,);
            expect(sharedSelection.packages,).toStrictEqual([],);
            expect(selectClosurePackages({
              changed: rangeOf([sharedManifest,],),
              graph: NO_GRAPH,
              cargoFolders: new Set([PACKAGE_FOLDER,],),
              redPackages: [],
            },).all,).toBe(true,);
            expect((await decideClosureRustCheck({
              record: {
                kind: 'found',
                commit: BASE,
                state: 'state=0',
              },
              kind: 'request',
              requestChanged: rangeOf(paths,),
              changedPathsFrom: async function changed() {
                return rangeOf(paths,);
              },
              graph: NO_GRAPH,
              cargoFolders: new Set([PACKAGE_FOLDER,],),
              headCommit: HEAD,
              textAt,
            },)).run,).toBe(false,);
          },
        },),
        it({
          name: 'starts no container tests, fuzz or Windows firewall tests for a version-only manifest and a changelog',
          fn: async () => {
            const textAt = textsOf(VERSION_TEXTS,);
            const paths = [MANIFEST, CHANGELOG,];
            const containerTestable = {
              tested: new Map([
                [CONTAINER_TASK.address, CONTAINER_TASK,],
              ],),
            };
            expect(await selectContainerTests({
              changed: rangeOf(paths,),
              redTasks: [],
              graph: NO_GRAPH,
              testable: containerTestable,
              headCommit: HEAD,
              textAt,
              needs: [],
            },),).toMatchObject({
              all: false,
              packages: [],
            },);
            expect((await selectContainerTests({
              changed: rangeOf([`${PACKAGE_FOLDER}/src/index.ts`,],),
              redTasks: [],
              graph: NO_GRAPH,
              testable: containerTestable,
              headCommit: HEAD,
              textAt,
              needs: [],
            },)).packages,).toContain(CONTAINER_TASK.address,);
            const fuzzTestable = {
              tested: new Map([
                [FUZZ_TASK.address, FUZZ_TASK,],
              ],),
            };
            expect(await selectFuzzTasks({
              changed: rangeOf(paths,),
              redTasks: [],
              graph: NO_GRAPH,
              testable: fuzzTestable,
              headCommit: HEAD,
              textAt,
              needs: [],
            },),).toMatchObject({
              all: false,
              packages: [],
            },);
            expect((await selectFuzzTasks({
              changed: rangeOf([`${PACKAGE_FOLDER}/src/index.ts`,],),
              redTasks: [],
              graph: NO_GRAPH,
              testable: fuzzTestable,
              headCommit: HEAD,
              textAt,
              needs: [],
            },)).packages,).toContain(FUZZ_TASK.address,);
            const windowsTextAt: CommitTextReader = async function windowsText({
              commit,
              path,
            }: {
              readonly commit: string;
              readonly path: string;
            },): Promise<string> {
              if (path === `${WINDOWS_CRATE}/Cargo.toml`) {
                return '[package]\nname = "pop-up-app"\nversion = "0.1.0"\n';
              }
              if (path === `${WINDOWS_CRATE}/package.json`) {
                return commit === BASE ? BEFORE : AFTER;
              }
              return '';
            };
            expect(await selectWindowsFirewallCrates({
              changed: rangeOf([
                `${WINDOWS_CRATE}/package.json`,
                `${WINDOWS_CRATE}/CHANGELOG.md`,
              ],),
              redPackages: [],
              crates: [WINDOWS_CRATE,],
              headCommit: HEAD,
              textAt: windowsTextAt,
            },),).toMatchObject({
              all: false,
              packages: [],
            },);
            expect((await selectWindowsFirewallCrates({
              changed: rangeOf([`${WINDOWS_CRATE}/src/lib.rs`,],),
              redPackages: [],
              crates: [WINDOWS_CRATE,],
              headCommit: HEAD,
              textAt: windowsTextAt,
            },)).packages,).toContain(WINDOWS_CRATE,);
          },
        },),
      ],
    },),
    describe({
      name: 'the recorded last version pull request',
      children: [
        it({
          name: `plans no check beyond the always-running ones and the search-fetch version reader (${fixture.range})`,
          fn: async () => {
            const batchAsks: string[] = [];
            const decisions = await planOf({
              kind: 'request',
              headCommit: fixture.head,
              baseCommit: fixture.start,
              dayStart: '',
              checks: CHECK_CATALOGUE,
              graph: CHECKOUT_GRAPH,
              cargoFolders: new Set<string>(),
              recordOf: function noRecord(): RecordState {
                return {
                  kind: 'absent',
                };
              },
              changedPathsFrom: async function changedFrom() {
                return {
                  start: fixture.start,
                  paths: new Set(RECORDED_PATHS,),
                };
              },
              textAt: recordedTextAt,
              textsAt: async function recordedTextsAt({
                commit,
                paths,
              }: {
                readonly commit: string;
                readonly paths: readonly string[];
              },): Promise<ReadonlyMap<string, string>> {
                batchAsks.push(commit,);
                return new Map(paths
                  .map(function textOf(path: string,): readonly [string, string] | undefined {
                    const pair = RECORDED_MANIFESTS[path];
                    if (pair === undefined) return undefined;
                    return [
                      path,
                      commit === fixture.start ? pair.before : pair.after,
                    ] as const;
                  },)
                  .filter(function isPresent(entry,): entry is readonly [string, string] {
                    return entry !== undefined;
                  },),);
              },
            },);
            const byId = new Map(decisions.map(function byIdOf(decision,) {
              return [decision.id, decision,] as const;
            },),);
            const expectedRunning = CHECK_CATALOGUE
              .filter(function startsForThisRange(check,) {
                return (check.alwaysRun === true) || (check.id === 'env-local-json-host');
              },)
              .map(function idOf(check,) {
                return check.id;
              },);
            expect(decisions
              .filter(function runs(decision,) {
                return decision.run;
              },)
              .map(function idOf(decision,) {
                return decision.id;
              },),).toStrictEqual(expectedRunning,);
            expect(byId.get('package-test-kinds',)?.run,).toBe(false,);
            expect(byId.get('catalog-specifiers',)?.run,).toBe(false,);
            expect(byId.get('plugin-bundles',)?.run,).toBe(false,);
            expect(byId.get('env-local-json-container',)?.run,).toBe(false,);
            expect(byId.get('env-local-json-host',)?.run,).toBe(true,);
            expect(byId.get('lint',)?.run,).toBe(true,);
            expect(byId.get('forbidden-strings',)?.run,).toBe(true,);
            for (const decision of decisions) {
              expect(decision.packages ?? '',).toBe('',);
            }
            expect(batchAsks,).toStrictEqual([
              fixture.start,
              fixture.head,
            ],);
          },
        },),
      ],
    },),
  ],
},);
