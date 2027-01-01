/**
 What the step programs of `.github/workflows/kotlin-linter-publish.yml` share: where the version and the bundle are,
 the coordinates, and the limits of the wait for Sonatype.

 Imports only `node:` modules, because the detect step runs on the runner's own Node with no dependency installed.

 @module
 */

import { join, } from 'node:path';

//region Where things are

/**
 The file whose `version=` line is the linter's published version.
 */
export const KOTLIN_LINTER_VERSION_FILE = 'package/linter/kotlin/gradle.properties';

/**
 What the version's line starts with.
 */
const VERSION_PREFIX = 'version=';

/**
 The length of a SHA-1 commit id in hexadecimal.
 */
const COMMIT_ID_LENGTH = 40;

/**
 The commit id GitHub reports as `before` when a push creates a ref: all zeros.
 */
export const ZERO_COMMIT: string = '0'.repeat(COMMIT_ID_LENGTH,);

/**
 The artifact's name in the Maven coordinates.
 */
export const ARTIFACT_ID = 'detekt-rules';

/**
 The group of the Maven coordinates.
 */
export const GROUP_ID = 'cat.aquati.monochromatic';

/**
 The Gradle build folder of the linter.
 */
export const BUILD_DIRECTORY: string = join(
  'package',
  'linter',
  'kotlin',
  'build',
);

/**
 The signed bundle `verify.publication` writes and the upload sends.

 @param version - Version of the release

 @returns Its path from the repository root

 @example
 ```ts
 bundlePathOf('1.2.3'); // '.../central-bundle/detekt-rules-1.2.3-central-bundle.zip'
 ```
 */
export function bundlePathOf(version: string,): string {
  return join(
    BUILD_DIRECTORY,
    'central-bundle',
    `${ARTIFACT_ID}-${version}-central-bundle.zip`,
  );
}

//endregion Where things are

//region Versions

/**
 The version a `gradle.properties` text declares.

 @param text - The file's text

 @returns The version

 @throws {@link Error} When there is no `version=` line or it is empty

 @example
 ```ts
 versionOfProperties('version=1.2.3\n'); // '1.2.3'
 ```
 */
export function versionOfProperties(text: string,): string {
  /**
   The first line that declares a version.
   */
  const line = text.split('\n',)
    .find(function declares(candidate: string,): boolean {
      return candidate.startsWith(VERSION_PREFIX,);
    },);
  if (line === undefined)
    throw new Error(`No version entry found in ${KOTLIN_LINTER_VERSION_FILE}`,);
  /**
   What follows the key.
   */
  const version = line.slice(VERSION_PREFIX.length,)
    .trim();
  if (version === '')
    throw new Error(`Empty version entry found in ${KOTLIN_LINTER_VERSION_FILE}`,);
  return version;
}

/**
 Whether an event is a push that has an earlier commit to compare with.

 @param eventName - The workflow's event

 @param beforeSha - The event's `before`, empty when it has none

 @returns True for a push whose `before` is a commit

 @example
 ```ts
 isComparablePush({ eventName: 'push', beforeSha: ZERO_COMMIT, }); // false
 ```
 */
export function isComparablePush(
  {
    eventName,
    beforeSha,
  }: {
    readonly eventName: string;
    readonly beforeSha: string;
  },
): boolean {
  return (eventName === 'push')
    && (beforeSha !== '')
    && (beforeSha !== ZERO_COMMIT);
}

//endregion Versions

//region Waiting for Sonatype

/**
 How long the upload step waits between two status requests.
 */
export const STATUS_INTERVAL_MILLISECONDS = 10_000;

/**
 How many status requests the upload step makes before it gives up: half an hour of waiting at the interval.
 */
export const MAXIMUM_STATUS_ATTEMPTS = 180;

//endregion Waiting for Sonatype
