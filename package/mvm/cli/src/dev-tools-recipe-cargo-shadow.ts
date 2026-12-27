/**
 The locked `cargo-shadow` release one dev-tools machine installs and how its
 folder is placed before the toolchain on `PATH`.

 The program is a finished release archive named by `chromapm.lock.json`;
 nothing compiles it on the machine. Its own folder holds a `cargo` symbolic
 link to it, so started as `cargo` it shadows the toolchain's plain cargo.
 When the download or its checksum fails, the preparation ends with a sentence
 saying the command does not start, so no bare cargo runs on the machine.

 @module
 */

import { readFile, } from 'node:fs/promises';
import { join, } from 'node:path';

import {
  DEV_TOOLS_CARGO_SHADOW_BIN_DIR,
  DEV_TOOLS_CARGO_SHADOW_BINARY,
  DEV_TOOLS_CARGO_SHADOW_DIR,
  DEV_TOOLS_DOWNLOAD_PATH,
} from './dev-tools-recipe-paths.ts';
import {
  downloadInLock,
  LOCK_ARTIFACT_OF,
  TOOLCHAIN_LOCK_FILE_NAME,
  type DownloadedRelease,
} from './backend/run-commit/toolchain-lock-read.ts';
import type { DevToolsArchitecture, } from './dev-tools-recipe-systems.ts';

//region Constants

/**
 Lock row of the prebuilt `cargo-shadow` release.
 */
export const CARGO_SHADOW_ROW = 'cargo:monochromatic-cargo-shadow';

/**
 Program name inside the release archive.
 */
const CARGO_SHADOW_PROGRAM = 'cargo-shadow';

/**
 Name of the link that makes the shadow run as cargo.
 */
const CARGO_LINK_NAME = 'cargo';

/**
 Folder whose default `PATH` entry precedes the toolchain links in
 `/usr/local/bin`.
 */
const LOCAL_SBIN_DIR = '/usr/local/sbin';

/**
 Profile script that puts the shadow's own folder before the toolchain on
 login shells' `PATH`.
 */
const PROFILE_SCRIPT_PATH = '/etc/profile.d/mvm-dev-tools-cargo-shadow.sh';

//endregion Constants

//region Shapes

/**
 One prebuilt `cargo-shadow` release and the digest its archive must match.
 */
export type CargoShadowRelease = DownloadedRelease;

//endregion Shapes

//region Helpers

/**
 One shell word quoted so the shell reads it back as itself alone.

 @param word - shell word

 @returns shell word in single quotes

 @example
 ```ts
 shellQuotedWord(`it's`); // `'it'\\''s'`
 ```
 */
function shellQuotedWord(word: string,): string {
  return `'${word.replaceAll(
    "'",
    `'\\''`,
  )}'`;
}

//endregion Helpers

//region Reading

/**
 Reads the `cargo-shadow` release row from the repository's lock file.

 @param root - folder holding `chromapm.lock.json`

 @param lockText - lock text to read instead of the folder's own file

 @param architecture - architecture the archive must run on, x64 when omitted

 @returns release, address and sha256 from the lock

 @throws Error when the lock cannot be read or lacks the row or a field

 @example
 ```ts
 const release = await cargoShadowReleaseInLock({ root: process.cwd() });
 ```
 */
export async function cargoShadowReleaseInLock({
  architecture = 'x64',
  root,
  lockText,
}: {
  readonly architecture?: DevToolsArchitecture;
  readonly root: string;
  readonly lockText?: string;
},): Promise<CargoShadowRelease> {
  /**
   Lock text, read from disk when the caller did not supply it.
   */
  const text = lockText ?? await readFile(
    join(
      root,
      TOOLCHAIN_LOCK_FILE_NAME,
    ),
    'utf8',
  );
  return downloadInLock({
    artifact: LOCK_ARTIFACT_OF[architecture],
    lock: JSON.parse(text,),
    row: CARGO_SHADOW_ROW,
  },);
}

//endregion Reading

//region Lines

/**
 The shell lines that download the locked `cargo-shadow` archive, check its
 recorded sha256, install the finished program, create the `cargo` link in a
 folder of its own and place that folder before the toolchain on `PATH`.

 @param release - release, address and sha256 from the lock

 @returns shell lines, in order

 @example
 ```ts
 cargoShadowInstallLinesOf({ release: { release: '0.1.5-alpha.66', sha256: 'a'.repeat(64), url: 'https://example.invalid/cargo-shadow.tar.gz' } });
 ```
 */
export function cargoShadowInstallLinesOf({
  release,
}: {
  readonly release: CargoShadowRelease;
},): readonly string[] {
  return [
    `echo ${shellQuotedWord(`mvm dev tools: installing cargo-shadow ${release.release}`,)}`,
    `mkdir --parents ${DEV_TOOLS_CARGO_SHADOW_DIR} ${DEV_TOOLS_CARGO_SHADOW_BIN_DIR} /usr/local/sbin`,
    `if ! curl --fail --location --retry 2 --max-time 600 --output ${DEV_TOOLS_DOWNLOAD_PATH} ${release.url}; then`,
    `  printf '%s\\n' ${shellQuotedWord(`mvm: cargo-shadow ${release.release} could not be fetched from ${release.url}; the command is not started and no bare cargo runs`,)} >&2`,
    '  exit 1',
    'fi',
    `if ! printf '%s  %s\\n' ${release.sha256} ${DEV_TOOLS_DOWNLOAD_PATH} | sha256sum --check --strict -; then`,
    `  printf '%s\\n' ${shellQuotedWord(`mvm: cargo-shadow ${release.release} has a different checksum than chromapm.lock.json names (${release.sha256}); the command is not started and no bare cargo runs`,)} >&2`,
    '  exit 1',
    'fi',
    `tar --extract --gzip --file ${DEV_TOOLS_DOWNLOAD_PATH} --directory ${DEV_TOOLS_CARGO_SHADOW_DIR} --strip-components=1`,
    `rm --force ${DEV_TOOLS_DOWNLOAD_PATH}`,
    `chmod 0755 ${DEV_TOOLS_CARGO_SHADOW_BINARY}`,
    `ln --force --symbolic ${DEV_TOOLS_CARGO_SHADOW_BINARY} ${DEV_TOOLS_CARGO_SHADOW_BIN_DIR}/${CARGO_LINK_NAME}`,
    `ln --force --symbolic ${DEV_TOOLS_CARGO_SHADOW_BINARY} ${DEV_TOOLS_CARGO_SHADOW_BIN_DIR}/${CARGO_SHADOW_PROGRAM}`,
    `ln --force --symbolic ${DEV_TOOLS_CARGO_SHADOW_BIN_DIR}/${CARGO_LINK_NAME} ${LOCAL_SBIN_DIR}/${CARGO_LINK_NAME}`,
    `ln --force --symbolic ${DEV_TOOLS_CARGO_SHADOW_BINARY} /usr/local/bin/${CARGO_SHADOW_PROGRAM}`,
    `printf '%s\\n' ${shellQuotedWord(`export PATH=${DEV_TOOLS_CARGO_SHADOW_BIN_DIR}:$PATH`,)} > ${PROFILE_SCRIPT_PATH}`,
    `chmod 0644 ${PROFILE_SCRIPT_PATH}`,
    `if ! test -x ${DEV_TOOLS_CARGO_SHADOW_BIN_DIR}/${CARGO_LINK_NAME}; then`,
    `  printf '%s\\n' ${shellQuotedWord(`mvm: cargo-shadow ${release.release} is installed but its ${CARGO_LINK_NAME} link is not executable; the command is not started and no bare cargo runs`,)} >&2`,
    '  exit 1',
    'fi',
  ];
}

/**
 The shell lines a run-commit preparation checks before the caller's command:
 `cargo` on `PATH` resolves to the installed shadow and its link is
 executable. A missing program ends the preparation with a sentence saying
 the command is not started and no bare cargo runs.

 @returns shell lines, in order

 @example
 ```ts
 cargoShadowReadyLinesOf();
 ```
 */
export function cargoShadowReadyLinesOf(): readonly string[] {
  return [
    `if ! test -x ${DEV_TOOLS_CARGO_SHADOW_BIN_DIR}/${CARGO_LINK_NAME}; then`,
    `  printf '%s\\n' ${shellQuotedWord(`mvm run-commit: cargo-shadow is not installed in ${DEV_TOOLS_CARGO_SHADOW_BIN_DIR}; the command is not started and no bare cargo runs`,)} >&2`,
    '  exit 1',
    'fi',
    `if test "$(command -v cargo)" != ${shellQuotedWord(`${DEV_TOOLS_CARGO_SHADOW_BIN_DIR}/${CARGO_LINK_NAME}`,)}; then`,
    `  printf '%s\\n' ${shellQuotedWord('mvm run-commit: cargo on PATH is not cargo-shadow; the command is not started and no bare cargo runs',)} >&2`,
    '  exit 1',
    'fi',
  ];
}

//endregion Lines
