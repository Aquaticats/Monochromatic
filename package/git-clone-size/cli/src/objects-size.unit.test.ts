/**
 Tests that the object-store directory walk tolerates a file that vanishes or
 cannot be statted mid-walk, and still sums files it can stat.
 
 @module
 */

import {
  chmod,
  mkdir,
  mkdtempDisposable,
  writeFile,
} from 'node:fs/promises';
import { join, } from 'node:path';

import {
  describe,
  expect,
  it,
} from '@monochromatic-dev/test-harness-core/ts';
import { scratchRoot, } from '@monochromatic-dev/test-harness-core/ts/scratch-root.ts';

import { isMeasured, } from './measure.ts';
import { dirSize, } from './objects-size.ts';

/**
 Mode that lets the directory be listed but denies the execute bit `stat` needs
 on a child entry.
 */
const LIST_WITHOUT_SEARCH_MODE = 0o400;

/**
 Mode that lets the fixture be removed when its scope ends.
 */
const RESTORED_DIRECTORY_MODE = 0o700;

await describe({
  name: dirSize.name,
  children: [
    it({
      name: 'skips a file that cannot be statted mid-walk instead of rejecting the whole measurement',
      fn: async ({ expect, }) => {
        await using fixture = await mkdtempDisposable(join(
          scratchRoot(),
          'gcs-objects-size-stat-',
        ),);
        const objects = join(
          fixture.path,
          'objects',
        );
        await mkdir(objects,);
        await writeFile(
          join(objects, 'object',),
          'bytes',
        );
        await chmod(
          objects,
          LIST_WITHOUT_SEARCH_MODE,
        );
        await using restore = {
          async [Symbol.asyncDispose](): Promise<void> {
            await chmod(
              objects,
              RESTORED_DIRECTORY_MODE,
            );
          },
        };

        const bytes = await dirSize({ path: objects, },);

        expect(isMeasured(bytes,),).toBe(true,);
        expect(bytes,).toBe(0,);
      },
    }),

    it({
      name: 'still sums every regular file when each can be statted',
      fn: async ({ expect, }) => {
        await using fixture = await mkdtempDisposable(join(
          scratchRoot(),
          'gcs-objects-size-readable-',
        ),);
        const objects = join(
          fixture.path,
          'objects',
        );
        const content = 'file content';
        await mkdir(objects,);
        await writeFile(
          join(objects, 'object',),
          content,
        );

        const bytes = await dirSize({ path: objects, },);

        expect(isMeasured(bytes,),).toBe(true,);
        expect(bytes,).toBe(Buffer.byteLength(content,),);
      },
    }),
  ],
},);
