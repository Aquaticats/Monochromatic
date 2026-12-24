/**
 Controls for the program behind every package's `test.unit` task: a package whose test files are all left out must end
 the task with a failure, because a task that runs nothing looks like one that passed.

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
 Runs the program in a package that holds the given test files.

 @param files - names of the test files, each of which prints one line

 @returns how the program ended and what it printed

 @example
 ```ts
 const run = await runInPackageWith(['a.unit.test.ts',],);
 ```
 */
async function runInPackageWith(files: readonly string[],): Promise<{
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
  for (const file of files) {
    // oxlint-disable-next-line eslint/no-await-in-loop -- a handful of small files, written in the order they are listed
    await writeFile(join(packageFolder, 'src', file,), `console.log('${RAN}');\n`,);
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
        const run = await runInPackageWith(['slow.expensive.unit.test.ts',],);
        expect(run.output,).not.toContain(RAN,);
        expect(run.output,).toContain('would run no test and report success',);
        expect(run.status === 0,).toBe(false,);
      },
    },),
    it({
      name: 'passes when a file beside the expensive one runs',
      fn: async function passesWithOneRun() {
        const run = await runInPackageWith(['slow.expensive.unit.test.ts', 'quick.unit.test.ts',],);
        expect(run.output,).toContain(RAN,);
        expect(run.status,).toBe(0,);
      },
    },),
  ],
},);
