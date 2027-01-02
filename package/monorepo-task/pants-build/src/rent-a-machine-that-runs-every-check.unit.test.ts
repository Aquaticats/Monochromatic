/**
 Tests that the stored results go to the machine and back, with stand-ins for Google and for `mvm`.

 @module
 */

import { spawn, } from 'node:child_process';
import { once, } from 'node:events';
import {
  mkdir,
  mkdtempDisposable,
  readFile,
  writeFile,
} from 'node:fs/promises';
import {
  delimiter,
  join,
} from 'node:path';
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
const PROGRAM = fileURLToPath(new URL('rent-a-machine-that-runs-every-check.ts', import.meta.url,),);

/**
 Status the stand-in for `mvm` ends with, as after red checks.
 */
const RED = 7;

/**
 Stand-in for Google's program: copies between the folder and a file that stands for the stored results.
 */
const GCLOUD = `#!/bin/sh
exec cp "$3" "$4"
`;

/**
 Stand-in for `mvm`: writes down what it was asked, adds one result to the file it was handed, and ends red.
 */
const MVM = `import { appendFileSync, writeFileSync } from 'node:fs';
writeFileSync('asked', process.argv.slice(2).join(' '));
appendFileSync('check-results.tar.zst', ' new');
process.exitCode = ${String(RED,)};
`;

/**
 Runs the program in a throwaway checkout.

 @param folder - throwaway folder

 @param without - whether the stored results are to be left out

 @returns status it ended with, what is stored afterwards, and what `mvm` was asked
 */
async function outcomeIn({
  folder,
  without,
}: {
  readonly folder: string;
  readonly without: string;
},): Promise<{ readonly asked: string; readonly status: number; readonly stored: string; }> {
  await mkdir(join(folder, 'package', 'mvm', 'cli', 'src',), { recursive: true, },);
  await mkdir(join(folder, 'bin',),);
  await writeFile(join(folder, 'bin', 'gcloud',), GCLOUD, { mode: 0o755, },);
  await writeFile(join(folder, 'package', 'mvm', 'cli', 'src', 'cli.ts',), MVM,);
  /**
   The running program.
   */
  const child = spawn(
    process.execPath,
    [PROGRAM,],
    {
      cwd: folder,
      env: {
        ...process.env,
        MACHINE_NAME: 'ci-checks-1-1',
        PATH: [
          join(folder, 'bin',),
          process.env.PATH ?? '',
        ].join(delimiter,),
        STORED_RESULTS: join(folder, 'stored',),
        WITHOUT_STORED_RESULTS: without,
      },
      stdio: 'ignore',
    },
  );
  await once(child, 'exit',);
  return {
    asked: await readFile(join(folder, 'asked',), 'utf8',),
    status: child.exitCode ?? (-1),
    stored: await readFile(join(folder, 'stored',), 'utf8',),
  };
}

/**
 Makes a throwaway folder.

 @returns folder that goes when the test ends
 */
async function throwaway(): ReturnType<typeof mkdtempDisposable> {
  return await mkdtempDisposable(join(scratchRoot(), 'rented-machine-',),);
}

await describe({
  name: 'the program that rents the machine for every check',
  children: [
    it({
      name: 'hands the stored results over, stores the new ones also after a red check, and ends as the checks did',
      fn: async () => {
        await using folder = await throwaway();
        await writeFile(join(folder.path, 'stored',), 'old',);
        const outcome = await outcomeIn({ folder: folder.path, without: 'false', },);
        expect(outcome.status,).toBe(RED,);
        expect(outcome.stored,).toBe('old new',);
        expect(outcome.asked,).toContain('--name ci-checks-1-1',);
        expect(outcome.asked,).toContain('WITHOUT_STORED_RESULTS=false node',);
      },
    },),
    it({
      name: 'goes on when nothing is stored yet, and passes on that every check has to run',
      fn: async () => {
        await using folder = await throwaway();
        const outcome = await outcomeIn({ folder: folder.path, without: 'true', },);
        expect(outcome.status,).toBe(RED,);
        expect(outcome.stored,).toContain('new',);
        expect(outcome.asked,).toContain('WITHOUT_STORED_RESULTS=true node',);
      },
    },),
  ],
},);
