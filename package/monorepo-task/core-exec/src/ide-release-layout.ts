/**
 The names the IDE's Linux release files carry, which packaging, the archive check and the notes share.

 Pure values and functions without `node:` or workspace imports.

 @module
 */

import {
  IDE_RELEASE_PRODUCT,
  releaseNoticesName,
  releaseStageName,
} from './product-release-layout.ts';

/**
 The IDE's package folder from the repository root.
 */
export const IDE_APP_FOLDER: string = IDE_RELEASE_PRODUCT.appFolder;

/**
 The program's file name.
 */
export const IDE_PROGRAM_NAME: string = IDE_RELEASE_PRODUCT.programName;

/**
 The launcher entry's file name.
 */
export const IDE_DESKTOP_ENTRY: string = IDE_RELEASE_PRODUCT.desktopEntry;

/**
 Every file an archive holds, from its top folder, in byte order.
 */
export const IDE_ARCHIVE_FILES: readonly string[] = IDE_RELEASE_PRODUCT.archiveFiles;

/**
 The top folder of an archive, which is its file name without `.tar.gz`.

 @param version - Released version

 @param arch - The architecture spelling of the file names

 @returns The folder name

 @example
 ```ts
 const stage = ideStageName({ version: '0.2.0', arch: 'x64', },); // 'ide-0.2.0-linux-x64'
 ```
 */
export function ideStageName(
  {
    version,
    arch,
  }: {
    readonly version: string;
    readonly arch: string;
  },
): string {
  return releaseStageName({
    product: IDE_RELEASE_PRODUCT,
    version,
    arch,
  },);
}

/**
 The file name of a release's license notices.

 @param version - Released version

 @returns The file name

 @example
 ```ts
 const notices = ideNoticesName('0.2.0',); // 'ide-0.2.0-third-party-licenses.txt'
 ```
 */
export function ideNoticesName(version: string,): string {
  return releaseNoticesName({
    product: IDE_RELEASE_PRODUCT,
    version,
  },);
}
