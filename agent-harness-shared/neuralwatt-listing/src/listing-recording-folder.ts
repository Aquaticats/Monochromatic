/**
 Locates the folder the Neuralwatt listing recording modules are written into.

 @module
 */

import { stat, } from 'node:fs/promises';

//region Layout

/**
 Folder the generated modules are written into, relative to this package's
 source folder. Git ignores it, and the build writes it before bundling.
 */
const GENERATED_FOLDER = 'generated';

/**
 Source folder the generated modules sit in, beside the modules that read them.
 */
const SOURCE_FOLDER = 'src';

/**
 Folders this module may sit in, to the package root: the source layout, and the
 built layout two folders deeper.
 */
const PACKAGE_ROOT_HOPS = [
  '../',
  '../../../',
] as const;

//endregion Layout

//region Folder

/**
 Whether one folder holds the package manifest, which is what makes it this
 package's root.

 @param folder - folder URL to probe

 @returns `true` when the folder holds a `package.json`
 */
async function holdsPackageManifest(folder: URL,): Promise<boolean> {
  /**
   The manifest's own directory entry, absent when the folder has none.
   */
  const entry = await stat(
    new URL(
      'package.json',
      folder,
    ),
    { throwIfNoEntry: false, },
  );
  return entry !== undefined;
}

/**
 This package's root folder: the first candidate hop from this module that holds
 a `package.json`. The walk keeps the recording beside the source in both
 layouts, since the built copy sits two folders deeper than the source.

 @returns `file:` URL of the package root, with a trailing separator
 */
async function packageRootUrl(): Promise<URL> {
  /**
   Candidate package roots, one per layout this module is emitted into.
   */
  const candidates = PACKAGE_ROOT_HOPS.map(function toCandidate(hops: string,) {
    return new URL(
      hops,
      import.meta.url,
    );
  },);
  /**
   Manifest probes, one per candidate, resolved together so the walk never
   awaits inside a loop.
   */
  const probes = await Promise.all(candidates.map(holdsPackageManifest,),);
  /**
   Index of the first candidate that holds the manifest.
   */
  const index = probes.indexOf(true,);
  return index === (-1)
    ? new URL(
      './',
      import.meta.url,
    )
    : (candidates[index] ?? new URL(
      './',
      import.meta.url,
    ));
}

/**
 The generated folder's URL, inside this package's source tree: the folder Git
 ignores and the build writes.

 @returns `file:` URL of `<package root>/src/generated/`, with a trailing
 separator

 @example
 ```ts
 const folder = await recordingFolderUrl();
 ```
 */
export async function recordingFolderUrl(): Promise<URL> {
  return new URL(
    `${SOURCE_FOLDER}/${GENERATED_FOLDER}/`,
    await packageRootUrl(),
  );
}

//endregion Folder
