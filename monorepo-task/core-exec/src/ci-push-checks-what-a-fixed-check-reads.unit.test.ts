/**
 Controls for the fixed checks' range reading: a changed package list counts only for a package the check runs, a
 changed root `BUILD` only for a target the check runs, a linter configuration layout block only for its own package,
 and anything that cannot be compared stays whole.

 The cases use the recorded range of pull request 7314 and the recorded range of run 51912606032, whose package-list
 files are kept as fixtures so the suite needs no old commit.

 @module
 */

import {
  describe,
  expect,
  it,
} from '@monochromatic-dev/test-harness-core/ts';
import { EXCLUDE_GAMES, } from '../dist/final/node/ci-push-checks-ignored-range-testing.mjs';
import { Buffer, } from 'node:buffer';
import { spawnSync, } from 'node:child_process';
import { readFileSync, } from 'node:fs';
import { join, } from 'node:path';
import { fileURLToPath, } from 'node:url';
import { gunzipSync, } from 'node:zlib';

import {
  CHECK_CATALOGUE,
  planOf,
  type ChangedPaths,
  type CheckDecision,
  type PushCheck,
} from '../dist/final/node/ci-push-checks-testing.mjs';
import {
  fixedCheckCoverageOf,
  pantsTargetAddressOf,
  rootBuildImpactOf,
  type CommitTextReader,
  type RootBuildImpact,
} from '../dist/final/node/ci-push-checks-package-testing.mjs';
import {
  allClosurePackages,
  decideClosureRustCheck,
} from '../dist/final/node/ci-push-checks-closure-testing.mjs';
import {
  decideRustLintCheck,
  rustLintCratesOf,
} from '../dist/final/node/ci-push-checks-rust-lint-testing.mjs';
import closureRange from './ci-push-checks-closure-configuration-range/fixture.json' with { type: 'json', };
import prRange from './ci-push-checks-pull-request-7314-range/fixture.json' with { type: 'json', };
import rustLintRange from './ci-push-checks-rust-lint-recorded-range/fixture.json' with { type: 'json', };

//region Fixtures

/**
 The commit a request compares against.
 */
const BASE = 'a'.repeat(40,);
/**
 The commit under test.
 */
const HEAD = 'b'.repeat(40,);
/**
 A graph with no declarations.
 */
const NO_GRAPH = {
  folderOfName: new Map<string, string>(),
  declares: new Map<string, readonly string[]>(),
};
/**
 The package list whose entries name crate test runner needs.
 */
const RUNNER_NEEDS = 'package/monorepo-task/core-exec/src/ci-push-checks-rust-tests-runner-needs.data.ts';
/**
 The package list whose records name Ubuntu packages per package folder.
 */
const RUST_UBUNTU = 'package/monorepo-task/core-exec/src/rust-ubuntu-packages.ts';
/**
 The repository linter configuration.
 */
const LINTER_CONFIG = 'monochromatic-lint.config.jsonc';
/**
 This checkout's root, which a test file does not run from.
 */
const REPOSITORY_ROOT = fileURLToPath(new URL('../../../../', import.meta.url,),);

/**
 One catalogue check by its id.

 @param id - the check's id

 @returns the check

 @throws When the catalogue names no such check

 @example
 ```ts
 checkOf('build-p-map');
 ```
 */
function checkOf(id: string,): PushCheck {
  /**
   The check found.
   */
  const check = CHECK_CATALOGUE.find(function isNamed(candidate: PushCheck,): boolean {
    return candidate.id === id;
  },);
  if (check === undefined) throw new Error(`the catalogue names no ${id}`,);
  return check;
}

/**
 A before and after text for one path.

 @param before - the text at the range's start

 @param after - the text under test

 @returns the reader of that path's two texts
 */
function textsOfOnePath({
  path,
  before,
  after,
}: {
  readonly path: string;
  readonly before: string;
  readonly after: string;
},): CommitTextReader {
  return async function textAt({ commit, path: asked, },): Promise<string> {
    if (asked !== path) return '';
    return commit === BASE ? before : after;
  };
}

/**
 What the check chooser answers for some fixed checks on one range.

 @param checkIds - the checks' ids

 @param paths - the changed paths of the range

 @param textAt - reads one file at one commit

 @param rootImpactReaders - readers of the root `BUILD` by check id, when the range changed it

 @param baseCommit - the range's start

 @param headCommit - the commit under test

 @returns each check's decision by id
 */
async function decisionsOf({
  checkIds,
  paths,
  textAt,
  rootImpactReaders,
  baseCommit = BASE,
  headCommit = HEAD,
}: {
  readonly checkIds: readonly string[];
  readonly paths: readonly string[];
  readonly textAt: CommitTextReader;
  readonly rootImpactReaders?: ReadonlyMap<string, () => Promise<RootBuildImpact>>;
  readonly baseCommit?: string;
  readonly headCommit?: string;
},): Promise<ReadonlyMap<string, CheckDecision>> {
  /**
   The decisions the check chooser wrote.
   */
  const decisions = await planOf({
    kind: 'request',
    headCommit,
    baseCommit,
    dayStart: '',
    checks: checkIds.map(checkOf,),
    graph: NO_GRAPH,
    cargoFolders: new Set(),
    recordOf: function recordOf() {
      return { kind: 'absent', };
    },
    changedPathsFrom: async function changed(): Promise<ChangedPaths> {
      return {
        start: baseCommit,
        paths: new Set(paths,),
      };
    },
    textAt,
    ...(rootImpactReaders === undefined ? {} : { rootImpactReaders, }),
  },);
  return new Map(decisions.map(function entryOf(decision: CheckDecision,): readonly [string, CheckDecision] {
    return [
      decision.id,
      decision,
    ];
  },),);
}

/**
 A small root `BUILD` whose targets the fixed check cases change.

 @returns the file's text

 @example
 ```ts
 rootBuildText(); // starts with the workspace environment
 ```
 */
function rootBuildText(): string {
  return [
    'experimental_workspace_environment(name="workspace")',
    'files(name="gitignore", sources=[".gitignore"])',
    'system_binary(name="node", binary_name="node")',
    'adhoc_tool(',
    '    name="build",',
    '    runnable="//:node",',
    '    execution_dependencies=["//package/upstream-fork/p-map:build"],',
    ')',
    '',
  ].join('\n',);
}

/**
 The generated `BUILD` text of the p-map package, as its build target names the root targets.

 @returns the file's text
 */
function pMapBuildText(): string {
  return [
    'adhoc_tool(',
    '    name="build",',
    '    runnable="//:node",',
    '    execution_dependencies=[":sources", "//:gitignore"],',
    '    environment="workspace",',
    ')',
    '',
  ].join('\n',);
}

/**
 A reader of what one changed root `BUILD` reaches for the p-map build check.

 @param before - the root `BUILD` at the range's start

 @param after - the root `BUILD` under test

 @returns the reader

 @example
 ```ts
 rootReaderOf({ before: rootBuildText(), after: rootBuildText() });
 ```
 */
function rootReaderOf({
  before,
  after,
}: {
  readonly before: string;
  readonly after: string;
},): () => Promise<RootBuildImpact> {
  return async function impactFrom() {
    return rootBuildImpactOf({
      before,
      after,
      job: {
        ownTexts: [],
        startsOf: function startsOf(folder: string,): readonly string[] {
          return folder === 'package/upstream-fork/p-map' ? ['//package/upstream-fork/p-map:build',] : [];
        },
      },
      folders: ['package/upstream-fork/p-map',],
      buildTextOf: function buildTextOf(folder: string,): string {
        return folder === 'package/upstream-fork/p-map' ? pMapBuildText() : '';
      },
    },);
  };
}

/**
 All tracked crate folders of this checkout, so the recorded rust-lint range selects the crates it names and not every
 crate that exists.

 @returns each crate folder

 @example
 ```ts
 cargoFoldersOfCheckout();
 ```
 */
function cargoFoldersOfCheckout(): ReadonlySet<string> {
  /**
   Every tracked path.
   */
  const tracked = spawnSync(
    'git',
    [
      'ls-files',
      '-z',
      '--',
      EXCLUDE_GAMES,
    ],
    {
      cwd: REPOSITORY_ROOT,
      encoding: 'utf8',
      maxBuffer: Number.MAX_SAFE_INTEGER,
    },
  ).stdout
    .split('\0',)
    .filter(function isPath(path: string,): boolean {
      return path !== '';
    },);
  return new Set(tracked
    .filter(function isCrateManifest(path: string,): boolean {
      return path.endsWith('/Cargo.toml',) && (path.split('/',)
        .length === 4);
    },)
    .map(function folderOf(path: string,): string {
      return path.slice(
        0,
        -'/Cargo.toml'.length,
      );
    },),);
}

/**
 The decoded root `BUILD` texts of the recorded pull request 7314 range.

 @returns both texts

 @example
 ```ts
 prRootBuilds();
 ```
 */
function prRootBuilds(): { readonly before: string; readonly after: string; } {
  return {
    before: gunzipSync(Buffer.from(prRange.rootBuildGzipBase64.before, 'base64',)).toString('utf8',),
    after: gunzipSync(Buffer.from(prRange.rootBuildGzipBase64.after, 'base64',)).toString('utf8',),
  };
}

//endregion Fixtures

await describe({
  name: '',
  children: [
    describe({
      name: 'a fixed check over one changed package list',
      children: [
        it({
          name: 'starts for a test-runner-needs entry of its package and not for another package\'s entry',
          fn: async () => {
            /**
             The list with one entry for a package the build check does not run.
             */
            const otherEntry = await decisionsOf({
              checkIds: ['build-p-map',],
              paths: [RUNNER_NEEDS,],
              textAt: textsOfOnePath({
                path: RUNNER_NEEDS,
                before: 'export const CRATE_TEST_RUNNER_NEEDS = [{ folder: \'package/a/core\', needs: [], reason: \'a\' }];\n',
                after: 'export const CRATE_TEST_RUNNER_NEEDS = [{ folder: \'package/a/core\', needs: [], reason: \'a\' }, { folder: \'package/system-monitor/app\', needs: [], reason: \'b\' }];\n',
              },),
            });
            expect(otherEntry.get('build-p-map',)
              ?.run,).toBe(false,);
            /**
             The list with the build check's own package added.
             */
            const ownEntry = await decisionsOf({
              checkIds: ['build-p-map',],
              paths: [RUNNER_NEEDS,],
              textAt: textsOfOnePath({
                path: RUNNER_NEEDS,
                before: 'export const CRATE_TEST_RUNNER_NEEDS = [{ folder: \'package/a/core\', needs: [], reason: \'a\' }];\n',
                after: 'export const CRATE_TEST_RUNNER_NEEDS = [{ folder: \'package/a/core\', needs: [], reason: \'a\' }, { folder: \'package/upstream-fork/p-map\', needs: [], reason: \'b\' }];\n',
              },),
            });
            expect(ownEntry.get('build-p-map',)
              ?.run,).toBe(true,);
            expect(ownEntry.get('build-p-map',)
              ?.reason,).toContain(RUNNER_NEEDS,);
          },
        },),
        it({
          name: 'reads both rust-ubuntu records by package folder',
          fn: async () => {
            /**
             A changed `RUST_UBUNTU_PACKAGES` entry for another package.
             */
            const otherPackage = await decisionsOf({
              checkIds: ['build-p-map',],
              paths: [RUST_UBUNTU,],
              textAt: textsOfOnePath({
                path: RUST_UBUNTU,
                before: 'export const RUST_UBUNTU_PACKAGES = { \'package/a/core\': [\'libc6\'], };\nexport const RUST_CLOSURE_PACKAGES_NOT_CHECKED_ON_LINUX = {};\n',
                after: 'export const RUST_UBUNTU_PACKAGES = { \'package/a/core\': [\'libc6\'], \'package/system-monitor/app\': [\'libfontconfig-dev\'], };\nexport const RUST_CLOSURE_PACKAGES_NOT_CHECKED_ON_LINUX = {};\n',
              },),
            });
            expect(otherPackage.get('build-p-map',)
              ?.run,).toBe(false,);
            /**
             A changed `RUST_CLOSURE_PACKAGES_NOT_CHECKED_ON_LINUX` entry for a package the build check does not run.
             */
            const otherRecord = await decisionsOf({
              checkIds: ['build-p-map',],
              paths: [RUST_UBUNTU,],
              textAt: textsOfOnePath({
                path: RUST_UBUNTU,
                before: 'export const RUST_UBUNTU_PACKAGES = {};\nexport const RUST_CLOSURE_PACKAGES_NOT_CHECKED_ON_LINUX = {};\n',
                after: 'export const RUST_UBUNTU_PACKAGES = {};\nexport const RUST_CLOSURE_PACKAGES_NOT_CHECKED_ON_LINUX = { \'package/system-monitor/core-rust\': \'why\' };\n',
              },),
            });
            expect(otherRecord.get('build-p-map',)
              ?.run,).toBe(false,);
            /**
             A changed entry of the build check's own package.
             */
            const ownPackage = await decisionsOf({
              checkIds: ['build-p-map',],
              paths: [RUST_UBUNTU,],
              textAt: textsOfOnePath({
                path: RUST_UBUNTU,
                before: 'export const RUST_UBUNTU_PACKAGES = {};\nexport const RUST_CLOSURE_PACKAGES_NOT_CHECKED_ON_LINUX = {};\n',
                after: 'export const RUST_UBUNTU_PACKAGES = { \'package/upstream-fork/p-map\': [\'libc6\'], };\nexport const RUST_CLOSURE_PACKAGES_NOT_CHECKED_ON_LINUX = {};\n',
              },),
            });
            expect(ownPackage.get('build-p-map',)
              ?.run,).toBe(true,);
          },
        },),
        it({
          name: 'counts a linter layout block only for a package a check that reads the linter configuration runs',
          fn: async () => {
            /**
             A check that reads the linter configuration and the linter's own package, as the linter tests check did.
             */
            const linterCheck: PushCheck = {
              id: 'fixture-linter',
              title: 'fixture linter',
              tier: 'heavy',
              platform: 'linux',
              job: 'heavy-linux',
              marker: 'fixture',
              reads: [
                'monochromatic-lint.config.jsonc',
                'package/linter/monochromatic-lint/',
              ],
              wholeTree: false,
              alwaysRun: false,
            };
            /**
             What one changed linter configuration counts for one check.
             */
            async function changeCountOf({
              check,
              before,
              after,
            }: {
              readonly check: PushCheck;
              readonly before: string;
              readonly after: string;
            },) {
              return (await fixedCheckCoverageOf({
                check,
                changed: {
                  start: BASE,
                  paths: new Set([LINTER_CONFIG,],),
                },
                graph: NO_GRAPH,
                headCommit: HEAD,
                textAt: textsOfOnePath({
                  path: LINTER_CONFIG,
                  before,
                  after,
                },),
              },)).changeCount;
            }
            /**
             A configuration with a layout block for another package than the linter's own.
             */
            const baseConfig = '[{"name":"rust","files":["**/*.rs"],"rules":{}},{"name":"layout-system-monitor","files":["package/system-monitor/app/**/*.rs"],"rules":{}}]';
            expect(await changeCountOf({
              check: linterCheck,
              before: '[{"ignores":["a/"]}]',
              after: '[{"ignores":["b/"]}]',
            },),).toBeGreaterThan(0,);
            expect(await changeCountOf({
              check: linterCheck,
              before: '[{"name":"rust","files":["**/*.rs"],"rules":{}}]',
              after: baseConfig,
            },),).toBe(0,);
            expect(await changeCountOf({
              check: linterCheck,
              before: '[{"rules":{"a":"off"}},{"rules":{"a":"error"}}]',
              after: '[{"rules":{"a":"error"}},{"rules":{"a":"off"}}]',
            },),).toBeGreaterThan(0,);
            // A check that never runs the linter does not read the configuration at all.
            expect(await changeCountOf({
              check: checkOf('build-p-map',),
              before: '[{"ignores":["a/"]}]',
              after: '[{"ignores":["b/"]}]',
            },),).toBe(0,);
          },
        },),
        it({
          name: 'counts the root BUILD only when a target the check runs changed',
          fn: async () => {
            /**
             A changed list target of another package and a changed target the p-map build task names.
             */
            const rootBefore = rootBuildText();
            const rootOtherTarget = rootBefore.replace('name="build",', 'name="build",\n    description="changed",');
            const rootOwnTarget = rootBefore.replace('binary_name="node"', 'binary_name="node26"',);
            /**
             The plan's answers for each root change.
             */
            const other = await decisionsOf({
              checkIds: ['build-p-map',],
              paths: ['BUILD',],
              textAt: async function nothing() {
                return '';
              },
              rootImpactReaders: new Map([
                [
                  'build-p-map',
                  rootReaderOf({
                    before: rootBefore,
                    after: rootOtherTarget,
                  },),
                ],
              ],),
            });
            expect(other.get('build-p-map',)
              ?.run,).toBe(false,);
            /**
             The target the p-map build task names changed.
             */
            const own = await decisionsOf({
              checkIds: ['build-p-map',],
              paths: ['BUILD',],
              textAt: async function nothing() {
                return '';
              },
              rootImpactReaders: new Map([
                [
                  'build-p-map',
                  rootReaderOf({
                    before: rootBefore,
                    after: rootOwnTarget,
                  },),
                ],
              ],),
            });
            expect(own.get('build-p-map',)
              ?.run,).toBe(true,);
            /**
             A root BUILD no reader could compare stays whole.
             */
            const unread = await decisionsOf({
              checkIds: ['build-p-map',],
              paths: ['BUILD',],
              textAt: async function nothing() {
                return '';
              },
            });
            expect(unread.get('build-p-map',)
              ?.run,).toBe(true,);
          },
        },),
        it({
          name: 'keeps a list whole when it cannot be read or compared',
          fn: async () => {
            /**
             A list whose two versions do not load.
             */
            const unread = await decisionsOf({
              checkIds: ['build-p-map',],
              paths: [RUNNER_NEEDS,],
              textAt: textsOfOnePath({
                path: RUNNER_NEEDS,
                before: 'export const CRATE_TEST_RUNNER_NEEDS = [ broken',
                after: 'export const CRATE_TEST_RUNNER_NEEDS = [ broken too',
              },),
            });
            expect(unread.get('build-p-map',)
              ?.run,).toBe(true,);
            /**
             A list whose changed entry names no package.
             */
            const noPackage = await decisionsOf({
              checkIds: ['build-p-map',],
              paths: [RUNNER_NEEDS,],
              textAt: textsOfOnePath({
                path: RUNNER_NEEDS,
                before: 'export const CRATE_TEST_RUNNER_NEEDS = [{ needs: [], reason: \'a\' }];\n',
                after: 'export const CRATE_TEST_RUNNER_NEEDS = [{ needs: [\'x\'], reason: \'b\' }];\n',
              },),
            });
            expect(noPackage.get('build-p-map',)
              ?.run,).toBe(true,);
          },
        },),
        it({
          name: 'does not read the Rust dependency catalog as a package list',
          fn: async () => {
            /**
             The plan's answer for a range that changed only the catalog.
             */
            const catalog = await decisionsOf({
              checkIds: ['build-p-map',],
              paths: ['rust-catalog.toml',],
              textAt: textsOfOnePath({
                path: 'rust-catalog.toml',
                before: '[catalog]\n',
                after: '[catalog]\nprocfs = ">=0.18.0"\n',
              },),
            });
            expect(catalog.get('build-p-map',)
              ?.run,).toBe(false,);
          },
        },),
      ],
    },),
    describe({
      name: 'the recorded range of pull request 7314',
      children: [
        it({
          name: 'starts no fixed check whose package the new entries do not name',
          fn: async () => {
            /**
             Both ends of the root `BUILD`.
             */
            const roots = prRootBuilds();
            /**
             What the check chooser answers for the fixed checks on that request.
             */
            const fixedChecks = CHECK_CATALOGUE.filter(function isFixed(check: PushCheck,): boolean {
              return (![
                'package-tests',
                'browser-tests',
                'oxlint-packages',
                'closure-rust',
                'rust-lint',
                'rust-tests',
                'container-tests',
                'fuzz',
                'windows-crate-tests',
                'windows-firewall-tests',
              ].includes(check.id,));
            },);
            /**
             The reader the plan uses for one fixed check's root `BUILD` change.
             */
            function rootReaderOfCheck(check: PushCheck,): () => Promise<RootBuildImpact> {
              if (check.task === undefined) {
                return async function nothingReached(): Promise<RootBuildImpact> {
                  return {
                    all: false,
                    reason: '',
                    reached: [],
                    listed: [],
                  };
                };
              }
              /**
               The check's task address.
               */
              const address = pantsTargetAddressOf({ task: check.task, },);
              /**
               Where its package path ends.
               */
              const colonAt = address.indexOf(':',);
              /**
               The package folder holding its task.
               */
              const folder = address.slice(
                '//'.length,
                colonAt,
              );
              return async function impactFrom(): Promise<RootBuildImpact> {
                return rootBuildImpactOf({
                  before: roots.before,
                  after: roots.after,
                  job: {
                    ownTexts: [],
                    startsOf: function startsOf(asked: string,): readonly string[] {
                      return asked === folder ? [address,] : [];
                    },
                  },
                  folders: [folder,],
                  buildTextOf: function buildTextOf(asked: string,): string {
                    if (asked === '') return roots.after;
                    try {
                      return readFileSync(
                        join(
                          REPOSITORY_ROOT,
                          asked,
                          'BUILD',
                        ),
                        'utf8',
                      );
                    }
                    catch (error) {
                      void String(error,);
                      return '';
                    }
                  },
                },);
              };
            }
            /**
             The decisions of every fixed check.
             */
            const decisions = await decisionsOf({
              checkIds: fixedChecks.map(function idOf(check: PushCheck,): string {
                return check.id;
              },),
              paths: prRange.paths,
              baseCommit: prRange.start,
              headCommit: prRange.head,
              textAt: async function textAt({ commit, path, },): Promise<string> {
                /**
                 The recorded texts of this path, when it is one of the list files.
                 */
                const recorded = (prRange.texts as Readonly<Record<string, { readonly before: string; readonly after: string; }>>)[path];
                if (recorded !== undefined) return commit === prRange.start ? recorded.before : recorded.after;
                if (path === 'BUILD') return commit === prRange.start ? roots.before : roots.after;
                return '';
              },
              rootImpactReaders: new Map(fixedChecks.map(function entryOf(check: PushCheck,): readonly [string, () => Promise<RootBuildImpact>] {
                return [
                  check.id,
                  rootReaderOfCheck(check,),
                ];
              },),),
            },);
            for (const id of [
              'build-p-map',
              'build-logger-core',
              'cargo-shadow-suite',
              'catalog-specifiers',
              'fs-id-linux',
            ]) {
              expect([
                id,
                decisions.get(id,)
                  ?.run,
              ],).toStrictEqual([
                id,
                false,
              ],);
            }
            expect(decisions.get('lint',)
              ?.run,).toBe(true,);
          },
        },),
      ],
    },),
    describe({
      name: 'the sandbox-deps drift check',
      children: [
        it({
          name: 'starts for a changed lock, manifest or generator and leaves other changes out',
          fn: async () => {
            /**
             Each changed path and whether it starts the check.
             */
            const cases: readonly (readonly [string, boolean])[] = [
              ['pnpm-lock.yaml', true,],
              ['sandbox-deps.json', true,],
              ['package/monorepo-task/pants-build/src/sandbox.ts', true,],
              ['doc/notes.md', false,],
              ['package/logger/core/src/wait.ts', false,],
            ];
            /**
             What the check chooser decides for each changed path.
             */
            const decided = await Promise.all(cases.map(async function decisionOf([path, run,]) {
              /**
               What the check chooser decides for that one changed path.
               */
              const decisions = await decisionsOf({
                checkIds: ['sandbox-deps-drift',],
                paths: [path,],
                textAt: async function noText() {
                  return '';
                },
              },);
              return {
                path,
                run: decisions.get('sandbox-deps-drift',)
                  ?.run,
                expected: run,
              };
            },),);
            expect(decided,).toStrictEqual(cases.map(function expected([path, run,]) {
              return {
                path,
                run,
                expected: run,
              };
            },),);
          },
        },),
      ],
    },),
    describe({
      name: 'the recorded range of run 51918901939',
      children: [
        it({
          name: 'closure-rust ignores a renamed layout block and reads only what the configuration says about its rule',
          fn: async () => {
            /**
             Every crate this checkout holds.
             */
            const cargoFolders = cargoFoldersOfCheckout();
            /**
             The linter configuration path.
             */
            const path = LINTER_CONFIG;
            /**
             The job files of the closure check, none of which the range changed.
             */
            async function jobFilesFrom(): Promise<readonly string[]> {
              return ['package/monorepo-task/core-exec/src/ci-push-checks-closure-changed.ts',];
            }
            /**
             What the check decides for the recorded range.
             */
            const decision = await decideClosureRustCheck({
              record: {
                kind: 'found',
                commit: closureRange.start,
                state: 'state=0',
                observedAt: new Date(0,),
              },
              kind: 'push-main',
              requestChanged: {
                start: '',
                paths: new Set(),
              },
              changedPathsFrom: async function changed() {
                return {
                  start: closureRange.start,
                  paths: new Set(closureRange.paths,),
                };
              },
              graph: NO_GRAPH,
              cargoFolders,
              headCommit: closureRange.head,
              jobFilesFrom,
              textAt: async function textAt({ commit, path: asked, },): Promise<string> {
                if (asked !== path) return '';
                return commit === closureRange.start ? closureRange.config.before : closureRange.config.after;
              },
            },);
            /**
             The selected crate folders.
             */
            const selected = decision.packages.split(' ',)
              .filter(function isFolder(folder: string,): boolean {
                return folder !== '';
              },);
            expect(selected,).not.toContain('package/system-monitor/core-rust',);
            expect(selected,).toContain('package/file-enforcer/core-rust',);
            expect(decision.packages,).not.toBe(allClosurePackages({ cargoFolders, },)
              .join(' ',),);
            /**
             The configuration renamed alone.
             */
            const renamed = await decideClosureRustCheck({
              record: {
                kind: 'found',
                commit: closureRange.start,
                state: 'state=0',
                observedAt: new Date(0,),
              },
              kind: 'push-main',
              requestChanged: {
                start: '',
                paths: new Set(),
              },
              changedPathsFrom: async function changed() {
                return {
                  start: closureRange.start,
                  paths: new Set([path,],),
                };
              },
              graph: NO_GRAPH,
              cargoFolders,
              headCommit: closureRange.head,
              jobFilesFrom,
              textAt: async function textAt({ commit, path: asked, },): Promise<string> {
                if (asked !== path) return '';
                return commit === closureRange.start ? closureRange.config.before : closureRange.config.after;
              },
            },);
            expect(renamed.run,).toBe(false,);
          },
        },),
      ],
    },),
    describe({
      name: 'the recorded range of run 51912606032',
      children: [
        it({
          name: 'rust-lint chooses the system monitor entry and not every crate, and a removed entry still counts',
          fn: async () => {
            /**
             Every crate this checkout holds.
             */
            const cargoFolders = cargoFoldersOfCheckout();
            /**
             The rust-ubuntu list path.
             */
            const path = RUST_UBUNTU;
            /**
             What the rust-lint check decides for the recorded range.
             */
            const decision = await decideRustLintCheck({
              record: {
                kind: 'found',
                commit: rustLintRange.start,
                state: 'state=0',
                observedAt: new Date(0,),
              },
              kind: 'push-main',
              requestChanged: {
                start: '',
                paths: new Set(),
              },
              changedPathsFrom: async function changed() {
                return {
                  start: rustLintRange.start,
                  paths: new Set(rustLintRange.paths,),
                };
              },
              graph: NO_GRAPH,
              cargoFolders,
              headCommit: rustLintRange.head,
              textAt: async function textAt({ commit, path: asked, },): Promise<string> {
                if (asked !== path) return '';
                return commit === rustLintRange.start ? rustLintRange.rustUbuntu.before : rustLintRange.rustUbuntu.after;
              },
            },);
            /**
             The selected crate folders.
             */
            const selected = decision.packages.split(' ',);
            expect(selected,).toContain('package/system-monitor/app',);
            expect(selected.length,).toBeLessThan(cargoFolders.size,);
            expect(selected,).not.toContain('package/logger/core',);
            expect(decision.packages,).not.toBe(rustLintCratesOf({ cargoFolders, },)
              .join(' ',),);
            /**
             The entry removed instead of added.
             */
            const removal = await decideRustLintCheck({
              record: {
                kind: 'found',
                commit: rustLintRange.start,
                state: 'state=0',
                observedAt: new Date(0,),
              },
              kind: 'push-main',
              requestChanged: {
                start: '',
                paths: new Set(),
              },
              changedPathsFrom: async function changed() {
                return {
                  start: rustLintRange.start,
                  paths: new Set([path,],),
                };
              },
              graph: NO_GRAPH,
              cargoFolders,
              headCommit: rustLintRange.head,
              textAt: async function textAt({ commit, path: asked, },): Promise<string> {
                if (asked !== path) return '';
                return commit === rustLintRange.start ? rustLintRange.rustUbuntu.after : rustLintRange.rustUbuntu.before;
              },
            },);
            expect(removal.packages,).toBe('package/system-monitor/app',);
          },
        },),
      ],
    },),
  ],
},);
