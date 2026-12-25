/**
 What one plain start of `repository-link-check` does to the drive: the files it opens and reads, what it changes, and
 the programs it starts.

 Every tool starts the check before its own work, so each file it opens is paid for at every tool start. A fast drive
 hides that work, so it is counted and never timed: the one identity file, the one marker and the source modules the
 built command's stale-copy guard reads are each read once, nothing is changed, and no program besides Node is started.

 The stand-in link and repository lie in a fixture the test makes. Where the fixture's filesystem has a UUID, as on
 GitHub's Ubuntu, the check answers that the repository is ready. Where it has none, as on ZFS or in a container, the
 check refuses the drive before it reads the marker; that start is counted the same way.

 Node's own looks at files and its search for a `package.json` are not bounded: how often Node reads one follows its
 loader and not this check's work.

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
  EXIT_TEMPFAIL,
  realProbe,
  ROOT_COMMIT_MARKER,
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
 UUID the identity records where the fixture's filesystem has none, so that the check refuses the drive; a name, not a
 hash.
 */
const UUID_OF_NO_DRIVE = 'uuid-of-no-drive';

/**
 For a kind of look or search this test does not bound.
 */
const ANY_NUMBER = Number.POSITIVE_INFINITY;

await describe({
  name: 'how much disk a repository link check takes',
  concurrency: 1,
  children: [
    it({
      name: 'reads the identity, the marker and each of its modules once, changes nothing and starts no other program',
      fn: async () => {
        await using scratch = await usingTempDirectory({ prefix: 'disk-work-of-a-link-check-', },);
        /**
         Folder of the run, under the one name the kernel gives it.
         */
        const root = await realpath(scratch.path,);
        /**
         Home of the run, which holds the link and the identity file.
         */
        const home = join(
          root,
          'home',
        );
        /**
         Stand-in repository the link names.
         */
        const repository = join(
          root,
          'repository',
        );
        /**
         Folder whose presence makes the stand-in a repository.
         */
        const gitFolder = join(
          repository,
          '.git',
        );
        await Promise.all([
          mkdir(
            home,
            { recursive: true, },
          ),
          mkdir(
            gitFolder,
            { recursive: true, },
          ),
        ],);
        /**
         Link the check follows.
         */
        const link = join(
          home,
          'Monochromatic',
        );
        await symlink(
          repository,
          link,
        );
        /**
         Marker that names the repository's first commit.
         */
        const markerFile = join(
          gitFolder,
          ROOT_COMMIT_MARKER,
        );
        await writeFile(
          markerFile,
          `${ROOT_COMMIT}\n`,
        );
        /**
         UUID of the fixture's filesystem; empty when it has none.
         */
        const uuid = await realProbe.uuidOf(repository,);
        /**
         Whether the check can answer that the repository is ready.
         */
        const ready = uuid !== '';
        /**
         UUID the identity records.
         */
        const driveUuid = ready ? uuid : UUID_OF_NO_DRIVE;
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
            driveUuid,
            nvmeUuid: driveUuid,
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
            || (dirname(path,) === dirname(command,))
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
          expectedStatus: ready ? 0 : EXIT_TEMPFAIL,
          allowed,
          mustOpen: [
            identityFile,
            command,
            ...ready ? [markerFile,] : [],
          ],
          programs: [],
        },);
        // Either answer shows that the check followed the link to the repository.
        if (ready)
          expect(run.outputText,).toBe(`the repository at ${link} is ready (on the 860)\n`,);
        else
          expect(run.errorText,).toContain(`${link} resolves to ${repository} on filesystem unknown`,);
      },
      timeout: 300_000,
    },),
  ],
},);
