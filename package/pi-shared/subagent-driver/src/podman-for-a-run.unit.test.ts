/**
 The `podman` a run's unit finds first on its `PATH`: the link the run gets and the entry it points at.

 The entry is a tracked executable file of the checkout, so indexing the link's path with `chmod` changes the entry's own mode and
 takes away the group's and other accounts' read and execute bits from a file Git records as `100755`. A test here makes its own
 entry in a scratch folder and reads the entry's mode after the link is made.

 @module
 */

import {
  chmod,
  lstat,
  mkdir,
  mkdtempDisposable,
  readlink,
  stat,
  symlink,
  writeFile,
} from 'node:fs/promises';
import { join, } from 'node:path';
import {
  describe,
  expect,
  it,
} from '@monochromatic-dev/test-harness-core/ts';
import { scratchRoot, } from '@monochromatic-dev/test-harness-core/ts/scratch-root.ts';
import { pathOfARunThatCanStartContainers, } from '../dist/final/node/index.mjs';

/**
 The entry's file name inside the package's source folder.
 */
const ENTRY_FILE_NAME = 'hand-a-podman-command-to-the-manager.ts';

/**
 The mode Git records for a tracked executable file and a checkout writes under the usual mask.
 */
const EXECUTABLE_FILE_MODE = 0o755;

/**
 The bits of a file's mode that say who may read, write or run it.
 */
const PERMISSION_BITS = 0o777;

/**
 The folder inside a run folder that holds its own `podman`.
 */
const BIN_FOLDER_NAME = 'bin';

/**
 The name a run types to reach its own `podman`.
 */
const PODMAN_NAME = 'podman';

/**
 The `PATH` a run already has before its own `podman` folder goes in front of it.
 */
const PATH_OF_THE_RUN = '/usr/bin:/bin';

await describe({
  name: '',
  children: [
    describe({
      name: pathOfARunThatCanStartContainers.name,
      children: [
        it({
          name: 'links the entry into the run folder without changing the entry\'s own mode',
          fn: async () => {
            await using made = await mkdtempDisposable(join(scratchRoot(), 'podman-for-a-run-',),);
            const packageFolder = join(made.path, 'package', 'src',);
            const runFolder = join(made.path, 'run',);
            await mkdir(packageFolder, { recursive: true, },);
            const entry = join(packageFolder, ENTRY_FILE_NAME,);
            await writeFile(entry, '#!/usr/bin/env node\n',);
            await chmod(entry, EXECUTABLE_FILE_MODE,);
            const path = await pathOfARunThatCanStartContainers({
              runFolder,
              packageFolder,
              path: PATH_OF_THE_RUN,
            },);
            const binFolder = join(runFolder, BIN_FOLDER_NAME,);
            const link = join(binFolder, PODMAN_NAME,);
            expect(path,).toBe(`${binFolder}:${PATH_OF_THE_RUN}`,);
            expect((await lstat(link,)).isSymbolicLink(),).toBe(true,);
            expect(await readlink(link,),).toBe(entry,);
            expect((await stat(entry,)).mode & PERMISSION_BITS,).toBe(EXECUTABLE_FILE_MODE,);
          },
        },),
        it({
          name: 'keeps a link a launcher already made and adds no second one',
          fn: async () => {
            await using made = await mkdtempDisposable(join(scratchRoot(), 'podman-for-a-run-',),);
            const packageFolder = join(made.path, 'package', 'src',);
            const runFolder = join(made.path, 'run',);
            await mkdir(packageFolder, { recursive: true, },);
            const entry = join(packageFolder, ENTRY_FILE_NAME,);
            await writeFile(entry, '#!/usr/bin/env node\n',);
            await chmod(entry, EXECUTABLE_FILE_MODE,);
            const binFolder = join(runFolder, BIN_FOLDER_NAME,);
            await mkdir(binFolder, { recursive: true, },);
            const link = join(binFolder, PODMAN_NAME,);
            await symlink(entry, link,);
            const path = await pathOfARunThatCanStartContainers({
              runFolder,
              packageFolder,
              path: PATH_OF_THE_RUN,
            },);
            expect(path,).toBe(`${binFolder}:${PATH_OF_THE_RUN}`,);
            expect(await readlink(link,),).toBe(entry,);
          },
        },),
      ],
    },),
  ],
},);
