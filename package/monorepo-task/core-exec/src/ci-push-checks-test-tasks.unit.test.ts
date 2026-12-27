/**
 Which targets are test tasks, which of them the package tests job runs, what the check of test tasks refuses on planted
 checkouts, and when Pants is asked to read the `BUILD` files.

 @module
 */

import {
  describe,
  expect,
  it,
} from '@monochromatic-dev/test-harness-core/ts';

import {
  addressesNamedIn,
  cargoCheckCoveredByClippy,
  checkTestTasks,
  isLintOrInspectTaskName,
  isListedTestTask,
  isPackageJobTaskName,
  isReadByPantsList,
  isTestTaskName,
  isWorthLooking,
  lintAndInspectTaskNamesOf,
  lintTasksClippyCovers,
  lintTasksGradleCompileCovers,
  lintTasksOxlintWrapperCovers,
  oxlintTaskNamesOf,
  plantedTreeOf,
  type ProgramStarter,
  reportPantsReadsBuildFiles,
  reportTestTasks,
  runsRust,
  testTaskMessageOf,
  testTaskNamesOf,
  type TestTaskFinding,
  type TestTasksNoJobRuns,
} from '../dist/final/node/package-test-kinds-testing.mjs';
import {
  packageTasksOf,
  targetsIn,
  testedPackagesOf,
} from '../dist/final/node/ci-push-checks-package-testing.mjs';

//region Planting

/**
 One target of a planted task file.
 */
type Planted = {
  readonly name: string;
  readonly runnable?: string;
  readonly args?: readonly string[];
  readonly after?: readonly string[];
  readonly programs?: readonly string[];
  readonly kind?: string;
};

/**
 A task file with the targets given.

 @param targets - each target

 @returns the file's text

 @example
 ```ts
 buildFileOf([{ name: 'test.unit' }]);
 ```
 */
function buildFileOf(targets: readonly Planted[],): string {
  return targets.map(function asTarget({
    name,
    runnable = 'node',
    args = ['src/check.ts',],
    after = [],
    programs = [],
    kind = 'adhoc_tool',
  }: Planted,): string {
    return `${kind}(
    name="${name}",
    runnable="//:${runnable}",
    args=${JSON.stringify(args,)},
    execution_dependencies=${JSON.stringify(after,)},${programs.length === 0
  ? ''
  : `\n    runnable_dependencies=${JSON.stringify(programs,)},`}
)
`;
  },)
    .join('\n',);
}

/**
 A wrapper: a target whose own script is empty.

 @param name - its name

 @param after - what it runs after

 @returns the target

 @example
 ```ts
 wrapperOf('test', [':test.unit']);
 ```
 */
function wrapperOf(
  name: string,
  after: readonly string[],
): Planted {
  return {
    name,
    args: ['-e', '',],
    after,
  };
}

/**
 A workflow that runs the tasks named, one step each.

 @param addresses - each task as a workflow writes it

 @returns the workflow's text

 @example
 ```ts
 workflowOf(['//package/a/b:test:unit']);
 ```
 */
function workflowOf(addresses: readonly string[],): string {
  return addresses.map(function step(address: string,): string {
    return `      - run: pants --no-pantsd export-codegen "${address}"\n`;
  },)
    .join('',);
}

/**
 The findings of one planted checkout, as words.

 @param files - the planted files by path

 @param groups - the planted list

 @param programs - the planted tasks a job runs as a program

 @returns each finding's problem and task

 @example
 ```ts
 await foundIn({ files: {} });
 ```
 */
async function foundIn({
  files,
  groups = [],
  programs = [],
}: {
  readonly files: Readonly<Record<string, string>>;
  readonly groups?: readonly TestTasksNoJobRuns[];
  readonly programs?: readonly {
    readonly task: string;
    readonly file: string;
    readonly text: string;
  }[];
},): Promise<readonly string[]> {
  /**
   What the check found.
   */
  const result = await checkTestTasks({
    tree: plantedTreeOf({ files, },),
    groups,
    programs,
    coveredElsewhere: [],
  },);
  return result.findings
    .map(function wordsOf(finding: TestTaskFinding,): string {
      return `${finding.problem} ${finding.task}`;
    },);
}

/**
 A package with a unit test and a second test task, both of which the package tests job runs.
 */
const ONE_PACKAGE: Readonly<Record<string, string>> = {
  'package/demo/one/BUILD': buildFileOf([
    { name: 'test.unit', },
    { name: 'test.scripts', },
  ],),
};

//endregion Planting

//region A program stand-in

/**
 What a stand-in for Git and Pants answers, and what it was asked.
 */
function standIn({
  changed = '',
  gitStatus = 0,
  listed = '//:a\n',
  pantsStatus = 0,
}: {
  readonly changed?: string;
  readonly gitStatus?: number;
  readonly listed?: string;
  readonly pantsStatus?: number;
},): {
  readonly run: ProgramStarter;
  readonly asked: string[];
} {
  /**
   Each program it was asked to run.
   */
  const asked: string[] = [];
  return {
    asked,
    run: async function answer({
      file,
      args,
    },) {
      asked.push([file, ...args,].join(' ',),);
      return file === 'git'
        ? {
          status: gitStatus,
          stdout: changed,
          stderr: '',
        }
        : {
          status: pantsStatus,
          stdout: listed,
          stderr: '',
        };
    },
  };
}

//endregion A program stand-in

await describe({
  name: '',
  // The growth case is timed, so no other case runs beside it.
  concurrency: 1,
  children: [
    describe({
      name: isTestTaskName.name,
      children: [
        ...[
          'test',
          'test.unit',
          'check.files',
          'verify.extension',
          'native.test.host',
          'native.mutation',
          'fuzz.coverage',
          'smoke',
          'e2e.zfs-slot-state',
          'conformance.regenerate',
          'chromapm.lock.check',
        ].map(function says(name: string,) {
          return it({
            name: `takes ${name} for a test task`,
            fn: async () => {
              expect(isTestTaskName(name,),).toBe(true,);
            },
          },);
        },),
        ...[
          'build',
          'lint.types.check',
          'format.rust.check',
          'watch.test.unit',
          'inspect.tarballs',
          'bench.cache',
          'audit.weight',
          'buildAndTest',
          '_test_step_0',
          'desktop-file-validate',
          'mutation-test',
        ].map(function saysNot(name: string,) {
          return it({
            name: `takes ${name} for none`,
            fn: async () => {
              expect(isTestTaskName(name,),).toBe(false,);
            },
          },);
        },),
      ],
    },),
    describe({
      name: isLintOrInspectTaskName.name,
      children: [
        ...[
          'lint',
          'lint.types',
          'lint.clippy.windows',
          'lint.slint',
          'inspect.bundle',
          'inspect.no-software-renderer',
        ].map(function says(name: string,) {
          return it({
            name: `takes ${name} for a lint task or inspection`,
            fn: async () => {
              expect(isLintOrInspectTaskName(name,),).toBe(true,);
            },
          },);
        },),
        ...[
          'lint.oxlint.fix',
          'lint-fixture',
          'lint-fixture-readonly',
          'format.rust.check',
          'test.unit',
          'desktop-file-validate',
          '_lint_step_0',
        ].map(function saysNot(name: string,) {
          return it({
            name: `takes ${name} for none`,
            fn: async () => {
              expect(isLintOrInspectTaskName(name,),).toBe(false,);
            },
          },);
        },),
      ],
    },),
    describe({
      name: lintAndInspectTaskNamesOf.name,
      children: [
        it({
          name: 'leaves out fixers, fixtures, test tasks and a composite lint whose own body is empty',
          fn: async () => {
            const targets = targetsIn(buildFileOf([
              { name: 'lint.types', },
              { name: 'lint.oxlint.fix', },
              { name: 'lint-fixture', },
              { name: 'inspect.bundle', },
              { name: 'test.unit', },
              wrapperOf('lint', [':_lint_step_0',],),
              { name: '_lint_step_0', },
            ],),);
            expect(lintAndInspectTaskNamesOf({ targets, },),).toStrictEqual([
              'inspect.bundle',
              'lint.types',
            ],);
          },
        },),
        it({
          name: 'takes a composite lint whose own body does work',
          fn: async () => {
            const targets = targetsIn(buildFileOf([
              {
                name: 'lint',
                runnable: 'cargo',
              },
            ],),);
            expect(lintAndInspectTaskNamesOf({ targets, },),).toStrictEqual(['lint',],);
          },
        },),
      ],
    },),
    describe({
      name: oxlintTaskNamesOf.name,
      children: [
        it({
          name: 'finds every lint task whose own body runs the Oxlint wrapper, and none that only checks TypeScript',
          fn: async () => {
            const targets = targetsIn(buildFileOf([
              {
                name: 'lint.oxlint',
                args: ['--input-type=module-typescript', '-e', "runWorkspaceNode('package/monorepo-task/core-exec', 'oxlint-wrapper', [])",],
              },
              {
                name: 'lint.scope',
                args: ['--input-type=module-typescript', '-e', "runWorkspaceNode('package/monorepo-task/core-exec', 'oxlint-wrapper', ['src/a.ts'])",],
              },
              {
                name: 'lint.types',
                args: ['--input-type=module-typescript', '-e', "runWorkspaceNode('package/monorepo-task/core-exec', 'tsrs-filter', ['--build'])",],
              },
            ],),);
            expect(oxlintTaskNamesOf({ targets, },),).toStrictEqual(['lint.oxlint', 'lint.scope',],);
          },
        },),
      ],
    },),
    describe({
      name: testTaskNamesOf.name,
      children: [
        it({
          name: 'leaves out a wrapper with an empty body, and takes one whose steps of its own file do the work',
          fn: async () => {
            const targets = targetsIn(buildFileOf([
              { name: 'test.unit', },
              wrapperOf('test', [':test.unit',],),
              wrapperOf('test.all', [':_test.all_step_0',],),
              { name: '_test.all_step_0', },
              wrapperOf('test.none', [':_test.none_step_0',],),
              wrapperOf('_test.none_step_0', [':test.unit',],),
            ],),);
            expect(testTaskNamesOf({ targets, },),).toStrictEqual([
              'test.all',
              'test.unit',
            ],);
          },
        },),
        it({
          name: 'takes no files target for a task, and takes a shell command that runs',
          fn: async () => {
            const targets = targetsIn(`files(name="test.sources", sources=["**"])
run_shell_command(
    name="test.sweep",
    command="exec node sweep.ts",
)
`,);
            expect(testTaskNamesOf({ targets, },),).toStrictEqual(['test.sweep',],);
          },
        },),
      ],
    },),
    describe({
      name: runsRust.name,
      children: [
        it({
          name: 'finds Cargo in a task and in a step of it, and none in a Node task',
          fn: async () => {
            const targets = targetsIn(buildFileOf([
              {
                name: 'test.debug',
                runnable: 'cargo',
              },
              wrapperOf('test.all', [':_test.all_step_0',],),
              {
                name: '_test.all_step_0',
                runnable: 'cargo-shadow',
              },
              { name: 'test.bin', },
            ],),);
            expect(['test.debug', 'test.all', 'test.bin',].map(function rust(name: string,): boolean {
              return runsRust({
                targets,
                name,
              },);
            },),).toStrictEqual([true, true, false,],);
          },
        },),
      ],
    },),
    describe({
      name: packageTasksOf.name,
      children: [
        it({
          name: 'runs every test, check and verify task beside the unit tests, and none that is Rust\'s, the list\'s, another check\'s, the whole suite or beyond a push',
          fn: async () => {
            const targets = targetsIn(buildFileOf([
              { name: 'test.unit', },
              { name: 'test.scripts', },
              { name: 'check.generated', },
              { name: 'verify.extension', },
              { name: 'test.listed', },
              { name: 'test.elsewhere', },
              {
                name: 'test.debug',
                runnable: 'cargo',
              },
              { name: 'test.mutation', },
              { name: 'fuzz', },
              wrapperOf('test', [':_test_step_0',],),
              { name: '_test_step_0', },
              { name: 'inspect.bundle', },
            ],),);
            const tasks = packageTasksOf({
              folder: 'package/demo/one',
              targets,
              leftOutAddresses: new Set(['//package/demo/one:test.elsewhere',],),
              isListed: function listed(address: string,): boolean {
                return address === '//package/demo/one:test.listed';
              },
            },);
            expect(tasks.testTasks,).toStrictEqual([
              '//package/demo/one:check:generated',
              '//package/demo/one:test:scripts',
              '//package/demo/one:verify:extension',
            ],);
            expect(tasks.leftOut,).toBe(true,);
          },
        },),
        it({
          name: 'leaves what a crate\'s test task runs to the Rust tests job, which runs that task',
          fn: async () => {
            const targets = targetsIn(buildFileOf([
              wrapperOf('test', [':_test_step_1',],),
              {
                name: '_test_step_1',
                after: [':_test_step_0', ':test.tooling',],
              },
              {
                name: '_test_step_0',
                runnable: 'cargo',
              },
              { name: 'test.tooling', },
              { name: 'test.scripts', },
            ],),);
            const tasks = packageTasksOf({
              folder: 'package/demo/one',
              targets,
              leftOutAddresses: new Set(),
              isListed: function listed(): boolean {
                return false;
              },
            },);
            expect(tasks.testTasks,).toStrictEqual(['//package/demo/one:test:scripts',],);
          },
        },),
        it({
          name: 'runs an other Node-only lint task beside the tests and leaves Cargo, Oxlint, the repository linter, container and already-run lint tasks out',
          fn: async () => {
            const targets = targetsIn(buildFileOf([
              { name: 'test.unit', },
              { name: 'lint.cover', },
              {
                name: 'lint.rust',
                runnable: 'cargo',
                args: ['check',],
              },
              {
                name: 'lint.oxlint',
                args: ['--input-type=module-typescript', '-e', "runWorkspaceNode('package/monorepo-task/core-exec', 'oxlint-wrapper', [])",],
              },
              {
                name: 'lint.repository',
                args: ['--input-type=module-typescript', '-e', "runWorkspaceNode('package/monorepo-task/core-exec', 'lint-monochromatic-lint', [])",],
              },
              { name: 'lint.container', },
              {
                name: 'lint.after-test',
                after: [':test.unit',],
              },
            ],),);
            const tasks = packageTasksOf({
              folder: 'package/demo/one',
              targets,
              leftOutAddresses: new Set(),
              isListed: function listed(): boolean {
                return false;
              },
            },);
            expect(tasks.lintTasks,).toStrictEqual(['//package/demo/one:lint:cover',],);
          },
        },),
        it({
          name: 'runs a package lint task whose bodies all run a tool its runner needs',
          fn: async () => {
            const targets = targetsIn(buildFileOf([
              { name: 'test.unit', },
              {
                name: 'lint.tofu',
                runnable: 'tofu',
                args: ['validate',],
              },
            ],),);
            const withoutTool = packageTasksOf({
              folder: 'package/demo/one',
              targets,
              leftOutAddresses: new Set(),
              isListed: function listed(): boolean {
                return false;
              },
            },);
            expect(withoutTool.lintTasks,).toStrictEqual([],);
            const withTool = packageTasksOf({
              folder: 'package/demo/one',
              targets,
              leftOutAddresses: new Set(),
              isListed: function listed(): boolean {
                return false;
              },
              tools: ['tofu',],
            },);
            expect(withTool.lintTasks,).toStrictEqual(['//package/demo/one:lint:tofu',],);
          },
        },),
        it({
          name: 'leaves a window test to the run of its own that follows the unit tests',
          fn: async () => {
            const tasks = packageTasksOf({
              folder: 'package/demo/one',
              targets: targetsIn(buildFileOf([
                { name: 'test.unit', },
                { name: 'test.wayland', },
              ],),),
              leftOutAddresses: new Set(),
              isListed: function listed(): boolean {
                return false;
              },
            },);
            expect(tasks.windowTestTask,).toBe('//package/demo/one:test:wayland',);
            expect(tasks.testTasks,).toStrictEqual([],);
          },
        },),
        ...['test.mutation', 'test.e2e', 'fuzz', 'smoke', 'conformance.regenerate',].map(function beyond(name: string,) {
          return it({
            name: `leaves a new ${name} to be listed or given a job`,
            fn: async () => {
              expect(isPackageJobTaskName(name,),).toBe(false,);
            },
          },);
        },),
      ],
    },),
    describe({
      name: addressesNamedIn.name,
      children: [
        it({
          name: 'reads quoted words and lines of a list of tasks, and no comment',
          fn: async () => {
            /**
             A comment, a quoted word and a line of a list of tasks.
             */
            const workflow = [
              '# pants export-codegen //package/demo/one:test:scripts',
              '        run: pants export-codegen "//package/demo/one:test:unit"',
              '          TASKS: |',
              '            //package/demo/two:fuzz -- --budget 3000',
            ].join('\n',);
            expect(addressesNamedIn(workflow,),).toStrictEqual([
              '//package/demo/one:test.unit',
              '//package/demo/two:fuzz',
            ],);
          },
        },),
      ],
    },),
    describe({
      name: checkTestTasks.name,
      children: [
        it({
          name: 'passes a package whose test tasks the package tests job runs',
          fn: async () => {
            expect(await foundIn({ files: ONE_PACKAGE, },),).toStrictEqual([],);
          },
        },),
        ...[
          {
            why: 'a mutation campaign no list names',
            build: [{ name: 'test.mutation', },],
            task: '//package/demo/one:test.mutation',
          },
          {
            why: 'a Cargo task beside the crate\'s test',
            build: [{
              name: 'test.scale',
              runnable: 'cargo',
            },],
            task: '//package/demo/one:test.scale',
          },
          {
            why: 'a lint task whose body is not Node\'s',
            build: [{
              name: 'lint.style',
              runnable: 'slint-viewer',
            },],
            task: '//package/demo/one:lint.style',
          },
          {
            why: 'an inspection',
            build: [{ name: 'inspect.bundle', },],
            task: '//package/demo/one:inspect.bundle',
          },
        ].map(function refuses({
          why,
          build,
          task,
        },) {
          return it({
            name: `refuses a new, unlisted task no job runs: ${why}`,
            fn: async () => {
              expect(await foundIn({ files: { 'package/demo/one/BUILD': buildFileOf(build,), }, },),)
                .toStrictEqual([`no-job-runs-it ${task}`,],);
            },
          },);
        },),
        it({
          name: 'refuses a new root task no workflow names, and accepts it once a workflow does',
          fn: async () => {
            const build = buildFileOf([{ name: 'check.files', },],);
            expect(await foundIn({ files: { BUILD: build, }, },),).toStrictEqual(['no-job-runs-it //:check.files',],);
            expect(await foundIn({
              files: {
                BUILD: build,
                '.github/workflows/checks.yml': workflowOf(['//:check:files',],),
              },
            },),).toStrictEqual([],);
          },
        },),
        it({
          name: 'counts a crate\'s test and window test the Rust tests job runs, and both Playwright tasks of the browser tests job',
          fn: async () => {
            expect(await foundIn({
              files: {
                BUILD: buildFileOf([
                  { name: 'test.browser', },
                  { name: 'test.e2e', },
                ],),
                'package/demo/crate/BUILD': buildFileOf([
                  {
                    name: 'test',
                    runnable: 'cargo',
                  },
                  { name: 'test.wayland', },
                ],),
                'package/demo/crate/Cargo.toml': '[package]\n',
              },
            },),).toStrictEqual([],);
          },
        },),
        it({
          name: 'counts a crate\'s type check that Clippy of the same crate covers as run, and no other lint task beside it',
          fn: async () => {
            expect(await foundIn({
              files: {
                'package/demo/crate/BUILD': buildFileOf([
                  {
                    name: 'lint.clippy',
                    runnable: 'cargo',
                    args: ['clippy', '--all-targets',],
                  },
                  wrapperOf(
                    'lint.types',
                    [':_lint.types_step_0',],
                  ),
                  {
                    name: '_lint.types_step_0',
                    runnable: 'cargo',
                    args: ['check',],
                  },
                  {
                    name: 'lint.crate',
                    runnable: 'pants',
                    args: ['--no-pantsd', 'export-codegen', '//package/demo/crate:lint.types',],
                  },
                  {
                    name: 'lint.fuzzing',
                    runnable: 'cargo',
                    args: ['build', '--features', 'fuzzing',],
                  },
                  {
                    name: 'lint.layout',
                    runnable: 'dprint',
                  },
                ],),
                'package/demo/crate/Cargo.toml': '[package]\n',
              },
            },),).toStrictEqual([
              'no-job-runs-it //package/demo/crate:lint.fuzzing',
              'no-job-runs-it //package/demo/crate:lint.layout',
            ],);
          },
        },),
        it({
          name: 'counts an unlisted inspection of a crate as run by the Rust tests job',
          fn: async () => {
            expect(await foundIn({
              files: {
                'package/demo/crate/BUILD': buildFileOf([
                  {
                    name: 'test',
                    runnable: 'cargo',
                  },
                  { name: 'inspect.check', },
                ],),
                'package/demo/crate/Cargo.toml': '[package]\n',
              },
            },),).toStrictEqual([],);
          },
        },),
        it({
          name: 'leaves a listed crate inspection out of the Rust tests job, so the list and the job agree',
          fn: async () => {
            expect(await foundIn({
              files: {
                'package/demo/crate/BUILD': buildFileOf([
                  {
                    name: 'test',
                    runnable: 'cargo',
                  },
                  { name: 'inspect.check', },
                ],),
                'package/demo/crate/Cargo.toml': '[package]\n',
              },
              groups: [{
                reason: 'needs a device',
                tasks: ['//package/demo/crate:inspect.check',],
              },],
            },),).toStrictEqual([],);
          },
        },),
        it({
          name: 'runs a crate\'s slint lint task and its Cargo check whose features host Clippy does not compile',
          fn: async () => {
            expect(await foundIn({
              files: {
                'package/demo/crate/BUILD': buildFileOf([
                  {
                    name: 'lint.clippy',
                    runnable: 'cargo',
                    args: ['clippy', '--all-targets',],
                  },
                  {
                    name: 'lint.fuzzing',
                    runnable: 'cargo',
                    args: ['check', '--features', 'fuzzing',],
                  },
                  {
                    name: 'lint.slint',
                    runnable: 'slint-viewer',
                    args: ['--check', 'ui/app.slint',],
                  },
                ],),
                'package/demo/crate/Cargo.toml': '[package]\n',
              },
            },),).toStrictEqual([],);
            expect(cargoCheckCoveredByClippy({
              checkArgs: ['check', '--features', 'fuzzing',],
              clippyCommands: [['clippy', '--all-targets',],],
            },),).toBe(false,);
            expect(cargoCheckCoveredByClippy({
              checkArgs: ['check', '--features', 'fuzzing',],
              clippyCommands: [['clippy', '--all-targets', '--all-features',],],
            },),).toBe(true,);
          },
        },),
        it({
          name: 'counts a sidecar compile check covered only when every sibling crate\'s Clippy runs',
          fn: async () => {
            const subjectBuild = buildFileOf([
              {
                name: 'lint.clippy',
                runnable: 'cargo',
                args: ['clippy', '--all-targets',],
              },
              {
                name: 'lint.sidecar-compiles',
                runnable: 'cargo',
                args: ['run', '--bin', 'check_sidecar_builds', '--',],
              },
            ],);
            const siblingBuild = buildFileOf([{
              name: 'lint.types',
              runnable: 'cargo',
              args: ['clippy', '--all-targets',],
            },],);
            const targetsByFolder: ReadonlyMap<string, ReturnType<typeof targetsIn>> = new Map([
              ['package/demo/cli', targetsIn(subjectBuild,),],
              ['package/demo/cli.fuzz', targetsIn(siblingBuild,),],
            ],);
            const cargoFolders = new Set(targetsByFolder.keys(),);
            const withClippy = new Set([
              '//package/demo/cli:lint.clippy',
              '//package/demo/cli.fuzz:lint.types',
            ],);
            expect(lintTasksClippyCovers({
              crates: ['package/demo/cli',],
              targetsOf: function targetsOf(folder: string,) {
                return targetsByFolder.get(folder,) ?? new Map();
              },
              run: withClippy,
              cargoFolders,
            },).has('//package/demo/cli:lint.sidecar-compiles',),).toBe(true,);
            expect(lintTasksClippyCovers({
              crates: ['package/demo/cli',],
              targetsOf: function targetsOf(folder: string,) {
                return targetsByFolder.get(folder,) ?? new Map();
              },
              run: new Set(['//package/demo/cli:lint.clippy',],),
              cargoFolders,
            },).has('//package/demo/cli:lint.sidecar-compiles',),).toBe(false,);
          },
        }),
        it({
          name: 'counts a package\'s Oxlint wrapper lint task covered by its whole-package Oxlint task',
          fn: async () => {
            const wrapperScript = "runWorkspaceNode('p', 'oxlint-wrapper', [])";
            const targets = targetsIn(buildFileOf([
              {
                name: 'lint.oxlint',
                args: ['--input-type=module-typescript', '-e', wrapperScript,],
              },
              {
                name: 'lint.scope',
                args: ['--input-type=module-typescript', '-e', wrapperScript,],
              },
            ],),);
            expect(lintTasksOxlintWrapperCovers({
              folders: ['package/demo/tool',],
              targetsOf: function targetsOf() {
                return targets;
              },
              run: new Set(['//package/demo/tool:lint.oxlint',],),
            },).has('//package/demo/tool:lint.scope',),).toBe(true,);
            expect(lintTasksOxlintWrapperCovers({
              folders: ['package/demo/tool',],
              targetsOf: function targetsOf() {
                return targets;
              },
              run: new Set<string>(),
            },).has('//package/demo/tool:lint.scope',),).toBe(false,);
          },
        }),
        it({
          name: 'counts a package lint task whose only work is Gradle compilation that its running test covers, once its started lint task runs',
          fn: async () => {
            /**
             The Kotlin linter package's three targets.
             */
            const targets = targetsIn(buildFileOf([
              {
                name: 'lint',
                runnable: 'sh',
                args: ['-c', './gradlew compileKotlin compileTestKotlin --no-daemon --console=plain',],
                after: [':lint.detekt',],
              },
              {
                name: 'lint.detekt',
                runnable: 'sh',
                args: ['-c', './gradlew detektCheck --no-daemon --console=plain',],
              },
              {
                name: 'test',
                runnable: 'sh',
                args: ['-c', './gradlew test --no-daemon --console=plain',],
                after: [':lint.detekt',],
              },
            ],),);
            expect(lintTasksGradleCompileCovers({
              folders: ['package/demo/kotlin',],
              targetsOf: function targetsOf() {
                return targets;
              },
              run: new Set([
                '//package/demo/kotlin:test',
                '//package/demo/kotlin:lint.detekt',
              ],),
            },).has('//package/demo/kotlin:lint',),).toBe(true,);
            expect(lintTasksGradleCompileCovers({
              folders: ['package/demo/kotlin',],
              targetsOf: function targetsOf() {
                return targets;
              },
              run: new Set(['//package/demo/kotlin:test',],),
            },).has('//package/demo/kotlin:lint',),).toBe(false,);
            expect(lintTasksGradleCompileCovers({
              folders: ['package/demo/kotlin',],
              targetsOf: function targetsOf() {
                return targets;
              },
              run: new Set(['//package/demo/kotlin:lint.detekt',],),
            },).has('//package/demo/kotlin:lint',),).toBe(false,);
            /**
             The same lint task in a package whose test does not run Gradle.
             */
            const withoutGradleTest = targetsIn(buildFileOf([
              {
                name: 'lint',
                runnable: 'sh',
                args: ['-c', './gradlew compileKotlin --no-daemon --console=plain',],
                after: [':lint.detekt',],
              },
              {
                name: 'lint.detekt',
                runnable: 'sh',
                args: ['-c', './gradlew detektCheck --no-daemon --console=plain',],
              },
              { name: 'test', },
            ],),);
            expect(lintTasksGradleCompileCovers({
              folders: ['package/demo/kotlin',],
              targetsOf: function targetsOf() {
                return withoutGradleTest;
              },
              run: new Set([
                '//package/demo/kotlin:test',
                '//package/demo/kotlin:lint.detekt',
              ],),
            },).has('//package/demo/kotlin:lint',),).toBe(false,);
          },
        }),
        it({
          name: 'counts a package lint task compiled through Gradle as run when its test and started lint task a job runs',
          fn: async () => {
            expect(await foundIn({
              files: {
                'package/demo/kotlin/BUILD': buildFileOf([
                  {
                    name: 'lint',
                    runnable: 'sh',
                    args: ['-c', './gradlew compileKotlin compileTestKotlin --no-daemon --console=plain',],
                    after: [':lint.detekt',],
                  },
                  {
                    name: 'lint.detekt',
                    runnable: 'sh',
                    args: ['-c', './gradlew detektCheck --no-daemon --console=plain',],
                  },
                  {
                    name: 'test',
                    runnable: 'sh',
                    args: ['-c', './gradlew test --no-daemon --console=plain',],
                    after: [':lint.detekt',],
                  },
                ],),
                '.github/workflows/checks.yml': workflowOf(['//package/demo/kotlin:test',],),
              },
            },),).toStrictEqual([],);
          },
        }),
        it({
          name: 'refuses a listed task that a workflow runs',
          fn: async () => {
            expect(await foundIn({
              files: {
                'package/demo/one/BUILD': buildFileOf([{ name: 'test.mutation', },],),
                '.github/workflows/checks.yml': workflowOf(['//package/demo/one:test:mutation',],),
              },
              groups: [{
                reason: 'too slow',
                tasks: ['//package/*/*:test.mutation*',],
              },],
            },),).toStrictEqual(['listed-and-run //package/demo/one:test.mutation',],);
          },
        },),
        it({
          name: 'refuses a listed task that runs because a task a workflow names runs after it',
          fn: async () => {
            expect(await foundIn({
              files: {
                'package/demo/one/BUILD': buildFileOf([
                  { name: 'test.mutation', },
                  {
                    name: 'test.all',
                    after: [':test.mutation',],
                  },
                ],),
                '.github/workflows/checks.yml': workflowOf(['//package/demo/one:test:all',],),
              },
              groups: [{
                reason: 'too slow',
                tasks: ['//package/demo/one:test.mutation',],
              },],
            },),).toStrictEqual(['listed-and-run //package/demo/one:test.mutation',],);
          },
        },),
        it({
          name: 'refuses a member that names no test task any more',
          fn: async () => {
            expect(await foundIn({
              files: ONE_PACKAGE,
              groups: [{
                reason: 'gone',
                tasks: ['//package/demo/one:test.removed',],
              },],
            },),).toStrictEqual(['listed-and-gone //package/demo/one:test.removed',],);
          },
        },),
        it({
          name: 'leaves a listed package task out of the job, so the list and the job agree',
          fn: async () => {
            expect(await foundIn({
              files: ONE_PACKAGE,
              groups: [{
                reason: 'needs a device',
                tasks: ['//package/demo/one:test.scripts',],
              },],
            },),).toStrictEqual([],);
          },
        },),
        it({
          name: 'skips a composite lint whose own body is empty and counts its run member, so it is not reported',
          fn: async () => {
            expect(await foundIn({
              files: {
                'package/demo/one/BUILD': buildFileOf([
                  { name: 'lint.oxlint', },
                  wrapperOf('lint', [':_lint_step_0',],),
                  { name: '_lint_step_0', },
                ],),
              },
            },),).toStrictEqual([],);
          },
        },),
        it({
          name: 'counts a Node-only lint task as run by the package tests job and reports a Cargo lint task as unrun',
          fn: async () => {
            expect(await foundIn({
              files: {
                'package/demo/one/BUILD': buildFileOf([
                  { name: 'test.unit', },
                  { name: 'lint.cover', },
                  {
                    name: 'lint.rust',
                    runnable: 'cargo',
                    args: ['check',],
                  },
                ],),
              },
            },),).toStrictEqual(['no-job-runs-it //package/demo/one:lint.rust',],);
          },
        },),
        it({
          name: 'counts a task the container tests job runs as run, by its name or by its declared Podman need',
          fn: async () => {
            const result = await checkTestTasks({
              tree: plantedTreeOf({
                files: {
                  'package/demo/one/BUILD': buildFileOf([
                    { name: 'test.container', },
                    { name: 'test.wrap', programs: ['//:podman',], },
                  ],),
                },
              },),
              groups: [],
              programs: [],
              coveredElsewhere: [],
            },);
            expect(result.run,).toBe(2,);
            expect(result.findings,).toStrictEqual([],);
          },
        },),
        it({
          name: 'leaves a task the container tests job runs out of the package tests job',
          fn: async () => {
            const testable = testedPackagesOf({
              buildFiles: new Map([[
                'package/demo/one',
                buildFileOf([
                  { name: 'test.unit', },
                  { name: 'test.container', },
                  { name: 'test.scripts', },
                ],),
              ],],),
              tsconfigTexts: new Map(),
              rootBuildText: '',
              otherChecksTasks: [],
              exemptions: [],
            },);
            expect(testable.tested
              .get('package/demo/one',)
              ?.testTasks,).toStrictEqual(['//package/demo/one:test:scripts',],);
          },
        },),
        it({
          name: 'refuses a container task the list names, since a job runs it',
          fn: async () => {
            expect(await foundIn({
              files: {
                'package/demo/one/BUILD': buildFileOf([
                  { name: 'test.unit', },
                  { name: 'test.container', },
                ],),
              },
              groups: [{
                reason: 'needs a container',
                tasks: ['//package/demo/one:test.container',],
              },],
            },),).toStrictEqual(['listed-and-run //package/demo/one:test.container',],);
          },
        },),
        it({
          name: 'takes a task whose program a job starts, and refuses the entry when the program is no longer started',
          fn: async () => {
            const programs = [{
              task: '//package/demo/one:test.sweep',
              file: '.github/workflows/publish.yml',
              text: 'sweep.ts',
            },];
            const files = {
              'package/demo/one/BUILD': buildFileOf([{ name: 'test.sweep', },],),
              '.github/workflows/publish.yml': '      - run: node sweep.ts\n',
            };
            expect(await foundIn({
              files,
              programs,
            },),).toStrictEqual([],);
            expect(await foundIn({
              files: {
                ...files,
                '.github/workflows/publish.yml': '      - run: node other.ts\n',
              },
              programs,
            },),).toStrictEqual(['listed-and-gone //package/demo/one:test.sweep',],);
          },
        },),
        it({
          name: 'takes time that grows with the number of packages, not with its square',
          timeout: 120_000,
          fn: async () => {
            /**
             How long the check takes over a checkout of this many packages.
             */
            async function millisecondsOver(packages: number,): Promise<number> {
              /**
               The planted checkout.
               */
              const tree = plantedTreeOf({
                files: Object.fromEntries(Array.from(
                  { length: packages, },
                  function plantedPackage(
                    _unused: unknown,
                    at: number,
                  ) {
                    return [
                      `package/demo/p${String(at,)}/BUILD`,
                      ONE_PACKAGE['package/demo/one/BUILD'] ?? '',
                    ] as const;
                  },
                ),),
              },);
              /**
               The quickest of a few runs, so one pause of the computer does not decide.
               */
              const times: number[] = [];
              for (let run = 0; run < 3; run += 1) {
                const startedAt = performance.now();
                // oxlint-disable-next-line eslint/no-await-in-loop -- each run is timed alone.
                await checkTestTasks({
                  tree,
                  coveredElsewhere: [],
                },);
                times.push(performance.now() - startedAt,);
              }
              return Math.min(...times,);
            }
            const small = await millisecondsOver(200,);
            const large = await millisecondsOver(800,);
            // Four times the input: three times that again allows for noise, and a squared reader would take sixteen.
            expect(large,).toBeLessThan(small * 12,);
          },
        },),
      ],
    },),
    describe({
      name: testTaskMessageOf.name,
      children: [
        it({
          name: 'names the task and the list, and for a listed one the entry\'s reason',
          fn: async () => {
            expect(testTaskMessageOf({
              problem: 'no-job-runs-it',
              task: '//package/demo/one:test.mutation',
              entry: '',
            },),).toContain('//package/demo/one:test.mutation: no job of any workflow runs this task',);
            expect(testTaskMessageOf({
              problem: 'listed-and-run',
              task: '//a:test',
              entry: 'needs a device',
            },),).toContain('(needs a device). Take it out of that entry.',);
            expect(testTaskMessageOf({
              problem: 'listed-and-gone',
              task: '//a:test',
              entry: 'needs a device',
            },),).toContain('names no task, or its program is gone',);
          },
        },),
      ],
    },),
    describe({
      name: reportTestTasks.name,
      children: [
        it({
          name: 'does not judge a checkout without the list, such as another test\'s planted one',
          fn: async () => {
            expect(await reportTestTasks({ tree: plantedTreeOf({ files: { BUILD: buildFileOf([{ name: 'check.x', },],), }, },), },),)
              .toBe(false,);
          },
        },),
      ],
    },),
    describe({
      name: isListedTestTask.name,
      children: [
        it({
          name: 'names by folder and by name, and by the program a job starts',
          fn: async () => {
            const groups = [{
              reason: 'needs a compositor',
              tasks: [
                '//package/*/*:test.wayland',
                '//package/a/b:test.{one,two.three}',
                '//package/a/b:inspect.bundle',
              ],
              needs: { '//package/a/b:inspect.bundle': 'slint-viewer', },
            },];
            const programs = [{
              task: '//package/a/b:test.sweep',
              file: 'w.yml',
              text: 'sweep',
            },];
            expect([
              '//package/x/y:test.wayland',
              '//package/a/b:test.two.three',
              '//package/a/b:test.sweep',
              '//package/a/b:inspect.bundle',
              '//package/a/b/c:test.wayland',
              '//package/a/b:test.four',
            ].map(function listed(address: string,): boolean {
              return isListedTestTask({
                address,
                groups,
                programs,
              },);
            },),).toStrictEqual([true, true, true, true, false, false,],);
          },
        },),
      ],
    },),
    describe({
      name: reportPantsReadsBuildFiles.name,
      children: [
        ...['BUILD', 'package/a/b/BUILD', 'package/a/b/BUILD.extra', 'pants.toml',].map(function read(path: string,) {
          return it({
            name: `asks after a change of ${path}`,
            fn: async () => {
              expect(isReadByPantsList(path,),).toBe(true,);
              const { run, asked, } = standIn({ changed: `${path}\0`, },);
              expect(await isWorthLooking({
                since: 'abc',
                cwd: '.',
                run,
              },),).toBe(true,);
              expect(asked,).toStrictEqual(['git diff --name-only --no-renames -z abc HEAD --',],);
            },
          },);
        },),
        it({
          name: 'does not ask Pants when the range changed neither a BUILD file nor pants.toml',
          fn: async () => {
            const { run, asked, } = standIn({ changed: 'package/a/b/src/build.ts\0BUILDING.md\0', },);
            expect(await reportPantsReadsBuildFiles({
              since: 'abc',
              cwd: '.',
              run,
            },),).toBe(false,);
            expect(asked.length,).toBe(1,);
          },
        },),
        it({
          name: 'asks Pants without reading Git for the whole tree and for no range, and accepts a listing',
          fn: async () => {
            for (const since of ['whole-tree', '',]) {
              const { run, asked, } = standIn({},);
              // oxlint-disable-next-line eslint/no-await-in-loop -- two cases of one claim.
              expect(await reportPantsReadsBuildFiles({
                since,
                cwd: '.',
                run,
              },),).toBe(false,);
              expect(asked,).toStrictEqual(['pants --no-pantsd --unmatched-build-file-globs=ignore list ::',],);
            }
          },
        },),
        it({
          name: 'asks when Git cannot list the range',
          fn: async () => {
            const { run, } = standIn({ gitStatus: 128, },);
            expect(await isWorthLooking({
              since: 'abc',
              cwd: '.',
              run,
            },),).toBe(true,);
          },
        },),
        ...[
          {
            why: 'ends with an error, as for an unterminated string in a BUILD file',
            answer: {
              pantsStatus: 1,
              listed: '',
            },
          },
          {
            why: 'lists no target',
            answer: {
              pantsStatus: 0,
              listed: '',
            },
          },
        ].map(function refused({
          why,
          answer,
        },) {
          return it({
            name: `refuses when Pants ${why}`,
            fn: async () => {
              const { run, } = standIn(answer,);
              expect(await reportPantsReadsBuildFiles({
                since: 'whole-tree',
                cwd: '.',
                run,
              },),).toBe(true,);
            },
          },);
        },),
      ],
    },),
  ],
},);
