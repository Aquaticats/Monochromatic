/**
 Tests that a build runs once for each run of Pants, with a stand-in for Pants.

 @module
 */

import { spawn, } from 'node:child_process';
import { once, } from 'node:events';
import {
  mkdir,
  mkdtempDisposable,
  readdir,
  readFile,
  writeFile,
} from 'node:fs/promises';
import {
  delimiter,
  join,
} from 'node:path';
import { text, } from 'node:stream/consumers';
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
const PROGRAM = fileURLToPath(new URL('build-what-a-check-needs.ts', import.meta.url,),);

/**
 How many checks a big rented machine runs side by side.
 */
const CHECKS_AT_ONCE = 20;

/**
 Stand-in for Pants. As `test` it starts the checks it is given and passes their statuses on. As a build it notes that it
 ran, takes a moment, and fails when its address says so. The first build of `//killed` ends the shell that holds its lock.
 */
const PANTS = `#!/bin/sh
if [ "$1" = test ]; then shift; jobs=; for check in "$@"; do sh -c "$check" & jobs="$jobs $!"; done; failed=0; for job in $jobs; do wait "$job" || failed=$((failed + 1)); done; exit "$failed"; fi
for address in "$@"; do :; done
echo "$address" >> "$LEDGER"
echo "words of $address"
sleep 0.3
case "$address" in
  *red*) exit 3 ;;
  //killed:*) [ "$(grep -c killed "$LEDGER")" = 1 ] && kill -KILL "$PPID" ;;
esac
exit 0
`;

/**
 What a run of the stand-in left behind.
 */
type Outcome = {
  readonly builds: readonly string[];
  readonly failedChecks: number;
  readonly folders: number;
  readonly printed: string;
};

/**
 Runs checks side by side under one run of the stand-in.

 @param folder - throwaway folder, the same for runs that follow one another

 @param checks - commands, each of which begins with the program

 @returns builds that ran so far, how many checks failed, how many runs have a folder, and what was printed
 */
async function runOfPants({
  folder,
  checks,
}: {
  readonly folder: string;
  readonly checks: readonly string[];
},): Promise<Outcome> {
  /**
   Where the builds note that they ran.
   */
  const ledger = join(folder, 'ledger',);
  await mkdir(join(folder, 'bin',), { recursive: true, },);
  await writeFile(join(folder, 'bin', 'pants',), PANTS, { mode: 0o755, },);
  await writeFile(ledger, '', { flag: 'a', },);
  /**
   The running stand-in.
   */
  const child = spawn(
    join(folder, 'bin', 'pants',),
    [
      'test',
      ...checks,
    ],
    {
      env: {
        ...process.env,
        LEDGER: ledger,
        PATH: [
          join(folder, 'bin',),
          process.env.PATH ?? '',
        ].join(delimiter,),
        XDG_RUNTIME_DIR: folder,
      },
      stdio: [
        'ignore',
        'pipe',
        'inherit',
      ],
    },
  );
  const [printed,] = await Promise.all([
    text(child.stdout,),
    once(child, 'exit',),
  ],);
  return {
    builds: (await readFile(ledger, 'utf8',)).split('\n',).filter(Boolean,),
    failedChecks: child.exitCode ?? (-1),
    folders: (await readdir(join(folder, 'builds-of-pants-runs',),)).length,
    printed,
  };
}

/**
 Writes the command of a check that needs builds.

 @param addresses - builds it needs

 @returns command
 */
function checkThatNeeds(addresses: readonly string[],): string {
  return `'${process.execPath}' '${PROGRAM}' ${addresses.join(' ',)} && echo the check ran`;
}

/**
 Makes a throwaway folder.

 @returns folder that goes when the test ends
 */
async function throwaway(): ReturnType<typeof mkdtempDisposable> {
  return await mkdtempDisposable(join(scratchRoot(), 'builds-of-a-check-',),);
}

await describe({
  name: 'the builds a check needs',
  children: [
    it({
      name: 'run once however many checks ask at the same time, and every check goes on',
      fn: async () => {
        await using folder = await throwaway();
        const outcome = await runOfPants({
          folder: folder.path,
          checks: Array.from({ length: CHECKS_AT_ONCE, }, () => checkThatNeeds(['//a:build', '//b:build',],),),
        },);
        expect(outcome.failedChecks,).toBe(0,);
        expect(outcome.builds.toSorted(),).toStrictEqual(['//a:build', '//b:build',],);
        expect(outcome.printed,).toBe('the check ran\n'.repeat(CHECKS_AT_ONCE,),);
      },
    },),
    it({
      name: 'keep their check from running when one fails, which every check hears and only one tries',
      fn: async () => {
        await using folder = await throwaway();
        const outcome = await runOfPants({
          folder: folder.path,
          checks: [
            checkThatNeeds(['//red:build',],),
            checkThatNeeds(['//red:build',],),
            checkThatNeeds(['//a:build',],),
          ],
        },);
        expect(outcome.failedChecks,).toBe(2,);
        expect(outcome.builds.toSorted(),).toStrictEqual(['//a:build', '//red:build',],);
        expect(outcome.printed.split('words of //red:build',).length - 1,).toBe(2,);
        expect(outcome.printed,).toContain('the build //red:build it needs ended with status 3',);
        expect(outcome.printed.split('the check ran',).length - 1,).toBe(1,);
      },
    },),
    it({
      name: 'run again when the one that builds is killed',
      fn: async () => {
        await using folder = await throwaway();
        const outcome = await runOfPants({
          folder: folder.path,
          checks: [
            checkThatNeeds(['//killed:build',],),
            checkThatNeeds(['//killed:build',],),
          ],
        },);
        expect(outcome.builds,).toStrictEqual(['//killed:build', '//killed:build',],);
        expect(outcome.printed,).toContain('the check ran',);
      },
    },),
    it({
      name: 'run again in the next run of Pants, and the folder of the run before is gone',
      fn: async () => {
        await using folder = await throwaway();
        await runOfPants({ folder: folder.path, checks: [checkThatNeeds(['//a:build',],),], },);
        const second = await runOfPants({ folder: folder.path, checks: [checkThatNeeds(['//a:build',],),], },);
        expect(second.builds,).toStrictEqual(['//a:build', '//a:build',],);
        expect(second.folders,).toBe(1,);
      },
    },),
  ],
},);
