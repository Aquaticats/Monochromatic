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

import { existsSync, } from 'node:fs';
import { readFile, } from 'node:fs/promises';
import {
  dirname,
  join,
} from 'node:path';

import {
  DEV_TOOLS_CARGO_SHADOW_BIN_DIR,
  DEV_TOOLS_CARGO_SHADOW_BINARY,
  DEV_TOOLS_CARGO_SHADOW_DIR,
  DEV_TOOLS_DOWNLOAD_PATH,
  DEV_TOOLS_ROOT,
  DEV_TOOLS_RUSTUP_HOME,
} from './dev-tools-recipe-paths.ts';
import { gitQueryOf, } from './backend/run-commit/commit-git-query.ts';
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

/**
 Public repository the main build is fetched from.
 */
const CARGO_SHADOW_REPOSITORY_URL = 'https://github.com/Aquaticats/Monochromatic.git';

/**
 Folders of cargo-shadow and the crates it uses: fetched to build it and
 checked for the commit that decides its main build.
 */
const CARGO_SHADOW_SOURCE_FOLDERS: readonly string[] = [
  'package/cargo-shadow',
  'package/cargo-build-folder-copy/core-rust',
  'package/dependency-catalog/core-native',
  'package/disposable-test-folders/core-rust',
  'package/installing-a-user-unit/core-rust',
  'package/old-leftover-removal/core-rust',
  'package/parallel-work-within-a-budget/core-rust',
  'package/quoting-a-word-for-every-shell/core-rust',
  'package/starting-and-watching-programs/core-rust',
  'package/test-harness/empty-home-rust',
];

/**
 Folder the temporary fetch of main builds in.
 */
const BUILD_SOURCE_DIR = '/root/mvm-cargo-shadow-source';

/**
 Folder the temporary main build owns and removes.
 */
const BUILD_DIR = '/root/mvm-cargo-shadow-build';

/**
 File the fetch and build output go to until a failure prints them.
 */
const BUILD_LOG = '/root/mvm-cargo-shadow-build.log';

/**
 Folder the main build's program and records stand in.
 */
const MAIN_DIR = `${DEV_TOOLS_ROOT}/cargo-shadow-main`;

/**
 Path of the program built from main.
 */
const MAIN_BINARY = `${MAIN_DIR}/cargo-shadow`;

/**
 Path recording the commit main was built from.
 */
const MAIN_COMMIT = `${MAIN_DIR}/main-commit`;

/**
 Length of a full Git commit hash.
 */
const FULL_COMMIT_LENGTH = 40;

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

/**
 Reads the commit of `origin/main` that last touched `package/cargo-shadow` or
 a crate it uses, or the branch word `main` when the folder is no Git checkout
 or names no such commit.

 @param root - folder holding the repository checkout

 @returns full commit hash or `main`

 @example
 ```ts
 await cargoShadowMainCommitOf({ root: process.cwd() });
 ```
 */
export async function cargoShadowMainCommitOf({
  root,
}: {
  readonly root: string;
},): Promise<string> {
  /**
   Folder of the Git checkout holding one folder, when one stands above it.
   */
  function gitRootOf(folder: string,): string | undefined {
    let current = folder;
    while (!existsSync(join(current, '.git',))) {
      const parent = dirname(current,);
      if (parent === current)
        return undefined;
      current = parent;
    }
    return current;
  }
  const gitRoot = gitRootOf(root,);
  if (gitRoot === undefined)
    return 'main';
  try {
    /**
     Git answer naming the last commit touching cargo-shadow or its crates.
     */
    const answer = await gitQueryOf({
      args: [
        'log',
        '-1',
        '--format=%H',
        'origin/main',
        '--',
        ...CARGO_SHADOW_SOURCE_FOLDERS,
      ],
      root: gitRoot,
    },);
    /**
     Commit text Git printed.
     */
    const commit = answer.stdout
      .trim();
    if ((answer.status === 0) && (commit.length === FULL_COMMIT_LENGTH))
      return commit;
  }
  catch {
    // A missing Git leaves the branch word, which the recipe fetches from the remote.
  }
  return 'main';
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

/**
 The shell lines that fetch a commit of main and build cargo-shadow with the
 recipe's own Rust toolchain, keeping the program and its commit record only
 when the build succeeds.

 @param commit - full commit hash or `main`

 @param release - locked release named in the build message

 @param rustRelease - recipe Rust toolchain release

 @param rustTarget - recipe Rust target triple

 @returns shell lines, in order

 @example
 ```ts
 cargoShadowBuildFromMainLinesOf({ commit: 'main', release, rustRelease: 'nightly-1', rustTarget: 'x86_64-unknown-linux-gnu' });
 ```
 */
export function cargoShadowBuildFromMainLinesOf({
  commit,
  release,
  rustRelease,
  rustTarget,
}: {
  readonly commit: string;
  readonly release: CargoShadowRelease;
  readonly rustRelease: string;
  readonly rustTarget: string;
},): readonly string[] {
  /**
   Toolchain folder the recipe rustup installed.
   */
  const toolchainBin = `${DEV_TOOLS_RUSTUP_HOME}/toolchains/${rustRelease}-${rustTarget}/bin`;
  /**
   One line naming the release that runs when the main build is absent.
   */
  const fallbackLine = shellQuotedWord(
    `mvm dev tools: cargo-shadow from main could not be built; cargo runs the released ${release.release}`,
  );
  return [
    'if test -z "${MVM_DEV_TOOLS_PREPARATION:-}"; then',
    `  echo ${shellQuotedWord(`mvm dev tools: building cargo-shadow from main for ${release.release}`,)}`,
    `  rm --recursive --force ${BUILD_SOURCE_DIR} ${BUILD_DIR}`,
    `  rm --force ${BUILD_LOG}`,
    '  cargo_shadow_commit=""',
    `  if { git init --quiet ${BUILD_SOURCE_DIR} \\`,
    `    && git -C ${BUILD_SOURCE_DIR} remote add origin ${CARGO_SHADOW_REPOSITORY_URL} \\`,
    `    && git -C ${BUILD_SOURCE_DIR} sparse-checkout init --cone \\`,
    `    && git -C ${BUILD_SOURCE_DIR} sparse-checkout set ${CARGO_SHADOW_SOURCE_FOLDERS.join(' ',)} \\`,
    `    && git -C ${BUILD_SOURCE_DIR} fetch --quiet --depth 1 --filter=blob:none origin ${shellQuotedWord(commit,)} \\`,
    `    && git -C ${BUILD_SOURCE_DIR} checkout --quiet FETCH_HEAD; } >${BUILD_LOG} 2>&1; then`,
    `    cargo_shadow_commit=$(git -C ${BUILD_SOURCE_DIR} rev-parse HEAD 2>>${BUILD_LOG} || true)`,
    '  fi',
    `  if test -n "$cargo_shadow_commit" \\`,
    `    && PATH=${toolchainBin}:$PATH CARGO_HOME=${BUILD_DIR}/cargo-home CARGO_TARGET_DIR=${BUILD_DIR}/target RUSTUP_HOME=${DEV_TOOLS_RUSTUP_HOME} RUSTUP_TOOLCHAIN=${shellQuotedWord(rustRelease,)} ${toolchainBin}/cargo build --release --locked --manifest-path ${BUILD_SOURCE_DIR}/package/cargo-shadow/cli/Cargo.toml >>${BUILD_LOG} 2>&1 \\`,
    `    && test -x ${BUILD_DIR}/target/release/cargo-shadow; then`,
    `    install --directory --mode=0755 ${MAIN_DIR}`,
    `    install --mode=0755 ${BUILD_DIR}/target/release/cargo-shadow ${MAIN_BINARY}.new`,
    `    mv --force ${MAIN_BINARY}.new ${MAIN_BINARY}`,
    `    printf '%s\\n' "$cargo_shadow_commit" > ${MAIN_COMMIT}`,
    '  else',
    '    cargo_shadow_failure="the failing step printed nothing"',
    `    if test -s ${BUILD_LOG}; then`,
    `      cat ${BUILD_LOG} >&2`,
    `      cargo_shadow_failure=$(tail --lines=1 ${BUILD_LOG})`,
    '    fi',
    `    rm --force ${MAIN_BINARY} ${MAIN_BINARY}.new ${MAIN_COMMIT}`,
    `    printf '%s: %s\\n' ${fallbackLine} "$cargo_shadow_failure" >&2`,
    '  fi',
    `  rm --recursive --force ${BUILD_SOURCE_DIR} ${BUILD_DIR}`,
    `  rm --force ${BUILD_LOG}`,
    'fi',
  ];
}

/**
 The shell lines that point the `cargo` and `cargo-shadow` links at the main
 build when it stands, unless the recipe runs as a preparation.

 @returns shell lines, in order

 @example
 ```ts
 cargoShadowUseMainLinesOf();
 ```
 */
export function cargoShadowUseMainLinesOf(): readonly string[] {
  return [
    'if test -z "${MVM_DEV_TOOLS_PREPARATION:-}" \\',
    `  && test -x ${MAIN_BINARY}; then`,
    `  ln --force --symbolic ${MAIN_BINARY} ${DEV_TOOLS_CARGO_SHADOW_BIN_DIR}/cargo`,
    `  ln --force --symbolic ${MAIN_BINARY} ${DEV_TOOLS_CARGO_SHADOW_BIN_DIR}/${CARGO_SHADOW_PROGRAM}`,
    `  ln --force --symbolic ${DEV_TOOLS_CARGO_SHADOW_BIN_DIR}/${CARGO_LINK_NAME} ${LOCAL_SBIN_DIR}/${CARGO_LINK_NAME}`,
    `  ln --force --symbolic ${MAIN_BINARY} /usr/local/bin/${CARGO_SHADOW_PROGRAM}`,
    'fi',
  ];
}

//endregion Lines
