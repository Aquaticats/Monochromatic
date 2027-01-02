/**
 The shell lines of the desktop need's Orca 51: GNOME's release archive,
 checked against its recorded digest and built with meson under `/usr/local`
 only when the `orca` already on `PATH` is older than 51.

 @module
 */

import { shellQuote, } from '@monochromatic-dev/shell-argument-core/ts/shell-quote.ts';
import { DEV_TOOLS_DOWNLOAD_PATH, } from './dev-tools-recipe-paths.ts';
import {
  ORCA_ARCHIVE_SHA256,
  ORCA_ARCHIVE_URL,
  ORCA_INSTALL_PREFIX,
  ORCA_MAJOR,
  ORCA_RELEASE,
} from './orca-release.ts';

//region Constants

/**
 Folder the unpacked release occupies while it is built.
 */
const ORCA_SOURCE_FOLDER = `/root/orca-${ORCA_RELEASE}`;

/**
 Folder meson builds the release in.
 */
const ORCA_BUILD_FOLDER = '/root/orca-build';

//endregion Constants

//region Script

/**
 Lines that install the pinned Orca release unless the `orca` on `PATH` already
 has major version {@link ORCA_MAJOR} or newer.

 @returns shell lines

 @example
 ```ts
 const lines = orcaInstallLinesOf();
 ```
 */
export function orcaInstallLinesOf(): readonly string[] {
  return [
    'orca_version=0',
    'if command -v orca >/dev/null 2>&1; then',
    String.raw`  orca_version="$(orca --version 2>/dev/null | sed --quiet 's/^Orca version \([0-9][0-9.]*\).*/\1/p' | head --lines=1 || true)"`,
    '  if test -z "$orca_version"; then orca_version=0; fi',
    'fi',
    // Install unless the Orca on PATH is at least the pinned release.
    `if test "$(printf '%s\\n%s\\n' ${shellQuote(ORCA_RELEASE,)} "$orca_version" | sort --version-sort | head --lines=1)" != ${shellQuote(ORCA_RELEASE,)}; then`,
    `  echo ${shellQuote(`mvm dev tools: installing orca ${ORCA_RELEASE}`,)}`,
    `  rm --recursive --force ${ORCA_SOURCE_FOLDER} ${ORCA_BUILD_FOLDER}`,
    `  curl --fail --location --retry 2 --max-time 600 --output ${DEV_TOOLS_DOWNLOAD_PATH} ${ORCA_ARCHIVE_URL}`,
    String.raw`  printf '%s  %s\n' ${ORCA_ARCHIVE_SHA256} ${DEV_TOOLS_DOWNLOAD_PATH} | sha256sum --check --strict -`,
    `  tar --extract --xz --file ${DEV_TOOLS_DOWNLOAD_PATH} --directory /root`,
    `  rm --force ${DEV_TOOLS_DOWNLOAD_PATH}`,
    `  meson setup ${ORCA_BUILD_FOLDER} ${ORCA_SOURCE_FOLDER} --prefix=${ORCA_INSTALL_PREFIX} -Dmathcat=false`,
    `  meson compile -C ${ORCA_BUILD_FOLDER}`,
    `  meson install --no-rebuild -C ${ORCA_BUILD_FOLDER}`,
    `  rm --recursive --force ${ORCA_SOURCE_FOLDER} ${ORCA_BUILD_FOLDER}`,
    'fi',
  ];
}

//endregion Script
