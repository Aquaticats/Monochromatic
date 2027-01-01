/**
 Cases for the package test file selection rules: reach through imports and mentioned file names, reach through a built
 entry mapped by the package's rolldown configuration, the fallback when a built import cannot be mapped, changes outside
 the source folder, red records, the accumulated range, the selection carried into the job, and the job's log.
 */

import { glob, } from 'node:fs/promises';
import { fileURLToPath, } from 'node:url';

import {
  describe,
  expect,
  it,
} from '@monochromatic-dev/test-harness-core/ts';

import {
  decidePackageCheck,
  importGraphOf,
  selectTestedPackages,
  targetsIn,
  testPackages,
  type DependencyGraph,
  type ImportGraph,
  type PackageSelection,
  type PackageTestTarget,
} from '../dist/final/node/ci-push-checks-package-testing.mjs';
import {
  basenameIndexOf,
  builtEntriesByFolderOf,
  builtEntrySourcesOfPackage,
  decodeTestFileSelections,
  encodeTestFileSelections,
  mentionedFilesOf,
  outcomeOf,
  testFilesReachingChanged,
  type PackageTestFileSelection,
} from '../dist/final/node/ci-push-checks-package-testing-file-selection.mjs';

/**
 The fixture package folder.
 */
const A = 'package/a/core';

/**
 The dependent package folder.
 */
const B = 'package/b/core';

/**
 The package folder whose test reads pages in a form the scan cannot place.
 */
const C = 'package/c/core';

/**
 The manifest of package `a`.
 */
const MANIFEST_A = JSON.stringify({
  name: '@scope/a',
  exports: {
    '.': { default: './dist/final/node/index.mjs', },
    './ts': './src/index.ts',
  },
},);

/**
 The manifest of package `b`, which depends on `a`.
 */
const MANIFEST_B = JSON.stringify({
  name: '@scope/b',
  dependencies: { '@scope/a': 'workspace:*', },
  exports: { '.': './src/index.ts', },
},);

/**
 The fixture manifests.
 */
const MANIFESTS = [
  { path: `${A}/package.json`, text: MANIFEST_A, },
  { path: `${B}/package.json`, text: MANIFEST_B, },
  { path: `${C}/package.json`, text: JSON.stringify({ name: '@scope/c', exports: { '.': './src/index.ts', }, },), },
];

/**
 The fixture tree's paths.
 */
const PATHS = [
  `${A}/package.json`,
  `${A}/rolldown.node.config.ts`,
  `${A}/README.md`,
  `${A}/doc/guide.md`,
  `${A}/src/index.ts`,
  `${A}/src/helper.ts`,
  `${A}/src/other.ts`,
  `${A}/src/unrelated.ts`,
  `${A}/src/ignored.ts`,
  `${A}/src/program.ts`,
  `${A}/src/mentions-module.ts`,
  `${A}/src/fixtures/data.json`,
  `${A}/src/a.unit.test.ts`,
  `${A}/src/b.unit.test.ts`,
  `${A}/src/c.unit.test.ts`,
  `${A}/src/d.unit.test.ts`,
  `${A}/src/e.unit.test.ts`,
  `${A}/src/f.unit.test.ts`,
  `${A}/src/g.unit.test.ts`,
  `${A}/src/h.unit.test.ts`,
  `${A}/src/p.unit.test.ts`,
  `${A}/src/m.unit.test.ts`,
  `${A}/src/mentions-page-module.ts`,
  `${B}/package.json`,
  `${B}/README.md`,
  `${B}/src/index.ts`,
  `${B}/src/b.unit.test.ts`,
  `${B}/src/walk.unit.test.ts`,
  `${B}/src/pages.unit.test.ts`,
  `${C}/package.json`,
  `${C}/README.md`,
  `${C}/src/index.ts`,
  `${C}/src/read.unit.test.ts`,
];

/**
 The fixture tree's code texts.
 */
const TEXTS = new Map<string, string>([
  [`${A}/rolldown.node.config.ts`, "nodeConfig({ input: { index: './src/index.ts', other: './src/other.ts' } });\n",],
  [`${A}/src/index.ts`, "export { helper, } from './helper.ts';\n",],
  [`${A}/src/helper.ts`, 'export const helper = 1;\n',],
  [`${A}/src/other.ts`, 'export const other = 2;\n',],
  [`${A}/src/unrelated.ts`, 'export const unrelated = 3;\n',],
  [`${A}/src/ignored.ts`, 'export const ignored = 4;\n',],
  [`${A}/src/program.ts`, "import { unrelated, } from './unrelated.ts';\nconsole.log(unrelated,);\n",],
  [`${A}/src/mentions-module.ts`, "export const mentioned = 'unrelated.ts';\n",],
  [`${A}/src/a.unit.test.ts`, "import { helper, } from '../dist/final/node/index.mjs';\n",],
  [`${A}/src/b.unit.test.ts`, "import { other, } from '../dist/final/node/other.mjs';\n",],
  [`${A}/src/c.unit.test.ts`, "export const fixture = 'src/unrelated.ts';\n",],
  [`${A}/src/d.unit.test.ts`, "import './mentions-module.ts';\n",],
  [`${A}/src/e.unit.test.ts`, "import { missing, } from '../dist/final/node/missing.mjs';\n",],
  [`${A}/src/f.unit.test.ts`, "import { other, } from '../dist/final/node/other.mjs';\n",],
  [`${A}/src/g.unit.test.ts`, "export const data = 'fixtures/data.json';\n",],
  [`${A}/src/h.unit.test.ts`, "export const program = 'src/program.ts';\n",],
  [`${A}/src/p.unit.test.ts`, "export const page = 'doc/guide.md';\n",],
  [`${A}/src/m.unit.test.ts`, "import './mentions-page-module.ts';\n",],
  [`${A}/src/mentions-page-module.ts`, "export const page = 'doc/guide.md';\n",],
  [`${B}/src/index.ts`, "import { helper, } from '../../../a/core/src/helper.ts';\n",],
  [`${B}/src/b.unit.test.ts`, "export const dependency = 'package/a/core/src/unrelated.ts';\n",],
  [`${B}/src/walk.unit.test.ts`, "import { readdir, } from 'node:fs/promises';\nconst names = await readdir('.',);\nnames.filter((name) => name.endsWith('.md'));\n",],
  [`${B}/src/pages.unit.test.ts`, "export const page = 'package/a/core/README.md';\n",],
  [`${C}/src/index.ts`, 'export const c = 1;\n',],
  [`${C}/src/read.unit.test.ts`, "import { readFile, } from 'node:fs/promises';\nconst text = await readFile('x', 'utf8');\nexport const pattern = '*.md';\nvoid text;\n",],
]);

/**
 The fixture import graph.
 */
const GRAPH: ImportGraph = importGraphOf({
  paths: PATHS,
  texts: TEXTS,
  manifests: MANIFESTS,
},);

/**
 The fixture dependency graph.
 */
const DEPENDENCIES: DependencyGraph = {
  folderOfName: new Map([
    ['@scope/a', A,],
    ['@scope/b', B,],
    ['@scope/c', C,],
  ],),
  declares: new Map([
    [B, [A,],],
  ],),
};

/**
 One package target with a unit test task.

 @param folder - the package folder

 @returns the target

 @example
 ```ts
 targetOf(A);
 ```
 */
function targetOf(folder: string,): PackageTestTarget {
  return {
    folder,
    unitTestTask: `//${folder}:test:unit`,
    typeCheckTask: '',
    testTasks: [],
    lintTasks: [],
    taskDependencyFolders: [],
    tsconfigFolders: [],
    outsideReads: [],
    namedFileReads: [],
  };
}

/**
 The fixture's tested packages.
 */
const TESTED = new Map([
  [A, targetOf(A,),],
  [B, targetOf(B,),],
  [C, targetOf(C,),],
],);

/**
 One selection of the fixture tree.

 @param changedPaths - the paths the range changed

 @param redPackages - the red packages of the record

 @param start - the commit the range starts at

 @param head - the commit under test

 @param textAt - reads a file at a commit

 @returns the selection

 @example
 ```ts
 await selectionOf({ changedPaths: [`${A}/src/helper.ts`] });
 ```
 */
async function selectionOf({
  changedPaths,
  redPackages = [],
  start = 'start',
  head = 'head',
  textAt = async function nothing() {
    return '';
  },
}: {
  readonly changedPaths: readonly string[];
  readonly redPackages?: readonly string[];
  readonly start?: string;
  readonly head?: string;
  readonly textAt?: (request: { readonly commit: string; readonly path: string }) => Promise<string>;
},): Promise<PackageSelection> {
  return await selectTestedPackages({
    changed: {
      start,
      paths: new Set(changedPaths,),
    },
    redPackages,
    graph: DEPENDENCIES,
    testable: {
      tested: TESTED,
      leftOut: new Set(),
      present: new Set([A, B, C,],),
      sharedInputs: [],
      jobFiles: [],
    },
    headCommit: head,
    textAt,
    importGraph: GRAPH,
  },);
}

/**
 The narrowed selection of one package.

 @param selection - the whole selection

 @param folder - the package folder

 @returns its test file choice

 @example
 ```ts
 narrowedOf(selection, A);
 ```
 */
function narrowedOf(selection: PackageSelection, folder: string,): PackageTestFileSelection {
  const choice = selection.testFiles?.get(folder,);
  if (choice === undefined) throw new Error(`no test file selection for ${folder}`,);
  return choice;
}

/**
 The relative paths of the selected files of one package choice.

 @param choice - the package selection

 @returns the selected file paths

 @example
 ```ts
 filesOf(choice);
 ```
 */
function filesOf(choice: PackageTestFileSelection,): readonly string[] {
  return choice.all ? [] : choice.files
    .map(function fileOf(entry: { readonly file: string }) {
      return entry.file;
    },);
}

/**
 A type check run that passed and printed the compiler's line.
 */
const TYPECHECK_PASSED = {
  status: 0,
  output: 'TSFILE: .cache/typescript/tsconfig.tsbuildinfo\n',
};

/**
 The targets of the stand-in package for the job tests.
 */
const JOB_TARGETS = [
  'adhoc_tool(\n    name="build",\n    execution_dependencies=[":build.js"],\n)\n',
  'adhoc_tool(\n    name="build.js",\n)\n',
  'adhoc_tool(\n    name="test.unit",\n)\n',
  'adhoc_tool(\n    name="lint.types",\n    runnable="//:tsrs",\n    args=["--build"],\n)\n',
  'adhoc_tool(\n    name="test.scripts",\n)\n',
].join('',);

/**
 A work item with one narrowed file selection.

 @param files - the selected files

 @param selection - the package selection

 @param includesOtherWork - whether the work item runs the other tasks

 @returns the work item

 @example
 ```ts
 workOf(['src/a.unit.test.ts'], { all: false, reason: 'x', files: [], total: 2, omitted: 1 });
 ```
 */
function workOf(
  files: readonly string[],
  selection: PackageTestFileSelection,
  includesOtherWork = true,
): {
  readonly folder: string;
  readonly partIndex: number;
  readonly partCount: number;
  readonly files: readonly string[];
  readonly includesOtherWork: boolean;
  readonly milliseconds: number;
  readonly longestFileMilliseconds: number;
  readonly selection: PackageTestFileSelection;
} {
  return {
    folder: A,
    partIndex: 1,
    partCount: 1,
    files,
    includesOtherWork,
    milliseconds: 1,
    longestFileMilliseconds: 0,
    selection,
  };
}

await describe({
  name: '',
  children: [
    describe({
      name: 'test file selection',
      children: [
        it({
          name: 'reads a built entry from the rolldown configuration and runs the test that imports it',
          fn: async () => {
            expect(builtEntrySourcesOfPackage({
              folder: A,
              configText: TEXTS.get(`${A}/rolldown.node.config.ts`,) ?? '',
            },).sources.get(`${A}/dist/final/node/index.mjs`,),).toBe(`${A}/src/index.ts`,);
            expect(builtEntrySourcesOfPackage({
              folder: A,
              configText: TEXTS.get(`${A}/rolldown.node.config.ts`,) ?? '',
              browserConfigText: "const config = { ...neutralConfig, input: ['./src/helper.ts'] };\n",
            },).sources.get(`${A}/dist/final/neutral/helper.mjs`,),).toBe(`${A}/src/helper.ts`,);
            expect(builtEntrySourcesOfPackage({
              folder: A,
              configText: "perEntryNodeConfig({ entries: ['./src/helper.ts'] });\n",
            },).sources.get(`${A}/dist/final/node/helper.mjs`,),).toBe(`${A}/src/helper.ts`,);
            expect(builtEntrySourcesOfPackage({
              folder: A,
              configText: TEXTS.get(`${A}/rolldown.node.config.ts`,) ?? '',
            },).sources.get(`${A}/dist/final/node/index.d.mts`,),).toBe(`${A}/src/index.ts`,);
            /**
             What a change of the helper that only the built entry imports selects.
             */
            const selection = await selectionOf({ changedPaths: [`${A}/src/helper.ts`,], },);
            /**
             The test that imports the built entry of the helper's source.
             */
            const choice = narrowedOf(selection, A,);
            expect(filesOf(choice,),).toContain('src/a.unit.test.ts',);
            // Without the dist mapping the test imports no source file and would be left out.
            expect(choice.all,).toBe(false,);
            if (!choice.all) expect(choice.files
              .find(function isTheDistTest(entry: { readonly file: string; readonly reason: string }) {
                return entry.file === 'src/a.unit.test.ts';
              },)
              ?.reason,).toContain(`${A}/src/helper.ts`,);
            expect(filesOf(choice,),).not.toContain('src/b.unit.test.ts',);
          },
        },),
        it({
          name: 'runs a test that mentions a changed file name in a path, through an imported module, or through a program it starts',
          fn: async () => {
            /**
             What a change of the unrelated source selects.
             */
            const selection = await selectionOf({ changedPaths: [`${A}/src/unrelated.ts`,], },);
            /**
             The selected files of the package.
             */
            const files = filesOf(narrowedOf(selection, A,),);
            expect(files,).toContain('src/c.unit.test.ts',);
            expect(files,).toContain('src/d.unit.test.ts',);
            expect(files,).toContain('src/h.unit.test.ts',);
            // A test that imports neither the changed file nor a file mentioning it is left out.
            expect(files,).not.toContain('src/b.unit.test.ts',);
            // A change of a data file selects the test that mentions its path.
            expect(
              filesOf(narrowedOf(await selectionOf({ changedPaths: [`${A}/src/fixtures/data.json`,], },), A,),),
            ).toContain('src/g.unit.test.ts',);
          },
        },),
        it({
          name: 'marks a file whose built import cannot be mapped as reaching everything',
          fn: async () => {
            /**
             The mentioned paths of the test importing the unmapped built file.
             */
            expect(GRAPH.unmappedBuildFiles.has(`${A}/src/e.unit.test.ts`,),).toBe(true,);
            /**
             What an unrelated change selects.
             */
            const selection = await selectionOf({ changedPaths: [`${A}/src/ignored.ts`,], },);
            /**
             The selected files of the package.
             */
            const choice = narrowedOf(selection, A,);
            expect(filesOf(choice,),).toStrictEqual(['src/e.unit.test.ts',],);
            if (!choice.all) expect(choice.files[0]?.reason,).toContain('reaches everything',);
          },
        },),
        it({
          name: 'resolves a mentioned path and file name against the package and its built entries',
          fn: async () => {
            /**
             The package files by base name.
             */
            const index = basenameIndexOf(PATHS,);
            /**
             The package's built entry sources.
             */
            const built = builtEntriesByFolderOf({
              folders: [A,],
              texts: TEXTS,
              workspacePackageOf: function packageOf(folder: string,) {
                return folder === A ? { present: true, value: { folder: A, name: '@scope/a', manifest: JSON.parse(MANIFEST_A,) as Record<string, unknown>, }, } : { present: false, };
              },
            },);
            /**
             The mentions of the test that names the unrelated source.
             */
            const mentioned = mentionedFilesOf({
              path: `${A}/src/c.unit.test.ts`,
              text: TEXTS.get(`${A}/src/c.unit.test.ts`,) ?? '',
              paths: new Set(PATHS,),
              basenameIndex: index,
              builtEntriesByFolder: built,
            },);
            expect(mentioned.has(`${A}/src/unrelated.ts`,),).toBe(true,);
          },
        },),
        it({
          name: 'leaves out every test file that reaches no changed file, keeping the package selected for its other tasks',
          fn: async () => {
            /**
             The chosen files of a call where no test reaches the changed source.
             */
            const choice = testFilesReachingChanged({
              folder: A,
              changedFiles: [`${A}/src/ignored.ts`,],
              graph: {
                ...GRAPH,
                unmappedBuildFiles: new Set(),
              },
              testFiles: ['src/a.unit.test.ts', 'src/b.unit.test.ts',],
            },);
            expect(choice.all,).toBe(false,);
            if (!choice.all) {
              expect(choice.files,).toStrictEqual([],);
              expect(choice.total,).toBe(2,);
              expect(choice.omitted,).toBe(2,);
            }
          },
        },),
        it({
          name: 'starts every test file of a package and of its dependents when a change lies outside the source folder',
          fn: async () => {
            /**
             What a change of the package build file selects.
             */
            const build = await selectionOf({ changedPaths: [`${A}/BUILD`,], },);
            /**
             The package's own choice.
             */
            const own = narrowedOf(build, A,);
            expect(own.all,).toBe(true,);
            if (own.all) expect(own.reason,).toContain('outside its source folder',);
            /**
             What a non-version manifest change selects, which reaches the dependent package too.
             */
            const manifest = await selectionOf({
              changedPaths: [`${A}/package.json`,],
              textAt: async function beforeOrAfter({ commit, }) {
                return commit === 'start'
                  ? '{"version":"1.0.0","scripts":{"a":"b"}}'
                  : '{"version":"1.0.0","scripts":{"a":"c"}}';
              },
            },);
            expect(manifest.packages,).toContain(A,);
            expect(manifest.packages,).toContain(B,);
            expect(narrowedOf(manifest, A,).all,).toBe(true,);
            expect(narrowedOf(manifest, B,).all,).toBe(true,);
          },
        },),
        it({
          name: 'selects no unit test file of a package for a page nobody mentions, keeping its other tasks',
          fn: async () => {
            /**
             What a change of the unmentioned page selects.
             */
            const selection = await selectionOf({ changedPaths: [`${A}/README.md`,], },);
            /**
             The package's own choice.
             */
            const own = narrowedOf(selection, A,);
            expect(own.all,).toBe(false,);
            expect(filesOf(own,),).toStrictEqual([],);
            if (!own.all) expect(own.total,).toBeGreaterThan(0,);
            // The dependent package names that page, so it runs only the test that names it.
            expect(selection.packages,).toContain(B,);
            /**
             The files selected for package B.
             */
            const files = filesOf(narrowedOf(selection, B,),);
            expect(files,).toStrictEqual(['src/pages.unit.test.ts',],);
          },
        },),
        it({
          name: 'selects a test that mentions a page by path or through an imported module, and leaves the dependent package out',
          fn: async () => {
            /**
             What a change of the mentioned page selects.
             */
            const selection = await selectionOf({ changedPaths: [`${A}/doc/guide.md`,], },);
            /**
             The selected files of package A.
             */
            const files = filesOf(narrowedOf(selection, A,),);
            expect(files,).toContain('src/p.unit.test.ts',);
            expect(files,).toContain('src/m.unit.test.ts',);
            expect(files,).not.toContain('src/a.unit.test.ts',);
            expect(selection.packages,).not.toContain(B,);
          },
        },),
        it({
          name: 'selects a test that lists pages by pattern for a page its walk can open',
          fn: async () => {
            /**
             What a change of package B's own page selects.
             */
            const selection = await selectionOf({ changedPaths: [`${B}/README.md`,], },);
            /**
             The selected files of package B.
             */
            const files = filesOf(narrowedOf(selection, B,),);
            expect(files,).toContain('src/walk.unit.test.ts',);
            expect(files,).not.toContain('src/b.unit.test.ts',);
            expect(selection.packages,).not.toContain(A,);
          },
        }),
        it({
          name: 'selects the tests that reach a changed page together with the tests that reach a changed source file',
          fn: async () => {
            /**
             What a change of the mentioned page and a helper selects.
             */
            const selection = await selectionOf({ changedPaths: [`${A}/doc/guide.md`, `${A}/src/helper.ts`,], },);
            /**
             The selected files of package A.
             */
            const files = filesOf(narrowedOf(selection, A,),);
            expect(files,).toContain('src/p.unit.test.ts',);
            expect(files,).toContain('src/m.unit.test.ts',);
            expect(files,).toContain('src/a.unit.test.ts',);
            expect(files,).not.toContain('src/b.unit.test.ts',);
          },
        }),
        it({
          name: 'starts every test file when a changed page arrives together with a change outside the source folder',
          fn: async () => {
            /**
             What a change of the mentioned page alone selects.
             */
            const pageOnly = await selectionOf({ changedPaths: [`${A}/doc/guide.md`,], },);
            expect(narrowedOf(pageOnly, A,).all,).toBe(false,);
            /**
             What a change of the mentioned page and the build file selects.
             */
            const selection = await selectionOf({ changedPaths: [`${A}/doc/guide.md`, `${A}/BUILD`,], },);
            /**
             The package's own choice.
             */
            const own = narrowedOf(selection, A,);
            expect(own.all,).toBe(true,);
            if (own.all) expect(own.reason,).toContain('outside its source folder',);
          },
        }),
        it({
          name: 'starts every test file of a package whose page reading the scan cannot place, and says why',
          fn: async () => {
            /**
             What a change of the unplaceable reader's package page selects.
             */
            const selection = await selectionOf({ changedPaths: [`${C}/README.md`,], },);
            /**
             The package's own choice.
             */
            const own = narrowedOf(selection, C,);
            expect(own.all,).toBe(true,);
            if (own.all) expect(own.reason,).toContain('cannot place',);
          },
        },),
        it({
          name: 'selects no package for a manifest whose only change is its version line',
          fn: async () => {
            /**
             What a version-only manifest change selects.
             */
            const selection = await selectionOf({
              changedPaths: [`${A}/package.json`,],
              textAt: async function beforeOrAfter({ commit, }) {
                return commit === 'start'
                  ? '{"version":"1.0.0"}'
                  : '{"version":"1.0.1"}';
              },
            },);
            expect(selection.all,).toBe(false,);
            expect(selection.packages,).toStrictEqual([],);
          },
        },),
        it({
          name: 'runs every test file of a package that the record marks red',
          fn: async () => {
            /**
             What a change of the helper selects when the record marks the package red.
             */
            const selection = await selectionOf({
              changedPaths: [`${A}/src/helper.ts`,],
              redPackages: [A,],
            },);
            /**
             The red package's choice.
             */
            const choice = narrowedOf(selection, A,);
            expect(choice.all,).toBe(true,);
            if (choice.all) expect(choice.reason,).toBe('its record is red',);
          },
        },),
        it({
          name: 'leaves a quarter free of what Linux gives one variable, with every test file of the repository chosen for a reason of its own',
          fn: async () => {
            /**
             What Linux gives one variable of a program's environment: 32 pages of 4 KiB (`MAX_ARG_STRLEN`). The last job of
             a run gets this text and every other output of the plan in one variable.
             */
            const oneVariable = 32 * 4_096;
            /**
             The unit test files of each package folder.
             */
            const filesByFolder = new Map<string, { file: string; reason: string; }[]>();
            for await (
              const path of glob(
                'package/*/*/**/*.unit.test.ts',
                {
                  cwd: fileURLToPath(new URL('../../../../', import.meta.url,),),
                  exclude: function isNotOurs(name,) {
                    return name.endsWith('node_modules',);
                  },
                },
              )
            ) {
              const [root, category, name, ...rest] = path.split('/',);
              const folder = [root, category, name,].join('/',);
              const file = rest.join('/',);
              const files = filesByFolder.get(folder,) ?? [];
              files.push({
                file,
                reason: `imports ${folder}/${file.replace('.unit.test', '',)}, which reaches ${folder}/src/index.ts`,
              },);
              filesByFolder.set(folder, files,);
            }
            expect(filesByFolder.size,).toBeGreaterThan(0,);
            const text = await encodeTestFileSelections({
              selections: new Map([...filesByFolder,].map(function chosen([folder, files,],) {
                return [
                  folder,
                  {
                    all: false,
                    reason: 'only the test files that reach the changed files in the range',
                    files,
                    total: files.length,
                    omitted: 0,
                  },
                ] as const;
              },),),
            },);
            // All 2,857 files took 50,204 characters on 2027-01-01, and the other outputs of a plan about 6,000.
            expect(text.length,).toBeLessThan((oneVariable * 3) / 4,);
          },
        },),
        it({
          name: 'carries the selection in a decision and reads it back from the text',
          fn: async () => {
            /**
             The selection of one changed helper.
             */
            const selection = await selectionOf({ changedPaths: [`${A}/src/helper.ts`,], },);
            /**
             The selection text the plan writes.
             */
            const text = await encodeTestFileSelections({ selections: selection.testFiles ?? new Map(), },);
            expect((await decodeTestFileSelections({ text, },)).get(A,),).toStrictEqual(selection.testFiles?.get(A,),);
            /**
             The decision a per-package check makes from that selection.
             */
            const decision = await decidePackageCheck({
              check: {
                id: 'package-tests',
                words: { does: 'tests', reads: 'tests read', },
                everyPackage: function everyPackage() {
                  return `${A} ${B}`;
                },
                unreadableStore: 'fails',
                select: function select() {
                  return selection;
                },
              },
              record: {
                kind: 'found',
                commit: 'base',
                state: 'state=0',
              },
              kind: 'push-main',
              requestChanged: { start: 'whole-tree', paths: new Set(), },
              changedPathsFrom: async function range() {
                return { start: 'base', paths: new Set(), };
              },
            },);
            expect(decision.testFiles,).toBe(text,);
          },
        },),
      ],
    },),
    describe({
      name: 'the job runs only the selected files and names them',
      children: [
        it({
          name: 'runs the selected files through the file runner, leaves out the rest, and logs each file with its reason and the omitted count',
          fn: async () => {
            /**
             What ran, in order.
             */
            const ran: string[] = [];
            /**
             The lines the job printed.
             */
            const lines: string[] = [];
            /**
             The selection the plan narrowed to one of two files.
             */
            const selection: PackageTestFileSelection = {
              all: false,
              reason: 'only the test files that reach the changed files',
              files: [{
                file: 'src/a.unit.test.ts',
                reason: 'imports package/a/core/src/helper.ts',
              },],
              total: 2,
              omitted: 1,
            };
            /**
             What became of the work item.
             */
            const outcomes = await testPackages({
              folders: [A,],
              works: [workOf(['src/a.unit.test.ts',], selection,),],
              cwd: process.cwd(),
              needsOf: async function noNeeds() {
                return {
                  ownOutput: false,
                  generatedSource: false,
                  dependencyFolders: [],
                };
              },
              targetsOf: async function targets() {
                return targetsIn(JOB_TARGETS,);
              },
              runBuild: async function build() {
                return {
                  status: 0,
                  stdout: '',
                };
              },
              runTypeCheck: async function typeCheck() {
                ran.push('type check',);
                return TYPECHECK_PASSED;
              },
              runTest: async function whole() {
                throw new Error('the whole package test task must not run for a narrowed selection',);
              },
              runTestFiles: async function selectedFiles({ files: runFiles, }) {
                ran.push(`files ${runFiles.join(' ',)}`,);
                return {
                  status: 0,
                  output: '',
                };
              },
              runTestTask: async function other({ task, }) {
                ran.push(`other ${task}`,);
                return {
                  status: 0,
                  output: '',
                };
              },
              runWindowTest: async function windowed() {
                return {
                  status: 0,
                  output: '',
                };
              },
              timeJudgingTestPackagesOf: async function none() {
                return [];
              },
              reportMeasuredTime: function quiet() {
                // The time line goes to the job's log.
              },
              print: function line(text: string,) {
                lines.push(text,);
              },
              printError: function error(text: string,) {
                lines.push(text,);
              },
            },);
            expect(outcomes[0]?.verdict,).toBe('passed',);
            expect(ran,).toContain('files src/a.unit.test.ts',);
            expect(ran,).toContain('type check',);
            expect(ran,).toContain(`other //${A}:test:scripts`,);
            /**
             The job's whole log text.
             */
            const log = lines.join('\n',);
            expect(log,).toContain('runs src/a.unit.test.ts -- imports package/a/core/src/helper.ts',);
            expect(log,).toContain('leaving out 1',);
            expect(log,).toContain('of 2 active unit test files',);
          },
        },),
        it({
          name: 'still type checks and runs the other tasks of a package whose last selected test file is none',
          fn: async () => {
            /**
             What ran, in order.
             */
            const ran: string[] = [];
            /**
             The tools with a file runner that must not run.
             */
            const tools = {
              cwd: process.cwd(),
              needsOf: async function noNeeds() {
                return {
                  ownOutput: false,
                  generatedSource: false,
                  dependencyFolders: [],
                };
              },
              build: async function build() {
                return {
                  status: 0,
                  stdout: '',
                };
              },
              runTestFiles: async function files() {
                throw new Error('no unit test file may run when none was selected',);
              },
              ownBuildsOf: async function ownBuilds() {
                return {
                  testsRunThem: false,
                  builds: [],
                };
              },
              unitTestBuildFoldersOf: async function none() {
                return [];
              },
              stepsOf: function none() {
                return [];
              },
              runNeeded: async function needed() {
                return {
                  status: 0,
                  output: '',
                };
              },
              checksOf: async function checks() {
                return {
                  unitTestTask: `//${A}:test:unit`,
                  typeCheckTask: `//${A}:lint:types`,
                  windowTestTask: '',
                  testTasks: [`//${A}:test:scripts`,],
                  lintTasks: [],
                  targetNames: [
                    'test.unit',
                    'lint.types',
                    'test.scripts',
                  ],
                  leftOut: false,
                  typeCheckPrints: true,
                  serialTaskReasons: new Map(),
                  taskReachedAddresses: new Map(),
                };
              },
              runTypeCheck: async function typeCheck() {
                ran.push('type check',);
                return TYPECHECK_PASSED;
              },
              runTest: async function whole() {
                throw new Error('the whole package test task must not run for a narrowed selection',);
              },
              runWindowTest: async function windowed() {
                return {
                  status: 0,
                  output: '',
                };
              },
              runTestTask: async function other({ task, }: { readonly task: string; }) {
                ran.push(`other ${task}`,);
                return {
                  status: 0,
                  output: '',
                };
              },
              runTestTasks: async function others() {
                return {
                  status: 0,
                  output: '',
                };
              },
              now: Date.now,
              print: function quiet() {
                // The lines go to the job's log.
              },
            };
            /**
             What became of the package.
             */
            const outcome = await outcomeOf({
              folder: A,
              tools,
              work: workOf([], {
                all: false,
                reason: 'only the test files that reach the changed files',
                files: [],
                total: 1,
                omitted: 1,
              },),
            },);
            expect(outcome.verdict,).toBe('passed',);
            expect(ran,).toContain('type check',);
            expect(ran,).toContain(`other //${A}:test:scripts`,);
          },
        },),
      ],
    },),
  ],
},);
