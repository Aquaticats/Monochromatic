/**
 The package test kinds check on planted packages: one of each kind, with the test that satisfies it and the near misses
 that must not.

 @module
 */

import {
  describe,
  expect,
  it,
} from '@monochromatic-dev/test-harness-core/ts';

import {
  checkPackageTestKinds,
  type Finding,
  kotlinFactsOf,
  messageOf,
  plantedTreeOf,
  speedTestEntryListOf,
} from '../dist/final/node/package-test-kinds-testing.mjs';

//region Planting

/**
 A task file with the targets given, one `adhoc_tool` each.

 @param targets - each target's name, runnable and arguments

 @returns the file's text
 */
function buildFileOf(
  targets: readonly {
    readonly name: string;
    readonly runnable: string;
    readonly args: readonly string[];
    readonly after?: readonly string[];
  }[],
): string {
  return targets.map(function asTarget({ name, runnable, args, after = [], },): string {
    return `adhoc_tool(
    name="${name}",
    runnable="//:${runnable}",
    args=${JSON.stringify(args,)},${after.length === 0
  ? ''
  : `\n    execution_dependencies=${JSON.stringify(after,)},`}
)
`;
  },).join('\n',);
}

/**
 A workflow that runs the tasks named, one step each.

 @param addresses - each task as a workflow writes it

 @returns the workflow's text
 */
function workflowOf(addresses: readonly string[],): string {
  return addresses.map(function step(address: string,): string {
    return `      - run: pants --no-pantsd export-codegen "${address}"\n`;
  },)
    .join('',);
}

/**
 The target that runs a package's unit tests, as the generated task files spell it.
 */
const UNIT_TESTS = {
  name: 'test.unit',
  runnable: 'node',
  args: [
    '--input-type=module-typescript',
    '-e',
    "runWorkspaceNode('package/monorepo-task/core-exec', 'root-unit-test-discovery', [])",
  ],
};

/**
 The root's task file: it runs the browser tests of every package.
 */
const ROOT_BUILD = buildFileOf([{
  name: 'test.browser',
  runnable: 'node',
  args: ['-e', "run('playwright', 'test', '--config', 'playwright.browser.config.ts')",],
},],);

/**
 The target that checks a crate's format.
 */
const FORMAT_CHECK = {
  name: 'format.rust.check',
  runnable: 'cargo',
  args: ['fmt', '--check',],
};

/**
 The planted package's folder.
 */
const FOLDER = 'package/demo/thing';

/**
 A package's files as paths from the repository root.

 @param files - each file's text by its path from the package folder

 @param folder - the package folder

 @returns the planted files
 */
function inPackage(
  files: Readonly<Record<string, string>>,
  folder: string = FOLDER,
): Record<string, string> {
  return Object.fromEntries(Object.entries(files,).map(([path, text,],) => [`${folder}/${path}`, text,]),);
}

/**
 A TypeScript package with code, a unit test of it and the target that runs the test.

 @param files - further files, or replacements, by path from the package folder

 @returns the planted files
 */
function testedPackage(files: Readonly<Record<string, string>> = {},): Record<string, string> {
  return inPackage({
    'package.json': '{"name":"@monochromatic-dev/demo-thing"}',
    BUILD: buildFileOf([UNIT_TESTS,],),
    'src/index.ts': 'export const one = 1;\n',
    'src/index.unit.test.ts': "import { one } from './index.ts';\n",
    ...files,
  },);
}

/**
 One line for each finding, so a case can say exactly what is refused.

 @param finding - the finding

 @returns the line
 */
function lineOf(finding: Finding,): string {
  if (finding.problem === 'missing')
    return `missing ${finding.folder} ${finding.kind}${finding.command === '' ? '' : ` ${finding.command}`}`;
  if (finding.problem === 'unrun') return `unrun ${finding.folder} ${finding.files.join(',',)}`;
  if (finding.problem === 'stale')
    return `stale ${finding.folder} ${finding.excuse.kind}${finding.excuse.name === '' ? '' : ` ${finding.excuse.name}`}`;
  if (finding.problem === 'unclear') return `unclear ${finding.folder}`;
  if (finding.problem === 'no-format-check') return `no-format-check ${finding.folder}`;
  if (finding.problem === 'no-run-rust-tests') return `no-run-rust-tests ${finding.folder}`;
  if (finding.problem === 'rust-tests-for-release') return `rust-tests-for-release ${finding.folder} ${finding.place}`;
  if (finding.problem === 'covering-without-speed-test')
    return `covering-without-speed-test ${finding.folder} ${finding.covering}`;
  if (finding.problem === 'speed-test-stale')
    return `speed-test-stale ${finding.folder} ${finding.entryKind}`;
  return `unreadable ${finding.detail}`;
}

/**
 The package folders a planted tree holds, leaving out fixtures and sidecars.

 @param files - the tree

 @returns each judged package folder once
 */
function judgedFoldersOf(files: Readonly<Record<string, string>>,): readonly string[] {
  const paths = Object.keys(files,);
  const folders = new Set<string>();
  for (const path of paths) {
    const parts = path.split('/',);
    if ((parts.length <= 3) || (parts[0] !== 'package') || (parts[1] === 'test-fixture')) continue;
    const folder = parts.slice(0, 3,).join('/',);
    const dot = folder.lastIndexOf('.',);
    const sidecar = (dot > folder.lastIndexOf('/',))
      && ['.bench', '.conformance', '.container-tests', '.e2e', '.fixture', '.fuzz', '.matrix', '.mutation',]
        .includes(folder.slice(dot,),);
    if (sidecar && paths.some(other => other.startsWith(`${folder.slice(0, dot,)}/`,))) continue;
    folders.add(folder,);
  }
  return [...folders,];
}

/**
 The speed-test helper names and crate paths a planted file could use.
 */
const SPEED_HELPER_MARKERS = [
  'countDiskWork',
  'readingEachFileOnce',
  'expectDiskWorkOfRunWithin',
  'expectDiskWorkWithin',
  'expectLinearTimeGrowth',
  'measureTwoSizeRatio',
  'expectWithinTimesOfControl',
  'timeAProgramRun',
  'expectAnswerWithinTimesOfDoingNothing',
  'expectBuiltPageWithinTimesOfAnEmptyOne',
  'expectExtensionWithinTimesOfAnEmptyOne',
  'expectToolListWithinTimesOfAnEmptyServer',
  'runPostingProgram',
  'time-growth-with-input-size',
  'speed-comparison-in-turns',
  'monochromatic_time_growth_with_input_size',
  'monochromatic_speed_comparison_in_turns',
  'assert_time_grows_linearly',
  'compare_two_programs',
  'liveHeapBytes',
  'liveHeapClasses',
  'allocatedBytes',
  'assertTimeGrowsWithInputSize',
] as const;

/**
 Gives every judged planted package without a speed test an entry, so a test of another kind sees only its own refusal.

 @param files - the tree

 @returns the tree with the entries added where the test planted none
 */
function withSpeedEntries(files: Readonly<Record<string, string>>,): Record<string, string> {
  const existing = files['speed_test_entries.json'];
  const entries: Record<string, unknown> = existing === undefined
    ? {}
    : JSON.parse(existing,) as Record<string, unknown>;
  for (const folder of judgedFoldersOf(files,)) {
    if (entries[folder] !== undefined) continue;
    const usesHelper = Object.entries(files,).some(([path, text,],) => {
      const namesHelper = SPEED_HELPER_MARKERS.some(marker => text.includes(marker,));
      return namesHelper && path.startsWith(`${folder}/`,);
    },);
    if (usesHelper) continue;
    entries[folder] = { 'test-still-to-be-written': 'planted for a test of another kind' };
  }
  return { ...files, 'speed_test_entries.json': JSON.stringify(entries,), };
}

/**
 Everything the check refuses in a planted tree, sorted.

 @param files - the tree

 @returns one line per finding
 */
async function refusedIn(
  files: Readonly<Record<string, string>>,
  options: { readonly coverSpeed?: boolean } = {},
): Promise<readonly string[]> {
  const tree = options.coverSpeed === false ? files : withSpeedEntries(files,);
  return (await checkPackageTestKinds({ tree: plantedTreeOf({ files: tree, },), },)).findings
    .map(function asLine(finding,): string {
      return lineOf(finding,);
    },)
    .toSorted();
}

/**
 A list of excuses as the repository keeps it.

 @param list - the entries

 @returns the planted file
 */
function excusing(list: unknown,): Record<string, string> {
  return { 'unit_test_exempt_packages.json': JSON.stringify(list,), };
}

//endregion Planting

await describe({
  name: checkPackageTestKinds.name,
  children: [
    //region Tests of its own

    describe({
      name: 'a package with code',
      children: [
        it({
          name: 'is refused without a test of its own',
          fn: async () => {
            expect(
              await refusedIn(inPackage({
                'package.json': '{"name":"a"}',
                'src/index.ts': 'export const one = 1;',
              },),),
            ).toEqual([`missing ${FOLDER} own-tests`,],);
          },
        },),
        it({
          name: 'passes with a unit test a task discovers',
          fn: async () => {
            expect(
              await refusedIn(testedPackage(),),
            ).toEqual([],);
          },
        },),
        it({
          name: 'needs nothing when it holds no code',
          fn: async () => {
            expect(
              await refusedIn(inPackage({
                'package.json': '{"name":"a"}',
                'preset.json': '{}',
                'rolldown.node.config.ts': 'export default {};',
                'doc/page.html': '<p>x</p>',
              },),),
            ).toEqual([],);
          },
        },),
        it({
          name: 'is refused when it has no manifest to say what it is',
          fn: async () => {
            expect(await refusedIn({
              ...testedPackage(),
              ...inPackage({ 'tool.py': 'print(1)', }, 'package/demo/other',),
              ...excusing({ 'package/demo/other': { 'own-tests': 'why', }, },),
            },),).toEqual(['unclear package/demo/other',],);
          },
        },),
        it({
          name: 'is not asked of a sidecar or a fixture',
          fn: async () => {
            expect(await refusedIn({
              ...testedPackage(),
              ...inPackage({ 'src/run.ts': 'export {};', }, `${FOLDER}.bench`,),
              ...inPackage({ 'src/a.ts': 'export {};', }, 'package/test-fixture/shape',),
            },),).toEqual([],);
          },
        },),
      ],
    },),

    //endregion Tests of its own

    //region Commands

    describe({
      name: 'a command of package.json',
      children: [
        ...[
          {
            name: 'is refused when its test only calls the module in its own process',
            test: "import { main } from './cli.ts';\n",
            refused: true,
          },
          {
            name: 'is refused when only a comment starts it',
            test: "import { spawn } from 'node:child_process';\n// spawn('node', ['dist/final/node/cli.mjs'])\nspawn('git', []);\n",
            refused: true,
          },
          {
            name: 'is refused when the entry is only compared with a string',
            test: "import { execFile } from 'node:child_process';\nexpect(unit).toContain('dist/final/node/cli.mjs');\n",
            refused: true,
          },
          {
            name: 'is refused when the entry is named and nothing starts a process',
            test: "readFile('../dist/final/node/cli.mjs');\n",
            refused: true,
          },
          {
            name: 'passes when its test starts the built entry',
            test: "import { spawn } from 'node:child_process';\nspawn('node', [new URL('../dist/final/node/cli.mjs', import.meta.url).pathname]);\n",
            refused: false,
          },
          {
            name: 'passes when the path is joined from its parts',
            test: "import spawn from 'nano-spawn';\nspawn('node', [join(root, 'dist', 'final', 'node', 'cli.mjs')]);\n",
            refused: false,
          },
          {
            name: 'passes when a helper starts it by a name it builds the file from',
            test: `import { execFile } from 'node:child_process';\nrun('tool');\nfunction run(name) { execFile('node', [\`\${name}.ts\`]); }\n`,
            refused: false,
          },
        ].map(function commandCase({ name, test, refused, },) {
          return it({
            name,
            fn: async () => {
              expect(
                await refusedIn(testedPackage({
                  'package.json': '{"name":"a","bin":{"tool":"./dist/final/node/cli.mjs"}}',
                  'src/cli.unit.test.ts': test,
                },),),
              ).toEqual(refused ? [`missing ${FOLDER} starts-the-command tool`,] : [],);
            },
          },);
        },),
        it({
          name: 'is judged command by command',
          fn: async () => {
            expect(
              await refusedIn(testedPackage({
                'package.json': '{"name":"a","bin":{"one":"src/one.ts","two":"src/two.ts"}}',
                'src/cli.unit.test.ts': "import { spawn } from 'node:child_process';\nspawn('node', ['src/one.ts']);\n",
              },),),
            ).toEqual([`missing ${FOLDER} starts-the-command two`,],);
          },
        },),
      ],
    },),
    describe({
      name: 'a binary of a crate',
      children: [
        {
          name: 'passes when an integration test starts it',
          test: '#[test]\nfn starts() { Command::new(env!("CARGO_BIN_EXE_tool")).status(); }\n',
          refused: false,
        },
        {
          name: 'is refused when only comments start it',
          test: '// Command::new(env!("CARGO_BIN_EXE_tool"))\n/* env!("CARGO_BIN_EXE_tool") /* nested */ */\n#[test]\nfn starts() {}\n',
          refused: true,
        },
      ].map(function crateCase({ name, test, refused, },) {
        return it({
          name,
          fn: async () => {
            expect(
              await refusedIn(inPackage({
                'Cargo.toml': '[package]\nname = "tool"\n',
                BUILD: buildFileOf([{ name: 'test', runnable: 'cargo', args: ['nextest', 'run',], }, FORMAT_CHECK,],),
                'src/main.rs': 'fn main() {}\n',
                'tests/cli.rs': test,
              },),),
            ).toEqual(refused ? [`missing ${FOLDER} starts-the-command tool`,] : [],);
          },
        },);
      },),
    },),

    //endregion Commands

    //region Plugins, servers and web pages

    describe({
      name: 'a plugin or a server',
      children: [
        it({
          name: 'is refused when its test imports the source rather than the built file',
          fn: async () => {
            expect(
              await refusedIn(testedPackage({
                'package.json': '{"name":"a","pi":{"extensions":["./dist/final/node/index.mjs"]}}',
              },),),
            ).toEqual([`missing ${FOLDER} uses-the-built-file`,],);
          },
        },),
        it({
          name: 'passes when its test imports the built file',
          fn: async () => {
            expect(
              await refusedIn(testedPackage({
                'package.json': '{"name":"a","pi":{"extensions":["./dist/final/node/index.mjs"]}}',
                'src/index.unit.test.ts': "import { one } from '../dist/final/node/index.mjs';\n",
              },),),
            ).toEqual([],);
          },
        },),
        it({
          name: 'passes when the file its users get is the source its test imports',
          fn: async () => {
            expect(
              await refusedIn(testedPackage({
                'package.json': '{"name":"a","pi":{"extensions":["./src/index.ts"]}}',
              },),),
            ).toEqual([],);
          },
        },),
        it({
          name: 'is known by a server library it depends on',
          fn: async () => {
            expect(
              await refusedIn(testedPackage({
                'package.json': '{"name":"a","dependencies":{"h3":"catalog:"}}',
              },),),
            ).toEqual([`missing ${FOLDER} uses-the-built-file`,],);
          },
        },),
      ],
    },),
    describe({
      name: 'a web page',
      children: [
        it({
          name: 'is refused without a test in a browser',
          fn: async () => {
            expect(
              await refusedIn(testedPackage({ 'rolldown.client.config.ts': 'export default {};', },),),
            )
              .toEqual([`missing ${FOLDER} runs-in-a-browser`,],);
          },
        },),
        it({
          name: 'passes with a browser test the root config runs',
          fn: async () => {
            expect(await refusedIn({
              BUILD: ROOT_BUILD,
              ...testedPackage({
                'src/index.html': '<p></p>',
                'src/page.browser.test.ts': "import { test } from '@playwright/test';\n",
              },),
            },),).toEqual([],);
          },
        },),
        it({
          name: 'is refused when no task runs its browser test',
          fn: async () => {
            expect(
              await refusedIn(testedPackage({
                'src/index.html': '<p></p>',
                'src/page.browser.test.ts': "import { test } from '@playwright/test';\n",
              },),),
            ).toEqual([
              `missing ${FOLDER} runs-in-a-browser`,
              `unrun ${FOLDER} src/page.browser.test.ts`,
            ],);
          },
        },),
      ],
    },),

    //endregion Plugins, servers and web pages

    //region Text of any length

    describe({
      name: 'a package that reads text',
      children: [
        ...[
          { name: 'is refused without large or hostile input', files: {}, refused: true, },
          {
            name: 'passes with a test file named for it',
            files: { 'src/large-input.unit.test.ts': 'export {};\n', },
            refused: false,
          },
          {
            name: 'passes with a test that generates its inputs',
            files: { 'src/index.unit.test.ts': "import fc from 'fast-check';\n", },
            refused: false,
          },
          {
            name: 'passes when its statement names a test that does it',
            files: { 'package-kind.json': '{"largeOrHostileInputTests":["src/index.unit.test.ts"]}', },
            refused: false,
          },
          {
            name: 'is refused when its statement names a test that is not there',
            files: { 'package-kind.json': '{"largeOrHostileInputTests":["src/gone.unit.test.ts"]}', },
            refused: true,
          },
        ].map(function readerCase({ name, files, refused, },) {
          return it({
            name,
            fn: async () => {
              expect(
                await refusedIn(inPackage(
                  {
                    'package.json': '{"name":"a"}',
                    BUILD: buildFileOf([UNIT_TESTS,],),
                    'src/index.ts': 'export const one = 1;\n',
                    'src/index.unit.test.ts': 'export {};\n',
                    ...files,
                  },
                  'package/demo/toml',
                ),),
              ).toEqual(refused ? ['missing package/demo/toml large-or-hostile-input',] : [],);
            },
          },);
        },),
        it({
          name: 'passes with a fuzz sidecar a task runs',
          fn: async () => {
            expect(await refusedIn({
              ...inPackage({
                'package.json': '{"name":"a"}',
                BUILD: buildFileOf([UNIT_TESTS,],),
                'src/index.ts': 'export const one = 1;\n',
                'src/index.unit.test.ts': 'export {};\n',
              }, 'package/demo/toml',),
              ...inPackage({
                BUILD: buildFileOf([UNIT_TESTS,],),
                'src/smoke.unit.test.ts': 'export {};\n',
              }, 'package/demo/toml.fuzz',),
            },),).toEqual([],);
          },
        },),
        it({
          name: 'is what a package says it is when its name does not',
          fn: async () => {
            expect(
              await refusedIn(testedPackage({ 'package-kind.json': '{"alsoIs":["reads-text"]}', },),),
            )
              .toEqual([`missing ${FOLDER} large-or-hostile-input`,],);
          },
        },),
        it({
          name: 'refuses a statement that says something unknown, so a misspelling is not silent',
          fn: async () => {
            const [first,] = await refusedIn(testedPackage({ 'package-kind.json': '{"alsoIs":["reads-txt"]}', },),);
            expect(first,).toContain('reads-txt',);
          },
        },),
      ],
    },),

    //endregion Text of any length

    //region Test files no task runs

    describe({
      name: 'a test file',
      children: [
        ...[
          {
            name: 'is refused when no target names it',
            target: { name: 'test.bin', runnable: 'node', args: ['--test', 'bin/a.test.ts',], },
            refused: true,
          },
          {
            name: 'is refused when only a comment of a script names it',
            target: {
              name: 'test.bin',
              runnable: 'node',
              args: ['-e', "// bin/b.test.ts\nrun(['bin/a.test.ts'])",],
            },
            refused: true,
          },
          {
            name: 'passes when a target names it',
            target: { name: 'test.bin', runnable: 'node', args: ['--test', 'bin/a.test.ts', 'bin/b.test.ts',], },
            refused: false,
          },
          {
            name: 'passes when a script lists its folder',
            target: {
              name: 'test.bin',
              runnable: 'node',
              args: ['-e', "readdirSync('bin').filter(n => n.endsWith('.test.ts'))",],
            },
            refused: false,
          },
        ].map(function listedCase({ name, target, refused, },) {
          return it({
            name,
            fn: async () => {
              expect(
                await refusedIn(testedPackage({
                  BUILD: buildFileOf([UNIT_TESTS, target,],),
                  'bin/a.test.ts': 'export {};\n',
                  'bin/b.test.ts': 'export {};\n',
                },),),
              ).toEqual(refused ? [`unrun ${FOLDER} bin/b.test.ts`,] : [],);
            },
          },);
        },),
        ...[
          {
            name: 'named expensive is refused, as the unit test runner leaves it out',
            readme: '',
            refused: [
              `missing ${FOLDER} own-tests`,
              `unrun ${FOLDER} src/index.expensive.unit.test.ts`,
            ],
          },
          {
            name: 'named expensive passes when the package documents the command that runs it',
            readme: 'Run `node src/index.expensive.unit.test.ts`.\n',
            refused: [],
          },
        ].map(function expensiveCase({ name, readme, refused, },) {
          return it({
            name,
            fn: async () => {
              expect(
                await refusedIn(inPackage({
                  'package.json': '{"name":"a"}',
                  BUILD: buildFileOf([UNIT_TESTS,],),
                  'README.md': readme,
                  'src/index.ts': 'export const one = 1;\n',
                  'src/index.expensive.unit.test.ts': 'export {};\n',
                },),),
              ).toEqual(refused,);
            },
          },);
        },),
        it({
          name: 'of Rust is refused when no module declares it',
          fn: async () => {
            const crate = {
              'Cargo.toml': '[package]\nname = "a"\n',
              BUILD: buildFileOf([{ name: 'test', runnable: 'cargo', args: ['nextest', 'run',], }, FORMAT_CHECK,],),
              'src/lib.rs': 'mod parts;\n// mod lost_tests;\n',
              'src/parts.rs': '#[cfg(test)]\n#[path = "parts_tests.rs"]\nmod tests;\n',
              'src/parts_tests.rs': '#[test]\nfn a() {}\n',
              'src/lost_tests.rs': '#[test]\nfn b() {}\n',
            };
            expect(
              await refusedIn(inPackage(crate,),),
            ).toEqual([`unrun ${FOLDER} src/lost_tests.rs`,],);
          },
        },),
        it({
          name: 'of Rust is refused when cargo is told to test the library only',
          fn: async () => {
            expect(
              await refusedIn(inPackage({
                'Cargo.toml': '[package]\nname = "a"\n',
                BUILD: buildFileOf([{ name: 'test', runnable: 'cargo', args: ['nextest', 'run', '--lib',], }, FORMAT_CHECK,],),
                'src/lib.rs': '#[cfg(test)]\nmod tests { #[test] fn a() {} }\n',
                'tests/other.rs': '#[test]\nfn b() {}\n',
              },),),
            ).toEqual([`unrun ${FOLDER} tests/other.rs`,],);
          },
        },),
        it({
          name: 'of Kotlin is refused when the only Gradle task filters to another class',
          fn: async () => {
            expect(
              await refusedIn(inPackage({
                'build.gradle.kts': '',
                BUILD: buildFileOf([{ name: 'test', runnable: 'sh', args: ['-c', "./gradlew :app:testDebugUnitTest --tests '*.ATest'",], },],),
                'app/src/main/kotlin/A.kt': '',
                'app/src/test/kotlin/ATest.kt': '',
                'app/src/test/kotlin/BTest.kt': '',
              },),),
            ).toEqual([`unrun ${FOLDER} app/src/test/kotlin/BTest.kt`,],);
          },
        },),
      ],
    },),

    //endregion Test files no task runs

    //region Format checks of crates

    describe({
      name: 'a crate',
      children: [
        ...[
          {
            name: 'is refused without a format check',
            targets: [],
            refused: true,
          },
          {
            name: 'passes with one',
            targets: [FORMAT_CHECK,],
            refused: false,
          },
          {
            name: 'is refused when the target of that name rewrites the files',
            targets: [{ name: 'format.rust.check', runnable: 'cargo', args: ['fmt',], },],
            refused: true,
          },
        ].map(function formatCase({ name, targets, refused, },) {
          return it({
            name,
            fn: async () => {
              const files = {
                'Cargo.toml': '[package]\nname = "a"\n',
                BUILD: buildFileOf(targets,),
              };
              const planted = inPackage(files,);
              expect(await refusedIn(planted,),).toEqual(refused ? [`no-format-check ${FOLDER}`,] : [],);
            },
          },);
        },),
        it({
          name: 'is asked when it is a sidecar, and not when it is a fixture, a test crate or a workspace manifest',
          fn: async () => {
            const crate = { 'Cargo.toml': '[package]\nname = "a"\n', };
            expect(await refusedIn({
              ...inPackage(crate, `${FOLDER}.bench`,),
              ...inPackage(crate, `${FOLDER}/tests/helper`,),
              ...inPackage(crate, 'package/test-fixture/shape',),
              ...inPackage({ 'Cargo.toml': '[workspace]\nmembers = []\n', }, 'package/demo/space',),
            },),).toEqual([`no-format-check ${FOLDER}.bench`,],);
          },
        },),
        it({
          name: 'is excused while somebody has it, and its entry is refused once it has the check',
          fn: async () => {
            const list = excusing({ [FOLDER]: { 'rust-format-check': 'held on a branch', }, },);
            const crate = { 'Cargo.toml': '[package]\nname = "a"\n', };
            expect(await refusedIn({ ...inPackage(crate,), ...list, },),).toEqual([],);
            expect(await refusedIn({
              ...inPackage({ ...crate, BUILD: buildFileOf([FORMAT_CHECK,],), },),
              ...list,
            },),).toEqual([`stale ${FOLDER} rust-format-check`,],);
          },
        },),
        it({
          name: 'is told which task file to copy and what to write in the list',
          fn: async () => {
            const { findings, } = await checkPackageTestKinds({
              tree: plantedTreeOf({
                files: {
                  ...inPackage({ 'Cargo.toml': '[package]\nname = "a"\n', },),
                  ...inPackage(
                    { 'Cargo.toml': '[package]\nname = "b"\n', BUILD: buildFileOf([FORMAT_CHECK,],), },
                    'package/demo/other',
                  ),
                },
              },),
            },);
            const message = findings.map(function wordsOf(finding,): string {
              return messageOf(finding,);
            },)
              .join('\n',);
            for (const part of [
              'no format.rust.check target',
              'One to copy from: package/demo/other/BUILD',
              `"${FOLDER}": { "rust-format-check": "<who has it>" }`,
            ]) expect(message,).toContain(part,);
          },
        },),
      ],
    },),

    //endregion Format checks of crates

    //region Rust tests compiled for release

    describe({
      name: 'Rust tests compiled for release',
      children: [
        ...[
          {
            name: 'is refused in a task that runs the tests',
            target: { name: 'test', runnable: 'cargo', args: ['nextest', 'run', '--release',], },
            refused: true,
          },
          {
            name: 'is refused in a task that packs the tests for another machine',
            target: { name: 'test.archive', runnable: 'cargo', args: ['nextest', 'archive', '--release',], },
            refused: true,
          },
          {
            name: 'passes with the quick profile',
            target: { name: 'test', runnable: 'cargo', args: ['nextest', 'run',], },
            refused: false,
          },
          {
            name: 'passes in a task that only builds the program',
            target: { name: 'build', runnable: 'cargo', args: ['build', '--release',], },
            refused: false,
          },
          {
            name: 'passes in a task whose name says that it measures speed',
            target: { name: 'test.link-timing', runnable: 'cargo', args: ['nextest', 'run', '--release',], },
            refused: false,
          },
          {
            name: 'is refused when a speed word is only a part of another word',
            target: { name: 'test.speedometer', runnable: 'cargo', args: ['nextest', 'run', '--release',], },
            refused: true,
          },
        ].map(function releaseCase({ name, target, refused, },) {
          return it({
            name,
            fn: async () => {
              const { findings, } = await checkPackageTestKinds({
                tree: plantedTreeOf({ files: inPackage({ BUILD: buildFileOf([target,],), },), },),
              },);
              expect(findings.map(lineOf,)
                .filter(function isAboutRelease(line,): boolean {
                  return line.startsWith('rust-tests-for-release',);
                },),).toEqual(refused ? [`rust-tests-for-release ${FOLDER} ${target.name}`,] : [],);
            },
          },);
        },),
        it({
          name: 'is refused in a program the package starts, and not in its test',
          fn: async () => {
            const program = "spawnSync('cargo', ['nextest', 'run', '--release'])\n";
            const { findings, } = await checkPackageTestKinds({
              tree: plantedTreeOf({
                files: inPackage({
                  'bin/test-suite.ts': program,
                  'bin/test-suite.unit.test.ts': program,
                  'bin/measure-speed.ts': program,
                },),
              },),
            },);
            expect(findings.map(lineOf,)
              .filter(function isAboutRelease(line,): boolean {
                return line.startsWith('rust-tests-for-release',);
              },),).toEqual([`rust-tests-for-release ${FOLDER} bin/test-suite.ts`,],);
          },
        },),
        it({
          name: 'is excused for the one task an entry names, which is refused once the task is quick',
          fn: async () => {
            const list = excusing({ [FOLDER]: { 'rust-tests-for-release': { 'test.window': 'starts the release build', }, }, },);
            const release = ['nextest', 'run', '--release',];
            const linesFor = async function linesFor(windowArguments: readonly string[],): Promise<readonly string[]> {
              const { findings, } = await checkPackageTestKinds({
                tree: plantedTreeOf({
                  files: {
                    ...inPackage({
                      BUILD: buildFileOf([
                        { name: 'test.window', runnable: 'cargo', args: windowArguments, },
                        { name: 'test', runnable: 'cargo', args: release, },
                      ],),
                    },),
                    ...list,
                  },
                },),
              },);
              return findings.map(lineOf,)
                .filter(function isAboutRelease(line,): boolean {
                  return line.includes('rust-tests-for-release',);
                },);
            };
            expect(await linesFor(release,),).toEqual([`rust-tests-for-release ${FOLDER} test`,],);
            expect(await linesFor(['nextest', 'run',],),).toEqual([
              `rust-tests-for-release ${FOLDER} test`,
              `stale ${FOLDER} rust-tests-for-release test.window`,
            ],);
          },
        },),
        it({
          name: 'is told what to remove, how to make slow tests quicker and what to write in the list',
          fn: async () => {
            const message = messageOf({ problem: 'rust-tests-for-release', folder: FOLDER, place: 'test', },);
            for (const part of [
              'Remove --release there',
              '[profile.test]',
              'timing',
              `"${FOLDER}": { "rust-tests-for-release": { "test": "<why>" } }`,
            ]) expect(message,).toContain(part,);
          },
        },),
      ],
    },),

    //endregion Rust tests compiled for release

    //region Rust tests no push check runs

    describe({
      name: 'Rust tests no push check runs',
      children: [
        it({
          name: 'names a crate whose Rust tests no push check runs',
          fn: async () => {
            /**
             The crate that holds tests and no task a push check runs.
             */
            const planted = inPackage({
              'Cargo.toml': '[package]\nname = "a"\n',
              BUILD: buildFileOf([
                { name: 'rust.test', runnable: 'cargo', args: ['nextest', 'run',], },
                FORMAT_CHECK,
              ],),
              'src/lib.rs': '#[cfg(test)]\nmod tests { #[test] fn a() {} }\n',
            },);
            expect(await refusedIn(planted,),).toEqual([`no-run-rust-tests ${FOLDER}`,],);
          },
        },),
        it({
          name: 'does not name one whose tests a task of another name runs',
          fn: async () => {
            expect(await refusedIn({
              ...inPackage({
                'Cargo.toml': '[package]\nname = "a"\n',
                BUILD: buildFileOf([
                  { name: 'rust.test', runnable: 'cargo', args: ['nextest', 'run',], },
                  FORMAT_CHECK,
                ],),
                'src/lib.rs': '#[cfg(test)]\nmod tests { #[test] fn a() {} }\n',
              },),
              '.github/workflows/planted.yml': workflowOf(['//package/demo/thing:rust.test',],),
            },),).toEqual([],);
          },
        }),
        it({
          name: 'does not name one whose test target of another name the Rust tests job runs',
          fn: async () => {
            /**
             The crate whose `test.unit` target runs Cargo.
             */
            const planted = inPackage({
              'Cargo.toml': '[package]\nname = "a"\n',
              BUILD: buildFileOf([
                { name: 'test.unit', runnable: 'cargo', args: ['nextest', 'run',], },
                FORMAT_CHECK,
              ],),
              'src/lib.rs': '#[cfg(test)]\nmod tests { #[test] fn a() {} }\n',
            },);
            expect(await refusedIn(planted,),).toEqual([],);
          },
        }),
        it({
          name: 'does not count a task that only depends on another crate\'s tests',
          fn: async () => {
            expect(await refusedIn({
              ...inPackage({
                'Cargo.toml': '[package]\nname = "a"\n',
                BUILD: buildFileOf([
                  {
                    name: 'test',
                    runnable: 'node',
                    args: ['-e', '',],
                    after: ['//package/demo/other:test',],
                  },
                  { name: 'rust.test', runnable: 'cargo', args: ['nextest', 'run',], },
                  FORMAT_CHECK,
                ],),
                'src/lib.rs': '#[cfg(test)]\nmod tests { #[test] fn a() {} }\n',
              },),
              ...inPackage({
                'Cargo.toml': '[package]\nname = "b"\n',
                BUILD: buildFileOf([
                  { name: 'test', runnable: 'cargo', args: ['nextest', 'run',], },
                  FORMAT_CHECK,
                ],),
                'src/lib.rs': '#[cfg(test)]\nmod tests { #[test] fn b() {} }\n',
              }, 'package/demo/other',),
            },),).toEqual([`no-run-rust-tests ${FOLDER}`,],);
          },
        }),
        it({
          name: 'does not name one whose tests a script task runs',
          fn: async () => {
            expect(await refusedIn({
              ...inPackage({
                'Cargo.toml': '[package]\nname = "a"\n',
                BUILD: buildFileOf([
                  { name: 'rust.test', runnable: 'cargo', args: ['nextest', 'run',], },
                  { name: 'test.push-check', runnable: 'node', args: ['bin/test-suite.ts',], },
                  FORMAT_CHECK,
                ],),
                'bin/test-suite.ts': "spawn('cargo', ['nextest', 'run']);\n",
                'src/lib.rs': '#[cfg(test)]\nmod tests { #[test] fn a() {} }\n',
              },),
              '.github/workflows/planted.yml': workflowOf(['//package/demo/thing:test.push-check',],),
            },),).toEqual([],);
          },
        }),
        it({
          name: 'does not name one with an entry and its reason, and names an entry without need',
          fn: async () => {
            const excusedCrate = {
              ...inPackage({
                'Cargo.toml': '[package]\nname = "a"\n',
                BUILD: buildFileOf([
                  { name: 'rust.test', runnable: 'cargo', args: ['nextest', 'run',], },
                  FORMAT_CHECK,
                ],),
                'src/lib.rs': '#[cfg(test)]\nmod tests { #[test] fn a() {} }\n',
              },),
              ...excusing({ [FOLDER]: { 'rust-tests-not-run': 'another session brings them in on a branch', }, },),
            };
            expect(await refusedIn(excusedCrate,),).toEqual([],);
            expect(await refusedIn({
              ...inPackage({
                'Cargo.toml': '[package]\nname = "a"\n',
                BUILD: buildFileOf([
                  { name: 'test', runnable: 'cargo', args: ['nextest', 'run',], },
                  FORMAT_CHECK,
                ],),
                'src/lib.rs': '#[cfg(test)]\nmod tests { #[test] fn a() {} }\n',
              },),
              ...excusing({ [FOLDER]: { 'rust-tests-not-run': 'another session brings them in on a branch', }, },),
            },),).toEqual([`stale ${FOLDER} rust-tests-not-run`,],);
          },
        }),
      ],
    },),

    //endregion Rust tests no push check runs

    //region Another system's Clippy

    describe({
      name: 'an entry that leaves a crate\'s code for another system unlinted',
      children: [
        {
          name: 'stands while the crate has code for that system and no Clippy target of its own for it',
          source: '#[cfg(target_os = "macos")]\nfn a() {}\n',
          targets: [],
          kind: 'rust-macos-clippy',
          refused: false,
        },
        {
          name: 'is refused once the crate has no such code',
          source: '#[cfg(unix)]\nfn a() {}\n',
          targets: [],
          kind: 'rust-macos-clippy',
          refused: true,
        },
        {
          name: 'is refused when the crate has code for the other system only',
          source: '#[cfg(target_os = "macos")]\nfn a() {}\n',
          targets: [],
          kind: 'rust-windows-clippy',
          refused: true,
        },
        {
          name: 'is refused once the crate declares its own Clippy target for that system',
          source: '#[cfg(windows)]\nfn a() {}\n',
          targets: [{ name: 'lint.clippy.windows', runnable: 'cargo', args: ['clippy', '--target', 'x86_64-pc-windows-gnu',], },],
          kind: 'rust-windows-clippy',
          refused: true,
        },
      ].map(function staleCase({ name, source, targets, kind, refused, },) {
        return it({
          name,
          fn: async () => {
            const planted = {
              ...inPackage({
                'Cargo.toml': '[package]\nname = "a"\n',
                BUILD: buildFileOf([FORMAT_CHECK, ...targets,],),
                'src/lib.rs': source,
              },),
              ...excusing({ [FOLDER]: { 'own-tests': 'a planted crate', [kind]: 'a planted reason', }, },),
            };
            expect(await refusedIn(planted,),).toEqual(refused ? [`stale ${FOLDER} ${kind}`,] : [],);
          },
        },);
      },),
    },),

    //endregion Another system's Clippy

    //region Excuses

    describe({
      name: 'an entry of the list',
      children: [
        it({
          name: 'excuses the gap it names, a reason or a branch, command by command',
          fn: async () => {
            expect(await refusedIn({
              ...testedPackage({ 'package.json': '{"name":"a","bin":{"one":"src/one.ts"}}', },),
              ...excusing({
                [FOLDER]: { 'starts-the-command': { one: { closingBranch: 'test/adds-it', }, }, },
              },),
            },),).toEqual([],);
          },
        },),
        it({
          name: 'is refused once the gap is closed, and once the package or command is gone',
          fn: async () => {
            expect(await refusedIn({
              ...testedPackage(),
              ...excusing({
                [FOLDER]: { 'own-tests': 'none yet', 'starts-the-command': { gone: 'why', }, },
                'package/demo/gone': { 'own-tests': 'why', },
              },),
            },),).toEqual([
              'stale package/demo/gone own-tests',
              `stale ${FOLDER} own-tests`,
              `stale ${FOLDER} starts-the-command gone`,
            ],);
          },
        },),
        it({
          name: 'covers unrun files by pattern, and is refused once none is left unrun',
          fn: async () => {
            const list = excusing({ [FOLDER]: { 'unrun-test-files': { 'bin/**': 'run by hand', }, }, },);
            expect(await refusedIn({ ...testedPackage({ 'bin/a.test.ts': 'export {};', },), ...list, },),).toEqual([],);
            expect(await refusedIn({ ...testedPackage(), ...list, },),)
              .toEqual([`stale ${FOLDER} unrun-test-files bin/**`,],);
          },
        },),
        it({
          name: 'without a reason is refused and excuses nothing',
          fn: async () => {
            const refused = await refusedIn({
              ...inPackage({ 'package.json': '{"name":"a"}', 'src/index.ts': 'export {};', },),
              ...excusing({ [FOLDER]: { 'own-tests': '', }, },),
            },);
            expect(refused,).toHaveLength(2,);
            expect(refused[0],).toBe(`missing ${FOLDER} own-tests`,);
            expect(refused[1],).toContain('unit_test_exempt_packages.json',);
          },
        },),
      ],
    },),

    //endregion Excuses

    //region Speed tests

    describe({
      name: 'a speed test',
      children: [
        it({
          name: 'is refused without a shared helper or an entry, and the message names each helper and where to read',
          fn: async () => {
            expect(await refusedIn(testedPackage(), { coverSpeed: false, },),)
              .toEqual([`missing ${FOLDER} speed-test`,],);
            const { findings, } = await checkPackageTestKinds({
              tree: plantedTreeOf({ files: testedPackage(), },),
            },);
            const missing = findings.find(finding => (finding.problem === 'missing') && (finding.kind === 'speed-test'));
            expect(missing,).toBeDefined();
            if ((missing === undefined) || (missing.problem !== 'missing')) return;
            const message = messageOf(missing,);
            for (const part of [
              'expectDiskWorkOfRunWithin',
              'expectWithinTimesOfControl',
              'expectAnswerWithinTimesOfDoingNothing',
              'expectExtensionWithinTimesOfAnEmptyOne',
              'expectToolListWithinTimesOfAnEmptyServer',
              'expectLinearTimeGrowth',
              'monochromatic-speed-comparison-in-turns',
              'assertTimeGrowsWithInputSize',
              'liveHeapBytes',
              'package/monorepo-task/core-exec/README.md',
              '"The package test kinds check"',
              '"The list of speed-test entries"',
              'speed_test_entries.json',
            ]) expect(message,).toContain(part,);
          },
        },),
        it({
          name: 'is not asked of a folder that holds a README alone, which says where its package went',
          fn: async () => {
            expect(await refusedIn(inPackage({ 'README.md': '# Moved\n', },), { coverSpeed: false, },),)
              .toEqual([],);
          },
        },),
        it({
          name: 'does not count a file named for speed without a helper',
          fn: async () => {
            expect(await refusedIn(testedPackage({
              'src/index.speed.unit.test.ts': 'export const namedForSpeed = 1;\n',
            },), { coverSpeed: false, },),).toEqual([`missing ${FOLDER} speed-test`,],);
          },
        },),
        it({
          name: 'does not count a helper named only in a comment',
          fn: async () => {
            expect(await refusedIn(testedPackage({
              'src/index.unit.test.ts': "// expectLinearTimeGrowth\nexport const one = 1;\n",
            },), { coverSpeed: false, },),).toEqual([`missing ${FOLDER} speed-test`,],);
          },
        },),
        it({
          name: 'counts a TypeScript test that calls a helper',
          fn: async () => {
            expect(await refusedIn(testedPackage({
              'src/index.unit.test.ts':
                "import { expectLinearTimeGrowth } from '@monochromatic-dev/test-harness-core-expect';\nexpectLinearTimeGrowth();\n",
            },), { coverSpeed: false, },),).toEqual([],);
          },
        },),
        it({
          name: 'counts a Rust test that names a growth or turns helper',
          fn: async () => {
            expect(await refusedIn(inPackage({
              'Cargo.toml': '[package]\nname = "a"\n',
              BUILD: buildFileOf([
                { name: 'test', runnable: 'cargo', args: ['nextest', 'run',], },
                FORMAT_CHECK,
              ],),
              'src/lib.rs': '',
              'tests/growth.rs':
                '#[test]\nfn growth() { let _ = monochromatic_time_growth_with_input_size::measure(); }\n',
            },), { coverSpeed: false, },),).toEqual([],);
            expect(await refusedIn(inPackage({
              'Cargo.toml': '[package]\nname = "a"\n',
              BUILD: buildFileOf([
                { name: 'test', runnable: 'cargo', args: ['nextest', 'run',], },
                FORMAT_CHECK,
              ],),
              'src/lib.rs': '',
              'tests/turns.rs':
                '#[test]\nfn turns() { let _ = monochromatic_speed_comparison_in_turns::compare_two_programs(); }\n',
            },), { coverSpeed: false, },),).toEqual([],);
          },
        },),
        it({
          name: 'counts a Rust test that names the helper source by path string',
          fn: async () => {
            expect(await refusedIn(inPackage({
              'Cargo.toml': '[package]\nname = "a"\n',
              BUILD: buildFileOf([
                { name: 'test', runnable: 'cargo', args: ['nextest', 'run',], },
                FORMAT_CHECK,
              ],),
              'src/lib.rs': '',
              'tests/growth.rs':
                '#[path = "../../../time-growth-with-input-size/core-rust/src/lib.rs"]\nmod growth;\n#[test]\nfn a() {}\n',
            },), { coverSpeed: false, },),).toEqual([],);
          },
        },),
        it({
          name: 'counts a Kotlin test that uses a cost helper',
          fn: async () => {
            expect(await refusedIn(inPackage({
              'build.gradle.kts': '',
              BUILD: buildFileOf([
                { name: 'test', runnable: 'sh', args: ['-c', './gradlew :app:testDebugUnitTest',], },
              ],),
              'app/src/main/kotlin/A.kt': 'class A',
              'app/src/test/kotlin/ATest.kt': 'val bytes = liveHeapBytes()\n',
            },), { coverSpeed: false, },),).toEqual([],);
          },
        },),
        it({
          name: 'counts a Kotlin test that uses the growth helper',
          fn: async () => {
            expect(await refusedIn(inPackage({
              'build.gradle.kts': '',
              BUILD: buildFileOf([
                { name: 'test', runnable: 'sh', args: ['-c', './gradlew test',], },
              ],),
              'src/main/kotlin/A.kt': 'class A',
              'src/test/kotlin/ATest.kt': 'assertTimeGrowsWithInputSize()\n',
            },), { coverSpeed: false, },),).toEqual([],);
          },
        },),
        it({
          name: 'passes with an entry of any of the three kinds',
          fn: async () => {
            const refused = await Promise.all([
              { 'nothing-takes-time': 'nothing in it takes time', },
              { 'test-still-to-be-written': 'its speed test is not written yet', },
            ].map(async function refusedWith(entry,): Promise<readonly string[]> {
              return await refusedIn({
                ...testedPackage(),
                'speed_test_entries.json': JSON.stringify({ [FOLDER]: entry, },),
              }, { coverSpeed: false, },);
            },),);
            expect(refused,).toEqual([
              [],
              [],
            ],);
            expect(await refusedIn({
              ...testedPackage(),
              ...inPackage({
                'package.json': '{"name":"@monochromatic-dev/demo-cover"}',
                BUILD: buildFileOf([UNIT_TESTS,],),
                'src/index.ts': 'export const one = 1;\n',
                'src/index.unit.test.ts': 'expectLinearTimeGrowth();\n',
              }, 'package/demo/cover',),
              'speed_test_entries.json': JSON.stringify({
                [FOLDER]: {
                  'covered-by': { package: 'package/demo/cover', reason: 'its cost is the caller\'s', },
                },
              },),
            }, { coverSpeed: false, },),).toEqual([],);
          },
        },),
        it({
          name: 'passes with an entry that names the benchmark sidecar of the crate itself',
          fn: async () => {
            const cargoTasks = buildFileOf([
              { name: 'test', runnable: 'cargo', args: ['nextest', 'run',], },
              FORMAT_CHECK,
            ],);
            const covered = (benchTest: string,) => ({
              ...inPackage({
                'Cargo.toml': '[package]\nname = "a"\n',
                BUILD: cargoTasks,
                'src/lib.rs': '',
                'tests/one.rs': '#[test]\nfn one() { assert_eq!(1, 1); }\n',
              },),
              ...inPackage({
                'Cargo.toml': '[package]\nname = "a-bench"\n',
                BUILD: cargoTasks,
                'src/lib.rs': '',
                'tests/turns.rs': benchTest,
              }, `${FOLDER}.bench`,),
              'speed_test_entries.json': JSON.stringify({
                [FOLDER]: {
                  'covered-by': { package: `${FOLDER}.bench`, reason: 'its speed tests stand there', },
                },
              },),
            });
            expect(await refusedIn(
              covered('#[test]\nfn turns() { let _ = monochromatic_speed_comparison_in_turns::compare_two_programs(); }\n',),
              { coverSpeed: false, },
            ),).toEqual([],);
            expect(await refusedIn(
              covered('#[test]\nfn turns() { assert_eq!(1, 1); }\n',),
              { coverSpeed: false, },
            ),).toEqual([
              `covering-without-speed-test ${FOLDER} ${FOLDER}.bench`,
              `missing ${FOLDER} speed-test`,
            ],);
          },
        },),
        it({
          name: 'refuses an entry for a package that has a speed test',
          fn: async () => {
            expect(await refusedIn({
              ...testedPackage({
                'src/index.unit.test.ts': 'expectLinearTimeGrowth();\n',
              },),
              'speed_test_entries.json': JSON.stringify({
                [FOLDER]: { 'nothing-takes-time': 'nothing', },
              },),
            }, { coverSpeed: false, },),).toEqual([`speed-test-stale ${FOLDER} nothing-takes-time`,],);
          },
        },),
        it({
          name: 'refuses an entry naming a covering package without a speed test, or one that is gone',
          fn: async () => {
            expect(await refusedIn({
              ...testedPackage(),
              ...inPackage({
                'package.json': '{"name":"@monochromatic-dev/demo-cover"}',
                BUILD: buildFileOf([UNIT_TESTS,],),
                'src/index.ts': 'export const one = 1;\n',
                'src/index.unit.test.ts': 'export {};\n',
              }, 'package/demo/cover',),
              'speed_test_entries.json': JSON.stringify({
                [FOLDER]: {
                  'covered-by': { package: 'package/demo/cover', reason: 'its cost is the caller\'s', },
                },
                'package/demo/cover': { 'test-still-to-be-written': 'not yet', },
              },),
            }, { coverSpeed: false, },),).toEqual([
              `covering-without-speed-test ${FOLDER} package/demo/cover`,
              `missing ${FOLDER} speed-test`,
            ],);
            expect(await refusedIn({
              ...testedPackage(),
              'speed_test_entries.json': JSON.stringify({
                [FOLDER]: {
                  'covered-by': { package: 'package/demo/gone', reason: 'its cost is the caller\'s', },
                },
              },),
            }, { coverSpeed: false, },),).toEqual([
              `covering-without-speed-test ${FOLDER} package/demo/gone`,
              `missing ${FOLDER} speed-test`,
            ],);
          },
        },),
        it({
          name: 'refuses an entry for a package that is gone',
          fn: async () => {
            expect(await refusedIn({
              ...testedPackage(),
              'speed_test_entries.json': JSON.stringify({
                [FOLDER]: { 'nothing-takes-time': 'nothing', },
                'package/demo/gone': { 'nothing-takes-time': 'nothing', },
              },),
            }, { coverSpeed: false, },),).toEqual([
              'speed-test-stale package/demo/gone nothing-takes-time',
            ],);
          },
        },),
        it({
          name: 'reads each entry kind and reports an entry it cannot understand',
          fn: async () => {
            expect(speedTestEntryListOf({ text: JSON.stringify({
              'package/a/b': {
                'covered-by': { package: 'package/c/d', reason: 'why', },
              },
              'package/a/e': { 'nothing-takes-time': 'why', },
              'package/a/f': { 'test-still-to-be-written': 'why', },
            },), },).problems,).toEqual([],);
            for (const [text, part] of [
              ['[]', 'not an object keyed by package folder',],
              ['{"package/a/b":"why"}', 'not an object keyed by kind',],
              ['{"package/a/b":{}}', 'exactly one of',],
              ['{"package/a/b":{"nothing-takes-time":"why","other":"why"}}', 'exactly one of',],
              ['{"package/a/b":{"nothing-takes-time":""}}', 'reason in words',],
              ['{"package/a/b":{"covered-by":"why"}}', 'covered-by entry is',],
              ['{"package/a/b":{"covered-by":{"package":"","reason":"why"}}}', 'names a package and a reason',],
            ] as const) {
              const read = speedTestEntryListOf({ text, },);
              expect(read.entries,).toEqual([],);
              expect(read.problems[0]?.detail,).toContain(part,);
            }
          },
        },),
        it({
          name: 'reads Kotlin identifiers while skipping comments, strings and backtick identifiers',
          fn: async () => {
            expect(kotlinFactsOf({
              sourceText:
                '// liveHeapBytes\n/* /* allocatedBytes */ */\nval s = "liveHeapClasses"\nval r = """liveHeapBytes"""\nval `liveHeapBytes` = 1\nval real = liveHeapBytes()\n',
            },).identifiers.has('liveHeapBytes',),).toBe(true,);
            expect(kotlinFactsOf({
              sourceText: 'val s = "liveHeapBytes"\n// allocatedBytes\n/* liveHeapClasses */\n',
            },).identifiers.has('liveHeapBytes',),).toBe(false,);
          },
        },),
      ],
    },),

    //region Messages

    describe({
      name: messageOf.name,
      children: [
        it({
          name: 'names a crate whose Rust tests no push check runs, and both ways out',
          fn: async () => {
            const { findings, } = await checkPackageTestKinds({
              tree: plantedTreeOf({
                files: inPackage({
                  'Cargo.toml': '[package]\nname = "a"\n',
                  BUILD: buildFileOf([
                    { name: 'rust.test', runnable: 'cargo', args: ['nextest', 'run',], },
                    FORMAT_CHECK,
                  ],),
                  'src/lib.rs': '#[cfg(test)]\nmod tests { #[test] fn a() {} }\n',
                },),
              },),
            },);
            /**
             The finding for the crate's Rust tests.
             */
            const finding = findings.find(function isRustTests(candidate,): boolean {
              return candidate.problem === 'no-run-rust-tests';
            },);
            expect(finding,).toBeDefined();
            if (finding === undefined) return;
            /**
             Its message.
             */
            const message = messageOf(finding,);
            for (const part of [
              FOLDER,
              'no push check runs a task that tests them',
              '"rust-tests-not-run"',
              'unit_test_exempt_packages.json',
            ]) expect(message,).toContain(part,);
          },
        },),
        it({
          name: 'names the package, the missing kind, a package to copy from and both ways out',
          fn: async () => {
            const { findings, } = await checkPackageTestKinds({
              tree: plantedTreeOf({
                files: {
                  ...testedPackage({
                    'package.json': '{"name":"a","bin":{"tool":"src/tool.ts"}}',
                    'src/index.unit.test.ts': "import { spawn } from 'node:child_process';\nspawn('node', ['src/tool.ts']);\n",
                  },),
                  ...inPackage({ 'package.json': '{"name":"b","bin":{"other":"src/other.ts"}}', }, 'package/demo/other',),
                },
              },),
            },);
            const message = findings.map(function wordsOf(finding,): string {
              return messageOf(finding,);
            },)
              .join('\n',);
            for (const part of [
              'package/demo/other',
              'no test starts the command (VB1): other',
              `One to copy from: ${FOLDER}/src/index.unit.test.ts`,
              'Write a test',
              '"package/demo/other": { "starts-the-command": { "other": "<why>" } }',
            ]) expect(message,).toContain(part,);
          },
        },),
      ],
    },),

    //endregion Messages
  ],
},);
