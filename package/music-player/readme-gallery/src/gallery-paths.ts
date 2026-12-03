/**
 Where this package's commands read and write: its own build folder, the gallery's asset folder, and the documents its
 list is written into.

 Every path is derived from this module's own location, so a task run from any directory writes the same places, and no
 path is written twice.

 @example
 ```ts
 import { galleryPaths, } from './gallery-paths.ts';

 galleryPaths().assetDirectory; // '<repo>/package/music-player/asset/readme'
 ```

 @packageDocumentation
 */

import { join, } from 'node:path';
import { fileURLToPath, } from 'node:url';

/**
 The folder this package's source sits in.
 */
const SOURCE_DIRECTORY: string = fileURLToPath(new URL(
  '.',
  import.meta.url
),);

/**
 The package's own folder, one level above its source.
 */
export const PACKAGE_ROOT: string = join(
  SOURCE_DIRECTORY,
  '..',
);

/**
 The desktop app's folder, which holds its release binary.
 */
export const APP_DIRECTORY: string = join(
  PACKAGE_ROOT,
  '..',
  'desktop-app',
);

/**
 Where every artifact of a gallery run goes: the library, the sessions, the PNG captures and the two records.
 */
export const BUILD_ROOT: string = join(
  PACKAGE_ROOT,
  'target',
  'gallery',
);

/**
 Where the AVIF files the README links to are committed.
 */
export const ASSET_DIRECTORY: string = join(
  PACKAGE_ROOT,
  '..',
  'asset',
  'readme',
);

/**
 The document the list of captures is written into.
 */
export const CAPTURES_DOCUMENT: string = join(
  PACKAGE_ROOT,
  'doc',
  'captures.md',
);

/**
 The record of the PNG captures, written by the capture command and read by the AVIF command.
 */
export const CAPTURES_RECORD: string = join(
  BUILD_ROOT,
  'captures.json',
);

/**
 The record of every AVIF candidate measured, written by the AVIF command.
 */
export const AVIF_RECORD: string = join(
  BUILD_ROOT,
  'avif-measurements.json',
);

/**
 Every path the commands use, as one object.

 @returns the paths

 @example
 ```ts
 const paths = galleryPaths();
 await readFile(paths.capturesRecord, 'utf8',);
 ```
 */
export function galleryPaths(): {
  readonly appDirectory: string;
  readonly assetDirectory: string;
  readonly avifRecord: string;
  readonly buildRoot: string;
  readonly capturesDocument: string;
  readonly capturesRecord: string;
  readonly packageRoot: string;
} {
  return {
    appDirectory: APP_DIRECTORY,
    assetDirectory: ASSET_DIRECTORY,
    avifRecord: AVIF_RECORD,
    buildRoot: BUILD_ROOT,
    capturesDocument: CAPTURES_DOCUMENT,
    capturesRecord: CAPTURES_RECORD,
    packageRoot: PACKAGE_ROOT,
  };
}
