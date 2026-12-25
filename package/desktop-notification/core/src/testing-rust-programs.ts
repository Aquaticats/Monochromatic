/**
 The Rust programs this package's tests need, built with Cargo before the first test. Cargo builds only
 what changed.

 @module
 */

import { join, } from 'node:path';

import { cargoBuiltFiles, } from '../bin/cargo-built-files.ts';

/**
 Manifest of the C library's package, which holds the programs for tests.
 */
const MANIFEST = join(
  import.meta.dirname,
  '..',
  '..',
  'c-library',
  'Cargo.toml',
);

/**
 Target folder of the library that panics, apart from the ordinary one so neither build overwrites the other.
 */
const PANICKING_TARGET = join(
  import.meta.dirname,
  '..',
  '..',
  'c-library',
  'target',
  'panicking-for-tests',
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
 Builds the programs and the library the tests use.

 @returns where each is

 @throws when Cargo is missing or a build fails

 @example
 ```ts
 const programs = await buildRustPrograms();
 ```
 */
export async function buildRustPrograms(): Promise<{
  readonly recordingService: string;
  readonly postOnce: string;
  readonly panickingLibrary: string;
}> {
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
   The library whose every post panics, built as the shipped one is but for the feature.
   */
  const panicking = await cargoBuiltFiles([
    '--release',
    '--locked',
    '--features',
    'panicking-for-tests',
    '--target-dir',
    PANICKING_TARGET,
    '--manifest-path',
    MANIFEST,
  ],);
  return {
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
  };
}
