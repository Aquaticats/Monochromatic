import { execFile, } from 'node:child_process';
import { existsSync, } from 'node:fs';
import {
  cp,
  mkdir,
  mkdtempDisposable,
  readFile,
  realpath,
  writeFile,
} from 'node:fs/promises';
import {
  dirname,
  join,
  resolve,
} from 'node:path';
import { promisify, } from 'node:util';

import {
  describe,
  expect,
  it,
} from '@monochromatic-dev/test-harness-core/ts';
import { scratchRoot, } from '@monochromatic-dev/test-harness-core/ts/scratch-root.ts';

import { availableProcessors, } from '../dist/final/node/index.mjs';

//region The actual source entrypoint consumed by task-cli-setup

/**
 GitHub Actions invokes src/run.ts directly before repository artifacts exist.
 These consumer tests copy that source entry and its configuration into disposable repositories.
 Built library behavior is tested separately when an exported execution interface is available.
 */
const repositoryRoot = resolve(import.meta.dirname, '../../../..',);

/**
 The repository's own exemption list, copied into each fixture root so the task template reads the real declaration.
 */
const exemptionListText = await readFile(join(repositoryRoot, 'unit_test_exempt_packages.json',), 'utf8',);

/**
 The package path the repository's exemption list names.
 */
const LISTED_PACKAGE = 'package/pi-plugin/auto-mode';

/**
 The repository-root file holding the unit-test exemption list.
 */
const EXEMPTION_LIST_NAME = 'unit_test_exempt_packages.json';

/**
 Subprocess adapter for the consumer command.
 */
const promisifyExecFile: (original: typeof execFile) => typeof execFile.__promisify__ = promisify;

/** Subprocess completion retains Node's declared stdout, stderr and rejection contract. */
const executeFile = promisifyExecFile(execFile,);

/** Compares recorded JSON values by their textual identity. */
function compareText(left: unknown, right: unknown): number {
  return String(left).localeCompare(String(right));
}

/**
 Task definitions accepted by the disposable repository.
 */
type FixtureTasks = Readonly<Record<string, {
  readonly depends?: readonly string[];
  readonly extends?: string;
  readonly usage?: string;
  readonly run?: string | {
    readonly shell: string;
    readonly run: string;
  };
}>>;

/**
 Builds a terminal task that records its identity without running a real build.

 @param name - Identity whose execution the consumer observes.

 @returns Node task body writing one marker per execution.
 */
function marker(name: string,) {
  const encoded = JSON.stringify(name,);
  const line = JSON.stringify(`${encoded}\n`,);
  return {
    shell: 'node --input-type=module-typescript -e',
    run: `const { appendFileSync } = await import('node:fs');
if (!process.env.TASK_TEST_FIXTURE_ROOT) throw new Error('Missing fixture root');
appendFileSync(process.env.TASK_TEST_FIXTURE_ROOT + '/calls', ${line});`,
  };
}

/**
 Builds a unit test file that records its name as one JSONL event.

 @param name - Event name the test records.

 @returns Script source for the disposable package.
 */
function recordingTest(name: string,): string {
  const encoded = JSON.stringify(name,);
  const line = JSON.stringify(`${encoded}\n`,);
  return `import { appendFileSync } from 'node:fs';
if (!process.env.TASK_TEST_FIXTURE_ROOT) throw new Error('Missing fixture root');
appendFileSync(process.env.TASK_TEST_FIXTURE_ROOT + '/calls', ${line});
`;
}

/**
 Inputs one disposable task CLI invocation takes.
 */
type RecordedFixtureOptions = {
  readonly tasks: FixtureTasks;
  readonly target: string;
  readonly consumer?: 'source' | 'built';
  readonly argv?: readonly string[];
  readonly taskSource?: string;
  readonly rootTarget?: boolean;
  readonly packagePath?: string;
  readonly packageFiles?: Readonly<Record<string, string>>;
  readonly environment?: Readonly<Record<string, string>>;
};

/**
 Runs the configured source or built consumer against isolated task files.

 @param options - dependency graph, target, arguments and fixture package layout

 @returns exited identities and both output streams of the invocation
 */
async function runRecordedFixture(
  { tasks, target, consumer = 'source', argv = [], taskSource, rootTarget = false, packagePath = 'package/fixture/subject', packageFiles = {}, environment = {}, }: RecordedFixtureOptions,
): Promise<{ readonly events: readonly unknown[]; readonly output: string }> {
  await using directory = await mkdtempDisposable(join(scratchRoot(), 'task-graph-',),);
  const root = await realpath(directory.path,);
  const fixturePackage = join(root, packagePath,);
  const cliSource = join(root, 'package/monorepo-task/cli/src',);
  await mkdir(fixturePackage, { recursive: true, },);
  await cp(import.meta.dirname, cliSource, { recursive: true, },);
  await cp(join(repositoryRoot, 'task.ts',), join(root, 'task.ts',),);
  await writeFile(join(root, 'pnpm-workspace.yaml',), 'packages: ["package/*/*"]\n',);
  await writeFile(join(root, 'package.json',), '{"type":"module"}\n',);
  await writeFile(join(root, EXEMPTION_LIST_NAME,), exemptionListText,);
  await writeFile(join(root, 'calls',), '',);
  await writeFile(join(fixturePackage, 'package.json',), '{"name":"fixture-subject","type":"module"}\n',);
  const serialized = JSON.stringify(JSON.stringify(tasks,),);
  await writeFile(join(fixturePackage, 'task.ts',), taskSource ?? `export default JSON.parse(${serialized});\n`,);
  await Promise.all(Object.entries(packageFiles,)
    .map(async function writePackageFile([name, content,]: readonly [string, string,]) {
      await mkdir(dirname(join(fixturePackage, name,)), { recursive: true, },);
      await writeFile(join(fixturePackage, name,), content,);
    },),);
  const entry = consumer === 'source'
    ? join(cliSource, 'run.ts',)
    : join(repositoryRoot, 'package/monorepo-task/cli/dist/final/node/run.mjs',);
  if (consumer === 'built') {
    await writeFile(join(cliSource, 'run.ts',), "throw new Error('The built command delegated to the fixture source entry');\n",);
  }
  const result = await executeFile(process.execPath, [
    entry,
    rootTarget ? target : `//${packagePath}:${target}`,
    '--',
    ...argv,
  ], { cwd: root, env: { ...process.env, TASK_TEST_FIXTURE_ROOT: root, ...environment, }, },);
  const events = (await readFile(join(root, 'calls',), 'utf8',))
    .split('\n',)
    .filter((line) => line !== '',)
    .map((line,): unknown => JSON.parse(line,));
  return { events, output: `${result.stdout}\n${result.stderr}`, };
}

/**
 Runs the configured source consumer against isolated task files.

 @param options - dependency graph, target, arguments and fixture package layout

 @returns Identities actually executed by the task CLI.
 */
async function recordedExecutions(options: RecordedFixtureOptions,): Promise<readonly unknown[]> {
  return (await runRecordedFixture(options,)).events;
}

//endregion The actual source entrypoint consumed by task-cli-setup

//region Shared dependency regression cases

await describe({
  name: 'task CLI dependency graph',
  children: [
    ...(['source', 'built',] as const).flatMap(consumer => [
      it({
        name: `${consumer} executes a shared prerequisite once across sequential dependency branches`,
        fn: async () => {
          const tasks = {
            all: { depends: ['left', 'right',], },
            left: { depends: ['shared',], run: marker('left',), },
            right: { depends: ['shared',], run: marker('right',), },
            shared: { run: marker('shared',), },
          } satisfies FixtureTasks;
          const actual = await recordedExecutions({ tasks, target: 'all', consumer, },);
          const expected = Object.entries(tasks,).filter(([, task,]) => 'run' in task).map(([name,]) => name).toSorted(compareText,);
          expect(actual.toSorted(compareText,),).toEqual(expected,);
        },
      },),
      it({
        name: `${consumer} executes a shared prerequisite once across parallel template children`,
        fn: async () => {
          const tasks = {
            build: { extends: 'build', },
            'build:left': { depends: ['shared',], run: marker('build:left',), },
            'build:right': { depends: ['shared',], run: marker('build:right',), },
            shared: { run: marker('shared',), },
          } satisfies FixtureTasks;
          const actual = await recordedExecutions({ tasks, target: 'build', consumer, },);
          const expected = Object.entries(tasks,).filter(([, task,]) => 'run' in task).map(([name,]) => name).toSorted(compareText,);
          expect(actual.toSorted(compareText,),).toEqual(expected,);
        },
      },),
    ],),
    it({
      name: 'built command preserves literal arguments through a shell body',
      fn: async () => {
        const argv = ['space inside', "quote'inside", 'line\nbreak', '$(printf unused)', '../path', '--literal', 'path/with space', '',];
        const tasks = {
          capture: {
            run: `node --input-type=module -e 'import { appendFileSync } from "node:fs"; if (!process.env.TASK_TEST_FIXTURE_ROOT) throw new Error("Missing fixture root"); appendFileSync(process.env.TASK_TEST_FIXTURE_ROOT + "/calls", JSON.stringify(process.argv.slice(1)) + "\\n");' --`,
          },
        } satisfies FixtureTasks;
        const actual = await recordedExecutions({ tasks, target: 'capture', consumer: 'built', argv, },);
        expect(actual,).toEqual([argv,],);
      },
    },),
    ...(['source', 'built',] as const).map(consumer => it({
      name: `${consumer} passes paths, words with spaces and an empty word after -- to an inline Node body`,
      fn: async () => {
        const argv = ['path/with space', '', 'two words', 'a/b',];
        const tasks = {
          capture: {
            run: {
              shell: 'node --input-type=module-typescript -e',
              run: `const { appendFileSync } = await import('node:fs');
appendFileSync(process.env.TASK_TEST_FIXTURE_ROOT + '/calls', JSON.stringify(process.argv.slice(1)) + '\\n');`,
            },
          },
        } satisfies FixtureTasks;
        const actual = await recordedExecutions({ tasks, target: 'capture', consumer, argv, },);
        expect(actual,).toEqual([argv,],);
      },
    },),),
    it({
      name: 'built command provides function bodies with explicit cwd, environment and arguments',
      fn: async () => {
        const probe = 'literal environment value';
        const argv = ['argument with spaces',];
        const taskSource = String.raw`export default {
          capture: {
            dir: 'nested', env: { PROBE: ${JSON.stringify(probe,)} },
            run: async ({ cwd, env, argv }) => {
              const { appendFile, mkdir } = await import('node:fs/promises');
              const { existsSync } = await import('node:fs');
              const { join, relative } = await import('node:path');
              const root = process.env.TASK_TEST_FIXTURE_ROOT;
              if (!root || cwd !== join(root, 'package/fixture/subject/nested')) throw new Error('Unexpected fixture cwd');
              await mkdir(cwd, { recursive: true });
              await appendFile(join(root, 'calls'), JSON.stringify({
                bodyPath: relative(root, cwd), argv, probe: env.PROBE,
                rootUnchanged: process.cwd() === root && existsSync('pnpm-workspace.yaml')
              }) + '\n');
            }
          }
        };`;
        const actual = await recordedExecutions({ tasks: {}, target: 'capture', consumer: 'built', argv, taskSource, },);
        expect(actual,).toEqual([{
          bodyPath: join('package', 'fixture', 'subject', 'nested',), argv, probe, rootUnchanged: true,
        },],);
      },
    },),
    it({
      name: 'built command maps declared flags and positional arguments without losing passthrough words',
      fn: async () => {
        const usage = 'flag "--all" help="Include every item"\nflag "--output-path <path>"\narg "<file>"\narg "[args]" var=#true';
        const output = 'folder with spaces';
        const file = 'literal;$(false).txt';
        const rest = ["single'quote", '"double"', String.raw`\backslash`, '', 'line\nbreak',];
        const tasks = {
          capture: {
            usage,
            run: {
              shell: 'node --input-type=module-typescript -e',
              run: `const { appendFile } = await import('node:fs/promises');
await appendFile(process.env.TASK_TEST_FIXTURE_ROOT + '/calls', JSON.stringify({
  all: process.env.usage_all,
  output: process.env.usage_output_path,
  file: process.env.usage_file,
  args: parseUsageArgs(process.env.usage_args)
}) + '\\n');`,
            },
          },
        } satisfies FixtureTasks;
        const actual = await recordedExecutions({
          tasks, target: 'capture', consumer: 'built',
          argv: ['--all', '--output-path', output, file, '--', ...rest,],
        },);
        expect(actual,).toEqual([{ all: 'true', output, file, args: [file, ...rest,], },],);
      },
    },),
    ...[
      { usage: 'flag "--all"', argv: ['--unknown',], diagnostic: 'unknown option --unknown', },
      { usage: 'flag "--output <path>"', argv: ['--output',], diagnostic: 'needs <path>', },
      { usage: 'flag "--all"', argv: ['unexpected.txt',], diagnostic: 'unexpected positional arguments', },
    ].map(({ usage, argv, diagnostic, }) => it({
      name: `built command reports ${diagnostic}`,
      fn: async () => {
        let caught: unknown;
        try {
          await recordedExecutions({
            tasks: { capture: { usage, run: marker('must-not-run',), }, },
            target: 'capture', consumer: 'built', argv,
          },);
        }
        catch (error) {
          caught = error;
        }
        if ((!Error.isError(caught,)) || (!('stderr' in caught)))
          throw new Error('Expected task argument rejection',);
        expect(String(caught.stderr,),).toContain(diagnostic,);
      },
    },),),
    ...(['source', 'built',] as const).flatMap(consumer => [
      it({
        name: `${consumer} passes paths, words with spaces and an empty word through a shell body`,
        fn: async () => {
          const argv = ['path/with space', '', 'two words', 'a/b',];
          const tasks = {
            capture: {
              run: `node --input-type=module -e 'import { appendFileSync } from "node:fs"; if (!process.env.TASK_TEST_FIXTURE_ROOT) throw new Error("Missing fixture root"); appendFileSync(process.env.TASK_TEST_FIXTURE_ROOT + "/calls", JSON.stringify(process.argv.slice(1)) + "\\n");' --`,
            },
          } satisfies FixtureTasks;
          const actual = await recordedExecutions({ tasks, target: 'capture', consumer, argv, },);
          expect(actual,).toEqual([argv,],);
        },
      },),
      it({
        name: `${consumer} refuses a valued flag whose next word is another flag`,
        fn: async () => {
          const usage = 'flag "--output <path>"\nflag "--all"';
          let caught: unknown;
          try {
            await recordedExecutions({
              tasks: { capture: { usage, run: marker('must-not-run',), }, },
              target: 'capture', consumer, argv: ['--output', '--all',],
            },);
          }
          catch (error) {
            caught = error;
          }
          if ((!Error.isError(caught,)) || (!('stderr' in caught)))
            throw new Error('Expected task argument rejection',);
          expect(String(caught.stderr,),).toContain('option --output needs <path>',);
        },
      },),
      it({
        name: `${consumer} command hostEnv names only a clang resource directory that holds stdbool.h`,
        fn: async () => {
          const actual = await recordedExecutions({
            target: 'probe', consumer,
            tasks: {
              probe: {
                run: {
                  shell: 'node --input-type=module-typescript -e',
                  run: `const { appendFileSync } = await import('node:fs');
const environment = hostEnv();
appendFileSync(process.env.TASK_TEST_FIXTURE_ROOT + '/calls', JSON.stringify({ args: environment.BINDGEN_EXTRA_CLANG_ARGS }) + '\\n');`,
                },
              },
            },
          },);
          const [record,] = actual as readonly [{ readonly args?: string; },];
          if (record.args !== undefined) {
            const prefix = '-resource-dir=';
            expect(record.args.startsWith(prefix,),).toBe(true,);
            const resourceDir = record.args.slice(prefix.length,);
            expect(resourceDir,).not.toBe('',);
            const stdboolHeader = join(resourceDir, 'include', 'stdbool.h',);
            expect(existsSync(stdboolHeader,),).toBe(true,);
          }
        },
      },),
      it({
        name: `${consumer} bounds template child fanout to the processors the cgroup allows`,
        fn: async () => {
          const extraChildren = 1;
          const taskSource = `const { appendFileSync } = await import('node:fs');
const { join } = await import('node:path');
const { availableProcessors } = await import(process.getBuiltinModule('node:url').pathToFileURL(join(process.env.TASK_TEST_FIXTURE_ROOT, 'package', 'monorepo-task', 'cli', 'src', 'processor-allowance.ts')).href);
const limit = await availableProcessors();
const childCount = limit + ${extraChildren};
let active = 0;
let peak = 0;
const child = async () => {
  active += 1;
  peak = Math.max(peak, active);
  await new Promise((resolve) => { setTimeout(resolve, 20); });
  active -= 1;
};
const children = Object.fromEntries(Array.from({ length: childCount }, (_, index) => ['fan:' + (index + 1), { run: child }]));
export default {
  umbrella: {
    run: async ({ runChildren }) => {
      await runChildren('fan');
      appendFileSync(process.env.TASK_TEST_FIXTURE_ROOT + '/calls', JSON.stringify({ peak, limit, childCount }) + '\\n');
    },
  },
  ...children,
};`;
          const actual = await recordedExecutions({ tasks: {}, target: 'umbrella', consumer, taskSource, },);
          const [record,] = actual as readonly [{ readonly peak: number; readonly limit: number; readonly childCount: number; },];
          expect(record.childCount,).toBe(record.limit + extraChildren,);
          expect(record.peak,).toBeLessThanOrEqual(record.limit,);
        },
      },),
      ...[{
        label: 'which',
        which: '#!/bin/sh\necho "which probe refused: $1" >&2\nexit 1\n',
        pkgConfig: '#!/bin/sh\nexit 0\n',
        probe: 'which cargo',
        reason: 'which probe refused: cargo',
      }, {
        label: 'pkg-config',
        which: '#!/bin/sh\nexit 0\n',
        pkgConfig: '#!/bin/sh\necho "pkg-config probe refused" >&2\nexit 1\n',
        probe: 'pkg-config --exists',
        reason: 'pkg-config probe refused',
      },].map(({ label, which, pkgConfig, probe, reason, }) => it({
        name: `${consumer} reports the reason a host probe failed for ${label}`,
        fn: async () => {
          await using directory = await mkdtempDisposable(join(scratchRoot(), 'task-host-probe-',),);
          const bin = join(directory.path, 'bin',);
          await mkdir(bin, { recursive: true, },);
          await writeFile(join(bin, 'which',), which, { mode: 0o755, },);
          await writeFile(join(bin, 'pkg-config',), pkgConfig, { mode: 0o755, },);
          const result = await runRecordedFixture({
            target: 'probe', consumer,
            environment: { PATH: `${bin}:${process.env.PATH ?? ''}`, },
            tasks: {
              probe: {
                run: {
                  shell: 'node --input-type=module-typescript -e',
                  run: `const { appendFileSync } = await import('node:fs');
let failure = '';
try { runCargo(['--version']); } catch (error) { failure = String(error); }
appendFileSync(process.env.TASK_TEST_FIXTURE_ROOT + '/calls', JSON.stringify({ hostOk, failure }) + '\\n');`,
                },
              },
            },
          },);
          const [record,] = result.events as readonly [{ readonly hostOk: boolean; readonly failure: string; },];
          expect(record.hostOk,).toBe(false,);
          expect(record.failure,).not.toBe('',);
          expect(result.output,).toContain(probe,);
          expect(result.output,).toContain(reason,);
        },
      },)),
    ],),
    ...(['source', 'built',] as const).map(consumer => it({
      name: `${consumer} exposes only existing ancestor node_modules bin folders on PATH`,
      fn: async () => {
        const result = await runRecordedFixture({
          tasks: {
            path: {
              run: {
                shell: 'node --input-type=module-typescript -e',
                run: `const { appendFileSync } = await import('node:fs')
const { dirname, join } = await import('node:path')
appendFileSync(process.env.TASK_TEST_FIXTURE_ROOT + '/calls', JSON.stringify({ path: process.env.PATH, cwd: process.cwd() }) + '\\n')`,
              },
            },
          },
          target: 'path',
          consumer,
          packageFiles: { 'node_modules/.keep': '', },
        },);
        const [record,] = result.events as readonly [{ readonly path: string; readonly cwd: string; },];
        const entries = record.path.split(':',);
        expect(entries,).toContain(join(record.cwd, 'node_modules', '.bin',),);
        const parent = dirname(record.cwd,);
        const packageDirectory = dirname(parent,);
        const rootDirectory = dirname(packageDirectory,);
        expect(entries,).not.toContain(join(parent, 'node_modules', '.bin',),);
        expect(entries,).not.toContain(join(packageDirectory, 'node_modules', '.bin',),);
        expect(entries,).not.toContain(join(rootDirectory, 'node_modules', '.bin',),);
      },
    },)),
    it({
      name: 'built root fanout uses the same shared dependency execution',
      fn: async () => {
        const tasks = {
          build: { extends: 'build', },
          'build:left': { depends: ['shared',], run: marker('build:left',), },
          'build:right': { depends: ['shared',], run: marker('build:right',), },
          shared: { run: marker('shared',), },
        } satisfies FixtureTasks;
        const actual = await recordedExecutions({ tasks, target: 'build', consumer: 'built', rootTarget: true, },);
        const expected = Object.entries(tasks,).filter(([, task,]) => 'run' in task).map(([name,]) => name).toSorted(compareText,);
        expect(actual.toSorted(compareText,),).toEqual(expected,);
      },
    },),
    ...[false, true,].map(rootTarget => it({
      name: `built command rejects an undeclared prototype name in ${rootTarget ? 'root' : 'package'} tasks`,
      fn: async () => {
        let caught: unknown;
        try {
          // Where mise is on PATH, a name task.ts lacks goes to mise, so this case keeps only Node's own folder on it.
          await recordedExecutions({
            tasks: {},
            target: 'constructor',
            consumer: 'built',
            rootTarget,
            environment: { PATH: dirname(process.execPath,), },
          },);
        }
        catch (error) {
          caught = error;
        }
        if ((!Error.isError(caught,)) || (!('stderr' in caught)))
          throw new Error('Expected the task command itself to reject the undeclared name',);
        expect(String(caught.stderr,),).toContain('TaskSelectionError',);
        expect(String(caught.stderr,),).toContain('constructor',);
      },
    },),),
    ...(['source', 'built',] as const).flatMap(consumer => [
      it({
        name: `${consumer} fails when a package test:unit pattern finds no file, naming the package and what to do`,
        fn: async () => {
          const tasks = { 'test:unit': { extends: 'test:unit', }, } satisfies FixtureTasks;
          let caught: unknown;
          try {
            await recordedExecutions({ tasks, target: 'test:unit', consumer, },);
          }
          catch (error) {
            caught = error;
          }
          if ((!Error.isError(caught,)) || (!('stderr' in caught)))
            throw new Error('Expected the test:unit template to refuse an empty package',);
          const stderr = String(caught.stderr,);
          expect(stderr,).toContain('package/fixture/subject',);
          expect(stderr,).toContain('add a *.unit.test.ts file',);
          expect(stderr,).toContain(EXEMPTION_LIST_NAME,);
          expect(stderr,).toContain('remove',);
        },
      },),
      it({
        name: `${consumer} passes a listed package with no unit test file and prints its reason`,
        fn: async () => {
          const tasks = { 'test:unit': { extends: 'test:unit', }, } satisfies FixtureTasks;
          const result = await runRecordedFixture({
            tasks,
            target: 'test:unit',
            consumer,
            packagePath: LISTED_PACKAGE,
          },);
          expect(result.events,).toEqual([],);
          expect(result.output,).toContain('is exempt in',);
          expect(result.output,).toContain(LISTED_PACKAGE,);
          expect(result.output,).toContain(EXEMPTION_LIST_NAME,);
          expect(result.output,).toContain('placeholder',);
        },
      },),
      it({
        name: `${consumer} refuses a listed package that has gained a unit test file`,
        fn: async () => {
          const tasks = { 'test:unit': { extends: 'test:unit', }, } satisfies FixtureTasks;
          let caught: unknown;
          try {
            await recordedExecutions({
              tasks,
              target: 'test:unit',
              consumer,
              packagePath: LISTED_PACKAGE,
              packageFiles: { 'sample.unit.test.ts': recordingTest('should-not-run'), },
            },);
          }
          catch (error) {
            caught = error;
          }
          if ((!Error.isError(caught,)) || (!('stderr' in caught)))
            throw new Error('Expected the test:unit template to refuse a stale exemption',);
          const stderr = String(caught.stderr,);
          expect(stderr,).toContain(EXEMPTION_LIST_NAME,);
          expect(stderr,).toContain('remove the entry',);
        },
      },),
      it({
        name: `${consumer} never second-guesses an explicit argument for a listed package`,
        fn: async () => {
          const tasks = { 'test:unit': { extends: 'test:unit', }, } satisfies FixtureTasks;
          const actual = await recordedExecutions({
            tasks,
            target: 'test:unit',
            consumer,
            packagePath: LISTED_PACKAGE,
            argv: ['explicit.ts',],
            packageFiles: { 'explicit.ts': recordingTest('explicit'), },
          },);
          expect(actual,).toEqual(['explicit',],);
        },
      },),
      it({
        name: `${consumer} passes an expensive-only package and says why nothing ran`,
        fn: async () => {
          const tasks = { 'test:unit': { extends: 'test:unit', }, } satisfies FixtureTasks;
          const result = await runRecordedFixture({
            tasks,
            target: 'test:unit',
            consumer,
            packageFiles: { 'sample.expensive.unit.test.ts': recordingTest('expensive'), },
          },);
          expect(result.events,).toEqual([],);
          expect(result.output,).toContain('runs no file',);
        },
      },),
      it({
        name: `${consumer} runs a matching unit test file`,
        fn: async () => {
          const tasks = { 'test:unit': { extends: 'test:unit', }, } satisfies FixtureTasks;
          const actual = await recordedExecutions({
            tasks,
            target: 'test:unit',
            consumer,
            packageFiles: { 'covered.unit.test.ts': recordingTest('covered'), },
          },);
          expect(actual,).toEqual(['covered',],);
        },
      },),
      it({
        name: `${consumer} keeps a named file request's meaning when no file matches the pattern`,
        fn: async () => {
          const tasks = { 'test:unit': { extends: 'test:unit', }, } satisfies FixtureTasks;
          const actual = await recordedExecutions({
            tasks,
            target: 'test:unit',
            consumer,
            argv: ['named.test.ts',],
            packageFiles: { 'named.test.ts': recordingTest('named'), },
          },);
          expect(actual,).toEqual(['named',],);
        },
      },),
      it({
        name: `${consumer} bounds the shared prelude test-file runner to the processors the cgroup allows`,
        fn: async () => {
          const allowance = await availableProcessors();
          const fileCount = allowance + 1;
          const runnerFiles = Object.fromEntries(Array.from({ length: fileCount, }, (_, index) => {
            const fileName = `runner-case-${String(index,)}.ts`;
            const source = `import { appendFileSync } from 'node:fs';
const events = process.env.TASK_TEST_FIXTURE_ROOT + '/runner-events';
const id = ${String(index,)};
appendFileSync(events, JSON.stringify({ event: 'start', id }) + '\\n');
setTimeout(() => { appendFileSync(events, JSON.stringify({ event: 'end', id }) + '\\n'); }, 1000);
`;
            return [fileName, source,];
          },),);
          const taskSource = `const { appendFileSync, readFileSync } = await import('node:fs');
const { join } = await import('node:path');
const root = process.env.TASK_TEST_FIXTURE_ROOT;
process.env.MONOCHROMATIC_LOG_DIRECTORY = join(root, 'logs');
const files = Array.from({ length: ${String(fileCount,)} }, (_, index) => join(root, 'package', 'fixture', 'subject', 'runner-case-' + index + '.ts'));
await runTestFiles(files, []);
const events = readFileSync(join(root, 'runner-events'), 'utf8').split('\\n').filter((line) => line !== '').map((line) => JSON.parse(line));
let active = 0;
let peak = 0;
for (const event of events) {
  active += event.event === 'start' ? 1 : -1;
  if (active > peak) { peak = active; }
}
appendFileSync(join(root, 'calls'), JSON.stringify({ peak, limit: ${String(allowance,)}, fileCount: files.length }) + '\\n');
`;
          const actual = await recordedExecutions({
            tasks: {
              probe: {
                run: {
                  shell: 'node --input-type=module-typescript -e',
                  run: taskSource,
                },
              },
            },
            target: 'probe',
            consumer,
            packageFiles: runnerFiles,
          },);
          const [record,] = actual as readonly [{ readonly peak: number; readonly limit: number; readonly fileCount: number; },];
          expect(record.fileCount,).toBe(allowance + 1,);
          expect(record.peak,).toBeLessThanOrEqual(record.limit,);
        },
      },),
      it({
        name: `${consumer} refuses an empty file list in the shared prelude runner itself`,
        fn: async () => {
          const tasks = {
            probe: {
              run: {
                shell: 'node --input-type=module-typescript -e',
                run: 'await runTestFiles([], [])',
              },
            },
          } satisfies FixtureTasks;
          let caught: unknown;
          try {
            await recordedExecutions({ tasks, target: 'probe', consumer, },);
          }
          catch (error) {
            caught = error;
          }
          if ((!Error.isError(caught,)) || (!('stderr' in caught)))
            throw new Error('Expected the shared runner to refuse an empty file list',);
          expect(String(caught.stderr,),).toContain('no test files to run',);
        },
      },),
    ],),
    ...(['source', 'built',] as const).map(consumer => it({
      name: `${consumer} root test:unit fanout passes the listed package and prints its reason`,
      fn: async () => {
        const tasks = { 'test:unit': { extends: 'test:unit', }, } satisfies FixtureTasks;
        const result = await runRecordedFixture({
          tasks,
          target: 'test:unit',
          consumer,
          rootTarget: true,
          packagePath: LISTED_PACKAGE,
        },);
        expect(result.events,).toEqual([],);
        expect(result.output,).toContain('is exempt in',);
        expect(result.output,).toContain(LISTED_PACKAGE,);
        expect(result.output,).toContain(EXEMPTION_LIST_NAME,);
      },
    },)),
  ],
},);

//endregion Shared dependency regression cases
