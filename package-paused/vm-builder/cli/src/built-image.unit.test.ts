/**
 The image `:import` copies and the refusal it gives when the cache folder holds none, checked with fixture directories
 so no case reads a real cache folder or checkout.
 */

import {
  mkdir,
  mkdtempDisposable,
  writeFile,
} from 'node:fs/promises';
import {
  dirname,
  join,
} from 'node:path';

import {
  describe,
  expect,
  it,
} from '@monochromatic-dev/test-harness-core/ts';
import { scratchRoot, } from '@monochromatic-dev/test-harness-core/ts/scratch-root.ts';

import {
  NoBuiltImageError,
  requireBuiltImage,
} from '../dist/final/node/built-image.mjs';

//region Fixtures

/**
 Image in the cache folder every case passes, spelled inside the case's own fixture folder.
 */
const FIXTURE_QCOW2_SEGMENTS: readonly string[] = [
  'cache',
  'output',
  'qcow2',
  'disk.qcow2',
];

/**
 Image an older version of this package left in a checkout, inside the same fixture folder.
 */
const RETIRED_QCOW2_SEGMENTS: readonly string[] = [
  'checkout',
  'output',
  'qcow2',
  'disk.qcow2',
];

/**
 Writes a file at a path inside a fixture folder, making the folders above it.

 @param root - fixture folder the path is built under

 @param segments - path of the file below that folder

 @param text - what the file holds
 */
async function writeAt(root: string, segments: readonly string[], text: string,): Promise<void> {
  /**
   Absolute path of the file the case wants.
   */
  const path = join(
    root,
    ...segments,
  );
  await mkdir(
    dirname(path,),
    { recursive: true, },
  );
  await writeFile(path, text,);
}

/**
 Awaits an operation and returns its rejection reason, so a case reads the refusal.

 @param operation - Call expected to reject

 @returns The rejection reason, or `undefined` when the operation fulfilled
 */
async function rejectionOf(operation: Promise<unknown>,): Promise<unknown> {
  try {
    await operation;
  }
  catch (error) {
    return error;
  }
  return undefined;
}

//endregion Fixtures

await describe({
  name: '',
  children: [
    describe({
      name: requireBuiltImage.name,
      children: [
        it({
          name: 'accepts the image a run built into the cache folder',
          fn: async () => {
            await using fixture = await mkdtempDisposable(join(
              scratchRoot(),
              'vm-builder-image-there-',
            ),);
            await writeAt(fixture.path, FIXTURE_QCOW2_SEGMENTS, 'disk image',);
            /**
             What the check answered, which the case expects to be nothing.
             */
            const refusal = await rejectionOf(requireBuiltImage({
              builtQcow2Path: join(
                fixture.path,
                ...FIXTURE_QCOW2_SEGMENTS,
              ),
              retiredQcow2Path: join(
                fixture.path,
                ...RETIRED_QCOW2_SEGMENTS,
              ),
            },),);
            expect(refusal,).toBeUndefined();
          },
        },),
        it({
          name: 'refuses when the cache folder holds no image, naming both places it looked',
          fn: async () => {
            await using fixture = await mkdtempDisposable(join(
              scratchRoot(),
              'vm-builder-image-absent-',
            ),);
            /**
             Path in the cache folder the command reads.
             */
            const builtQcow2Path = join(
              fixture.path,
              ...FIXTURE_QCOW2_SEGMENTS,
            );
            /**
             Path in a checkout an older build sits at.
             */
            const retiredQcow2Path = join(
              fixture.path,
              ...RETIRED_QCOW2_SEGMENTS,
            );
            /**
             Why the check refused.
             */
            const caught = await rejectionOf(requireBuiltImage({
              builtQcow2Path,
              retiredQcow2Path,
            },),);
            expect(caught,).toBeInstanceOf(NoBuiltImageError,);
            expect((caught as Error).message,).toContain(builtQcow2Path,);
            expect((caught as Error).message,).toContain(retiredQcow2Path,);
          },
        },),
        it({
          name: 'reads nothing of the older checkout image, so a refusal is the same whether one is there or not',
          fn: async () => {
            await using fixture = await mkdtempDisposable(join(
              scratchRoot(),
              'vm-builder-image-retired-only-',
            ),);
            await writeAt(fixture.path, RETIRED_QCOW2_SEGMENTS, 'older disk image',);
            /**
             Path in the cache folder the command reads.
             */
            const builtQcow2Path = join(
              fixture.path,
              ...FIXTURE_QCOW2_SEGMENTS,
            );
            /**
             Why the check refused.
             */
            const caught = await rejectionOf(requireBuiltImage({
              builtQcow2Path,
              retiredQcow2Path: join(
                fixture.path,
                ...RETIRED_QCOW2_SEGMENTS,
              ),
            },),);
            expect(caught,).toBeInstanceOf(NoBuiltImageError,);
            expect((caught as Error).message,).toContain('Nothing was moved or deleted',);
            expect((caught as Error).message,).toContain(`sudo cp ${join(
              fixture.path,
              ...RETIRED_QCOW2_SEGMENTS,
            )} ${builtQcow2Path}`,);
          },
        },),
        it({
          name: 'refuses when a directory stands where the image should be',
          fn: async () => {
            await using fixture = await mkdtempDisposable(join(
              scratchRoot(),
              'vm-builder-image-directory-',
            ),);
            /**
             Path in the cache folder the command reads.
             */
            const builtQcow2Path = join(
              fixture.path,
              ...FIXTURE_QCOW2_SEGMENTS,
            );
            await mkdir(builtQcow2Path, { recursive: true, },);
            /**
             Why the check refused, when a directory stands where the image should be.
             */
            const caught = await rejectionOf(requireBuiltImage({
              builtQcow2Path,
              retiredQcow2Path: join(
                fixture.path,
                ...RETIRED_QCOW2_SEGMENTS,
              ),
            },),);
            expect(caught,).toBeInstanceOf(NoBuiltImageError,);
          },
        },),
      ],
    },),
  ],
},);
