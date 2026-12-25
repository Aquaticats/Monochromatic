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
  messageOf,
  plantedTreeOf,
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
  }[],
): string {
  return targets.map(function asTarget({ name, runnable, args, },): string {
    return `adhoc_tool(
    name="${name}",
    runnable="//:${runnable}",
    args=${JSON.stringify(args,)},
)
`;
  },).join('\n',);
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
  return `unreadable ${finding.detail}`;
}

/**
 Everything the check refuses in a planted tree, sorted.

 @param files - the tree

 @returns one line per finding
 */
async function refusedIn(files: Readonly<Record<string, string>>,): Promise<readonly string[]> {
  return (await checkPackageTestKinds({ tree: plantedTreeOf({ files, },), },)).findings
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

    //region Another system's Clippy

    describe({
      name: 'an entry that leaves a crate\'s code for another system unlinted',
      children: [
        ...[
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
      ],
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

    //region Messages

    describe({
      name: messageOf.name,
      children: [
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
