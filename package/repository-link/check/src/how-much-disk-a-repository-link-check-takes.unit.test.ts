/**
 What one plain start of `repository-link-check` does to the drive: the files it opens and reads, what it changes, and
 the programs it starts.

 Every tool starts the check before its own work, so each file it opens is paid for at every tool start. A fast drive
 hides that work, so it is counted and never timed: the one identity file, the one marker and the source modules the
 built command's stale-copy guard reads are each read once, nothing is changed, and no program besides Node is started.

 Node's own looks at files and its search for a `package.json` are not bounded: how often Node reads one follows its
 loader and not this check's work. The check's reads of the system's mount table and udev links lie outside the counted
 folders, because they name this machine's filesystems and belong to no fixture.

 Linux and `strace` only.

 @module
 */

import {
  mkdir,
  realpath,
  symlink,
  writeFile,
} from 'node:fs/promises';
import {
  dirname,
  join,
  sep,
} from 'node:path';
import { fileURLToPath, } from 'node:url';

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
  ROOT_COMMIT_MARKER,
  realProbe,
  writeIdentity,
} from '../dist/final/node/index.mjs';

/**
 Built command the package manifest and README name, which a person runs.
 */
const COMMAND_PATH = fileURLToPath(
  new URL('../dist/final/node/check.mjs', import.meta.url,),
);

/**
 Folder of the package, whose built command and source modules one start reads.
 */
const PACKAGE_FOLDER = fileURLToPath(new URL('../', import.meta.url,),);

/**
 Text of the marker the check compares with the recorded root commit; a stand-in value, not a commit hash.
 */
const ROOT_COMMIT = 'the first commit of the stand-in repository';

/**
 For a kind of look or search this test does not bound.
 */
const ANY_NUMBER = Number.POSITIVE_INFINITY;

await describe({
  name: 'how much disk a repository link check takes',
  concurrency: 1,
  children: [
    it({
      name: 'reads the identity, the link, the marker and the source modules once, changes nothing and starts no other program',
      fn: async () => {
        await using scratch = await usingTempDirectory({ prefix: 'disk-work-of-a-link-check-', },);
        /**
         Folder of the run, under the one name the kernel gives it.
         */
        const root = await realpath(scratch.path,);
        /**
         Disposable home of the run, holding the recorded identity and the stand-in link.
         */
        const home = join(
          root,
          'home',
        );
        /**
         Stand-in repository folder the link points at.
         */
        const repository = join(
          root,
          'repository',
        );
        /**
         Stand-in link a person's tools start the check on.
         */
        const link = join(
          home,
          'Monochromatic',
        );
        /**
         Marker inside the stand-in repository that names its first commit.
         */
        const markerFile = join(
          repository,
          '.git',
          ROOT_COMMIT_MARKER,
        );
        await Promise.all([
          mkdir(
            join(
              repository,
              '.git',
            ),
            { recursive: true, },
          ),
          mkdir(
            join(
              home,
              '.config',
              'monochromatic-dev',
            ),
            { recursive: true, },
          ),
        ],);
        await writeFile(
          markerFile,
          `${ROOT_COMMIT}\n`,
        );
        await symlink(
          repository,
          link,
        );
        /**
         Filesystem UUID of the fixture's own folder, which the recorded identity holds.
         */
        const filesystemUuid = await realProbe.uuidOf(repository,);
        /**
         Identity file the check reads by default from the home folder.
         */
        const identityFile = join(
          home,
          '.config',
          'monochromatic-dev',
          'repository-link.json',
        );
        await writeIdentity({
          path: identityFile,
          identity: {
            linkPath: link,
            linkText: repository,
            canonicalRoot: repository,
            mountPoint: home,
            driveUuid: filesystemUuid,
            nvmeUuid: filesystemUuid,
            rootCommit: ROOT_COMMIT,
            phase: 'after',
          },
        },);
        /**
         Built command under the name the kernel gives it.
         */
        const command = await realpath(COMMAND_PATH,);
        /**
         Package folder under the name the kernel gives it.
         */
        const packageFolder = await realpath(PACKAGE_FOLDER,);
        /**
         Folder holding the built command and the chunks it imports, each of which Node reads once to start.
         */
        const builtFolder = join(
          packageFolder,
          'dist',
          'final',
          'node',
        );
        /**
         Folder holding the source modules the built command's stale-copy guard reads once.
         */
        const sourceFolder = join(
          packageFolder,
          'src',
        );

        /**
         What one start of the check may do to one path.

         @param path - path the start touched

         @returns the most allowed

         @example
         ```ts
         await allowed(markerFile,);
         ```
         */
        async function allowed(path: string,): Promise<WorkAllowed> {
          // The identity and the marker are read whole once, the built command and its chunks are read once to start,
          // and the stale-copy guard reads each source module once.
          if ((path === identityFile)
            || (path === markerFile)
            || (dirname(path,) === builtFolder)
            || path.startsWith(`${sourceFolder}${sep}`,)) {
            return {
              ...await readingEachFileOnce(path,),
              stats: ANY_NUMBER,
            };
          }
          // Every other path is only looked at, as the check follows the link and Node searches its own way.
          return { stats: ANY_NUMBER, };
        }

        const run = await expectDiskWorkOfRunWithin({
          what: 'one start of the repository link check',
          command: process.execPath,
          args: [command,],
          env: {
            HOME: home,
            TMPDIR: home,
            PATH: '/usr/bin:/bin',
          },
          cwd: home,
          folders: [
            packageFolder,
            root,
          ],
          allowed,
          mustOpen: [
            identityFile,
            markerFile,
            command,
          ],
          programs: [],
        },);
        // A check that answered anything else would not have followed the stand-in link to its repository.
        expect(run.outputText,).toBe(`the repository at ${link} is ready (on the 860)\n`,);
      },
      timeout: 300_000,
    },),
  ],
},);
