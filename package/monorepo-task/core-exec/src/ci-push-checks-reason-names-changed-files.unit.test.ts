/**
 Controls for the plan's reason lines when a check selects every package: each check names the changed files that count
 as shared, and for a file read by its content names what changed in it.

 @module
 */

import {
  describe,
  expect,
  it,
} from '@monochromatic-dev/test-harness-core/ts';

import {
  selectContainerTests,
  selectFuzzTasks,
  selectOxlintPackages,
  type ChangedPaths,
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
import {
  PUSH_CHECKS_WORKFLOW_PATH,
  selectWindowsCrateTests,
  WINDOWS_FIREWALL_CHECK_ID,
} from '../dist/final/node/ci-push-checks-windows-crate-tests-testing.mjs';

//region Fixtures

/**
 The commit a range starts at.
 */
const BASE = 'a'.repeat(40,);
/**
 The commit a range ends at.
 */
const HEAD = 'b'.repeat(40,);
/**
 A range of many changed files under one shared path, to show one reason line stays bounded.
 */
const MANY_FILES = 1_000;
/**
 How many items a reason line names before it counts the rest.
 */
const NAMED_ITEMS = 3;
/**
 The package folder the fixtures test.
 */
const PACKAGE_FOLDER = 'package/a/core';
/**
 A dependency graph with no declarations.
 */
const NO_GRAPH = {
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
  lintTasks: [],
  taskDependencyFolders: [],
  tsconfigFolders: [],
  outsideReads: [],
};
/**
 What the package tests check can test.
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
 One range of changed paths.

 @param paths - the changed paths

 @returns the range

 @example
 ```ts
 rangeOf(['pants.toml']);
 ```
 */
function rangeOf(paths: readonly string[],): ChangedPaths {
  return {
    start: BASE,
    paths: new Set(paths,),
  };
}

/**
 A reader that answers with a text for the range's start and another for its head, and an empty string otherwise.

 @param texts - the two texts by path

 @returns the reader

 @example
 ```ts
 textsOf({ 'pants.toml': { before: 'a', after: 'b' } });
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
    /**
     The two texts of this path.
     */
    const pair = texts[path];
    if (pair === undefined) return '';
    return commit === BASE ? pair.before : pair.after;
  };
}

/**
 One tool lock naming the rows given.

 @param versions - each row's version, by the lock's row key

 @returns the lock text

 @example
 ```ts
 toolLockOf({ node: '1.0.0' });
 ```
 */
function toolLockOf(versions: Readonly<Record<string, string>>,): string {
  return JSON.stringify({
    tools: Object.fromEntries(Object.entries(versions,)
      .map(function entryOf([name, version,]) {
        return [name, { version, },] as const;
      },),),
  },);
}

/**
 One workspace lock whose root importer alone holds a dependency.

 @param dependency - the dependency's name

 @param version - its version

 @returns the lock text

 @example
 ```ts
 rootLockOf({ dependency: 'rolldown', version: '1.0.0' });
 ```
 */
function rootLockOf({
  dependency,
  version,
}: {
  readonly dependency: string;
  readonly version: string;
},): string {
  return [
    "lockfileVersion: '9.0'",
    'importers:',
    '  .:',
    '    devDependencies:',
    `      ${dependency}:`,
    "        specifier: 'catalog:'",
    `        version: ${version}`,
    `  ${PACKAGE_FOLDER}:`,
    '    dependencies: {}',
    'packages:',
    `  ${dependency}@1.0.0: {}`,
    `  ${dependency}@2.0.0: {}`,
    'snapshots:',
    `  ${dependency}@1.0.0: {}`,
    `  ${dependency}@2.0.0: {}`,
    '',
  ].join('\n',);
}

/**
 The browser tests check's decision for one range, with a reader for its content-read inputs.

 @param paths - the changed paths

 @param textAt - reads one file at one commit

 @returns the decision's reason

 @example
 ```ts
 await browserReasonOf({ paths: ['playwright/serve.ts'], textAt: async () => '' });
 ```
 */
async function browserReasonOf({
  paths,
  textAt,
}: {
  readonly paths: readonly string[];
  readonly textAt: CommitTextReader;
},): Promise<string> {
  return (await decideBrowserTestsCheck({
    record: {
      kind: 'found',
      commit: BASE,
      state: 'state=0',
    },
    kind: 'push-main',
    requestChanged: {
      start: 'whole-tree',
      paths: new Set<string>(),
    },
    changedPathsFrom: async function changed() {
      return rangeOf(paths,);
    },
    graph: NO_GRAPH,
    suites: PACKAGES,
    headCommit: HEAD,
    textAt,
  },)).reason;
}

//endregion Fixtures

await describe({
  name: '',
  children: [
    describe({
      name: 'a reason that selects every package',
      children: [
        it({
          name: 'names the shared files of the package tests check, bounded to three by path, and the content-read entries',
          fn: async () => {
            /**
             The shared files the range changed, past the three a line names.
             */
            const paths = Array.from({ length: MANY_FILES, }, function pathOf(_, at) {
              return `shared/${String(at,).padStart(4, '0',)}.ts`;
            },);
            /**
             What the package tests check answers for that range.
             */
            const shared = await selectTestedPackages({
              changed: rangeOf(paths,),
              redPackages: [],
              graph: NO_GRAPH,
              testable: PACKAGES,
              headCommit: HEAD,
              textAt: async function nothing() {
                return '';
              },
              sharedInputPatterns: ['shared/',],
            },);
            expect(shared.reason,).toBe(
              `shared inputs ${paths[0] ?? ''}, ${paths[1] ?? ''}, ${paths[2] ?? ''} and ${String(MANY_FILES - NAMED_ITEMS,)} more changed, so it tests every package`,
            );
            expect(shared.reason,).not.toContain(paths[NAMED_ITEMS] ?? '',);
            /**
             What the check answers for the tool lock moving its Node row.
             */
            const tool = await selectTestedPackages({
              changed: rangeOf(['chromapm.lock.json',],),
              redPackages: [],
              graph: NO_GRAPH,
              testable: PACKAGES,
              headCommit: HEAD,
              textAt: textsOf({
                'chromapm.lock.json': {
                  before: toolLockOf({
                    node: '1.0.0',
                    pnpm: '1.0.0',
                  },),
                  after: toolLockOf({
                    node: '2.0.0',
                    pnpm: '1.0.0',
                  },),
                },
              },),
            },);
            expect(tool.reason,).toBe(
              'chromapm.lock.json changed the row(s) node that run the tests, so it tests every package',
            );
            /**
             What the check answers for the workspace lock moving the root importer's rolldown row.
             */
            const lock = await selectTestedPackages({
              changed: rangeOf(['pnpm-lock.yaml',],),
              redPackages: [],
              graph: NO_GRAPH,
              testable: PACKAGES,
              headCommit: HEAD,
              textAt: textsOf({
                'pnpm-lock.yaml': {
                  before: rootLockOf({ dependency: 'rolldown', version: '1.0.0', },),
                  after: rootLockOf({ dependency: 'rolldown', version: '2.0.0', },),
                },
              },),
            },);
            expect(lock.reason,).toBe(
              "pnpm-lock.yaml changed the root importer's dependency row(s) rolldown, which every package can reach, so it tests every package",
            );
            /**
             What the check answers for the workspace settings catalogue moving the root's tool.
             */
            const catalog = await selectTestedPackages({
              changed: rangeOf(['pnpm-workspace.yaml',],),
              redPackages: [],
              graph: NO_GRAPH,
              testable: PACKAGES,
              headCommit: HEAD,
              textAt: textsOf({
                'pnpm-workspace.yaml': {
                  before: "catalog:\n  'tinytool': '>=1.0.0'\n",
                  after: "catalog:\n  'tinytool': '>=2.0.0'\n",
                },
                'pnpm-lock.yaml': {
                  before: rootLockOf({ dependency: 'tinytool', version: '1.0.0', },),
                  after: rootLockOf({ dependency: 'tinytool', version: '1.0.0', },),
                },
              },),
            },);
            expect(catalog.reason,).toBe(
              'pnpm-workspace.yaml changed the catalog entries tinytool, which the repository root declares, so every package can reach them, so it tests every package',
            );
            /**
             What the check answers for the sandbox manifest moving the root entry's dependency.
             */
            const sandbox = await selectTestedPackages({
              changed: rangeOf(['sandbox-deps.json',],),
              redPackages: [],
              graph: NO_GRAPH,
              testable: PACKAGES,
              headCommit: HEAD,
              textAt: textsOf({
                'sandbox-deps.json': {
                  before: JSON.stringify({
                    packages: {
                      '.': {
                        dep: {
                          kind: 'store',
                          version: '1.0.0',
                        },
                      },
                    },
                  },),
                  after: JSON.stringify({
                    packages: {
                      '.': {
                        dep: {
                          kind: 'store',
                          version: '2.0.0',
                        },
                      },
                    },
                  },),
                },
              },),
            },);
            expect(sandbox.reason,).toBe(
              "sandbox-deps.json changed the root entry's dependencies dep, which every package can reach, so it tests every package",
            );
          },
        },),
        it({
          name: 'names the shared files and tool-lock rows of the Oxlint package check',
          fn: async () => {
            expect(selectOxlintPackages({
              changed: rangeOf(['oxlint.config.ts',],),
              graph: NO_GRAPH,
              redPackages: [],
            },).reason,).toBe('shared input oxlint.config.ts changed, so it lints every package');
            expect(selectOxlintPackages({
              changed: rangeOf(['chromapm.lock.json',],),
              graph: NO_GRAPH,
              redPackages: [],
              toolLockChange: {
                readable: true,
                rows: ['node',],
              },
            },).reason,).toBe(
              'chromapm.lock.json changed the row(s) node that run the lint, so it lints every package',
            );
          },
        },),
        it({
          name: 'names the shared files and tool-lock rows of the browser tests check',
          fn: async () => {
            expect(await browserReasonOf({
              paths: ['playwright/serve.ts',],
              textAt: async function nothing() {
                return '';
              },
            },),).toBe("shared input playwright/serve.ts changed, so it runs every package's browser tests");
            expect(await browserReasonOf({
              paths: ['chromapm.lock.json',],
              textAt: textsOf({
                'chromapm.lock.json': {
                  before: toolLockOf({
                    node: '1.0.0',
                    pnpm: '1.0.0',
                  },),
                  after: toolLockOf({
                    node: '2.0.0',
                    pnpm: '1.0.0',
                  },),
                },
              },),
            },),).toBe(
              "chromapm.lock.json changed the row(s) node that run the tests, so it runs every package's browser tests",
            );
          },
        },),
        it({
          name: 'names the shared files and tool-lock rows of the closure rule check',
          fn: async () => {
            const cargoFolders = new Set([PACKAGE_FOLDER,],);
            expect(selectClosurePackages({
              changed: rangeOf(['monochromatic-lint.config.jsonc',],),
              graph: NO_GRAPH,
              cargoFolders,
              redPackages: [],
            },).reason,).toBe(
              'shared input monochromatic-lint.config.jsonc changed, so it checks every Rust package',
            );
            expect(selectClosurePackages({
              changed: rangeOf(['chromapm.lock.json',],),
              graph: NO_GRAPH,
              cargoFolders,
              redPackages: [],
              toolLockChange: {
                readable: true,
                rows: ['rust',],
              },
            },).reason,).toBe(
              'chromapm.lock.json changed the row(s) rust the closure rule reads, so it checks every Rust package',
            );
            expect((await decideClosureRustCheck({
              record: { kind: 'absent', },
              kind: 'request',
              requestChanged: rangeOf(['monochromatic-lint.config.jsonc',],),
              changedPathsFrom: async function nothing() {
                return rangeOf([],);
              },
              graph: NO_GRAPH,
              cargoFolders,
              headCommit: HEAD,
              textAt: async function nothing() {
                return '';
              },
            },)).reason,).toBe(
              'shared input monochromatic-lint.config.jsonc changed, so it checks every Rust package',
            );
          },
        },),
        it({
          name: 'names the shared files and tool-lock rows of the Rust tests check',
          fn: async () => {
            expect((await selectTestedCrates({
              changed: rangeOf(['.cargo/config.toml',],),
              redPackages: [],
              testable: CRATES,
              headCommit: HEAD,
              textAt: async function nothing() {
                return '';
              },
              needs: [],
            },)).reason,).toBe('shared input .cargo/config.toml changed, so it tests every crate');
            expect((await selectTestedCrates({
              changed: rangeOf(['chromapm.lock.json',],),
              redPackages: [],
              testable: CRATES,
              headCommit: HEAD,
              textAt: textsOf({
                'chromapm.lock.json': {
                  before: toolLockOf({
                    rust: 'nightly-2026-12-24',
                    pants: '1',
                  },),
                  after: toolLockOf({
                    rust: 'nightly-2026-12-25',
                    pants: '1',
                  },),
                },
              },),
              needs: [],
            },)).reason,).toBe(
              "chromapm.lock.json changed the row(s) rust every crate's tests run with, so it tests every crate",
            );
          },
        },),
        it({
          name: 'names the shared files and tool-lock rows of the Rust lint check',
          fn: async () => {
            const cargoFolders = new Set([PACKAGE_FOLDER,],);
            expect((await selectRustLintCrates({
              changed: rangeOf(['clippy.toml',],),
              redPackages: [],
              graph: NO_GRAPH,
              cargoFolders,
              headCommit: HEAD,
              textAt: async function nothing() {
                return '';
              },
            },)).reason,).toBe('shared input clippy.toml changed, so it lints every crate');
            expect((await selectRustLintCrates({
              changed: rangeOf(['chromapm.lock.json',],),
              redPackages: [],
              graph: NO_GRAPH,
              cargoFolders,
              headCommit: HEAD,
              textAt: textsOf({
                'chromapm.lock.json': {
                  before: toolLockOf({
                    rust: 'nightly-2026-12-24',
                    zig: '0.15.0',
                  },),
                  after: toolLockOf({
                    rust: 'nightly-2026-12-25',
                    zig: '0.15.0',
                  },),
                },
              },),
            },)).reason,).toBe(
              'chromapm.lock.json changed the row(s) rust that lint Rust, so it lints every crate',
            );
          },
        },),
        it({
          name: 'names the shared files and tool-lock rows of the container tests check',
          fn: async () => {
            const testable = {
              tested: new Map([
                [CONTAINER_TASK.address, CONTAINER_TASK,],
              ],),
            };
            expect((await selectContainerTests({
              changed: rangeOf(['pants.toml',],),
              redTasks: [],
              graph: NO_GRAPH,
              testable,
              headCommit: HEAD,
              textAt: async function nothing() {
                return '';
              },
              needs: [],
            },)).reason,).toBe('shared input pants.toml changed, so it runs every task');
            expect((await selectContainerTests({
              changed: rangeOf(['chromapm.lock.json',],),
              redTasks: [],
              graph: NO_GRAPH,
              testable,
              headCommit: HEAD,
              textAt: textsOf({
                'chromapm.lock.json': {
                  before: toolLockOf({
                    node: '1.0.0',
                    pnpm: '1.0.0',
                  },),
                  after: toolLockOf({
                    node: '2.0.0',
                    pnpm: '1.0.0',
                  },),
                },
              },),
              needs: [],
            },)).reason,).toBe(
              'chromapm.lock.json changed the row(s) node every container task runs with, so it runs every task',
            );
          },
        },),
        it({
          name: 'names the shared files and tool-lock rows of the fuzz check',
          fn: async () => {
            const testable = {
              tested: new Map([
                [FUZZ_TASK.address, FUZZ_TASK,],
              ],),
            };
            expect((await selectFuzzTasks({
              changed: rangeOf(['pants.toml',],),
              redTasks: [],
              graph: NO_GRAPH,
              testable,
              headCommit: HEAD,
              textAt: async function nothing() {
                return '';
              },
              needs: [],
            },)).reason,).toBe('shared input pants.toml changed, so it runs every task');
            expect((await selectFuzzTasks({
              changed: rangeOf(['chromapm.lock.json',],),
              redTasks: [],
              graph: NO_GRAPH,
              testable,
              headCommit: HEAD,
              textAt: textsOf({
                'chromapm.lock.json': {
                  before: toolLockOf({
                    node: '1.0.0',
                    pnpm: '1.0.0',
                  },),
                  after: toolLockOf({
                    node: '2.0.0',
                    pnpm: '1.0.0',
                  },),
                },
              },),
              needs: [],
            },)).reason,).toBe(
              'chromapm.lock.json changed the row(s) node every fuzz task runs with, so it runs every task',
            );
          },
        },),
        it({
          name: 'names the job files and tool-lock rows of the Windows firewall tests check',
          fn: async () => {
            expect((await selectWindowsCrateTests({
              checkId: WINDOWS_FIREWALL_CHECK_ID,
              changed: rangeOf(['.cargo/config.toml',],),
              redPackages: [],
              crates: [PACKAGE_FOLDER,],
              headCommit: HEAD,
              textAt: async function nothing() {
                return '';
              },
            },)).reason,).toBe(
              'shared input .cargo/config.toml changed as part of the job, so it tests every crate',
            );
            expect((await selectWindowsCrateTests({
              checkId: WINDOWS_FIREWALL_CHECK_ID,
              changed: rangeOf([PUSH_CHECKS_WORKFLOW_PATH,],),
              redPackages: [],
              crates: [PACKAGE_FOLDER,],
              headCommit: HEAD,
              textAt: textsOf({
                [PUSH_CHECKS_WORKFLOW_PATH]: {
                  before: 'jobs:\n  windows-firewall-tests:\n    runs-on: ubuntu-latest\n',
                  after: 'jobs:\n  windows-firewall-tests:\n    runs-on: windows-latest\n',
                },
              },),
            },)).reason,).toBe(
              `shared input ${PUSH_CHECKS_WORKFLOW_PATH} changed the job's own part, so it tests every crate`,
            );
            expect((await selectWindowsCrateTests({
              checkId: WINDOWS_FIREWALL_CHECK_ID,
              changed: rangeOf(['chromapm.lock.json',],),
              redPackages: [],
              crates: [PACKAGE_FOLDER,],
              headCommit: HEAD,
              textAt: textsOf({
                'chromapm.lock.json': {
                  before: JSON.stringify({
                    tools: {
                      rust: { version: 'nightly-2026-12-24', },
                      'cargo:cargo-nextest': { version: '0.9.154', },
                    },
                  },),
                  after: JSON.stringify({
                    tools: {
                      rust: { version: 'nightly-2026-12-25', },
                      'cargo:cargo-nextest': { version: '0.9.154', },
                    },
                  },),
                },
              },),
            },)).reason,).toBe(
              'chromapm.lock.json changed the row(s) rust the job installs, so it tests every crate',
            );
          },
        },),
      ],
    },),
  ],
},);
