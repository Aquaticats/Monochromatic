/**
 The `apt-get` arguments that make `apt-get update` ask only Ubuntu's own package lists, the one place the words of that
 command live, and why each option is there.

 The GitHub Ubuntu runner images carry package-list files of other vendors in `/etc/apt/sources.list.d`.
 `packages.microsoft.com` answered 403 at `apt-get update` from 2026-12-12 to 2026-12-16 and failed jobs that installed
 nothing from it (`doc/audit/tests-red-now-and-then-on-github-2026-12-25.md`). Ubuntu's own package sources live in
 `/etc/apt/sources.list.d/ubuntu.sources` on the Ubuntu runner images, as `ci-push-checks-apt-mirrors.ts` records.
 `Dir::Etc::sourcelist` names that file, and `Dir::Etc::sourceparts=-` names a folder that does not exist, so
 `pkgSourceList::ReadMainList` in APT's `apt-pkg/sourcelist.cc` reads no other file under `/etc/apt/sources.list.d`.
 `APT::Get::List-Cleanup=0` keeps the list files of sources this update did not name, which APT's default cleanup would
 erase because only Ubuntu's list is named. `Acquire::Retries=2` retries a failed package-list fetch twice; the
 repository's ZFS guest recipe in `package/zfs/request-to-openzfs-kernel-device/e2e/prepare-the-ubuntu-guest-install.ts`
 passes the same count.

 The options are documented by `apt-get(8)` (`--option`, `APT::Get::List-Cleanup` and the `Dir::Etc::sourcelist` and
 `Dir::Etc::sourceparts` items) and `apt.conf(5)` (`Acquire::Retries`, "Number of retries to perform. If this is non-zero
 APT will retry failed files the given number of times").

 @module
 */

//region The file, the retry count and the program

/**
 Ubuntu's own package-list file on the Ubuntu runner images.
 */
export const UBUNTU_PACKAGE_LISTS_FILE = '/etc/apt/sources.list.d/ubuntu.sources';

/**
 How many times APT retries a failed package-list fetch, the count the repository's ZFS guest recipe passes.
 */
export const APT_GET_UPDATE_RETRIES = 2;

/**
 The workflow command that runs `apt-get update` with these options: the step program beside this module.
 */
export const APT_GET_UPDATE_FOR_UBUNTU_PACKAGE_LISTS_COMMAND
  = 'node package/monorepo-task/core-exec/src/apt-get-update-for-ubuntu-package-lists.ts';

//endregion The file, the retry count and the program

//region The arguments

/**
 The `apt-get` arguments, after the program name, that update only Ubuntu's own package lists.

 @returns the options followed by `update`

 @example
 ```ts
 aptGetUpdateArgumentsForUbuntuPackageLists();
 // ['--option', 'Dir::Etc::sourcelist=/etc/apt/sources.list.d/ubuntu.sources', ..., 'update']
 ```
 */
export function aptGetUpdateArgumentsForUbuntuPackageLists(): readonly string[] {
  return [
    '--option',
    `Dir::Etc::sourcelist=${UBUNTU_PACKAGE_LISTS_FILE}`,
    '--option',
    'Dir::Etc::sourceparts=-',
    '--option',
    'APT::Get::List-Cleanup=0',
    '--option',
    `Acquire::Retries=${String(APT_GET_UPDATE_RETRIES,)}`,
    'update',
  ];
}

//endregion The arguments
