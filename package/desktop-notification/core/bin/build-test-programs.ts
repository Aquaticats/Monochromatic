#!/usr/bin/env node
/**
 Builds the Rust programs this package's tests run and the library whose every post panics, and prints
 where each is as one line of JSON. Cargo builds only what changed. With `--recording-service` it builds
 only the recording service, in the debug profile without debug info. With `--recording-service-from-the-release-build` it
 builds only that example from the release profile the package build already made.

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
 Whether only the recording service is built, in the debug profile without debug info.
 */
const RECORDING_SERVICE_ONLY = process.argv
  .includes('--recording-service',);

/**
 Whether the recording service alone is built from the release profile the package build already made.
 */
const RECORDING_SERVICE_FROM_THE_RELEASE_BUILD = process.argv
  .includes('--recording-service-from-the-release-build',);

/**
 The two programs under `examples`, or only the recording service.
 */
const examples = await cargoBuiltFiles(RECORDING_SERVICE_ONLY
  ? [
    ...(RECORDING_SERVICE_FROM_THE_RELEASE_BUILD
      ? ['--release',]
      : [
        '--config',
        'profile.dev.debug=false',
      ]),
    '--locked',
    '--example',
    'recording_notification_service',
    '--manifest-path',
    MANIFEST,
  ]
  : [
    '--locked',
    '--examples',
    '--manifest-path',
    MANIFEST,
  ],);

/**
 The library whose every post panics, built as the shipped one is but for the feature, in a target folder
 of its own so that neither build overwrites the other. Nothing when only the recording service is asked for.
 */
const panicking = RECORDING_SERVICE_ONLY
  ? []
  : await cargoBuiltFiles([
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

console.log(JSON.stringify(RECORDING_SERVICE_ONLY
  ? {
    recordingService: builtFile({
      files: examples,
      ending: '/examples/recording_notification_service',
    },),
  }
  : {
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
