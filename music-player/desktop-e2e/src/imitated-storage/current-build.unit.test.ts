/**
 Tests for refusing a release binary that does not come from the sources beside it.

 @module
 */

import {
  mkdtempDisposable,
  utimes,
  writeFile,
} from 'node:fs/promises';
import { join, } from 'node:path';

import {
  describe,
  it,
} from '@monochromatic-dev/test-harness-core/ts';
import { scratchRoot, } from '@monochromatic-dev/test-harness-core/ts/scratch-root.ts';

import { requireCurrentBuild, } from './current-build.ts';

/**
 Seconds since 1970 at which the made binary is dated.
 */
const BUILT = 2_000_000;

/**
 Makes a binary, its dep-info and one source, and says what the check says of them.

 @param sourceAge - seconds the source was written after the binary

 @param namedBinary - file name the dep-info gives the binary

 @param listed - file name the dep-info gives the source

 @returns the refusal's message, or `accepted`
 */
async function verdict({
  sourceAge,
  namedBinary = 'player',
  listed = String.raw`main\ file.rs`,
}: {
  readonly sourceAge: number;
  readonly namedBinary?: string;
  readonly listed?: string;
},): Promise<string> {
  /**
   Folder of this case.
   */
  await using directory = await mkdtempDisposable(join(
    scratchRoot(),
    'current-build-',
  ),);
  /**
   Its path.
   */
  const folder = directory.path;
  /**
   The made binary.
   */
  const binary = join(
    folder,
    'player',
  );
  /**
   The made source, whose name holds a space.
   */
  const source = join(
    folder,
    'main file.rs',
  );
  await writeFile(
    binary,
    '',
  );
  await writeFile(
    source,
    '',
  );
  await writeFile(
    `${binary}.d`,
    `${join(
      folder,
      namedBinary,
    )}: ${folder}/${listed}\n`,
  );
  await utimes(
    binary,
    BUILT,
    BUILT,
  );
  await utimes(
    source,
    BUILT + sourceAge,
    BUILT + sourceAge,
  );
  try {
    await requireCurrentBuild(binary,);
    return 'accepted';
  }
  catch (error: unknown) {
    return String(error,);
  }
}

await describe({
  name: requireCurrentBuild.name,
  children: [
    it({
      name: 'accepts a binary made after its sources',
      fn: async ({ expect, },) => {
        expect(await verdict({ sourceAge: -1, },),).toBe('accepted',);
      },
    },),
    it({
      name: 'refuses a binary older than a source',
      fn: async ({ expect, },) => {
        expect(await verdict({ sourceAge: 1, },),).toContain('main file.rs changed after it was made',);
      },
    },),
    it({
      name: 'refuses a binary that was made at another path',
      fn: async ({ expect, },) => {
        expect(await verdict({
          sourceAge: -1,
          namedBinary: 'elsewhere',
        },),).toContain('was made elsewhere',);
      },
    },),
    it({
      name: 'refuses a binary whose source is gone',
      fn: async ({ expect, },) => {
        expect(await verdict({
          sourceAge: -1,
          listed: 'gone.rs',
        },),).toContain('cannot be read now',);
      },
    },),
  ],
},);
