#!/usr/bin/env node
/**
 Builds `package/fs-id/c-library` for this operating system and processor, and puts the
 file where `src/rust-library.ts` looks for it: `dist/native`.
 
 @module
 */

import { execFile, } from 'node:child_process';
import {
  copyFile,
  mkdir,
  rename,
} from 'node:fs/promises';
import { suffix, } from 'node:ffi';
import { join, } from 'node:path';
import { promisify, } from 'node:util';

/**
 Name Cargo gives the library, from its `Cargo.toml`.
 */
const LIBRARY_NAME = 'monochromatic_fs_id_c_library';

/**
 Checks that one of Cargo's messages lists files it made.
 
 @param message - one parsed line of Cargo's output
 
 @returns whether it has a list of file names
 */
function listsFiles(message: unknown,): message is { readonly filenames: readonly string[]; } {
  return ((typeof message) === 'object') && (message !== null)
    && ('filenames' in message)
    && Array.isArray(message.filenames,);
}

/**
 Promise adapter for running one program.
 */
// oxlint-disable-next-line typescript/strict-void-return -- promisify deliberately ignores Node execFile's ChildProcess return while adapting its callback
const execFileAsync = promisify(execFile,);

/**
 Root folder of this package.
 */
const PACKAGE_DIR = join(
  import.meta.dirname,
  '..',
);

/**
 What Cargo prints, one JSON object on each line.
 */
const { stdout, } = await execFileAsync(
  'cargo',
  [
    'build',
    '--release',
    '--message-format',
    'json-render-diagnostics',
    '--manifest-path',
    join(
      PACKAGE_DIR,
      '..',
      'c-library',
      'Cargo.toml',
    ),
  ],
  { maxBuffer: Number.POSITIVE_INFINITY, },
);

/**
 File Cargo made. Cargo says where it is, because its target folder may be anywhere.
 */
const built = stdout.split('\n',)
  .filter(function isMessage(line,): boolean {
    return line.startsWith('{',);
  },)
  .flatMap(function filesOf(line,): readonly string[] {
    /**
     One thing Cargo reported.
     */
    const message: unknown = JSON.parse(line,);
    return listsFiles(message,) ? message.filenames : [];
  },)
  .find(function isSharedLibrary(name,): boolean {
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
  `fs-id-${process.platform}-${process.arch}.${suffix}`,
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
