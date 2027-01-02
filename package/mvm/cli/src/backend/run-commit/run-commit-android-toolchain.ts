/**
 The Android SDK and JDK installation lines `mvm --backend beam run-commit`
 embeds when a command needs Android or Gradle work.

 The archive URLs and SHA-256 digests come from the repository's
 `chromapm.lock.json`, and the SDK packages come from the lock row's
 `androidPackages` list. Both are kept under `/root/.mvm/toolchain`, so the
 worktree's Beam template carries them to the next run.

 @module
 */

import { shellQuote, } from '@monochromatic-dev/shell-argument-core/ts/shell-quote.ts';
import { gradleMirrorLinesOf, } from './run-commit-gradle-mirror.ts';
import type { ToolchainPins, } from '@monochromatic-dev/mvm-dev-tools-recipe/ts/toolchain-pins.ts';

//region Constants

/**
 Root of the toolchain downloads kept in the worktree's Beam template.
 */
export const RUN_COMMIT_TOOLCHAIN_ROOT = '/root/.mvm/toolchain';

/**
 Folder holding the preparation markers in the worktree's Beam template.
 */
export const RUN_COMMIT_MARKER_DIRECTORY = '/root/.mvm';

//endregion Constants

//region Helpers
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

 @param root - absolute toolchain root folder

 @returns the absolute folder path inside the machine's toolchain root

 @throws Error when the relative path is absolute, empty, or climbs upward
 */
function toolchainFolderOf({
  relative,
  root,
  what,
}: {
  readonly relative: string;
  readonly root: string;
  readonly what: string;
},): string {
  for (const segment of relative.split('/',)) {
    if ((segment === '') || (segment === '.')
      || (segment === '..'))
      throw new Error(`${what} is not a relative folder inside the toolchain root: ${relative}`,);
  }
  return `${root}/${relative}`;
}

/**
 The lines that install the locked JDK and Android SDK, their packages, export
 the environment that reaches them, and give Gradle the repository's switch of
 library sites.

 @param androidDigest - digest of the JDK and Android SDK pins

 @param javaDigest - digest of only the JDK pins, used when `javaOnly` is set

 @param javaOnly - install only the JDK, not the Android SDK

 @param pins - releases, digests, packages and folders from the lock

 @param home - home folder the toolchain lives under, `/root` when omitted

 @returns the shell lines, in order

 @example
 ```ts
 await androidSdkInstallLinesOf({ androidDigest: 'a'.repeat(32), pins });
 ```
 */
export async function androidSdkInstallLinesOf({
  androidDigest,
  home = '/root',
  javaDigest = androidDigest,
  javaOnly = false,
  pins,
}: {
  readonly androidDigest: string;
  readonly home?: string;
  readonly javaDigest?: string;
  readonly javaOnly?: boolean;
  readonly pins: ToolchainPins;
},): Promise<readonly string[]> {
  /**
   Absolute root of this home's toolchain downloads.
   */
  const toolchainRoot = `${home}/.mvm/toolchain`;
  /**
   Marker recording which Android SDK and JDK pins the template was prepared for.
   */
  const androidMarker = javaOnly ? `${home}/.mvm/prepared-java` : `${home}/.mvm/prepared-android-sdk`;
  /**
   Digest the marker compares against.
   */
  const markerDigest = javaOnly ? javaDigest : androidDigest;
  /**
   Archive path for the JDK download.
   */
  const javaArchive = `${home}/mvm-java.tar.gz`;
  /**
   Archive path for the Android command-line tools download.
   */
  const androidArchive = `${home}/mvm-android-commandlinetools.zip`;
  /**
   Absolute folder the lock names for the JDK.
   */
  const javaPrefix = toolchainFolderOf({
    relative: pins.java
      .home,
    root: toolchainRoot,
    what: 'JAVA_HOME',
  },);
  /**
   Absolute folder the lock names for the Android SDK.
   */
  const androidHome = toolchainFolderOf({
    relative: pins.androidSdk
      .home,
    root: toolchainRoot,
    what: 'ANDROID_HOME',
  },);
  /**
   Absolute folder the lock names for `ANDROID_SDK_ROOT`.
   */
  const androidSdkRoot = toolchainFolderOf({
    relative: pins.androidSdk
      .sdkRoot,
    root: toolchainRoot,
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
    .map(function quotedWord(word: string,): string {
      return shellQuote(word,);
    },)
    .join(' ',);
  /**
   Directory holding the build-tools programs.
   */
  const buildTools = `${androidHome}/build-tools/${buildToolsVersionOf(pins,)}`;
  /**
   Lines that install the JDK and export its path.
   */
  const javaLines: string[] = [
    `android_sdk_digest=${shellQuote(markerDigest,)}`,
    `if test "$(cat ${androidMarker} 2>/dev/null || true)" != "$android_sdk_digest"; then`,
    `  echo "mvm run-commit: installing Java ${pins.java
      .release}"`,
    `  rm --recursive --force ${shellQuote(javaPrefix,)}`,
    `  mkdir --parents ${shellQuote(javaPrefix,)}`,
    `  curl --fail --location --retry 2 --max-time 600 --output ${javaArchive} ${pins.java
      .url}`,
    `  printf '%s  %s\\n' ${pins.java
      .sha256} ${javaArchive} | sha256sum --check --strict -`,
    `  tar --extract --gzip --file ${javaArchive} --directory ${shellQuote(javaPrefix,)}`,
    `  rm --force ${javaArchive}`,
    ...(javaOnly
      ? [
        `  printf '%s\\n' "$android_sdk_digest" > ${androidMarker}`,
      ]
      : []),
    'fi',
    `java_home=${shellQuote(javaPrefix,)}`,
    `for candidate in ${shellQuote(javaPrefix,)}/*; do`,
    '  if test -x "$candidate/bin/java"; then java_home="$candidate"; fi',
    'done',
    'export JAVA_HOME="$java_home"',
    'export PATH="$java_home/bin:$PATH"',
  ];
  if (javaOnly) {
    return [
      ...javaLines,
      ...await gradleMirrorLinesOf(),
    ];
  }
  return [
    ...javaLines,
    `if test "$(cat ${androidMarker} 2>/dev/null || true)" != "$android_sdk_digest"; then`,
    `  echo "mvm run-commit: installing the Android SDK ${pins.androidSdk
      .release}"`,
    `  rm --recursive --force ${shellQuote(androidHome,)}`,
    `  mkdir --parents ${shellQuote(androidHome,)}`,
    `  rm --recursive --force ${shellQuote(staging,)}`,
    `  mkdir --parents ${shellQuote(staging,)}`,
    `  curl --fail --location --retry 2 --max-time 600 --output ${androidArchive} ${pins.androidSdk
      .url}`,
    `  printf '%s  %s\\n' ${pins.androidSdk
      .sha256} ${androidArchive} | sha256sum --check --strict -`,
    `  ( cd ${shellQuote(staging,)} && jar --extract --file ${androidArchive} )`,
    `  rm --force ${androidArchive}`,
    `  rm --recursive --force ${shellQuote(destination,)}`,
    `  mkdir --parents ${shellQuote(`${androidHome}/cmdline-tools`,)}`,
    `  mv ${shellQuote(`${staging}/cmdline-tools`,)} ${shellQuote(destination,)}`,
    `  chmod 0755 ${shellQuote(`${destination}/bin`,)}/*`,
    `  rm --recursive --force ${shellQuote(staging,)}`,
    `  yes | ANDROID_HOME=${shellQuote(androidHome,)} ANDROID_SDK_ROOT=${shellQuote(androidSdkRoot,)} ${shellQuote(`${destination}/bin/android`,)} sdk install${(packages === '') ? '' : ` ${packages}`}`,
    `  printf '%s\\n' "$android_sdk_digest" > ${androidMarker}`,
    'fi',
    `export ANDROID_HOME=${shellQuote(androidHome,)}`,
    `export ANDROID_SDK_ROOT=${shellQuote(androidSdkRoot,)}`,
    `export PATH=${shellQuote(`${destination}/bin`,)}:${shellQuote(`${androidHome}/platform-tools`,)}:${shellQuote(buildTools,)}:$PATH`,
    ...(await gradleMirrorLinesOf()),
  ];
}

//endregion Helpers
