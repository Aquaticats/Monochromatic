/**
 What a macOS job user created by these scripts is recorded in: the user name
 pattern, the creation marker shape, the marker file's path and the internal
 folder below the marker folder holding the profile and key pair.

 @module
 */

import { readFile, } from 'node:fs/promises';
import { join, } from 'node:path';

//region Constants

/**
 Default root of every job user's folder; each user gets `<root>/<name>`.
 */
export const DEFAULT_JOB_USER_ROOT: string = '/Volumes/MacData/job-users';

/**
 Folder holding one marker per user these scripts made and one internal folder
 per user with its profile and key pair.
 */
export const DEFAULT_MARKER_DIR: string = '/var/db/macos-job-users';

/**
 Longest user name these scripts make: one letter and up to thirty more
 characters.
 */
const MAXIMUM_JOB_USER_NAME_LENGTH = 31;

//endregion Constants

//region Types

/**
 A user created by this script, recorded so removal can refuse a user it did
 not make.
 */
export type JobUserMarker = {
  /**
   User name.
   */
  readonly name: string;
  /**
   Numeric user id the account answers.
   */
  readonly uid: number;
  /**
   Numeric group id of the account's group.
   */
  readonly gid: number;
  /**
   Root folder the account's own folder lies under.
   */
  readonly root: string;
  /**
   Folder on the big disk holding the account's home and work folders.
   */
  readonly base: string;
};

/**
 What reading a creation marker answered.
 */
export type JobUserMarkerAnswer =
  | {
    /**
     Marker of no creation marker standing.
     */
    readonly kind: 'absent';
  }
    | {
    /**
     Marker this script wrote for the user.
     */
      readonly marker: JobUserMarker;
    /**
     Marker of a creation marker that was read.
     */
      readonly kind: 'found';
    };

//endregion Types

//region Reading the marker

/**
 Whether a user name is a lower-case letter and then lower-case letters or
 digits, at most 31 characters long.

 @param name - user name to test

 @returns whether the name is one this script makes

 @example
 ```ts
 isJobUserName('jobuser'); // true
 ```
 */
export function isJobUserName(name: string,): boolean {
  if ((name.length === 0) || (name.length > MAXIMUM_JOB_USER_NAME_LENGTH))
    return false;
  /**
   First character, which must be a lower-case letter.
   */
  const first = name.slice(
    0,
    1,
  );
  if (!'abcdefghijklmnopqrstuvwxyz'.includes(first,))
    return false;
  for (const character of name.slice(1,)) {
    if (!'abcdefghijklmnopqrstuvwxyz0123456789'.includes(character,))
      return false;
  }
  return true;
}

/**
 Throws when a user name is one this script would not make.

 @param name - user name to check

 @throws Error when the name is not a lower-case letter and lower-case letters or digits

 @example
 ```ts
 assertJobUserName('jobuser');
 ```
 */
export function assertJobUserName(name: string,): void {
  if (!isJobUserName(name,)) {
    throw new Error(`refusing user name ${JSON.stringify(name,)}: use a lower-case letter then lower-case letters or digits`,);
  }
}

/**
 Whether a parsed value is one creation marker.

 @param value - parsed value

 @returns whether it is a marker

 @example
 ```ts
 isJobUserMarker({}); // false
 ```
 */
export function isJobUserMarker(value: unknown,): value is JobUserMarker {
  if (((typeof value) !== 'object') || (value === null))
    return false;
  if ((!('name' in value)) || ((typeof value.name) !== 'string'))
    return false;
  if ((!('uid' in value)) || ((typeof value.uid) !== 'number'))
    return false;
  if ((!('gid' in value)) || ((typeof value.gid) !== 'number'))
    return false;
  if ((!('root' in value)) || ((typeof value.root) !== 'string'))
    return false;
  return ('base' in value) && ((typeof value.base) === 'string');
}

/**
 Path of one job user's creation marker.

 @param markerDir - folder holding one marker per user

 @param name - user name

 @returns marker file path

 @example
 ```ts
 jobUserMarkerPath({ markerDir: '/var/db/macos-job-users', name: 'jobuser' });
 ```
 */
export function jobUserMarkerPath({
  markerDir,
  name,
}: {
  readonly markerDir: string;
  readonly name: string;
},): string {
  return join(
    markerDir,
    `${name}.json`,
  );
}

/**
 Reads the creation marker of one job user.

 @param markerDir - folder holding one marker per user

 @param name - user name

 @returns the marker, or absent when no complete marker stands

 @example
 ```ts
 await readJobUserMarker({ markerDir: '/var/db/macos-job-users', name: 'jobuser' });
 ```
 */
export async function readJobUserMarker({
  markerDir,
  name,
}: {
  readonly markerDir: string;
  readonly name: string;
},): Promise<JobUserMarkerAnswer> {
  try {
    /**
     Parsed content of the marker file.
     */
    const value: unknown = JSON.parse(await readFile(
      jobUserMarkerPath({
        markerDir,
        name,
      },),
      'utf8',
    ),);
    if (isJobUserMarker(value,)) {
      return {
        kind: 'found',
        marker: value,
      };
    }
    return { kind: 'absent', };
  }
  catch (error: unknown) {
    return { kind: 'absent', };
  }
}

//endregion Reading the marker
