#!/usr/bin/env node
/**
 Builds `package/desktop-notification/c-library` for this operating system and processor, and puts the
 file where `src/rust-library.ts` looks for it: `dist/native`.

 @module
 */

import {
  copyFile,
  mkdir,
  rename,
} from 'node:fs/promises';
import { suffix, } from 'node:ffi';
import { join, } from 'node:path';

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
console.log(`built ${placed}`,);
