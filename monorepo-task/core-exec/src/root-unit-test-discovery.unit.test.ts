/**
 Controls for the program behind every package's `test.unit` task: a package whose test files are all left out must end
 the task with a failure, and so must a test file that ends with status 0 without having run a test, because a task or
 a file that runs nothing looks like one that passed.

 The program is started from its source, as each `BUILD` file starts it, in a repository made for the case.

 @module
 */

import { spawnSync, } from 'node:child_process';
import {
  mkdir,
  mkdtempDisposable,
  writeFile,
} from 'node:fs/promises';
import { join, } from 'node:path';
import { fileURLToPath, } from 'node:url';

import {
  describe,
  expect,
  it,
} from '@monochromatic-dev/test-harness-core/ts';
import { scratchRoot, } from '@monochromatic-dev/test-harness-core/ts/scratch-root.ts';

/**
 The program under test.
 */
const PROGRAM = fileURLToPath(new URL('root-unit-test-discovery.ts', import.meta.url,),);

/**
 The line a test file of the fixture prints, which shows that it ran.
 */
const RAN = 'the fixture test ran';

/**
 The harness a fixture file imports, by its place in this repository because the fixture has no packages installed.
 */
const HARNESS = new URL('../../../test-harness/core/src/index.ts', import.meta.url,).href;

/**
 A test file of the fixture that runs one test.
 */
const ONE_TEST = [
  `import { describe, it } from '${HARNESS}';`,
  `await describe({ name: '', children: [it({ name: 'runs', fn: async () => { console.log('${RAN}'); console.log('compileCache=' + (process.env.NODE_COMPILE_CACHE ?? 'missing')); } })] });`,
  '',
]
  .join('\n',);

/**
 A test file of the fixture that builds its suite and never awaits it, so nothing in it runs.
 */
const NOTHING_AWAITED = [
  `import { describe, it } from '${HARNESS}';`,
  `describe({ name: '', children: [it({ name: 'runs', fn: async () => { console.log('${RAN}'); } })] });`,
  '',
]
  .join('\n',);

/**
 Runs the program in a package that holds the given test files.

 @param files - names of the test files

 @param text - what each file holds

 @returns how the program ended and what it printed

 @example
 ```ts
 const run = await runInPackageWith({ files: ['a.unit.test.ts',], text: ONE_TEST, });
 ```
 */
async function runInPackageWith({
  files,
  text = ONE_TEST,
  recordedRuntime,
}: {
  readonly files: readonly string[];
  readonly text?: string;
  readonly recordedRuntime?: string;
},): Promise<{
  readonly status: number;
  readonly output: string;
}> {
  /**
   The repository made for this case, removed when the case ends.
   */
  await using root = await mkdtempDisposable(join(scratchRoot(), 'unit-test-discovery-',),);
  /**
   The package the program is started in.
   */
  const packageFolder = join(root.path, 'package', 'a', 'b',);
  await mkdir(
    join(packageFolder, 'src',),
    { recursive: true, },
  );
  await writeFile(join(root.path, 'pants.toml',), '',);
  await writeFile(join(root.path, 'unit_test_exempt_packages.json',), '{}',);
  await writeFile(join(packageFolder, 'BUILD',), '',);
  /**
   What the test files write and the environment that carries the runtime record, when the case asks for one.
   */
  const recorded = recordedRuntime === undefined
    ? { text, env: {}, }
    : {
      text: [
        `import { appendFileSync } from 'node:fs';`,
        `import { describe, it } from '${HARNESS}';`,
        `await describe({ name: '', children: [it({ name: 'runs', fn: async () => {`,
        `  appendFileSync(process.env.MVM_STAND_IN_RUNTIME_RECORD, ${JSON.stringify(`${recordedRuntime}\n`,)});`,
        `  console.log('${RAN}');`,
        `} })] });`,
        '',
      ].join('\n',),
      env: {
        MVM_STAND_IN_RUNTIME_RECORD: join(root.path, 'stand-in-runtimes.txt',),
      },
    };
  for (const file of files) {
    // oxlint-disable-next-line eslint/no-await-in-loop -- a handful of small files, written in the order they are listed
    await writeFile(join(packageFolder, 'src', file,), recorded.text,);
  }
  /**
   What the program left.
   */
  const run = spawnSync(
    process.execPath,
    [PROGRAM,],
    {
      cwd: packageFolder,
      encoding: 'utf8',
      env: {
        ...process.env,
        ...recorded.env,
      },
    },
  );
  return {
    status: run.status ?? 1,
    output: `${run.stdout}${run.stderr}`,
  };
}

await describe({
  name: 'the unit test runner of a package',
  children: [
    it({
      name: 'fails when every test file is an expensive one, which it leaves out',
      fn: async function failsWithoutAnyRun() {
        const run = await runInPackageWith({ files: ['slow.expensive.unit.test.ts',], },);
        expect(run.output,).not.toContain(RAN,);
        expect(run.output,).toContain('would run no test and report success',);
        expect(run.status === 0,).toBe(false,);
      },
    },),
    it({
      name: 'passes when a file beside the expensive one runs',
      fn: async function passesWithOneRun() {
        const run = await runInPackageWith({ files: ['slow.expensive.unit.test.ts', 'quick.unit.test.ts',], },);
        expect(run.output,).toContain(RAN,);
        expect(run.output,).toContain('[PASS] quick.unit.test.ts: 1 test',);
        expect(run.output,).toContain('compileCache=');
        expect(run.output,).not.toContain('compileCache=missing');
        expect(run.output,).toContain('node-compile-cache');
        expect(run.status,).toBe(0,);
      },
    },),
    it({
      name: 'fails a file that ends with status 0 without awaiting its suite',
      fn: async function failsAFileThatRanNothing() {
        const run = await runInPackageWith({
          files: ['idle.unit.test.ts',],
          text: NOTHING_AWAITED,
        },);
        expect(run.output,).not.toContain(RAN,);
        expect(run.output,).toContain('[error] [idle.unit.test.ts] [FAIL] no test ran in this file',);
        expect(run.output,).toContain('test files failed: ',);
        expect(run.status === 0,).toBe(false,);
      },
    },),
    it({
      name: 'fails when a test file recorded that a stand-in chose Bun',
      fn: async function failsWhenAStandInChoseBun() {
        const run = await runInPackageWith({
          files: ['quick.unit.test.ts',],
          recordedRuntime: '/usr/bin/bun',
        },);
        expect(run.output,).toContain('/usr/bin/bun',);
        expect(run.output,).toContain('Bun',);
        expect(run.status,).not.toBe(0,);
      },
    },),
    it({
      name: 'fails when no test file recorded a stand-in runtime',
      fn: async function failsWhenNothingRecordedARuntime() {
        const run = await runInPackageWith({
          files: ['quick.unit.test.ts',],
          recordedRuntime: '',
        },);
        expect(run.output,).toContain('stand-in runtime',);
        expect(run.status,).not.toBe(0,);
      },
    },),
    it({
      name: 'passes when a test file recorded that the stand-in chose Node',
      fn: async function passesWhenNodeWasRecorded() {
        const run = await runInPackageWith({
          files: ['quick.unit.test.ts',],
          recordedRuntime: '/usr/bin/node',
        },);
        expect(run.status,).toBe(0,);
      },
    },),
    it({
      name: 'fails a file that uses no harness and only prints',
      fn: async function failsAPlainScript() {
        const run = await runInPackageWith({
          files: ['plain.unit.test.ts',],
          text: `console.log('${RAN}');\n`,
        },);
        expect(run.output,).toContain(RAN,);
        expect(run.output,).toContain('[error] [plain.unit.test.ts] [FAIL] no test ran in this file',);
        expect(run.status === 0,).toBe(false,);
      },
    },),
  ],
},);
