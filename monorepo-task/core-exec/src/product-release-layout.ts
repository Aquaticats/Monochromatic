/**
 The products whose Linux release archives the step programs package and check, and the names those archives carry.

 Pure values and functions without `node:` or workspace imports.

 @module
 */

import { BROWSER_SELECTOR_INSTALL_TEXT, } from './browser-selector-release-install-text.ts';
import { IDE_INSTALL_TEXT, } from './ide-release-install-text.ts';
import { SYSTEM_MONITOR_INSTALL_TEXT, } from './system-monitor-release-install-text.ts';

//region The license files every archive of this repository carries

/**
 The license text files under `LICENSES/` of a packaged archive, in byte order.
 */
const ARCHIVE_LICENSE_FILES: readonly string[] = [
  'GPL-3.0-or-later.txt',
  'LGPL-3.0-or-later.txt',
];

/**
 The license files under `LICENSES/` that every product's archive holds.
 */
const ARCHIVE_LICENSE_PATHS: readonly string[] = ARCHIVE_LICENSE_FILES.map(function underLicenses(
  name: string,
): string {
  return `./LICENSES/${name}`;
},);

/**
 Every file an archive of a product holds: its install notes, notices and the product's own files, in byte order.

 @param files - Files of the product's archive from its top folder, each starting `./`

 @returns The paths `find . -type f` prints from the unpacked top folder

 @example
 ```ts
 const files = archiveFilesOf(['./README.md',],);
 ```
 */
function archiveFilesOf(files: readonly string[],): readonly string[] {
  return [
    './INSTALL.txt',
    ...ARCHIVE_LICENSE_PATHS,
    './THIRD-PARTY-LICENSES.txt',
    ...files,
  ].toSorted();
}

//endregion The license files every archive of this repository carries

//region The products

/**
 One product whose Linux release archives one set of step programs packages and checks.
 */
export type ReleaseProduct = {
  /**
   The product's short name, used in the temporary folders of a build job.
   */
  readonly id: string;
  /**
   The product's package folder from the repository root.
   */
  readonly appFolder: string;
  /**
   The programs' file names, each at its own archive path named in {@link archiveFiles}.
   */
  readonly programs: readonly string[];
  /**
   The launcher entry's file name.
   */
  readonly desktopEntry: string;
  /**
   The first part of its asset and archive names, such as `ide`.
   */
  readonly archivePrefix: string;
  /**
   The install notes text of its archive, with `@MACHINE@` where the machine name goes.
   */
  readonly installText: string;
  /**
   Every file its archive holds, from the archive's top folder, in byte order.
   */
  readonly archiveFiles: readonly string[];
  /**
   Whether the program prints its license notices for `--licenses`.
   */
  readonly programPrintsLicenses: boolean;
};

/**
 The IDE (`package/ide/app`, program `monochromatic-ide`).
 */
export const IDE_RELEASE_PRODUCT: ReleaseProduct = {
  id: 'ide',
  appFolder: 'package/ide/app',
  programs: ['monochromatic-ide',],
  desktopEntry: 'monochromatic.ide.desktop',
  archivePrefix: 'ide',
  installText: IDE_INSTALL_TEXT,
  archiveFiles: archiveFilesOf([
    './LICENSE',
    './bin/monochromatic-ide',
    './share/applications/monochromatic.ide.desktop',
  ],),
  programPrintsLicenses: true,
};

/**
 The system monitor (`package/system-monitor/app`, program `monochromatic-system-monitor`).
 */
export const SYSTEM_MONITOR_RELEASE_PRODUCT: ReleaseProduct = {
  id: 'system-monitor',
  appFolder: 'package/system-monitor/app',
  programs: ['monochromatic-system-monitor',],
  desktopEntry: 'monochromatic.system-monitor.desktop',
  archivePrefix: 'system-monitor',
  installText: SYSTEM_MONITOR_INSTALL_TEXT,
  archiveFiles: archiveFilesOf([
    './LICENSE',
    './bin/monochromatic-system-monitor',
    './share/applications/monochromatic.system-monitor.desktop',
  ],),
  programPrintsLicenses: true,
};

/**
 The Browser Selector (`package/browser-selector/desktop-app`, its client, server and file-pages holder).
 */
export const BROWSER_SELECTOR_RELEASE_PRODUCT: ReleaseProduct = {
  id: 'browser-selector',
  appFolder: 'package/browser-selector/desktop-app',
  programs: [
    'monochromatic-browser-selector',
    'monochromatic-browser-selector-server',
    'monochromatic-browser-selector-file-pages-holder',
  ],
  desktopEntry: 'monochromatic.browser-selector.desktop',
  archivePrefix: 'browser-selector',
  installText: BROWSER_SELECTOR_INSTALL_TEXT,
  archiveFiles: archiveFilesOf([
    './README.md',
    './monochromatic-browser-selector',
    './monochromatic-browser-selector-server',
    './monochromatic-browser-selector-file-pages-holder',
    './monochromatic.browser-selector.desktop',
  ],),
  programPrintsLicenses: false,
};

//endregion The products

//region The names an archive and its notices carry

/**
 The top folder of an archive, which is its file name without `.tar.gz`.

 @param product - The product released

 @param version - Released version

 @param arch - The architecture spelling of the file names

 @returns The folder name

 @example
 ```ts
 const stage = releaseStageName({ product: IDE_RELEASE_PRODUCT, version: '0.2.0', arch: 'x64', });
 ```
 */
export function releaseStageName({
  product,
  version,
  arch,
}: {
  readonly product: ReleaseProduct;
  readonly version: string;
  readonly arch: string;
}): string {
  return `${product.archivePrefix}-${version}-linux-${arch}`;
}

/**
 The file name of a release's license notices.

 @param product - The product released

 @param version - Released version

 @returns The file name

 @example
 ```ts
 const notices = releaseNoticesName({ product: IDE_RELEASE_PRODUCT, version: '0.2.0', });
 ```
 */
export function releaseNoticesName({
  product,
  version,
}: {
  readonly product: ReleaseProduct;
  readonly version: string;
}): string {
  return `${product.archivePrefix}-${version}-third-party-licenses.txt`;
}

/**
 Finds a file's path inside the archive, from its top folder.

 @param product - The product released

 @param fileName - File name in the archive

 @returns The path without its leading `./`

 @throws {@link Error} When the product's archive files name no such file

 @example
 ```ts
 const path = releaseArchivePathOf({ product: IDE_RELEASE_PRODUCT, fileName: 'LICENSE', });
 ```
 */
export function releaseArchivePathOf({
  product,
  fileName,
}: {
  readonly product: ReleaseProduct;
  readonly fileName: string;
}): string {
  /**
   The archive member with that file name.
   */
  const member = product.archiveFiles
    .find(function hasName(file: string,): boolean {
      return (file === `./${fileName}`) || file.endsWith(`/${fileName}`);
    },);
  if (member === undefined) {
    throw new Error(`The archive files of ${product.id} name no ${fileName}`,);
  }
  return member.slice('./'.length,);
}

//endregion The names an archive and its notices carry
