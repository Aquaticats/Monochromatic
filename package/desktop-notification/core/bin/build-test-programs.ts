#!/usr/bin/env node
/**
 Builds the Rust programs this package's tests run and the library whose every post panics, and prints
 where each is as one line of JSON. Cargo builds only what changed.

 @module
 */

import { join, } from 'node:path';

import { cargoBuiltFiles, } from './cargo-built-files.ts';

/**
 Folder of the C library's package, which holds the programs under `examples`.
 */
const C_LIBRARY = join(
  import.meta.dirname,
  '..',
  '..',
  'c-library',
);

/**
 Its manifest.
 */
const MANIFEST = join(
  C_LIBRARY,
  'Cargo.toml',
);

/**
 Finds one built file by the end of its name.

 @param files - what Cargo said it made

 @param ending - end of the wanted name

 @returns the file

 @throws when Cargo made no such file
 */
function builtFile({
  files,
  ending,
}: {
  readonly files: readonly string[];
  readonly ending: string;
},): string {
  /**
   The file, if there is one.
   */
  const found = files.find(function hasEnding(file,): boolean {
    return file.endsWith(ending,);
  },);
  if (found === undefined)
    throw new Error(`cargo built no file ending with ${ending}`,);
  return found;
}

/**
 The two programs under `examples`.
 */
const examples = await cargoBuiltFiles([
  '--locked',
  '--examples',
  '--manifest-path',
  MANIFEST,
],);

/**
 The library whose every post panics, built as the shipped one is but for the feature, in a target folder
 of its own so that neither build overwrites the other.
 */
const panicking = await cargoBuiltFiles([
  '--release',
  '--locked',
  '--features',
  'panicking-for-tests',
  '--target-dir',
  join(
    C_LIBRARY,
    'target',
    'panicking-for-tests',
  ),
  '--manifest-path',
  MANIFEST,
],);

console.log(JSON.stringify({
  recordingService: builtFile({
    files: examples,
    ending: '/examples/recording_notification_service',
  },),
  postOnce: builtFile({
    files: examples,
    ending: '/examples/post_one_notification_and_exit',
  },),
  panickingLibrary: builtFile({
    files: panicking,
    ending: '/libmonochromatic_desktop_notification_c_library.so',
  },),
},),);
