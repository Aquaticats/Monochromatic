/**
 Reading one named package folder to tell whether a `run-commit` command
 needs the Android SDK and JDK, and the path checks the work-needs reader
 shares.

 @module
 */

import {
  access,
  readFile,
} from 'node:fs/promises';
import {
  join,
} from 'node:path';

//region Constants

/**
 Package-root files whose text tells that a package runs Gradle or Android work.
 */
const ANDROID_PACKAGE_FILE_NAMES: readonly string[] = [
  'build.gradle',
  'build.gradle.kts',
  'BUILD',
  'settings.gradle',
  'settings.gradle.kts',
];

/**
 Text that tells a command or package root needs the Android SDK or a JDK.
 */
export const ANDROID_MARKERS: readonly string[] = [
  'ANDROID_HOME',
  'ANDROID_NDK_HOME',
  'ANDROID_SDK_ROOT',
  'android-sdk',
  'com.android.application',
  'com.android.library',
  'gradlew',
];

/**
 Text that tells a package root builds native code with the Android NDK.
 */
export const ANDROID_NDK_MARKERS: readonly string[] = [
  'ANDROID_NDK_HOME',
  'cargo-ndk',
  'ndk-build',
];

//endregion Constants

//region Paths

/**
 Whether one caught filesystem error says the path is not there.

 @param error - caught value

 @returns whether its code is `ENOENT`

 @example
 ```ts
 isMissingPath({ code: 'ENOENT' }); // true
 ```
 */
export function isMissingPath(error: unknown,): boolean {
  return Error.isError(error,)
    && ('code' in error)
    && (error.code === 'ENOENT');
}

/**
 Whether one path exists, telling absence from another failure.

 @param path - file or folder path

 @returns whether the path exists

 @throws Error when the check fails for a reason other than absence

 @example
 ```ts
 await pathExists('/work/package.json'); // true or false
 ```
 */
export async function pathExists(path: string,): Promise<boolean> {
  try {
    await access(path,);
    return true;
  }
  catch (error) {
    if (isMissingPath(error,))
      return false;
    throw error;
  }
}

/**
 Whether one package-root file mentions any marker of a list.

 @param markers - texts that make the file count

 @param path - file to read

 @returns whether its text names a marker, or false when the file is absent

 @throws Error when the read fails for a reason other than absence
 */
async function fileMentionsMarker({
  markers,
  path,
}: {
  readonly markers: readonly string[];
  readonly path: string;
},): Promise<boolean> {
  try {
    /**
     Text of the file read.
     */
    const text = await readFile(
      path,
      'utf8',
    );
    return markers.some(function findsMarker(marker: string,): boolean {
      return text.includes(marker,);
    },);
  }
  catch (error) {
    if (isMissingPath(error,))
      return false;
    throw error;
  }
}

/**
 Whether any root file of one package folder names a marker.

 @param markers - texts that make a root file count

 @param packagePath - repository-relative package folder

 @param root - worktree root

 @returns whether a root file mentions one
 */
async function packageFilesMention({
  markers,
  packagePath,
  root,
}: {
  readonly markers: readonly string[];
  readonly packagePath: string;
  readonly root: string;
},): Promise<boolean> {
  /**
   Whether each package-root file names a marker.
   */
  const mentions = await Promise.all(ANDROID_PACKAGE_FILE_NAMES.map(async function readPackageFile(
    fileName: string,
  ): Promise<boolean> {
    return await fileMentionsMarker({
      markers,
      path: join(
        root,
        packagePath,
        fileName,
      ),
    },);
  },),);
  return mentions.some(Boolean,);
}

/**
 Tells whether one package folder runs Gradle or Android work.

 @param root - worktree root

 @param packagePath - repository-relative package folder

 @returns whether the package needs the Android SDK and JDK

 @example
 ```ts
 await packageNeedsAndroidSdk({ packagePath: 'package/linter/kotlin', root: '/work' });
 ```
 */
export async function packageNeedsAndroidSdk({
  packagePath,
  root,
}: {
  readonly packagePath: string;
  readonly root: string;
},): Promise<boolean> {
  /**
   Lowercase path segments of the package folder.
   */
  const segments = packagePath
    .toLowerCase()
    .split('/',);
  if (segments.some(function namesAndroid(segment: string,): boolean {
    return segment.includes('android',);
  },))
    return true;
  if (await pathExists(join(
    root,
    packagePath,
    'gradlew',
  ),))
    return true;
  return await packageFilesMention({
    markers: ANDROID_MARKERS,
    packagePath,
    root,
  },);
}

/**
 Tells whether one package folder builds native code with the Android NDK.

 @param root - worktree root

 @param packagePath - repository-relative package folder

 @returns whether the package needs the Android NDK

 @example
 ```ts
 await packageNeedsAndroidNdk({ packagePath: 'package/music-player/android-app', root: '/work' });
 ```
 */
export async function packageNeedsAndroidNdk({
  packagePath,
  root,
}: {
  readonly packagePath: string;
  readonly root: string;
},): Promise<boolean> {
  return await packageFilesMention({
    markers: ANDROID_NDK_MARKERS,
    packagePath,
    root,
  },);
}

//endregion Paths
