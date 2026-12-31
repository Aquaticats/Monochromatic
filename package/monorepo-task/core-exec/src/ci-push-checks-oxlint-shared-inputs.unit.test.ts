/**
 Controls for the paths the Oxlint package check reads: what selects every package, what the lock files select by their
 content, what each path taken off the shared list selects, and what the three measured ranges of 2026-12-25 select now.

 Every case calls the built seam with its own graph and ranges, so no case needs a checkout, a linter or a network except
 the measured-range cases, which read this checkout's own manifests, BUILD files and job programs.
 */

import { EXCLUDE_GAMES, } from '../dist/final/node/ci-push-checks-ignored-range-testing.mjs';
import { Buffer, } from 'node:buffer';
import { spawnSync, } from 'node:child_process';
import { readFileSync, } from 'node:fs';
import { join, } from 'node:path';
import { fileURLToPath, } from 'node:url';
import { gunzipSync, } from 'node:zlib';

import {
  describe,
  expect,
  it,
} from '@monochromatic-dev/test-harness-core/ts';

import {
  manifestGraphOf,
  oxlintLockImpactOfRange,
  oxlintToolLockChanged,
  OXLINT_MEASURED_RANGES,
  runProgram,
  selectOxlintPackages,
  versionOnlyPackageManifestPathsOfRange,
  type ChangedPaths,
  type DependencyGraph,
  type LintableFolders,
  type ManifestFile,
  type ProgramRun,
  type ProgramRunner,
} from '../dist/final/node/ci-push-checks-testing.mjs';
import {
  packageInputsOf,
  targetsIn,
  type CommitTextReader,
} from '../dist/final/node/ci-push-checks-package-testing.mjs';
import { oxlintTaskNamesOf, } from '../dist/final/node/package-test-kinds-testing.mjs';
import recordedVersionOnlyRanges from './ci-push-checks-oxlint-version-only-ranges/fixture.json' with { type: 'json', };

//region Fixtures

/**
 A commit a range starts at.
 */
const BASE = 'a'.repeat(40,);

/**
 The commit this checkout stands at.
 */
const HEAD = 'b'.repeat(40,);

/**
 The root of this checkout.
 */
const REPOSITORY_ROOT = fileURLToPath(new URL('../../../../', import.meta.url,),);

/**
 A graph where `consumer` depends on `logger`, and `app` depends on `consumer`.
 */
const GRAPH: DependencyGraph = {
  folderOfName: new Map([
    ['@monochromatic-dev/logger-core', 'package/logger/core',],
    ['@monochromatic-dev/consumer-core', 'package/consumer/core',],
    ['@monochromatic-dev/app-core', 'package/app/core',],
  ],),
  declares: new Map([
    ['package/logger/core', [],],
    ['package/consumer/core', ['package/logger/core',],],
    ['package/app/core', ['package/consumer/core',],],
  ],),
};

/**
 Whether a path names one package's file, `package/<category>/<name>/<fileName>`.

 @param path - repository-relative path

 @param fileName - the file's base name

 @returns whether the path names that package file
 */
function isPackageFileOf({
  path,
  fileName,
}: {
  readonly path: string;
  readonly fileName: string;
},): boolean {
  /**
   The path's segments.
   */
  const [top, category, name, file, ...rest] = path.split('/',);
  return (top === 'package')
    && (category !== undefined) && (category !== '')
    && (name !== undefined) && (name !== '')
    && (file === fileName)
    && (rest.length === 0);
}

/**
 One range of changed paths.

 @param paths - the changed paths

 @returns the range
 */
function rangeOf(paths: readonly string[],): ChangedPaths {
  return {
    start: BASE,
    paths: new Set(paths,),
  };
}

/**
 Whether one changed path selects every package.

 @param path - the changed path

 @param jobFiles - the job's files when they must be supplied

 @returns whether every package is selected
 */
function selectsEveryPackage(path: string, jobFiles?: readonly string[],): boolean {
  return selectOxlintPackages({
    changed: rangeOf([path,],),
    graph: GRAPH,
    redPackages: [],
    ...(jobFiles === undefined ? {} : { jobFiles, }),
  },).all;
}

/**
 What one changed path selects, without a job file list.

 @param path - the changed path

 @returns the selection
 */
function selectionOf(path: string,) {
  return selectOxlintPackages({
    changed: rangeOf([path,],),
    graph: GRAPH,
    redPackages: [],
  },);
}

/**
 A path this checkout tracks.

 @param path - repository-relative path
 */
function tracked(path: string,): void {
  const listed = spawnSync(
    'git',
    ['ls-files', '--error-unmatch', path,],
    {
      cwd: REPOSITORY_ROOT,
      encoding: 'utf8',
    },
  );
  expect(listed.status,).toBe(0,);
}

/**
 One tool lock's JSON text.

 @param rows - the row names and their versions

 @returns the lock text
 */
function toolLockOf(rows: Readonly<Record<string, string>>,): string {
  return JSON.stringify({
    tools: Object.fromEntries(Object.entries(rows,)
      .map(function rowOf([name, version,],) {
        return [name, { version, },];
      },),),
  },);
}

/**
 One recorded range whose changed manifests hold texts at both commits.
 */
type RecordedVersionOnlyRange = {
  readonly range: string;
  readonly start: string;
  readonly head: string;
  readonly paths: readonly string[];
  readonly lockImpact?: {
    readonly all: true;
    readonly reason: string;
  } | {
    readonly all: false;
    readonly folders: readonly string[];
  };
  readonly manifestsGzipBase64: string;
};

/**
 The manifest texts of one recorded range at both commits.

 @param range - the recorded range

 @returns each changed manifest by its path
 */
function manifestTextsOf(range: RecordedVersionOnlyRange,): Readonly<Record<string, { readonly before: string; readonly after: string; }>> {
  return JSON.parse(gunzipSync(Buffer.from(range.manifestsGzipBase64, 'base64',)).toString('utf8',),) as Readonly<Record<string, { readonly before: string; readonly after: string; }>>;
}

/**
 Reads the recorded manifest texts at each end of one range.

 @param range - the recorded range

 @returns the file reader for that range
 */
function manifestTextReaderOf(range: RecordedVersionOnlyRange,): CommitTextReader {
  const texts = manifestTextsOf(range,);
  return async function read({
    commit,
    path,
  },): Promise<string> {
    const text = texts[path];
    if (text === undefined) throw new Error(`unexpected manifest read of ${commit}:${path}`,);
    return commit === range.start ? text.before : text.after;
  };
}

//endregion Fixtures

//region This checkout

/**
 One Git command run in this checkout.

 @param args - its arguments

 @returns its standard output without the closing line break
 */
function gitOf(args: readonly string[],): string {
  return spawnSync(
    'git',
    [...args,],
    {
      cwd: REPOSITORY_ROOT,
      encoding: 'utf8',
      maxBuffer: Number.MAX_SAFE_INTEGER,
    },
  ).stdout
    .trimEnd();
}

process.chdir(REPOSITORY_ROOT,);

/**
 Every path Git tracks.
 */
const TRACKED: readonly string[] = gitOf(['ls-files', '--', EXCLUDE_GAMES,],).split('\n',)
  .filter(function isPath(path: string,): boolean {
    return path !== '';
  },);

/**
 The dependency graph of this checkout's package manifests.
 */
const REPOSITORY_GRAPH: DependencyGraph = manifestGraphOf(TRACKED
  .filter(function isPackageManifest(path: string,): boolean {
    return isPackageFileOf({ path, fileName: 'package.json', },);
  },)
  .map(function manifestOf(path: string,): ManifestFile {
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
  },),);

/**
 Every package folder and the folders that declare the Oxlint task.
 */
const REPOSITORY_LINTABLE: LintableFolders = (function lintableOf(): LintableFolders {
  const linted = new Set<string>();
  const present = new Set<string>();
  for (const path of TRACKED.filter(function isBuildFile(buildPath: string,): boolean {
    return isPackageFileOf({ path: buildPath, fileName: 'BUILD', },);
  },)) {
    const folder = path.slice(
      0,
      -'/BUILD'.length,
    );
    present.add(folder,);
    if (oxlintTaskNamesOf({
      targets: targetsIn(readFileSync(
        join(
          REPOSITORY_ROOT,
          path,
        ),
        'utf8',
      ),),
    },).length > 0) linted.add(folder,);
  }
  return {
    linted,
    present: new Set([
      ...present,
      ...REPOSITORY_GRAPH.folderOfName
        .values(),
    ],),
  };
}());

//endregion This checkout

//region The job files of this checkout

/**
 The files the Oxlint job runs in this checkout, read once and shared by every case that needs them.
 */
let oxlintJobFiles: Promise<readonly string[]> | undefined;

/**
 The files the Oxlint job runs in this checkout, read at its head commit.

 @returns each job file or imported package source folder

 @example
 ```ts
 await oxlintJobFilesOfCheckout();
 ```
 */
function oxlintJobFilesOfCheckout(): Promise<readonly string[]> {
  oxlintJobFiles ??= readOxlintJobFilesOfCheckout();
  return oxlintJobFiles;
}

/**
 Reads the files the Oxlint job runs in this checkout at its head commit.

 @returns each job file or imported package source folder
 */
async function readOxlintJobFilesOfCheckout(): Promise<readonly string[]> {
  async function inCheckout(request: Parameters<ProgramRunner>[0],): Promise<ProgramRun> {
    return await runProgram({
      ...request,
      args: [
        '-C',
        REPOSITORY_ROOT,
        ...request.args,
      ],
    },);
  }
  const inputs = await packageInputsOf({
    commit: gitOf(['rev-parse', 'HEAD',],),
    runner: inCheckout,
    namedChecks: '',
    manifests: TRACKED.filter(function isManifest(path: string,): boolean {
      return isPackageFileOf({ path, fileName: 'package.json', },);
    },)
      .map(function manifestOf(path: string,): ManifestFile {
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
      },),
  },);
  const read = inputs.jobFilesReaders.get('oxlint-packages',);
  if (read === undefined) throw new Error('the plan reads no files for the Oxlint job',);
  return await read();
}

//endregion The job files of this checkout

await describe({
  name: '',
  children: [
    describe({
      name: 'what selects every package',
      children: [
        it({
          name: 'selects every package for each kept kind of shared input, and leaves a job program to the sample',
          fn: async () => {
            for (const path of [
              '.github/workflows/push-checks.yml',
              '.github/actions/pants-setup/action.yml',
              '.github/actions/repo-tools-setup/action.yml',
              'pants.toml',
              'pnpm-workspace.yaml',
              '.pnpmfile.mjs',
              '.pnpmfile.policies.json',
              'package/pnpm-override/shim-katex/package.json',
              'file-enforcer.config.jsonc',
              '.gitignore',
              '.browserslistrc',
              'browserslist-data.lock.json',
              'package.json',
              'oxlint.config.ts',
              '.eslintignore',
              'package/config/oxlint/src/config-base.ts',
              'package/config/rolldown/src/index.node.ts',
              'package/config/typescript/tsconfig.dom.json',
              'package/oxlint-plugin/no-restricted-syntax/src/index.ts',
              'package/oxlint-plugin/prefer-readonly-parameter-type/src/index.ts',
              'package/oxlint-plugin/shared/src/index.ts',
              'package/oxlint-plugin/stylistic/src/index.ts',
              'package/oxlint-plugin/test-import/src/index.ts',
              'package/oxlint-plugin/tsdoc/src/index.ts',
              'package/async-time/core/src/index.ts',
              'package/caught-value/core/src/index.ts',
              'package/logger/core/src/index.ts',
              'package/or-throw/core/src/index.ts',
              'package/ownership-marker/foreign-borrowed/src/index.ts',
              'package/type-guard/core/src/index.ts',
            ]) {
              tracked(path,);
              expect({ path, selects: selectsEveryPackage(path,), },).toStrictEqual({
                path,
                selects: true,
              },);
            }
            expect(selectsEveryPackage('package/monorepo-task/core-exec/src/oxlint-wrapper.ts', ['package/monorepo-task/core-exec/src/oxlint-wrapper.ts',],),).toBe(false,);
          },
        },),
        it({
          name: 'leaves out a path nothing in the check opens, or selects only the package the path reaches',
          fn: async () => {
            for (const path of [
              '.github/workflows/cargo-publish.yml',
              '.github/actions/rust-toolchain-setup/action.yml',
              'sandbox-deps.json',
              'speed_test_entries.json',
              'rust-catalog.toml',
              'chromapm.plan.jsonc',
              'clippy.toml',
              'dprint.json',
              'bunfig.toml',
              'socket.json',
              'node.config.json',
              'playwright.Dockerfile',
              'monochromatic-lint.config.jsonc',
              'monochromatic-git-policy-cli.config.jsonc',
              'rustfmt.toml',
              'unit_test_exempt_packages.json',
              'tsconfig.json',
            ]) {
              tracked(path,);
              expect({ path, all: selectsEveryPackage(path,), },).toStrictEqual({
                path,
                all: false,
              },);
              expect(selectionOf(path,).packages,).toStrictEqual([],);
            }
            for (const path of [
              '.changeset/changelog.ts',
              'playwright.browser.config.ts',
              'playwright.e2e.config.ts',
              'playwright/active-package-discovery.ts',
              'playwright/global.d.ts',
              'playwright/serve.ts',
            ]) {
              tracked(path,);
              expect({ path, all: selectsEveryPackage(path,), },).toStrictEqual({
                path,
                all: false,
              },);
              expect(selectionOf(path,).packages,).toStrictEqual(['.',],);
            }
            for (const path of [
              'package/monorepo-task/core-exec/README.md',
              'package/monorepo-task/core-exec/package.json',
              'package/monorepo-task/core-exec/src/ci-push-checks-rust-tests-runner-needs.data.ts',
            ]) {
              const selection = selectOxlintPackages({
                changed: rangeOf([path,],),
                graph: GRAPH,
                redPackages: [],
                jobFiles: ['package/monorepo-task/core-exec/src/oxlint-wrapper.ts',],
              },);
              expect({ path, selection, },).toStrictEqual({
                path,
                selection: {
                  all: false,
                  packages: ['package/monorepo-task/core-exec',],
                },
              },);
            }
            expect(selectOxlintPackages({
              changed: rangeOf(['package/oxlint-plugin/test-support/src/index.ts',],),
              graph: GRAPH,
              redPackages: [],
            },),).toStrictEqual({
              all: false,
              packages: ['package/oxlint-plugin/test-support',],
            },);
          },
        },),
      ],
    },),
    describe({
      name: 'the lock files read by their content',
      children: [
        it({
          name: 'selects the packages a workspace lock change resolves and everything that depends on them',
          fn: async () => {
            expect(selectOxlintPackages({
              changed: rangeOf(['pnpm-lock.yaml',],),
              graph: GRAPH,
              redPackages: [],
              lockImpact: {
                all: false,
                folders: ['package/logger/core',],
              },
            },),).toStrictEqual({
              all: false,
              packages: ['package/app/core', 'package/consumer/core', 'package/logger/core',],
            },);
            expect(selectOxlintPackages({
              changed: rangeOf(['pnpm-lock.yaml',],),
              graph: GRAPH,
              redPackages: [],
              lockImpact: {
                all: true,
                reason: "pnpm-lock.yaml changed the root importer's dependency row(s) rolldown, which every package can reach",
              },
            },),).toStrictEqual({
              all: true,
              packages: [],
              reason: "pnpm-lock.yaml changed the root importer's dependency row(s) rolldown, which every package can reach, so it lints every package",
            },);
            expect(selectOxlintPackages({
              changed: rangeOf(['pnpm-lock.yaml',],),
              graph: GRAPH,
              redPackages: [],
            },).all,).toBe(true,);
          },
        },),
        it({
          name: 'reads the workspace lock at both ends, selecting every package for an absent or unreadable one',
          fn: async () => {
            const lockOf = (version: string,): string => [
              'lockfileVersion: \'9.0\'',
              'importers:',
              '  package/logger/core:',
              '    dependencies:',
              '      left-pad:',
              `        specifier: ${version}`,
              `        version: ${version}`,
              '  package/other/core:',
              '    dependencies:',
              '      left-pad:',
              '        specifier: 1.0.0',
              '        version: 1.0.0',
              'packages:',
              '  left-pad@1.0.0: {}',
              '  left-pad@2.0.0: {}',
              'snapshots:',
              '  left-pad@1.0.0: {}',
              '  left-pad@2.0.0: {}',
              '',
            ].join('\n',);
            const textAt = async ({ commit, path, }: { readonly commit: string; readonly path: string; },): Promise<string> => {
              if ((path !== 'pnpm-lock.yaml') || (commit === 'missing')) return '';
              return commit === BASE ? lockOf('1.0.0',) : lockOf('2.0.0',);
            };
            expect(await oxlintLockImpactOfRange({
              changed: rangeOf(['pnpm-lock.yaml',],),
              headCommit: HEAD,
              textAt,
            },),).toStrictEqual({
              all: false,
              folders: ['package/logger/core',],
            },);
            expect(await oxlintLockImpactOfRange({
              changed: rangeOf(['doc/a.md',],),
              headCommit: HEAD,
              textAt,
            },),).toStrictEqual({
              all: false,
              folders: [],
            },);
            expect((await oxlintLockImpactOfRange({
              changed: {
                start: 'missing',
                paths: new Set(['pnpm-lock.yaml',],),
              },
              headCommit: HEAD,
              textAt,
            },)).all,).toBe(true,);
          },
        },),
        it({
          name: 'lints every package only when the tool lock changes a row that runs the lint, and chooses every package for a lock it cannot read',
          fn: async () => {
            const before = toolLockOf({
              node: '1.0.0',
              pnpm: '1.0.0',
              pants: '1.0.0',
              'cargo:monochromatic-file-enforcer-cli': '1.0.0',
              other: '1.0.0',
            },);
            const textAtOf = (after: string,) => async ({ commit, path, }: { readonly commit: string; readonly path: string; },): Promise<string> => {
              if (path !== 'chromapm.lock.json') return '';
              return commit === BASE ? before : after;
            };
            expect(await oxlintToolLockChanged({
              changed: rangeOf(['chromapm.lock.json',],),
              headCommit: HEAD,
              textAt: textAtOf(toolLockOf({
                node: '1.0.0',
                pnpm: '1.0.0',
                pants: '1.0.0',
                'cargo:monochromatic-file-enforcer-cli': '1.0.0',
                other: '2.0.0',
              },),),
            },),).toBe(false,);
            for (const changedRow of ['node', 'pnpm', 'pants', 'cargo:monochromatic-file-enforcer-cli',]) {
              const afterRows: Record<string, string> = {
                node: '1.0.0',
                pnpm: '1.0.0',
                pants: '1.0.0',
                'cargo:monochromatic-file-enforcer-cli': '1.0.0',
                other: '1.0.0',
                [changedRow]: '2.0.0',
              };
              // oxlint-disable-next-line eslint/no-await-in-loop -- one row at a time names the failing row.
              expect(await oxlintToolLockChanged({
                changed: rangeOf(['chromapm.lock.json',],),
                headCommit: HEAD,
                textAt: textAtOf(toolLockOf(afterRows,),),
              },),).toBe(true,);
            }
            expect(await oxlintToolLockChanged({
              changed: rangeOf(['chromapm.lock.json',],),
              headCommit: HEAD,
              textAt: textAtOf('not json',),
            },),).toBe(true,);
            expect(selectOxlintPackages({
              changed: rangeOf(['chromapm.lock.json',],),
              graph: GRAPH,
              redPackages: [],
              toolLockChanged: false,
            },),).toStrictEqual({
              all: false,
              packages: [],
            },);
            expect(selectOxlintPackages({
              changed: rangeOf(['chromapm.lock.json',],),
              graph: GRAPH,
              redPackages: [],
              toolLockChanged: true,
            },).all,).toBe(true,);
          },
        },),
      ],
    },),
    describe({
      name: 'the measured ranges of 2026-12-25',
      children: OXLINT_MEASURED_RANGES.map(function rangeCase(range) {
        return it({
          name: `run ${range.run} selects the packages the report names`,
          fn: async () => {
            const jobFiles = await oxlintJobFilesOfCheckout();
            expect(await oxlintJobFilesOfCheckout(),).toBe(jobFiles,);
            const selection = selectOxlintPackages({
              changed: {
                start: range.start,
                paths: new Set(range.paths,),
              },
              graph: REPOSITORY_GRAPH,
              redPackages: [],
              lintable: REPOSITORY_LINTABLE,
              jobFiles,
              ...(range.lockImpact === undefined ? {} : { lockImpact: range.lockImpact, }),
            },);
            expect({
              all: selection.all,
              packages: selection.packages,
            },).toStrictEqual(range.expected,);
          },
        },);
      },),
    },),
    describe({
      name: 'the recorded ranges whose plugin manifests changed only in version',
      children: (recordedVersionOnlyRanges.ranges as readonly RecordedVersionOnlyRange[]).map(function rangeCase(range) {
        return it({
          name: `${range.range} reads its manifests by content and chooses no package for a version-only manifest`,
          fn: async () => {
            const jobFiles = await oxlintJobFilesOfCheckout();
            const changed: ChangedPaths = {
              start: range.start,
              paths: new Set(range.paths,),
            };
            const textAt = manifestTextReaderOf(range,);
            const versionOnly = await versionOnlyPackageManifestPathsOfRange({
              changed,
              headCommit: range.head,
              textAt,
            },);
            for (const path of [
              'package/config/oxlint/package.json',
              'package/logger/core/package.json',
              'package/oxlint-plugin/no-restricted-syntax/package.json',
              'package/oxlint-plugin/prefer-readonly-parameter-type/package.json',
              'package/oxlint-plugin/test-import/package.json',
              'package/oxlint-plugin/test-support/package.json',
            ]) expect({ path, versionOnly: versionOnly.has(path,), },).toStrictEqual({ path, versionOnly: true, },);
            if (range.range === '76398543db7..20d27f093f1') {
              for (const path of [
                'package/upstream-fork/conf/package.json',
                'package/upstream-fork/matcher/package.json',
                'package/upstream-fork/p-map/package.json',
                'package/upstream-fork/quick-lru/package.json',
              ]) expect(versionOnly.has(path,),).toBe(false,);
            }
            const base = {
              graph: REPOSITORY_GRAPH,
              redPackages: [],
              lintable: REPOSITORY_LINTABLE,
              jobFiles,
              ...(range.lockImpact === undefined ? {} : { lockImpact: range.lockImpact, }),
            } as const;
            const remaining = new Set([...range.paths,].filter(function isNotVersionOnly(path: string,): boolean {
              return !versionOnly.has(path,);
            },),);
            expect(selectOxlintPackages({
              ...base,
              changed,
              versionOnlyManifestPaths: versionOnly,
            },),).toStrictEqual(selectOxlintPackages({
              ...base,
              changed: {
                start: range.start,
                paths: remaining,
              },
            },),);
            expect(selectOxlintPackages({
              ...base,
              changed: {
                start: range.start,
                paths: new Set(versionOnly,),
              },
            },).all,).toBe(true,);
            expect(selectOxlintPackages({
              ...base,
              changed: {
                start: range.start,
                paths: new Set(versionOnly,),
              },
              versionOnlyManifestPaths: versionOnly,
            },),).toStrictEqual({
              all: false,
              packages: [],
            },);
            // Neither range has a change that selects every package: the range with the no-job list changes entries that
            // name two packages, not the whole list.
            expect(selectOxlintPackages({
              ...base,
              changed,
              versionOnlyManifestPaths: versionOnly,
            },).all,).toBe(false,);
          },
        },);
      },),
    },),
  ],
},);
