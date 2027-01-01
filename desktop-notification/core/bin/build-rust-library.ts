#!/usr/bin/env node
/**
 Builds `package/desktop-notification/c-library` for this operating system and processor, and puts the
 file where `src/rust-library.ts` looks for it: `dist/native`. A library that is there already stays when nothing it is
 built from has changed; a file beside it says what that was.

 @module
 */

import {
  access,
  copyFile,
  mkdir,
  readFile,
  rename,
  rm,
  writeFile,
} from 'node:fs/promises';
import { suffix, } from 'node:ffi';
import { join, } from 'node:path';

import { whatTheLibraryIsBuiltFrom, } from '../src/what-the-library-is-built-from.ts';
import { cargoBuiltFiles, } from './cargo-built-files.ts';

/**
 Name Cargo gives the library, from its `Cargo.toml`.
 */
const LIBRARY_NAME = 'monochromatic_desktop_notification_c_library';

/**
 Root folder of this package.
 */
const PACKAGE_DIR = join(
  import.meta.dirname,
  '..',
);

/**
 Folder of the finished files.
 */
const nativeDir = join(
  PACKAGE_DIR,
  'dist',
  'native',
);
/**
 Place `src/rust-library.ts` reads.
 */
const placed = join(
  nativeDir,
  `desktop-notification-${process.platform}-${process.arch}.${suffix}`,
);
/**
 File that says what the library beside it is built from.
 */
const record = `${placed}.built-from.txt`;

/**
 Whether the library is there and is built from exactly this.

 @param digest - digest of what it would be built from now

 @returns whether a build would only make the same library again
 */
async function isBuiltFrom(digest: string,): Promise<boolean> {
  try {
    await access(placed,);
    return (await readFile(
      record,
      'utf8',
    )) === digest;
  }
  catch (error) {
    if (
      Error.isError(error,)
        && ('code' in error)
        && (error.code === 'ENOENT')
    ) return false;
    throw error;
  }
}

/**
 Compiles the library and puts it in its place.

 @throws when the build fails or made no library
 */
async function compileTheLibrary(): Promise<void> {
  /**
   Files Cargo made.
   */
  const files = await cargoBuiltFiles([
    '--release',
    '--locked',
    '--manifest-path',
    join(
      PACKAGE_DIR,
      '..',
      'c-library',
      'Cargo.toml',
    ),
  ],);

  /**
   The library among them.
   */
  const built = files.find(function isSharedLibrary(name,): boolean {
    return name.endsWith(`${LIBRARY_NAME}.${suffix}`,);
  },);
  if (built === undefined)
    throw new Error(`cargo named no .${suffix} file for ${LIBRARY_NAME}`,);
  /**
   Name of the copy until it is whole, so a running program never opens half a file.
   */
  const unfinished = `${placed}.${String(process.pid,)}`;
  await mkdir(
    nativeDir,
    { recursive: true, },
  );
  await copyFile(
    built,
    unfinished,
  );
  await rename(
    unfinished,
    placed,
  );
}

/**
 What the library is built from now, taken before the build, so a file changed during it leads to another build.
 */
const { digest, } = await whatTheLibraryIsBuiltFrom({ packageFolder: PACKAGE_DIR, },);
if (await isBuiltFrom(digest,))
  console.log(`kept ${placed}: nothing it is built from has changed`,);
else {
  // The record goes first and comes back last, so a build that ends halfway never leaves one that is not true.
  await rm(
    record,
    { force: true, },
  );
  await compileTheLibrary();
  await writeFile(
    record,
    digest,
  );
  console.log(`built ${placed}`,);
}
