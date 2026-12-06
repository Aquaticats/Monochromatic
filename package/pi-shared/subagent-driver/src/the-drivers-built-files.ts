/**
 What the driver's own built files are, what the record of the last build of them says, and whether they are the ones a checkout's
 commit produces.

 A merge changes this package's sources and rebuilds nothing: `dist/final/node` is a build product Git ignores, so the launcher a pass
 hands its batches to, and every command a batch's rounds run, are files a build writes. This module holds the half of that which reads
 the built folder: what each file holds, and how that compares with the record of the last build. The half that builds, claims and
 records is `./bringing-the-drivers-built-files-up-to-date.ts`.

 @module
 */

import { readdir, } from 'node:fs/promises';
import { join, } from 'node:path';
import {
  type BuiltFilesStamp,
  stampIsCurrentFor,
} from './built-files-of-the-pi-plugins.ts';
import { errorCodeOf, } from './error-code-of.ts';
import {
  REFRESH_FOLDER_NAME,
  fingerprintOf,
} from './the-record-and-the-claim-of-a-pi-plugins-refresh.ts';

//region Constants

/**
 The package this module reads the built files of, as its folder below the checkout, which names it in the record, in git's pathspec
 and in every line a start prints.
 */
export const DRIVER_PACKAGE_NAME = 'package/pi-shared/subagent-driver';

/**
 The folder below the package that a build writes its files into.
 */
export const BUILT_FOLDER_PARTS: readonly string[] = [
  'dist',
  'final',
  'node',
];

/**
 The extension of the files a build writes, which is one kind of entry every command of this package has in the built folder.
 */
const BUILT_FILE_EXTENSION = '.mjs';

/**
 The entry of the package's own library, which is the built file the build is judged by and the file a type check reads.
 */
export const BUILT_ENTRY_NAME = 'index.mjs';

/**
 The file this checkout's record of the last build of the driver is kept in, inside the folder the plugin refresh keeps its own record
 in.
 */
export const DRIVERS_BUILT_FILES_STAMP_FILE_NAME = 'pi-shared-subagent-driver-built-files.json';

/**
 The name one build of the driver's files is claimed under, beside the plugin refresh's claim and of the same shape.
 */
export const DRIVERS_BUILT_FILES_CLAIM_NAME = 'pi-shared-subagent-driver-built-files';

/**
 The codes the operating system answers a folder that is not there, which is a package this checkout has never built.
 */
const ABSENT_FOLDER_CODES: ReadonlySet<string> = new Set<string>([
  'ENOENT',
  'ENOTDIR',
]);

//endregion Constants

//region What one built file holds

/**
 One built file as it stands on disk: where it lies below the package folder, and the hash of what it holds.
 */
export type BuiltFilePrint = {
  /**
   The file's path below the driver's folder, which is the key the record keeps it under.
   */
  readonly name: string;

  /**
   The hash of what the file holds.
   */
  readonly fingerprint: string;
};

/**
 The record of the last build of one checkout's driver, when the checkout holds one.
 */
export type DriversBuiltFilesRecord = {
  /**
   The record, absent when the folder holds none, which is a checkout no build has recorded.
   */
  readonly stamp?: BuiltFilesStamp;

  /**
   What the reader answered when the record is there and cannot be read, absent when it could be read or is not there.
   */
  readonly unreadable?: string;
};

/**
 The folder this package's built files are written into, below the folder the package lies in.

 @param driverFolder - the folder this package lies in

 @returns the built folder's path

 @example
 ```ts
 const built = builtFolderIn({ driverFolder: '/repo/package/pi-shared/subagent-driver', });
 ```
 */
export function builtFolderIn({ driverFolder, }: { readonly driverFolder: string },): string {
  return join(
    driverFolder,
    ...BUILT_FOLDER_PARTS,
  );
}

/**
 The folder a checkout keeps the record of the last build and the claim of a build in.

 @param checkoutFolder - the checkout

 @returns the folder's path

 @example
 ```ts
 const records = recordsFolderIn({ checkoutFolder: '/repo', });
 ```
 */
export function recordsFolderIn({ checkoutFolder, }: { readonly checkoutFolder: string },): string {
  return join(
    checkoutFolder,
    REFRESH_FOLDER_NAME,
  );
}

/**
 Reads the names in a built folder, and answers an empty list for a folder no build has written, which is a package this checkout has
 never built.

 @param builtFolder - the folder a build writes its files into

 @returns the names the folder holds, or none when the folder is not there

 @throws whatever a reader answers other than a folder that is not there

 @example
 ```ts
 const names = await namesInABuiltFolder({ builtFolder: '/repo/package/x/dist/final/node', },);
 ```
 */
async function namesInABuiltFolder({ builtFolder, }: { readonly builtFolder: string },): Promise<readonly string[]> {
  try {
    return await readdir(builtFolder,);
  }
  catch (error) {
    if (!ABSENT_FOLDER_CODES.has(errorCodeOf(error,) ?? '')) {
      throw error;
    }
    return [];
  }
}

/**
 Reads what every built file of the driver holds now, or nothing when the checkout has never built the package.

 @param builtFolder - the folder a build writes its files into

 @returns one print per built file, ordered by name so a record of them is one text

 @throws whatever a reader answers other than a folder that is not there, which the caller reports as a stopped build

 @example
 ```ts
 const prints = await printsIn({ builtFolder: '/repo/package/pi-shared/subagent-driver/dist/final/node', },);
 ```
 */
export async function printsIn({ builtFolder, }: { readonly builtFolder: string },): Promise<readonly BuiltFilePrint[]> {
  /**
   The names in the built folder, when it is there at all.
   */
  const names = await namesInABuiltFolder({ builtFolder, },);
  /**
   The built files among them, in one order so the record of one build is one text.
   */
  const built = names
    .filter(function isABuiltFile(name: string,): boolean {
      return name.endsWith(BUILT_FILE_EXTENSION,);
    },)
    .toSorted();
  return await Promise.all(built.map(async function printOf(name: string,): Promise<BuiltFilePrint> {
    /**
     The file's path, which is what the record keeps its fingerprint under.
     */
    const path = join(
      builtFolder,
      name,
    );
    /**
     What the file held when this was read.
     */
    const read = await fingerprintOf({ path, },);
    return {
      name: join(
        ...BUILT_FOLDER_PARTS,
        name,
      ),
      fingerprint: read.fingerprint,
    };
  },),);
}

/**
 Reads the record of the last build as the `files` field a build of the driver leaves.

 @param prints - what the built files hold

 @returns one fingerprint per built file, keyed by the file's path below the package

 @example
 ```ts
 const files = filesOfTheBuild({ prints, });
 ```
 */
export function filesOfTheBuild({ prints, }: { readonly prints: readonly BuiltFilePrint[] },): Readonly<Record<string, string>> {
  /**
   The fingerprints, one per built file.
   */
  const files: Record<string, string> = {};
  for (const print of prints) {
    files[print.name] = print.fingerprint;
  }
  return files;
}

/**
 Says whether every built file on disk is the one the record says a build left.

 @param record - what the checkout's record says, which holds no record when the folder holds none

 @param prints - what the built files hold now

 @returns whether the record names each of them with the bytes it holds

 @example
 ```ts
 const same = sameAsTheRecord({ record, prints, });
 ```
 */
export function sameAsTheRecord({
  record,
  prints,
}: {
  readonly record: DriversBuiltFilesRecord;
  readonly prints: readonly BuiltFilePrint[];
},): boolean {
  /**
   The record, when the checkout holds one.
   */
  const { stamp, } = record;
  if (stamp === undefined) {
    return false;
  }
  return prints.every(function isTheRecords(print: BuiltFilePrint,): boolean {
    return stamp.files[print.name] === print.fingerprint;
  },);
}

/**
 Says whether the files on disk are the ones the commit would produce, as far as the record and the disk can say.

 A checkout that holds no built file at all is not current whatever the record names: a record is written by a build that left files,
 and a start that found none would otherwise start a launcher that is not there.

 @param record - what the checkout's record says

 @param head - the commit the checkout stands at

 @param prints - what the built files hold now

 @returns whether nothing is owed

 @example
 ```ts
 const current = isCurrent({ record, head: 'cafef00d', prints, });
 ```
 */
export function isCurrent({
  record,
  head,
  prints,
}: {
  readonly record: DriversBuiltFilesRecord;
  readonly head: string;
  readonly prints: readonly BuiltFilePrint[];
},): boolean {
  if (prints.length === 0) {
    return false;
  }
  if (!stampIsCurrentFor({
    recorded: record,
    head,
  },)) {
    return false;
  }
  return sameAsTheRecord({
    record,
    prints,
  },);
}

/**
 Reads what each built file held before a build, so a build's own answer can be compared with it.

 @param before - what the built files held before the build

 @returns each file's path below the package, against the hash it held

 @example
 ```ts
 const was = fingerprintsBefore({ before, });
 ```
 */
function fingerprintsBefore({ before, }: { readonly before: readonly BuiltFilePrint[] },): ReadonlyMap<string, string> {
  /**
   The fingerprints before the build, one per built file.
   */
  const was = new Map<string, string>();
  for (const print of before) {
    was.set(
      print.name,
      print.fingerprint,
    );
  }
  return was;
}

/**
 Counts the built files a build changed: one whose bytes differ from the build before it, one that was not there before, and one the
 build no longer writes.

 @param before - what the built files held before the build

 @param after - what they hold after it

 @returns how many files the build changed

 @example
 ```ts
 const changed = changedCount({ before, after, });
 ```
 */
export function changedCount({
  before,
  after,
}: {
  readonly before: readonly BuiltFilePrint[];
  readonly after: readonly BuiltFilePrint[];
},): number {
  /**
   What each built file held before the build.
   */
  const was = fingerprintsBefore({ before, },);
  /**
   The names the build left behind, so a file it no longer writes is counted too.
   */
  const still = new Set<string>(after.map(function nameOf(print: BuiltFilePrint,): string {
    return print.name;
  },),);
  /**
   The files whose bytes the build changed, and the ones it no longer writes.
   */
  const rewritten = after.filter(function differs(print: BuiltFilePrint,): boolean {
    return was.get(print.name,) !== print.fingerprint;
  },);
  /**
   The files the build no longer writes.
   */
  const gone = before.filter(function isGone(print: BuiltFilePrint,): boolean {
    return !still.has(print.name,);
  },);
  return rewritten.length + gone.length;
}

//endregion What one built file holds
