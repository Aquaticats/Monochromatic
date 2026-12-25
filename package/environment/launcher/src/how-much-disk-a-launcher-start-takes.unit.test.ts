/**
 What one plain start of the launcher does to the drive: the files it opens and reads, what it changes, and the
 programs it starts.

 Every `pi`, `pnpm` and `node` of this repository starts through the launcher, so each file it opens is opened
 thousands of times a day.
 A fast drive hides disk work, so it is counted and never timed:
 the one committed bundle is opened once and read whole once,
 each of the three declarations is read once,
 no TypeScript source is opened,
 the launcher changes nothing,
 and the only other program it starts is the one it was asked to run.

 Manifests are left out of that bound: how often Node reads a `package.json` follows how many packages reach it
 by their own link, which is the layout of `node_modules` and not this start's work.
 So are looks at files, which are Node's own search for each import.
 The shared logger's file sink is off in the counted start, as the launcher's other tests set it:
 the sink's probe, retention sweep and log file belong to logger-core, not to this start.

 Linux and `strace` only.

 @module
 */

import {
  describe,
  expect,
  it,
  type WorkAllowed,
} from '@monochromatic-dev/test-harness-core/ts';
import {
  expectDiskWorkOfRunWithin,
  readingEachFileOnce,
} from '@monochromatic-dev/test-harness-core/ts/expect-disk-work-of-a-run.ts';
import { usingTempDirectory, } from '@monochromatic-dev/test-harness-core/ts/scratch-root.ts';
import {
  mkdir,
  realpath,
} from 'node:fs/promises';
import {
  dirname,
  join,
} from 'node:path';
import { fileURLToPath, } from 'node:url';

import {
  writeGitMarker,
  writeJsonFile,
  writeRepositoryDeclaration,
} from './fixture.ts';

/**
 Committed bundle the checkout's `launcher` manifest names, built from the source beside it.
 */
const LAUNCHER_PATH = fileURLToPath(
  new URL('../bundle/node/bin.mjs', import.meta.url,),
);

/**
 Folder of the repository, whose committed bundle the launcher reads to start.
 */
const REPOSITORY = fileURLToPath(
  new URL('../../../../', import.meta.url,),
);

/**
 Directory holding the Node executable, put on the fixture search path instead of this machine's.
 */
const NODE_DIRECTORY = dirname(process.execPath,);

/**
 For a kind of work this test does not bound.
 */
const ANY_NUMBER = Number.POSITIVE_INFINITY;

await describe({
  name: 'how much disk a launcher start takes',
  concurrency: 1,
  children: [
    it({
      name: 'reads each file once, changes nothing and starts only the program it runs',
      fn: async () => {
        await using scratch = await usingTempDirectory({ prefix: 'disk-work-of-a-launcher-start-', },);
        /**
         Folder of the run, under the one name the kernel gives it.
         */
        const root = await realpath(scratch.path,);
        /**
         Throwaway checkout the launcher computes the environment of.
         */
        const repository = join(
          root,
          'repository',
        );
        /**
         Home of the run, whose canonical path `{{home}}` would name.
         */
        const home = join(
          root,
          'home',
        );
        await mkdir(
          home,
          { recursive: true, },
        );
        await writeGitMarker({ dir: repository, },);
        await writeRepositoryDeclaration({
          root: repository,
          pathEntries: ['.cache/chromapm-bin',],
          variables: {
            CONFIG: '{{root}}/config.json',
            MODE: '{{root}}/from-repository',
          },
        },);
        await writeJsonFile({
          root: repository,
          relativePath: '.cache/chromapm.env.json',
          value: { MODE: 'from-tool', },
        },);
        await writeJsonFile({
          root: repository,
          relativePath: '.cache/package-bin-dirs.json',
          value: ['package/a/node_modules/.bin',],
        },);
        /**
         Committed declaration the launcher cannot start without.
         */
        const repositoryDeclaration = join(
          repository,
          'package',
          'environment',
          'launcher',
          'repository-declaration.json',
        );
        /**
         Tool variables the launcher reads once when they are there.
         */
        const toolEnvironment = join(
          repository,
          '.cache',
          'chromapm.env.json',
        );
        /**
         Package bin directories the launcher reads once when they are there.
         */
        const packageBinDirectories = join(
          repository,
          '.cache',
          'package-bin-dirs.json',
        );
        /**
         Marker the root walk reads to find the checkout.
         */
        const gitHead = join(
          repository,
          '.git',
          'HEAD',
        );
        /**
         Committed bundle under the name the kernel gives it.
         */
        const launcher = await realpath(LAUNCHER_PATH,);
        /**
         Every file of ours one start reads, named: the bundle and the declarations and marker it reads.
         */
        const readByAStart = new Set([
          launcher,
          repositoryDeclaration,
          toolEnvironment,
          packageBinDirectories,
          gitHead,
        ],);
        /**
         What the start may do to one path: of the files named above, read each whole once; of a manifest, whatever
         Node's own link walk does with it; of any other path, a look and no open.

         @param path - path the start touched

         @returns the most allowed

         @example
         ```ts
         await allowed('/repository/package/a/src/index.ts',);
         ```
         */
        async function allowed(path: string,): Promise<WorkAllowed> {
          if (path.endsWith('/package.json',)) {
            return {
              opens: ANY_NUMBER,
              // A `package.json` is looked for beside each source folder, where none is.
              failedOpens: 1,
              stats: ANY_NUMBER,
              reads: ANY_NUMBER,
              bytesRead: ANY_NUMBER,
            };
          }
          if (!readByAStart.has(path,))
            return { stats: ANY_NUMBER, };
          return {
            ...await readingEachFileOnce(path,),
            stats: ANY_NUMBER,
          };
        }
        /**
         What the launcher passes on: the program the start was asked to run.
         */
        const startedProgram = join(
          NODE_DIRECTORY,
          'node',
        );
        const run = await expectDiskWorkOfRunWithin({
          what: 'one start of the launcher',
          command: process.execPath,
          args: [
            launcher,
            'exec',
            '--',
            'node',
            '-e',
            'process.stdout.write(String(process.env.MODE) + " " + String(process.env.CONFIG))',
          ],
          env: {
            HOME: home,
            TMPDIR: root,
            PATH: `${NODE_DIRECTORY}:/usr/bin:/bin`,
            MONOCHROMATIC_LOG_FILE: 'off',
          },
          cwd: repository,
          folders: [
            REPOSITORY,
            root,
          ],
          allowed,
          mustOpen: [
            launcher,
            repositoryDeclaration,
            toolEnvironment,
            packageBinDirectories,
            gitHead,
          ],
          programs: [startedProgram,],
        },);
        // A launcher that read no declaration would pass on the wrong environment.
        expect(run.outputText,).toBe(`from-tool ${repository}/config.json`,);
      },
      timeout: 300_000,
    },),
  ],
},);
