/**
 Tests for finding the installed compositor: the candidates a search path gives, a lookup in stand-in folders, and a
 real lookup on the run's own PATH.
 
 @module
 */

import {
  chmod,
  mkdir,
  mkdtempDisposable,
  writeFile,
} from 'node:fs/promises';
import {
  delimiter,
  join,
} from 'node:path';
import { scratchRoot, } from '@monochromatic-dev/test-harness-core/ts/scratch-root.ts';

import {
  describe,
  it,
} from '@monochromatic-dev/test-harness-core/ts';

import {
  COMPOSITOR_EXECUTABLE,
  compositorCandidates,
  installedCompositorPath,
} from './compositor-path.ts';
import { pathExists, } from './files.ts';

/**
 Mode bits of an executable stand-in.
 */
const EXECUTABLE_MODE = 0o755;

/**
 Mode bits of a stand-in that is present but not executable.
 */
const PLAIN_MODE = 0o644;

await describe({
  name: compositorCandidates.name,
  children: [
    it({
      name: 'gives one candidate per absolute entry, in order, and skips empty and relative entries',
      fn: async ({ expect, }) => {
        const searchPath = ['/first', '', 'relative/bin', '/second',].join(delimiter,);
        expect(compositorCandidates(searchPath,),).toEqual([
          join('/first', COMPOSITOR_EXECUTABLE,),
          join('/second', COMPOSITOR_EXECUTABLE,),
        ],);
      },
    },),
    it({
      name: 'gives nothing for an empty search path',
      fn: async ({ expect, }) => {
        expect(compositorCandidates('',),).toEqual([],);
      },
    },),
  ],
},);

await describe({
  name: installedCompositorPath.name,
  children: [
    it({
      name: 'takes the first folder whose compositor is executable, passing a folder where it is not',
      fn: async ({ expect, }) => {
        await using directory = await mkdtempDisposable(join(scratchRoot(), 'e2e-compositor-path-',),);
        const plain = join(directory.path, 'plain',);
        const runnable = join(directory.path, 'runnable',);
        const later = join(directory.path, 'later',);
        await Promise.all([
          [plain, PLAIN_MODE,],
          [runnable, EXECUTABLE_MODE,],
          [later, EXECUTABLE_MODE,],
        ].map(async ([folder, mode,],) => {
          await mkdir(String(folder,),);
          await writeFile(join(String(folder,), COMPOSITOR_EXECUTABLE,), '',);
          await chmod(join(String(folder,), COMPOSITOR_EXECUTABLE,), Number(mode,),);
        },),);
        const searchPath = [plain, runnable, later,].join(delimiter,);
        expect(await installedCompositorPath({ searchPath, },),).toBe(join(runnable, COMPOSITOR_EXECUTABLE,),);
      },
    },),
    it({
      name: 'refuses a search path without the compositor, naming the folders, the install command and the override',
      fn: async ({ expect, }) => {
        await using directory = await mkdtempDisposable(join(scratchRoot(), 'e2e-compositor-path-',),);
        await expect(installedCompositorPath({ searchPath: directory.path, },),).rejects.toThrow(directory.path,);
        await expect(installedCompositorPath({ searchPath: directory.path, },),).rejects.toThrow(
          'pants --no-pantsd export-codegen //:chromapm.install',
        );
        await expect(installedCompositorPath({ searchPath: '', },),).rejects.toThrow('E2E_COMPOSITOR',);
      },
    },),
    it({
      name: 'finds the toolchain\'s compositor on the PATH the repository environment gives this run',
      fn: async ({ expect, }) => {
        const path = await installedCompositorPath({ searchPath: process.env.PATH ?? '', },);
        expect(path.endsWith(`/${COMPOSITOR_EXECUTABLE}`,),).toBe(true,);
        expect(await pathExists(path,),).toBe(true,);
      },
    },),
  ],
},);
