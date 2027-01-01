import {
  mkdir,
  mkdtempDisposable,
  readdir,
  writeFile,
} from 'node:fs/promises';
import { homedir, } from 'node:os';
import {
  basename,
  dirname,
  join,
} from 'node:path';

import {
  describe,
  expect,
  it,
} from '@monochromatic-dev/test-harness-core/ts';

import {
  createNativeContext,
  nativeScratchBase,
} from './native-container-scratch.ts';

/**
 Scratch folder one test owns, under the run's agent scratch parent.
 */
const scratchRootDirectory = join(
  homedir(),
  'temp',
  'agent',
);

await describe({
  name: createNativeContext.name,
  children: [
    it({
      name: 'keeps overlapping runs separate and leaves no empty Git parent beside the logs',
      fn: async () => {
        expect(nativeScratchBase,).toBe(join(import.meta.dirname, '..', 'node_modules', '.monochromatic',),);
        await mkdir(
          scratchRootDirectory,
          { recursive: true, mode: 0o700, },
        );
        await using fixture = await mkdtempDisposable(join(scratchRootDirectory, 'native-context-',));
        /**
         The same shared directory and prefix for two overlapping native checks.
         */
        const request = {
          base: join(fixture.path, '.monochromatic',),
          prefix: 'monochromatic-git-policy-cli-test-',
        };
        {
          await using first = await createNativeContext(request,);
          expect(dirname(first.path,),).toBe(request.base,);
          await writeFile(join(request.base, 'keep.log',), 'earlier run',);
          {
            await using second = await createNativeContext(request,);
            expect(second.path,).not.toBe(first.path,);
            await writeFile(join(second.path, 'Containerfile',), 'FROM scratch',);
          }
          expect((await readdir(request.base,)).toSorted(),).toEqual([
            'keep.log',
            basename(first.path,),
          ],);
        }
        expect(await readdir(request.base,),).toEqual(['keep.log',],);
      },
    },),
  ],
},);
