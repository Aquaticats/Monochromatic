/**
 The foreign-read guard on planted checkouts, the exemptions list, this checkout's own reads, and the plan's selection of
 the recipe pin test when the ZFS guest file changes.

 @module
 */

import { fileURLToPath, } from 'node:url';

import {
  describe,
  expect,
  it,
} from '@monochromatic-dev/test-harness-core/ts';

import {
  OTHER_CHECKS_TASKS,
  PACKAGE_TEST_EXEMPTIONS,
  selectTestedPackages,
  testedPackagesOf,
} from '../dist/final/node/ci-push-checks-package-testing.mjs';
import { manifestGraphOf, } from '../dist/final/node/ci-push-checks-testing.mjs';
import {
  CHECK_CATALOGUE,
  CRATE_TEST_EXEMPTIONS,
  selectTestedCrates,
  testedCratesOf,
} from '../dist/final/node/ci-push-checks-rust-tests-testing.mjs';
import {
  checkoutTreeOf,
  FOREIGN_READ_EXEMPTIONS,
  foreignReadFindingsOf,
  plantedTreeOf,
  QUICK_CHECK_TEST_FILES,
  WIDE_READ_NOTICED_MEANWHILE,
  WIDE_REPOSITORY_READ_TESTS,
} from '../dist/final/node/package-test-kinds-testing.mjs';

//region Fixtures

/**
 The repository root, which the suites do not run from.
 */
const REPOSITORY_ROOT = fileURLToPath(new URL('../../../../', import.meta.url,),);

/**
 The tree of this checkout, read once for the suites that judge it.
 */
const REPOSITORY_TREE = await checkoutTreeOf({ root: REPOSITORY_ROOT, },);

/**
 The ZFS guest install file whose change started no recipe pin test.
 */
const ZFS_GUEST_INSTALL = 'package/zfs/request-to-openzfs-kernel-device/e2e/prepare-the-ubuntu-guest-install.ts';

/**
 The crate-release chooser source the step tests start by a relative folder URL.
 */
const CRATE_RELEASE_PLANNER_SOURCE = 'package/crate-release/cli/src/publish-plan.ts';

/**
 The chromapm verb grammar whose change the quicker-exempt crate's test reads.
 */
const VERB_GRAMMAR_SOURCE = 'package/chromapm/cli/src/toolchain/verb_grammar.rs';

/**
 The Git wrapper's add-suite tests whose change the ZFS crate's test reads.
 */
const GIT_POLICY_ADD_SUITE_TESTS = 'package/git-policy/cli/src/the_fixtures_and_controls_a_test_of_the_built_program_uses/binary_zfs_add_guest_tests.rs';

/**
 A commit the stand-in range starts at.
 */
const BASE = 'a'.repeat(40,);

/**
 A commit the stand-in range ends at.
 */
const HEAD = 'b'.repeat(40,);

/**
 A root `BUILD` file declaring one package's external inputs.

 @param sources - the target's sources

 @returns the file's text

 @example
 ```ts
 rootBuildWith(['package/c/d/src/foreign.txt']);
 ```
 */
function rootBuildWith(sources: readonly string[],): string {
  return `files(
    name="external_inputs_package_a_b",
    sources=[${sources.map(function quoted(source,) {
      return JSON.stringify(source,);
    },)
      .join(', ',)}],
)
`;
}

/**
 A planted checkout with one test file of `package/a/b` naming one tracked file of `package/c/d`.

 @param rootBuild - the root `BUILD` file's text

 @param testText - the test file's text

 @returns the planted tree

 @example
 ```ts
 plantedForeignRead({ rootBuild: rootBuildWith([]), testText: "const p = 'package/c/d/src/foreign.txt';" });
 ```
 */
function plantedForeignRead({
  rootBuild,
  testText,
}: {
  readonly rootBuild: string;
  readonly testText: string;
},) {
  return plantedTreeOf({
    files: {
      'doc/a.md': '',
      BUILD: rootBuild,
      'package/a/b/src/probe.unit.test.ts': testText,
      'package/c/d/src/foreign.txt': '',
    },
  },);
}

/**
 A crate `BUILD` file declaring one test target's workspace invalidation sources.

 @param sources - the test target's sources

 @returns the file's text

 @example
 ```ts
 crateBuildWith(['../../c/d/src/foreign.txt']);
 ```
 */
function crateBuildWith(sources: readonly string[],): string {
  return `adhoc_tool(
    name="test",
    runnable="//:cargo",
    workspace_invalidation_sources=[${sources.map(function quoted(source,) {
      return JSON.stringify(source,);
    },)
      .join(', ',)}],
)
`;
}

/**
 A planted checkout with one Rust test file of `package/a/b` naming tracked files of `package/c/d`.

 @param rootBuild - the root `BUILD` file's text

 @param packageBuild - the crate `BUILD` file's text, when the tree holds one

 @param testText - the Rust test file's text

 @returns the planted tree

 @example
 ```ts
 plantedRustRead({ rootBuild: rootBuildWith([]), testText: 'const P: &str = "package/c/d/src/foreign.txt";' });
 ```
 */
function plantedRustRead({
  rootBuild,
  packageBuild,
  testText,
}: {
  readonly rootBuild: string;
  readonly packageBuild?: string;
  readonly testText: string;
},) {
  return plantedTreeOf({
    files: {
      'doc/a.md': '',
      BUILD: rootBuild,
      ...(packageBuild === undefined
        ? {}
        : { 'package/a/b/BUILD': packageBuild, }),
      'package/a/b/src/probe_tests.rs': testText,
      'package/c/d/src/foreign.txt': '',
      'package/c/d/src/helper.rs': '',
      'package/c/d/src/joined.txt': '',
    },
  },);
}

//endregion Fixtures

await describe({
  name: 'foreign test file reads',
  children: [
    describe({
      name: foreignReadFindingsOf.name,
      children: [
        it({
          name: 'names the test, the file and the exact line to add when no declaration covers a read',
          fn: async () => {
            expect(await foreignReadFindingsOf({
              tree: plantedForeignRead({
                rootBuild: rootBuildWith(['doc/a.md',],),
                testText: "const where = 'package/c/d/src/foreign.txt';\n",
              },),
            },),).toStrictEqual([
              'package/a/b/src/probe.unit.test.ts reads package/c/d/src/foreign.txt outside package/a/b, which no declaration names; add "package/c/d/src/foreign.txt", to the sources of files(name="external_inputs_package_a_b", ...) in the root BUILD, creating that target when the package has none',
            ],);
          },
        },),
        it({
          name: 'passes a path the package external inputs declare',
          fn: async () => {
            expect(await foreignReadFindingsOf({
              tree: plantedForeignRead({
                rootBuild: rootBuildWith(['package/c/d/src/foreign.txt',],),
                testText: "const where = 'package/c/d/src/foreign.txt';\n",
              },),
            },),).toStrictEqual([],);
          },
        },),
        it({
          name: 'passes a path a workspace dependency source block declares',
          fn: async () => {
            expect(await foreignReadFindingsOf({
              tree: plantedForeignRead({
                rootBuild: 'files(name="workspace_sources_package_a_b", sources=["package/c/d/**"])\n',
                testText: "const where = 'package/c/d/src/foreign.txt';\n",
              },),
            },),).toStrictEqual([],);
          },
        },),
        it({
          name: 'passes a path a shared root input declares',
          fn: async () => {
            expect(await foreignReadFindingsOf({
              tree: plantedForeignRead({
                rootBuild: 'files(name="sandbox_root_inputs", sources=["package/c/d/src/foreign.txt"])\n',
                testText: "const where = 'package/c/d/src/foreign.txt';\n",
              },),
            },),).toStrictEqual([],);
          },
        },),
        it({
          name: 'ignores a citation in a comment, a compared string, an own-package file and a missing file',
          fn: async () => {
            expect(await foreignReadFindingsOf({
              tree: plantedTreeOf({
                files: {
                  BUILD: rootBuildWith([],),
                  'package/a/b/src/own.txt': '',
                  'package/a/b/src/probe.unit.test.ts': [
                    "// 'package/c/d/src/foreign.txt'",
                    '/* "package/c/d/src/foreign.txt" */',
                    "expect(path).toBe('package/c/d/src/missing.txt');",
                    "const own = 'package/a/b/src/own.txt';",
                    "const missing = 'package/c/d/src/missing.txt';",
                    '',
                  ].join('\n',),
                  'package/c/d/src/foreign.txt': '',
                },
              },),
            },),).toStrictEqual([],);
          },
        },),
        it({
          name: 'names a Rust test that names a foreign file when no declaration covers it',
          fn: async () => {
            expect(await foreignReadFindingsOf({
              tree: plantedRustRead({
                rootBuild: rootBuildWith([],),
                testText: 'const where: &str = "package/c/d/src/foreign.txt";\n',
              },),
            },),).toStrictEqual([
              'package/a/b/src/probe_tests.rs reads package/c/d/src/foreign.txt outside package/a/b, which no declaration names; add "package/c/d/src/foreign.txt", to the sources of files(name="external_inputs_package_a_b", ...) in the root BUILD, creating that target when the package has none',
            ],);
          },
        },),
        it({
          name: 'passes a Rust read a crate BUILD test target declares',
          fn: async () => {
            expect(await foreignReadFindingsOf({
              tree: plantedRustRead({
                rootBuild: rootBuildWith([],),
                packageBuild: crateBuildWith(['../../c/d/src/foreign.txt',],),
                testText: 'const where: &str = "package/c/d/src/foreign.txt";\n',
              },),
            },),).toStrictEqual([],);
          },
        },),
        it({
          name: 'passes a Rust read the root BUILD declares',
          fn: async () => {
            expect(await foreignReadFindingsOf({
              tree: plantedRustRead({
                rootBuild: rootBuildWith(['package/c/d/src/foreign.txt',],),
                testText: 'const where: &str = "package/c/d/src/foreign.txt";\n',
              },),
            },),).toStrictEqual([],);
          },
        },),
        it({
          name: 'sees include_str!, #[path] and a join chain naming foreign files',
          fn: async () => {
            /**
             Every finding on the planted tree.
             */
            const findings = await foreignReadFindingsOf({
              tree: plantedRustRead({
                rootBuild: rootBuildWith([],),
                testText: [
                  'const text: &str = include_str!("../../../c/d/src/foreign.txt");',
                  '#[path = "../../../c/d/src/helper.rs"]',
                  'mod helper;',
                  'const other: PathBuf = root.join("package").join("c/d/src/joined.txt");',
                  '',
                ].join('\n',),
              },),
            },);
            /**
             Every path the findings name.
             */
            const paths = findings
              .map(function readOf(finding,): string {
                return finding.split(' reads ',)[1]
                  ?.split(' outside ',)[0]
                  ?? '';
              },);
            expect(paths,).toStrictEqual([
              'package/c/d/src/foreign.txt',
              'package/c/d/src/helper.rs',
              'package/c/d/src/joined.txt',
            ],);
          },
        },),
        it({
          name: 'passes a Rust read of a crate its Cargo.toml names by path',
          fn: async () => {
            expect(await foreignReadFindingsOf({
              tree: plantedTreeOf({
                files: {
                  BUILD: rootBuildWith([],),
                  'package/a/b/Cargo.toml': '[package]\nname = "a"\n[dependencies]\nmono-c = { path = "../../c/d" }\n',
                  'package/a/b/src/probe_tests.rs': 'const where: &str = "package/c/d/src/foreign.txt";\n',
                  'package/c/d/Cargo.toml': '[package]\nname = "mono-c"\n',
                  'package/c/d/src/foreign.txt': '',
                },
              },),
            },),).toStrictEqual([],);
          },
        },),
        it({
          name: 'excuses a Rust test that only names sample paths, and still refuses a literal it passes to a file-reading call',
          fn: async () => {
            /**
             The exemption of one Rust test that only names sample paths.
             */
            const exemptions = [{
              test: 'package/a/b/src/probe_tests.rs',
              reason: 'hands made-up changes to a selection',
            },];
            expect(await foreignReadFindingsOf({
              tree: plantedRustRead({
                rootBuild: rootBuildWith([],),
                testText: 'const samples = ["package/c/d/src/foreign.txt"];\n',
              },),
              exemptions,
            },),).toStrictEqual([],);
            expect(await foreignReadFindingsOf({
              tree: plantedRustRead({
                rootBuild: rootBuildWith([],),
                testText: 'const text: String = fs::read_to_string(root.join("package/c/d/src/foreign.txt")).expect("read");\n',
              },),
              exemptions,
            },),).toStrictEqual([
              'package/a/b/src/probe_tests.rs reads package/c/d/src/foreign.txt outside package/a/b, which no declaration names; add "package/c/d/src/foreign.txt", to the sources of files(name="external_inputs_package_a_b", ...) in the root BUILD, creating that target when the package has none',
            ],);
          },
        },),
        it({
          name: 'passes a named-only path an exemption lists with its reason',
          fn: async () => {
            expect(await foreignReadFindingsOf({
              tree: plantedForeignRead({
                rootBuild: rootBuildWith([],),
                testText: "const where = 'package/c/d/src/foreign.txt';\n",
              },),
              exemptions: [{
                folder: 'package/a/b',
                pattern: 'package/c/d/src/foreign.txt',
                reason: 'only named in a message',
              },],
            },),).toStrictEqual([],);
          },
        },),
        it({
          name: 'refuses an exemption that no longer matches a literal the package\'s tests hold',
          fn: async () => {
            expect(await foreignReadFindingsOf({
              tree: plantedForeignRead({
                rootBuild: rootBuildWith([],),
                testText: 'export {};\n',
              },),
              exemptions: [{
                folder: 'package/a/b',
                pattern: 'package/c/d/src/foreign.txt',
                reason: 'only named in a message',
              },],
            },),).toStrictEqual([
              'package/a/b: the foreign read exemption for package/c/d/src/foreign.txt no longer holds (only named in a message); remove its entry from FOREIGN_READ_EXEMPTIONS in package-test-kinds-foreign-reads.ts',
            ],);
          },
        },),
        it({
          name: 'excuses a test that only names sample paths, and still refuses a literal it passes to a file-reading call',
          fn: async () => {
            /**
             The exemption of one test that only names sample paths.
             */
            const exemptions = [{
              test: 'package/a/b/src/probe.unit.test.ts',
              reason: 'hands made-up changes to a selection',
            },];
            expect(await foreignReadFindingsOf({
              tree: plantedForeignRead({
                rootBuild: rootBuildWith([],),
                testText: "selection(['package/c/d/src/foreign.txt',]);\n",
              },),
              exemptions,
            },),).toStrictEqual([],);
            expect(await foreignReadFindingsOf({
              tree: plantedForeignRead({
                rootBuild: rootBuildWith([],),
                testText: "await readFile(join(root, 'package/c/d/src/foreign.txt'));\n",
              },),
              exemptions,
            },),).toStrictEqual([
              'package/a/b/src/probe.unit.test.ts reads package/c/d/src/foreign.txt outside package/a/b, which no declaration names; add "package/c/d/src/foreign.txt", to the sources of files(name="external_inputs_package_a_b", ...) in the root BUILD, creating that target when the package has none',
            ],);
          },
        },),
        it({
          name: 'refuses a test exemption whose test holds no foreign path any more',
          fn: async () => {
            expect(await foreignReadFindingsOf({
              tree: plantedForeignRead({
                rootBuild: rootBuildWith([],),
                testText: 'export {};\n',
              },),
              exemptions: [{
                test: 'package/a/b/src/probe.unit.test.ts',
                reason: 'hands made-up changes to a selection',
              },],
            },),).toStrictEqual([
              'package/a/b/src/probe.unit.test.ts: the foreign read exemption for the test no longer holds (hands made-up changes to a selection); remove its entry from FOREIGN_READ_EXEMPTIONS in package-test-kinds-foreign-reads.ts',
            ],);
          },
        },),
        it({
          name: 'states a reason for every exemption of this repository',
          fn: async () => {
            for (const exemption of FOREIGN_READ_EXEMPTIONS) {
              expect(exemption.reason.trim(),).not.toBe('',);
            }
          },
        },),
        it({
          name: 'refuses a relative folder URL unless one declaration fully names its tracked files',
          fn: async () => {
            /**
             A planted checkout whose test names another package's folder through a relative URL.
             */
            const planted = plantedTreeOf({
              files: {
                BUILD: rootBuildWith([],),
                'package/a/b/src/probe.unit.test.ts': "const sources = new URL('../../../c/src/', import.meta.url);\n",
                'package/c/src/foreign.txt': '',
              },
            },);
            expect(await foreignReadFindingsOf({ tree: planted, },),).toStrictEqual([
              'package/a/b/src/probe.unit.test.ts reads package/c/src/ outside package/a/b, which no declaration names; add "package/c/src/**", to the sources of files(name="external_inputs_package_a_b", ...) in the root BUILD, creating that target when the package has none',
            ],);
            expect(await foreignReadFindingsOf({
              tree: plantedTreeOf({
                files: {
                  BUILD: rootBuildWith(['package/c/src/**',],),
                  'package/a/b/src/probe.unit.test.ts': "const sources = new URL('../../../c/src/', import.meta.url);\n",
                  'package/c/src/foreign.txt': '',
                },
              },),
            },),).toStrictEqual([],);
          },
        },),
        it({
          name: 'runs only the documentation claims test in the quick check',
          fn: async () => {
            expect(QUICK_CHECK_TEST_FILES,).toStrictEqual([
              'package/monorepo-task/core-exec/src/repository-document-claims.unit.test.ts',
            ],);
          },
        },),
        it({
          name: 'names every wide-reading test with what it reads and who notices meanwhile',
          fn: async () => {
            const named = new Set<string>();
            for (const entry of WIDE_REPOSITORY_READ_TESTS) {
              expect(named.has(entry.test,),).toBe(false,);
              named.add(entry.test,);
              expect(entry.reads.length,).toBeGreaterThan(0,);
              expect(entry.noticedMeanwhile,).toBe(WIDE_READ_NOTICED_MEANWHILE,);
              expect(REPOSITORY_TREE.paths,).toContain(entry.test,);
            }
          },
        },),
      ],
    },),
    describe({
      name: 'this checkout',
      children: [
        it({
          name: 'starts package/mvm/cli for a change of the ZFS guest install file',
          fn: async () => {
            /**
             Each package's `BUILD` file path, by package folder.
             */
            const buildPaths = new Map<string, string>();
            /**
             Each package's `tsconfig.json` path, by package folder.
             */
            const tsconfigPaths = new Map<string, string>();
            /**
             Each package's manifests, for the dependency graph.
             */
            const manifestPaths: string[] = [];
            for (const path of REPOSITORY_TREE.paths) {
              /**
               The path's package folder, when it sits at the fixed package depth.
               */
              const parts = path.split('/',);
              if ((parts[0] !== 'package') || (parts.length < 4)) continue;
              /**
               The package folder of the path.
               */
              const folder = parts.slice(0, 3,)
                .join('/',);
              if (path === `${folder}/BUILD`) buildPaths.set(folder, path,);
              else if (path === `${folder}/tsconfig.json`) tsconfigPaths.set(folder, path,);
              else if ((path === `${folder}/package.json`) || (path === `${folder}/Cargo.toml`)) manifestPaths.push(path,);
            }
            /**
             Each package's `BUILD` file text.
             */
            const buildEntries = await Promise.all([...buildPaths,].map(async function textOf([folder, path,]) {
              return [folder, await REPOSITORY_TREE.textOf(path,),] as const;
            },),);
            /**
             Each package's `BUILD` text, by package folder.
             */
            const buildFiles = new Map(buildEntries,);
            /**
             Each package's `tsconfig.json` text.
             */
            const tsconfigEntries = await Promise.all([...tsconfigPaths,].map(async function textOf([folder, path,]) {
              return [folder, await REPOSITORY_TREE.textOf(path,),] as const;
            },),);
            /**
             Each package's `tsconfig.json` text, by package folder.
             */
            const tsconfigTexts = new Map(tsconfigEntries,);
            /**
             The root `BUILD` file's text.
             */
            const rootBuildText = await REPOSITORY_TREE.textOf('BUILD',);
            /**
             What can be tested, with no job files needed for a path outside them.
             */
            const declared = testedPackagesOf({
              buildFiles,
              tsconfigTexts,
              rootBuildText,
              otherChecksTasks: OTHER_CHECKS_TASKS,
              exemptions: PACKAGE_TEST_EXEMPTIONS,
            },);
            /**
             The manifests' dependency graph.
             */
            const manifestTexts = await Promise.all(manifestPaths.map(async function manifestOf(path,) {
              return {
                path,
                text: await REPOSITORY_TREE.textOf(path,),
              };
            },),);
            /**
             The dependency graph of the manifests.
             */
            const graph = manifestGraphOf(manifestTexts,);
            /**
             The manifests of the crates.
             */
            const cargoManifests = manifestTexts.filter(function isCargo(manifest,) {
              return manifest.path
                .endsWith('/Cargo.toml',);
            },);
            /**
             What the Rust tests check can test.
             */
            const crates = testedCratesOf({
              buildFiles,
              rootBuildText,
              cargoFolders: new Set(cargoManifests.map(function folderOf(manifest,) {
                return manifest.path
                  .slice(0, -'/Cargo.toml'.length,);
              },),),
              cargoGraph: manifestGraphOf(cargoManifests,),
              graph,
              otherChecks: CHECK_CATALOGUE,
              exemptions: CRATE_TEST_EXEMPTIONS,
            },);
            /**
             What a change of the ZFS guest install file alone selects.
             */
            const selection = await selectTestedPackages({
              changed: {
                start: BASE,
                paths: new Set([ZFS_GUEST_INSTALL,],),
              },
              redPackages: [],
              graph,
              testable: {
                ...declared,
                jobFiles: [],
              },
              headCommit: HEAD,
              textAt: async function nothing() {
                return '';
              },
            },);
            expect(selection.all,).toBe(false,);
            expect(selection.packages,).toContain('package/mvm/cli',);
            /**
             What a change of the crate-release chooser source alone selects.
             */
            const chooserSelection = await selectTestedPackages({
              changed: {
                start: BASE,
                paths: new Set([CRATE_RELEASE_PLANNER_SOURCE,],),
              },
              redPackages: [],
              graph,
              testable: {
                ...declared,
                jobFiles: [],
              },
              headCommit: HEAD,
              textAt: async function nothingChooser() {
                return '';
              },
            },);
            expect(chooserSelection.all,).toBe(false,);
            expect(chooserSelection.packages,).toContain('package/monorepo-task/core-exec',);
            /**
             What a change of the chromapm verb grammar alone selects for the Rust tests check.
             */
            const verbGrammarSelection = await selectTestedCrates({
              changed: {
                start: BASE,
                paths: new Set([VERB_GRAMMAR_SOURCE,],),
              },
              redPackages: [],
              testable: crates,
              headCommit: HEAD,
              textAt: async function nothingVerbGrammar() {
                return '';
              },
            },);
            expect(verbGrammarSelection.all,).toBe(false,);
            expect(verbGrammarSelection.packages,).toContain('package/wg/cli-quicker-exempt',);
            /**
             What a change of the Git wrapper's add-suite tests alone selects for the Rust tests check.
             */
            const addSuiteSelection = await selectTestedCrates({
              changed: {
                start: BASE,
                paths: new Set([GIT_POLICY_ADD_SUITE_TESTS,],),
              },
              redPackages: [],
              testable: crates,
              headCommit: HEAD,
              textAt: async function nothingAddSuite() {
                return '';
              },
            },);
            expect(addSuiteSelection.all,).toBe(false,);
            expect(addSuiteSelection.packages,).toContain('package/zfs/request-to-openzfs-kernel-device',);
          },
          timeout: 120_000,
        },),
      ],
    },),
  ],
},);
