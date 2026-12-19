/**
 Which qcow2 `:import` copies, and what it says when there is none.

 `:import` used to read a checkout's own `output/` folder. Since the builder writes into the account's cache folder,
 an image built there is the one the command reads. An image a run built before the move still sits in the checkout
 that built it, and this command names it instead of reading, moving or deleting it: from a worktree that folder is
 a copy of whatever the checkout held when the worktree was made, so importing it would define the guest from an
 image nobody chose.
 */
import { stat, } from 'node:fs/promises';
import { dirname, } from 'node:path';

import { caughtValueText, } from '@monochromatic-dev/caught-value-core/ts';
import { tagged, } from '@monochromatic-dev/logger-core/ts';

import { l, } from './logger.ts';

/**
 Raised when the cache folder holds no built qcow2, whatever a checkout may still hold.

 The message names both places that were looked at, so a person can tell an image that was never built from one
 built somewhere this command does not read, and gives the commands that promote an older image by hand.

 @example
 ```ts
 throw new NoBuiltImageError({
   builtQcow2Path: '/home/user/.cache/monochromatic-dev/vm-builder/output/qcow2/disk.qcow2',
   retiredQcow2Path: '/repo/package/vm-builder/cli/output/qcow2/disk.qcow2',
 });
 ```
 */
export class NoBuiltImageError extends Error {
  /**
   @param builtQcow2Path - path in the cache folder the command looked in

   @param retiredQcow2Path - checkout path an older version of this package wrote
   */
  constructor(
    {
      builtQcow2Path,
      retiredQcow2Path,
    }: {
      readonly builtQcow2Path: string;
      readonly retiredQcow2Path: string;
    },
  ) {
    super(
      `no qcow2 to import: looked in the account's cache folder at ${builtQcow2Path}, where a build run from any checkout or worktree now writes, and a build made before the output moved still sits in the checkout that made it, at ${retiredQcow2Path}. Nothing was moved or deleted. Build one with: pants --no-pantsd export-codegen //package/vm-builder/cli:run, or promote the older image yourself with: mkdir --parents ${dirname(builtQcow2Path,)} && sudo cp ${retiredQcow2Path} ${builtQcow2Path}`,
    );
    this.name = 'NoBuiltImageError';
  }
}

/**
 Checks that a whole built image stands where `:import` copies from.

 @param builtQcow2Path - image in the account's cache folder

 @param retiredQcow2Path - image an older version of this package left in the checkout, named in the refusal

 @throws {@link NoBuiltImageError} when no file stands at {@link builtQcow2Path}

 @example
 ```ts
 await requireBuiltImage({ builtQcow2Path: paths.builderQcow2Path, retiredQcow2Path: paths.retiredBuilderQcow2Path },);
 ```
 */
export async function requireBuiltImage(
  {
    builtQcow2Path,
    retiredQcow2Path,
  }: {
    readonly builtQcow2Path: string;
    readonly retiredQcow2Path: string;
  },
): Promise<void> {
  /**
   Logger for the probe's own record.
   */
  const rl = tagged({
    tag: requireBuiltImage.name,
    l,
  },);
  try {
    /**
     What stands at the path, so a directory that received the name is not read as an image.
     */
    const entry = await stat(builtQcow2Path,);
    if (!entry.isFile())
      throw new NoBuiltImageError({
        builtQcow2Path,
        retiredQcow2Path,
      },);
  }
  catch (error) {
    if (error instanceof NoBuiltImageError)
      throw error;
    rl.debug(`no file at ${builtQcow2Path}: ${caughtValueText(error,)}`,);
    throw new NoBuiltImageError({
      builtQcow2Path,
      retiredQcow2Path,
    },);
  }
}
