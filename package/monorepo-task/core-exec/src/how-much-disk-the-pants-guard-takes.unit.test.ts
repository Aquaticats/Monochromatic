/**
 What one command through the Pants command guard takes beside Pants itself: the files the guard opens and the programs
 it starts.

 Every Pants command of this repository goes through the guard where its folder is first on the search path,
 so each of them pays for what the guard does before Pants runs.
 A fast drive hides disk work, so it is counted and never timed:
 the guard's source files and its package manifest are each read once, a judged command reads the named `BUILD` file
 once, and the only programs started are the Node that runs the guard and the Pants it hands the command to.

 Linux and `strace` only.

 @module
 */

import {
  chmod,
  mkdir,
  realpath,
  symlink,
  writeFile,
} from 'node:fs/promises';
import { join, } from 'node:path';
import { fileURLToPath, } from 'node:url';

import {
  describe,
  expect,
  it,
  type WorkAllowed,
} from '@monochromatic-dev/test-harness-core/ts';
import {
  allowedToStartAScript,
  expectDiskWorkOfRunWithin,
  readingEachFileOnce,
} from '@monochromatic-dev/test-harness-core/ts/expect-disk-work-of-a-run.ts';
import { usingTempDirectory, } from '@monochromatic-dev/test-harness-core/ts/scratch-root.ts';

/**
 This package's folder, whose manifest and sources the guard is read from.
 */
const PACKAGE_FOLDER = fileURLToPath(new URL('../', import.meta.url,),);

/**
 Folder that holds only the guard's `pants` link, as the search path holds it.
 */
const GUARD_FOLDER = fileURLToPath(new URL('on-search-path-before-the-locked-pants', import.meta.url,),);

/**
 Source of the guard, without which no command is judged.
 */
const GUARD_SOURCE = fileURLToPath(new URL('pants-command-goal-guard.ts', import.meta.url,),);

/**
 Permission bits of a stand-in program.
 */
const RUNNABLE = 0o700;

/**
 What one path may see: a read of it once, and as many looks as Node and the search path give it;
 a `package.json` that Node looks for beside a source folder, where none is, may fail to open once;
 and the stand-in for Pants, a shell script, may be read as its own shell reads a script, but opened once.

 @param path - path the run touched

 @returns the most allowed

 @example
 ```ts
 await allowed('/repository/package/a/src/index.ts',);
 ```
 */
async function allowed(path: string,): Promise<WorkAllowed> {
  return {
    ...await readingEachFileOnce(path,),
    stats: Number.POSITIVE_INFINITY,
    ...(path.endsWith('/src/package.json',)
      ? { failedOpens: 1, }
      : {}),
    ...(path.endsWith('/locked/pants',)
      ? {
        reads: Number.POSITIVE_INFINITY,
        bytesRead: Number.POSITIVE_INFINITY,
      }
      : {}),
  };
}

await describe({
  name: 'how much disk the pants command guard takes',
  concurrency: 1,
  children: [
    {
      name: 'a command that is not judged',
      words: ['--version',],
      judged: false,
    },
    {
      name: 'an export-codegen command whose BUILD file it reads and lets through',
      words: [
        '--no-pantsd',
        'export-codegen',
        '//package/a:t',
      ],
      judged: true,
    },
  ].map(command => it({
    name: `reads each file once for ${command.name}, and starts only Node and Pants`,
    fn: async () => {
      await using scratch = await usingTempDirectory({ prefix: 'disk-work-of-the-pants-guard-', },);
      /**
       Folder of the run, under the one name the kernel gives it.
       */
      const root = await realpath(scratch.path,);
      /**
       Folder of the one Node on the search path.
       */
      const nodeFolder = join(
        root,
        'node',
      );
      /**
       Folder of the stand-in for the locked Pants.
       */
      const pantsFolder = join(
        root,
        'locked',
      );
      /**
       A repository with one target.
       */
      const repository = join(
        root,
        'repository',
      );
      await Promise.all(
        [
          nodeFolder,
          pantsFolder,
          join(
            repository,
            'package',
            'a',
          ),
        ]
          .map(async function make(folder,): Promise<void> {
            await mkdir(
              folder,
              { recursive: true, },
            );
          },),
      );
      await symlink(
        process.execPath,
        join(
          nodeFolder,
          'node',
        ),
      );
      /**
       The stand-in, which says what it was handed.
       */
      const pants = join(
        pantsFolder,
        'pants',
      );
      await writeFile(
        pants,
        '#!/bin/sh\necho "$@"\n',
      );
      await chmod(
        pants,
        RUNNABLE,
      );
      await writeFile(
        join(
          repository,
          'pants.toml',
        ),
        '[GLOBAL]\n',
      );
      /**
       The `BUILD` file a judged command names a target of.
       */
      const build = join(
        repository,
        'package',
        'a',
        'BUILD',
      );
      await writeFile(
        build,
        'adhoc_tool(\n    name="t",\n    runnable="//:node",\n)\n',
      );
      /**
       Environment the guard is started with: nothing but its own folder, one Node and the stand-in on the search path.
       */
      const env = {
        HOME: root,
        TMPDIR: root,
        PATH: `${GUARD_FOLDER}:${nodeFolder}:${pantsFolder}:/usr/bin:/bin`,
      };
      /**
       Source of the guard under the name the kernel gives it.
       */
      const guard = await realpath(GUARD_SOURCE,);
      /**
       What starting the guard by its first line takes of its source, which differs between systems.
       */
      const toStartTheGuard = await allowedToStartAScript({
        script: guard,
        folder: root,
        env,
      },);
      const run = await expectDiskWorkOfRunWithin({
        what: `pants ${command.words
          .join(' ',)}`,
        command: join(
          GUARD_FOLDER,
          'pants',
        ),
        args: command.words,
        env,
        cwd: repository,
        folders: [
          PACKAGE_FOLDER,
          root,
        ],
        allowed: async function allowedOfThisRun(path: string,): Promise<WorkAllowed> {
          return path === guard ? toStartTheGuard : await allowed(path,);
        },
        mustOpen: [
          guard,
          ...(command.judged ? [build,] : []),
        ],
        programs: [
          join(
            nodeFolder,
            'node',
          ),
          pants,
        ],
      },);
      // The command reaches Pants as written.
      expect(run.outputText,).toBe(`${command.words
        .join(' ',)}\n`,);
    },
    timeout: 300_000,
  },),),
},);
