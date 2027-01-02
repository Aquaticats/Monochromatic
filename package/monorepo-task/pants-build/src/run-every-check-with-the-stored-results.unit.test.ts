/**
 Tests what the program of the rented machine does with the stored results, with a stand-in for Pants.

 @module
 */

import { spawn, } from 'node:child_process';
import { once, } from 'node:events';
import {
  mkdir,
  mkdtempDisposable,
  readdir,
  utimes,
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
const PROGRAM = fileURLToPath(new URL('run-every-check-with-the-stored-results.ts', import.meta.url,),);

/**
 Name of the packed file, as the workflow spells it.
 */
const PACKED = 'check-results.tar.zst';

/**
 Status the stand-in for Pants ends with, as after red checks.
 */
const RED = 7;

/**
 Stand-in for Git: leaves a mark when it is asked for the large files.
 */
const GIT = `#!/bin/sh
[ "$1 $2" = 'lfs pull' ] && : > large-files-are-here
exit 0
`;

/**
 Status the stand-in for Pants ends with when the large files are missing.
 */
const TOO_EARLY = 8;

/**
 Stand-in for Pants: stores one result where it is told to, as a run with one red check does, and ends red.
 */
const PANTS = `#!/bin/sh
[ -f large-files-are-here ] || exit ${String(TOO_EARLY,)}
for argument in "$@"; do case "$argument" in --remote-store-address=file://*) store="\${argument#--remote-store-address=file://}";; esac; done
echo new > "$store/new-result"
exit ${String(RED,)}
`;

/**
 A time far enough back for a result to be dropped.
 */
const LONG_AGO = new Date('2026-01-01T00:00:00Z',);

/**
 Runs a program and waits for its end.

 @param file - program

 @param args - its arguments

 @param cwd - folder it runs in

 @param env - its variables

 @returns status it ended with, 1 when a signal ended it
 */
async function statusOf({
  file,
  args,
  cwd,
  env = process.env,
}: {
  readonly file: string;
  readonly args: readonly string[];
  readonly cwd: string;
  readonly env?: NodeJS.ProcessEnv;
},): Promise<number> {
  /**
   Running program.
   */
  const child = spawn(
    file,
    args,
    {
      cwd,
      env,
      stdio: 'ignore',
    },
  );
  await once(
    child,
    'exit',
  );
  return child.exitCode ?? 1;
}

/**
 Runs the program in a throwaway checkout whose packed file holds one fresh and one old result.

 @param folder - throwaway folder

 @returns status of the program, and the results it packed
 */
async function packedAfterARunIn(folder: string,): Promise<{ readonly status: number; readonly results: readonly string[]; }> {
  /**
   Places of the throwaway machine.
   */
  const [
    home,
    checkout,
    programs,
    before,
    after,
  ] = [
    'home',
    'checkout',
    'programs',
    'before',
    'after',
  ].map(function inFolder(name,): string {
    return join(
      folder,
      name,
    );
  },) as unknown as readonly [string, string, string, string, string,];
  await Promise.all([
    home,
    checkout,
    programs,
    before,
    after,
  ].map(async function make(place,) {
    await mkdir(place,);
  },),);
  await writeFile(
    join(
      programs,
      'pants',
    ),
    PANTS,
    { mode: 0o755, },
  );
  await writeFile(
    join(
      programs,
      'git',
    ),
    GIT,
    { mode: 0o755, },
  );
  /**
   Result whose state of the repository is long gone.
   */
  const old = join(
    before,
    'old-result',
  );
  await writeFile(
    old,
    'old',
  );
  await utimes(
    old,
    LONG_AGO,
    LONG_AGO,
  );
  await writeFile(
    join(
      before,
      'fresh-result',
    ),
    'fresh',
  );
  await statusOf({
    file: 'tar',
    args: [
      `--directory=${before}`,
      '--create',
      '--zstd',
      `--file=${PACKED}`,
      '.',
    ],
    cwd: checkout,
  },);
  /**
   How the program ended.
   */
  const status = await statusOf({
    file: process.execPath,
    args: [PROGRAM,],
    cwd: checkout,
    env: {
      ...process.env,
      HOME: home,
      PATH: [
        programs,
        process.env.PATH ?? '',
      ].join(delimiter,),
    },
  },);
  await statusOf({
    file: 'tar',
    args: [
      `--directory=${after}`,
      '--extract',
      '--zstd',
      `--file=${PACKED}`,
    ],
    cwd: checkout,
  },);
  return {
    status,
    results: (await readdir(after,)).toSorted(),
  };
}

await describe({
  name: 'the program of the machine that runs every check',
  children: [
    it({
      name: 'fetches the large files first, keeps fresh results and the new ones also after a red check, drops old ones, and ends as Pants did',
      fn: async () => {
        await using folder = await mkdtempDisposable(join(
          scratchRoot(),
          'stored-results-',
        ),);
        expect(await packedAfterARunIn(folder.path,),).toStrictEqual({
          status: RED,
          results: [
            'fresh-result',
            'new-result',
          ],
        },);
      },
    },),
  ],
},);
