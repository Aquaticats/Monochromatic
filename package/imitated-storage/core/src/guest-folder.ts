/**
 Puts this package into the folder a guest is given, so that the sources there can import it by its name and the folder
 needs nothing else: no package manager, no network.

 @packageDocumentation
 */

import {
  cp,
  mkdir,
  symlink,
} from 'node:fs/promises';
import { join, } from 'node:path';
import { fileURLToPath, } from 'node:url';

/**
 This package's own folder.
 */
const PACKAGE_FOLDER = fileURLToPath(new URL(
  '..',
  import.meta.url,
),);

/**
 What the package is called in the guest folder, beside the caller's sources.
 */
const COPY = 'imitated-storage-core';

/**
 The scope of the package's name.
 */
const SCOPE = '@monochromatic-dev';

/**
 Copies this package into a folder of sources and links it where Node looks for packages by name.

 The copy lies beside `node_modules` and not inside it, because Node refuses to run TypeScript from a file under
 `node_modules`; a link there is followed to the copy.

 @param folder - folder that the guest receives and runs its sources from

 @example
 ```ts
 await placeInGuestFolder({ folder: '/home/a/temp/agent/stage/sources', },);
 ```
 */
export async function placeInGuestFolder({ folder, }: { readonly folder: string; },): Promise<void> {
  /**
   Where Node finds packages of the scope.
   */
  const scope = join(
    folder,
    'node_modules',
    SCOPE,
  );
  await mkdir(
    scope,
    { recursive: true, },
  );
  await Promise.all([
    'package.json',
    'src',
  ].map(async function copyPart(part,): Promise<void> {
    await cp(
      join(
        PACKAGE_FOLDER,
        part,
      ),
      join(
        folder,
        COPY,
        part,
      ),
      { recursive: true, },
    );
  },),);
  await symlink(
    join(
      '../..',
      COPY,
    ),
    join(
      scope,
      COPY,
    ),
  );
}
