/**
 How a ReactOS bake that failed is reported: the error that names the build and
 what failed, and a picture of the machine's screen saved beside the images, so
 the failure can be looked at after the bake's machine is gone. Split out of
 `template-reactos.ts`, which bakes.

 @module
 */

import { join, } from 'node:path';
import { tagged, } from '@monochromatic-dev/logger-core/ts';

import {
  IMAGES_DIR,
  VM_PREFIX,
} from './config.ts';
import type { ReactosBuild, } from './reactos-builds.ts';
import { virsh, } from './virsh.ts';

/**
 Logger root for mvm after removing the package log shim.

 @example
 ```ts
 const rl = tagged({ tag: someFunction.name, l, },);
 ```
 */
const l = tagged({ tag: 'mvm', },);

//region Failure

/**
 Stands for a picture of a failed machine's screen that could not be taken.
 */
export const NO_PICTURE: unique symbol = Symbol('stands for a picture of a failed screen that could not be taken',);

/**
 Thrown when a build does not install or does not answer once installed. The
 caller remembers the build as failed and may try the one before it.

 @example
 ```ts
 throw new ReactosBakeError({ build, picturePath: '/x.png', stage: 'install', cause });
 ```
 */
export class ReactosBakeError extends Error {
  /**
   The build that failed.
   */
  readonly buildId: string;
  /**
   Where a picture of the machine's screen at the failure was saved, or
   {@link NO_PICTURE} when none could be taken.
   */
  readonly picturePath: string | typeof NO_PICTURE;

  /**
   @param build - the build that failed

   @param cause - the failure underneath

   @param picturePath - the saved picture of the screen, when there is one

   @param stage - what failed, in words
   */
  constructor({
    build,
    cause,
    picturePath,
    stage,
  }: {
    readonly build: ReactosBuild;
    readonly cause: unknown;
    readonly picturePath: string | typeof NO_PICTURE;
    readonly stage: string;
  },) {
    super(
      `ReactOS build ${build.id} failed: ${stage}: ${String(cause,)}${
        (picturePath === NO_PICTURE) ? '' : `; a picture of its screen is at ${picturePath}`
      }`,
      { cause, },
    );
    this.name = 'ReactosBakeError';
    this.buildId = build.id;
    this.picturePath = picturePath;
  }
}

/**
 Saves a picture of a bake machine's screen next to the images, so a failed build
 can be looked at after its machine is gone.

 @param build - the build being baked

 @param name - the bake machine's name without the mvm- prefix

 @returns the picture's path, or {@link NO_PICTURE} when none could be taken

 @example
 ```ts
 const picture = await pictureOfFailure({ build, name: 'template-bake-reactos-pid4321-1f2e3d4c' });
 ```
 */
export async function pictureOfFailure({
  build,
  name,
}: {
  readonly build: ReactosBuild;
  readonly name: string;
},): Promise<string | typeof NO_PICTURE> {
  /**
   Where the picture goes.
   */
  const picturePath = join(
    IMAGES_DIR,
    reactosFailurePictureName(build.id,),
  );
  try {
    await virsh({ args: [
      'screenshot',
      `${VM_PREFIX}${name}`,
      '--file',
      picturePath,
    ], },);
    return picturePath;
  }
  catch (error) {
    tagged({
      tag: pictureOfFailure.name,
      l,
    },)
      .info(`no picture of the failed install of ${build.id} could be taken: ${String(error,)}`,);
    return NO_PICTURE;
  }
}

/**
 Name of the picture of a failed build's screen in the images folder.

 @param buildId - the build's own name

 @returns the file name

 @example
 ```ts
 reactosFailurePictureName('0.4.17-dev-1443-ga9f9b6b'); // => 'reactos-build-failed-0.4.17-dev-1443-ga9f9b6b.png'
 ```
 */
export function reactosFailurePictureName(buildId: string,): string {
  return `reactos-build-failed-${buildId}.png`;
}

//endregion Failure
