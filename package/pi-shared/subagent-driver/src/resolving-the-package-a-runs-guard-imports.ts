/**
 Resolves the one package the copied files of a run's guard import, so the copy can carry it.

 `copying-a-runs-own-guard.ts` re-exports nothing of this module; the copy it makes uses the resolver here.

 @module
 */

import {
  readFile,
} from 'node:fs/promises';
import {
  dirname,
  join,
  relative,
} from 'node:path';
import { fileURLToPath, } from 'node:url';
import { errorCodeOf, } from './error-code-of.ts';
import {
  THE_GUARDS_SOURCE_PACKAGE_JSON_NAME,
  type APackageTheGuardsCopyHolds,
} from './names-of-a-runs-own-guard.ts';

//region Constants

/**
 What `indexOf` answers for a value a list does not hold, named because a bare `-1` nests a unary minus inside a comparison.
 */
const NOT_FOUND = -1;

/**
 The folder a manifest sits in, read from the file's own folder outward.
 */
const STEPS_ABOVE_A_FILE: readonly string[] = [
  '.',
  '..',
  '../..',
  '../../..',
  '../../../..',
];

//endregion Constants


//region Types

/**
 One package the copy carries, resolved from the specifier its files import.
 */
type APackageResolved = {
  /**
   The package's name, which is the folder the copy keeps it under.
   */
  readonly packageName: string;

  /**
   The subpath the specifier names, without the leading `./`, which is the key the copy's `exports` map answers.
   */
  readonly subpath: string;

  /**
   The folder holding the file the specifier resolves to, whose files the copy carries.
   */
  readonly sourceFolder: string;

  /**
   The file's path inside the package, which the copy keeps at the same place so its own `exports` map would answer it too.
   */
  readonly pathInThePackage: string;
};

//endregion Types

//region Resolving the package the guard imports

/**
 Finds the folder of a package the copied files import, from the folder a file of it sits in.

 The walk is bounded: a package's manifest is at its root, and four folders above a source file is further than any layout this
 repository uses puts one.

 @param folder - the folder the resolved file sits in

 @param packageName - the name that manifest has to carry

 @returns the package's root folder

 @throws Error when no folder above the file holds a manifest of that name, because the copy would then be a package Node cannot
 place

 @example
 ```ts
 const root = await packageRootAbove({ folder: '/repo/package/caught-value/core/src', packageName: '@monochromatic-dev/caught-value-core' });
 ```
 */
export async function packageRootAbove({
  folder,
  packageName,
}: {
  readonly folder: string;
  readonly packageName: string;
},): Promise<string> {
  /**
   Every folder a package's manifest could sit in, nearest the file first.
   */
  const candidates = STEPS_ABOVE_A_FILE.map(function aFolderAbove(step,) {
    return join(
      folder,
      step,
    );
  },);
  /**
   The name each of those folders' own manifest carries, in the same order.
   */
  const names = await Promise.all(candidates.map(async function nameIn(candidate,) {
    return await manifestOf({ folder: candidate, },);
  },),);
  /**
   Where the manifest naming this package stands, or `NOT_FOUND` when no candidate holds one.
   */
  const at = names.indexOf(packageName,);
  if ((at !== NOT_FOUND)) {
    return candidates[at] ?? folder;
  }
  throw new Error(
    `this run's guard cannot be armed: the package ${packageName} has no manifest naming itself in the folders above ${folder}, so the copy of the guard would import a package Node could not place. Nothing was started.`,
  );
}

/**
 Says whether a value parsed from a manifest is a manifest naming something, and what it names.

 @param manifest - what `JSON.parse` answered

 @returns the name, or empty text when the value names nothing

 @example
 ```ts
 const name = nameInAManifest({ name: '@monochromatic-dev/caught-value-core' });
 ```
 */
function nameInAManifest(manifest: unknown,): string {
  if (((typeof manifest) !== 'object')) {
    return '';
  }
  if ((manifest === null) || (!('name' in manifest))) {
    return '';
  }
  /**
   What that manifest says its own name is.
   */
  const { name, } = manifest;
  return ((typeof name) === 'string') ? name : '';
}

/**
 Reads the name a folder's `package.json` carries.

 @param folder - the folder to read

 @returns the name, or empty text when the folder holds no manifest this code can read

 @example
 ```ts
 const name = await manifestOf({ folder: '/repo/package/caught-value/core' });
 ```
 */
async function manifestOf({ folder, }: { readonly folder: string },): Promise<string> {
  try {
    /**
     What the manifest says, read as text.
     */
    /**
     The manifest's own path, so a failure names the file it read.
     */
    const path = join(
      folder,
      THE_GUARDS_SOURCE_PACKAGE_JSON_NAME,
    );
    /**
     The manifest's own bytes, as text.
     */
    const text = await readFile(
      path,
      'utf8',
    );
    return nameInAManifest(JSON.parse(text,),);
  }
  catch (error) {
    // A folder with no manifest, or one this code cannot read, is not the package's root: the walk goes on.
    if ([
      'ENOENT',
      'ENOTDIR',
    ].includes(errorCodeOf(error,),)) {
      return '';
    }
    throw error;
  }
}

/**
 Resolves one package the copied files import, so the copy can carry it.

 The specifier is resolved from this module, which is a file of the same package as the files being copied, so what it answers is what
 those files' own `import` names. A run's copy cannot resolve it itself: a run folder sits inside no package, so a bare specifier would
 travel up from it into nothing.

 @param specifier - the specifier the copied files write

 @param packageName - the package's name, which is the folder the copy keeps it in

 @param subpath - the subpath the specifier names, without the leading `./`

 @returns where the copy reads it and where inside the package it keeps it

 @throws Error when the specifier resolves to no file, because a copy that left it to the resolver would read a checkout after arming

 @example
 ```ts
 const resolved = await packageOf({ specifier: '@monochromatic-dev/caught-value-core/ts', packageName: '@monochromatic-dev/caught-value-core', subpath: 'ts' });
 ```
 */
export async function packageOf({
  specifier,
  packageName,
  subpath,
}: APackageTheGuardsCopyHolds,): Promise<APackageResolved> {
  /**
   What the specifier resolves to for a file of this package.
   */
  const resolved = fileURLToPath(import.meta.resolve(specifier,),);
  /**
   The package's own root folder.
   */
  const root = await packageRootAbove({
    folder: dirname(resolved,),
    packageName,
  },);
  return {
    packageName,
    subpath,
    sourceFolder: dirname(resolved,),
    pathInThePackage: relative(
      root,
      resolved,
    ),
  };
}

//endregion Resolving the package the guard imports
