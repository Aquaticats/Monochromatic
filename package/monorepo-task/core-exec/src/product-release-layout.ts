/**
 The products whose Linux release archives the step programs package and check, and the names those archives carry.

 Pure values and functions without `node:` or workspace imports.

 @module
 */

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
 Every file an archive of a product holds, from its top folder, in byte order.

 @param programName - File name of the program under `bin/`

 @param desktopEntry - File name of the launcher entry under `share/applications/`

 @returns The paths `find . -type f` prints from the unpacked top folder

 @example
 ```ts
 const files = archiveFilesOf({ programName: 'monochromatic-ide', desktopEntry: 'monochromatic.ide.desktop', });
 ```
 */
function archiveFilesOf({
  programName,
  desktopEntry,
}: {
  readonly programName: string;
  readonly desktopEntry: string;
}): readonly string[] {
  return [
    './INSTALL.txt',
    './LICENSE',
    ...ARCHIVE_LICENSE_FILES.map(function underLicenses(name: string,): string {
      return `./LICENSES/${name}`;
    },),
    './THIRD-PARTY-LICENSES.txt',
    `./bin/${programName}`,
    `./share/applications/${desktopEntry}`,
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
   The program's file name.
   */
  readonly programName: string;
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
};

/**
 The IDE (`package/ide/app`, program `monochromatic-ide`).
 */
export const IDE_RELEASE_PRODUCT: ReleaseProduct = {
  id: 'ide',
  appFolder: 'package/ide/app',
  programName: 'monochromatic-ide',
  desktopEntry: 'monochromatic.ide.desktop',
  archivePrefix: 'ide',
  installText: IDE_INSTALL_TEXT,
  archiveFiles: archiveFilesOf({
    programName: 'monochromatic-ide',
    desktopEntry: 'monochromatic.ide.desktop',
  },),
};

/**
 The system monitor (`package/system-monitor/app`, program `monochromatic-system-monitor`).
 */
export const SYSTEM_MONITOR_RELEASE_PRODUCT: ReleaseProduct = {
  id: 'system-monitor',
  appFolder: 'package/system-monitor/app',
  programName: 'monochromatic-system-monitor',
  desktopEntry: 'monochromatic.system-monitor.desktop',
  archivePrefix: 'system-monitor',
  installText: SYSTEM_MONITOR_INSTALL_TEXT,
  archiveFiles: archiveFilesOf({
    programName: 'monochromatic-system-monitor',
    desktopEntry: 'monochromatic.system-monitor.desktop',
  },),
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

//endregion The names an archive and its notices carry
