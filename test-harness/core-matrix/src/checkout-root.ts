/**
 Finds the checkout root whose files a container mounts and a host cell runs against.
 */

import {
  findRootCached,
  GIT_REPOSITORY,
} from '@monochromatic-dev/fs-path-core/ts';

/**
 Finds the checkout root whose files a container mounts and a host cell runs against.

 @param cwd - optional start directory; defaults to the process working directory

 @returns the checkout root of the directory the matrix runs in

 @example
 ```ts
 const root = await matrixCheckoutRoot();
 ```
 */
export async function matrixCheckoutRoot(
  { cwd, }: { readonly cwd?: string; } = {},): Promise<string> {
  return await findRootCached({
    marker: GIT_REPOSITORY,
    ...(cwd === undefined ? {} : { cwd, }),
  },);
}
