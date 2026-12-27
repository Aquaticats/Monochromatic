/**
 The Gradle builds of this repository that have a checksum file, with what each is run for and what declares its
 libraries.

 @module
 */

import { join, } from 'node:path';

/**
 One Gradle build with a checksum file.
 */
export type ChecksummedBuild = {
  /**
   Its name on the command line.
   */
  readonly name: string;
  /**
   Its folder, from the repository root.
   */
  readonly folder: string;
  /**
   The Gradle words that make it fetch everything any run of it fetches. Gradle resolves every configuration whenever it
   writes a checksum file, and these add what a task fetches for itself only while it runs, as Android's resource
   compiler and Lint's own jars.
   */
  readonly words: readonly string[];
  /**
   The files that declare which libraries it uses, from its folder. A change to one of them after the checksum file was
   written means the file is written again.
   */
  readonly declarations: readonly string[];
};

/**
 The files every build declares its libraries in.
 */
const EVERY_BUILD_DECLARATIONS = [
  'settings.gradle.kts',
  'build.gradle.kts',
  'gradle.properties',
  join(
    'gradle',
    'wrapper',
    'gradle-wrapper.properties',
  ),
] as const;

/**
 The builds, the Android app's and the Kotlin linter's.
 */
export const CHECKSUMMED_BUILDS: readonly ChecksummedBuild[] = [
  {
    name: 'androidApp',
    folder: join(
      'package',
      'music-player',
      'android-app',
    ),
    words: [
      ':app:assembleDebug',
      // The release build resolves the release variant's libraries and Lint's fatal checks.
      ':app:assembleRelease',
      ':app:assembleDebugAndroidTest',
      ':app:compileDebugUnitTestKotlin',
      ':app:syncRobolectricRuntime',
      ':app:lintDebug',
      ':app:licenseeAndroidRelease',
      ':app:collectAndroidLibraryNotices',
    ],
    declarations: [
      ...EVERY_BUILD_DECLARATIONS,
      join(
        'app',
        'build.gradle.kts',
      ),
      join(
        'gradle',
        'libs.versions.toml',
      ),
    ],
  },
  {
    name: 'kotlinLinter',
    folder: join(
      'package',
      'linter',
      'kotlin',
    ),
    words: [
      'jar',
      'compileTestKotlin',
      'detektCheck',
      '-PdetektInput=./src/main/kotlin',
    ],
    declarations: [...EVERY_BUILD_DECLARATIONS,],
  },
];
