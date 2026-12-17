/**
 The Node file-sink coverage scenarios stay inside staged throwaway packages
 even when the environment names a log directory: the documented
 `MONOCHROMATIC_LOG_DIRECTORY` override outranks the `process.cwd()` discovery
 the scenarios rely on, so a run must not write records into the caller's real
 log directory or skip the staged layouts.

 @module
 */

import {
  mkdir,
  mkdtempDisposable,
  readdir,
} from 'node:fs/promises';
import { join, } from 'node:path';

import {
  describe,
  expect,
  it,
} from '@monochromatic-dev/test-harness-core/ts';
import { scratchRoot, } from '@monochromatic-dev/test-harness-core/ts/scratch-root.ts';

import { exerciseNodeSinks, } from './coverage-node-sinks.ts';

await describe({
  name: '',
  children: [
    it({
      name: 'writes every file-sink scenario in its own staged folder when MONOCHROMATIC_LOG_DIRECTORY is set',
      fn: async () => {
        /**\n         Disposable fixture root holding the override directory.\n         */
        await using fixture = await mkdtempDisposable(join(scratchRoot(), 'logger-node-sinks-',),);
        /**
         Directory the environment names, which must receive no records.
         */
        const overrideDirectory = join(fixture.path, 'override',);
        await mkdir(overrideDirectory, { recursive: true, },);
        /**
         Previous override restored on dispose.
         */
        const previous = process.env
          .MONOCHROMATIC_LOG_DIRECTORY;
        process.env
          .MONOCHROMATIC_LOG_DIRECTORY = overrideDirectory;
        {
          using _restore = {
            [Symbol.dispose](): void {
              if (previous === undefined)
                delete process.env
                  .MONOCHROMATIC_LOG_DIRECTORY;
              else
                process.env
                  .MONOCHROMATIC_LOG_DIRECTORY = previous;
            },
          };
          await exerciseNodeSinks();
        }
        expect(await readdir(overrideDirectory,),).toEqual([],);
      },
    },),
  ],
},);
