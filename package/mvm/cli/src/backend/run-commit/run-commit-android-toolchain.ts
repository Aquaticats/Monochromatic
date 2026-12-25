/**
 The Android SDK and JDK installation lines `mvm --backend beam run-commit`
 embeds when a command needs Android or Gradle work.

 The archive URLs and SHA-256 digests come from the repository's
 `chromapm.lock.json`, and the SDK packages come from the lock row's
 `androidPackages` list. Both are kept under `/root/.mvm/toolchain`, so the
 worktree's Beam template carries them to the next run.

 @module
 */

import { gradleMirrorLinesOf, } from './run-commit-gradle-mirror.ts';
import type { ToolchainPins, } from './toolchain-pins.ts';

//region Constants

/**
 Root of the toolchain downloads kept in the worktree's Beam template.
 */
export const RUN_COMMIT_TOOLCHAIN_ROOT = '/root/.mvm/toolchain';

/**
 Folder holding the preparation markers in the worktree's Beam template.
 */
export const RUN_COMMIT_MARKER_DIRECTORY = '/root/.mvm';

/**
 Marker recording which Android SDK and JDK pins the template was prepared for.
 */
const ANDROID_MARKER = `${RUN_COMMIT_MARKER_DIRECTORY}/prepared-android-sdk`;

/**
 Archive path for the JDK download.
 */
const JAVA_ARCHIVE = '/root/mvm-java.tar.gz';

/**
 Archive path for the Android command-line tools download.
 */
const ANDROID_ARCHIVE = '/root/mvm-android-commandlinetools.zip';

//endregion Constants

//region Helpers

/**
 One shell word quoted so the machine's shell reads it back as itself alone.

 @param word - shell word

 @returns the single-quoted word

 @example
 ```ts
 quotedWord(`it's`); // `'it'\\''s'`
 ```
 */
export function quotedWord(word: string,): string {
  return `'${word.replaceAll(
    "'",
    `'\\''`,
  )}'`;
}

/**
 The build-tools directory version the lock's Android packages name.

 @param pins - Android SDK pins

 @returns the build-tools version, or the SDK version when no package names one

 @example
 ```ts
 buildToolsVersionOf(pins); // '37.0.0'
 ```
 */
function buildToolsVersionOf(pins: ToolchainPins,): string {
  for (const packageName of pins.androidSdk
    .packages) {
    for (const prefix of [
      'build-tools;',
      'build-tools/',
    ]) {
      if (packageName.startsWith(prefix,))
        return packageName.slice(prefix.length,);
    }
  }
  return pins.androidSdk
    .release;
}

/**
 One folder below the toolchain root from a lock's relative folder name.

 @param relative - folder path the lock entry names

 @param what - lock field named in the error

 @returns the absolute folder path inside the machine's toolchain root

 @throws Error when the relative path is absolute, empty, or climbs upward
 */
function toolchainFolderOf({
  relative,
  what,
}: {
  readonly relative: string;
  readonly what: string;
},): string {
  for (const segment of relative.split('/',)) {
    if ((segment === '') || (segment === '.')
      || (segment === '..'))
      throw new Error(`${what} is not a relative folder inside the toolchain root: ${relative}`,);
  }
  return `${RUN_COMMIT_TOOLCHAIN_ROOT}/${relative}`;
}

/**
 The lines that install the locked JDK and Android SDK, their packages, export
 the environment that reaches them, and give Gradle the repository's switch of
 library sites.

 @param androidDigest - digest of the JDK and Android SDK pins

 @param pins - releases, digests, packages and folders from the lock

 @returns the shell lines, in order

 @example
 ```ts
 await androidSdkInstallLinesOf({ androidDigest: 'a'.repeat(32), pins });
 ```
 */
export async function androidSdkInstallLinesOf({
  androidDigest,
  pins,
}: {
  readonly androidDigest: string;
  readonly pins: ToolchainPins;
},): Promise<readonly string[]> {
  /**
   Absolute folder the lock names for the JDK.
   */
  const javaPrefix = toolchainFolderOf({
    relative: pins.java
      .home,
    what: 'JAVA_HOME',
  },);
  /**
   Absolute folder the lock names for the Android SDK.
   */
  const androidHome = toolchainFolderOf({
    relative: pins.androidSdk
      .home,
    what: 'ANDROID_HOME',
  },);
  /**
   Absolute folder the lock names for `ANDROID_SDK_ROOT`.
   */
  const androidSdkRoot = toolchainFolderOf({
    relative: pins.androidSdk
      .sdkRoot,
    what: 'ANDROID_SDK_ROOT',
  },);
  /**
   Staging folder the command-line tools archive unpacks into before it is moved.
   */
  const staging = `${androidHome}/.cmdline-tools-staging`;
  /**
   Folder the unpacked command-line tools finally live in.
   */
  const destination = `${androidHome}/cmdline-tools/${pins.androidSdk
    .release}`;
  /**
   Quoted package names for `android sdk install`.
   */
  const packages = pins.androidSdk
    .packages
    .map(quotedWord,)
    .join(' ',);
  /**
   Directory holding the build-tools programs.
   */
  const buildTools = `${androidHome}/build-tools/${buildToolsVersionOf(pins,)}`;
  return [
    `android_sdk_digest=${quotedWord(androidDigest,)}`,
    `if test "$(cat ${ANDROID_MARKER} 2>/dev/null || true)" != "$android_sdk_digest"; then`,
    `  echo "mvm run-commit: installing Java ${pins.java
      .release}"`,
    `  rm --recursive --force ${quotedWord(javaPrefix,)}`,
    `  mkdir --parents ${quotedWord(javaPrefix,)}`,
    `  curl --fail --location --retry 2 --max-time 600 --output ${JAVA_ARCHIVE} ${pins.java
      .url}`,
    `  printf '%s  %s\\n' ${pins.java
      .sha256} ${JAVA_ARCHIVE} | sha256sum --check --strict -`,
    `  tar --extract --gzip --file ${JAVA_ARCHIVE} --directory ${quotedWord(javaPrefix,)}`,
    `  rm --force ${JAVA_ARCHIVE}`,
    'fi',
    `java_home=${quotedWord(javaPrefix,)}`,
    `for candidate in ${quotedWord(javaPrefix,)}/*; do`,
    '  if test -x "$candidate/bin/java"; then java_home="$candidate"; fi',
    'done',
    'export JAVA_HOME="$java_home"',
    'export PATH="$java_home/bin:$PATH"',
    `if test "$(cat ${ANDROID_MARKER} 2>/dev/null || true)" != "$android_sdk_digest"; then`,
    `  echo "mvm run-commit: installing the Android SDK ${pins.androidSdk
      .release}"`,
    `  rm --recursive --force ${quotedWord(androidHome,)}`,
    `  mkdir --parents ${quotedWord(androidHome,)}`,
    `  rm --recursive --force ${quotedWord(staging,)}`,
    `  mkdir --parents ${quotedWord(staging,)}`,
    `  curl --fail --location --retry 2 --max-time 600 --output ${ANDROID_ARCHIVE} ${pins.androidSdk
      .url}`,
    `  printf '%s  %s\\n' ${pins.androidSdk
      .sha256} ${ANDROID_ARCHIVE} | sha256sum --check --strict -`,
    `  ( cd ${quotedWord(staging,)} && jar --extract --file ${ANDROID_ARCHIVE} )`,
    `  rm --force ${ANDROID_ARCHIVE}`,
    `  rm --recursive --force ${quotedWord(destination,)}`,
    `  mkdir --parents ${quotedWord(`${androidHome}/cmdline-tools`,)}`,
    `  mv ${quotedWord(`${staging}/cmdline-tools`,)} ${quotedWord(destination,)}`,
    `  chmod 0755 ${quotedWord(`${destination}/bin`,)}/*`,
    `  rm --recursive --force ${quotedWord(staging,)}`,
    `  yes | ANDROID_HOME=${quotedWord(androidHome,)} ANDROID_SDK_ROOT=${quotedWord(androidSdkRoot,)} ${quotedWord(`${destination}/bin/android`,)} sdk install${(packages === '') ? '' : ` ${packages}`}`,
    `  printf '%s\\n' "$android_sdk_digest" > ${ANDROID_MARKER}`,
    'fi',
    `export ANDROID_HOME=${quotedWord(androidHome,)}`,
    `export ANDROID_SDK_ROOT=${quotedWord(androidSdkRoot,)}`,
    `export PATH=${quotedWord(`${destination}/bin`,)}:${quotedWord(`${androidHome}/platform-tools`,)}:${quotedWord(buildTools,)}:$PATH`,
    ...(await gradleMirrorLinesOf()),
  ];
}

//endregion Helpers
