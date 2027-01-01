/**
 The account's own podman as a run's hand-over finds it: the launcher writes the path it resolved from the session's search path
 beside the run's `podman` link, and the hand-over reads that record before falling back to the search path it was started with.

 Why the record: Pants fingerprints a `system_binary` candidate with `--version` in an environment that has no `PATH`, so a
 hand-over that only searched its own `PATH` saw no podman and exited 1. The launcher resolves the account podman once when it
 makes the run's `bin` folder and records it, and the hand-over reads the record when it needs the account's podman. Any candidate
 that resolves to the hand-over itself, or the folder holding its own link, is still skipped, so it never hands a command to itself.

 @module
 */

import {
  access,
  constants,
  readFile,
  realpath,
  rename,
  writeFile,
} from 'node:fs/promises';
import {
  join,
  resolve,
} from 'node:path';
import { randomUUID, } from 'node:crypto';
import { errorCodeOf, } from './error-code-of.ts';
import { isRecord, } from './read-pi-fields.ts';

/**
 The code the operating system gives a path that is not there.
 */
const MISSING_PATH_CODE = 'ENOENT';

/**
 The file the launcher writes in the run's `bin` folder beside its `podman` link, naming the account's own podman it resolved.
 */
export const ACCOUNT_PODMAN_RECORD_NAME: string = 'account-podman.json';

/**
 The mode the record is given, so it is readable only by the run's own owner.
 */
const ACCOUNT_PODMAN_RECORD_MODE = 0o600;

/**
 The answer of a record read when the launcher wrote no record beside the link.
 */
const NO_ACCOUNT_PODMAN_RECORD: unique symbol = Symbol('launcher wrote zero files naming account binary beside run link');

/**
 The answer of a search when no podman other than this program is on the search path.
 */
export const NO_ACCOUNT_PODMAN: unique symbol = Symbol('no account podman in any folder of PATH');

/**
 What the launcher records beside a run's `podman` link about the account's own podman.
 */
export type AccountPodmanRecord = {
  /**
   The account podman's path, absolute as the launcher resolved it from the session's search path.
   */
  readonly podman: string;
};

/**
 What one search of a search path for the account's podman needs.
 */
export type AccountPodmanRequest = {
  /**
   The search path to look through.
   */
  readonly path: string;

  /**
   The folder this program's own link is in, which is skipped.
   */
  readonly ownFolder: string;
};

/**
 The account's podman, and the search path without this program's own folder.
 */
export type AccountPodmanOnPath = {
  /**
   The account podman's path.
   */
  readonly podman: string;

  /**
   The search path without the folder holding this program's link.
   */
  readonly path: string;
};

/**
 Writes the account podman's path beside the run's `podman` link, whole by a rename.

 @param folder - the run's `bin` folder

 @param podman - the account podman's path

 @throws the error the write or rename gives, such as a folder that is not there

 @example
 ```ts
 await writeAccountPodmanRecord({ folder: '/runs/a-1/bin', podman: '/usr/bin/podman', });
 ```
 */
export async function writeAccountPodmanRecord({
  folder,
  podman,
}: {
  readonly folder: string;
  readonly podman: string;
},): Promise<void> {
  /**
   The record file, and the fresh temporary name it is written under before being renamed into place.
   */
  const file = join(
    folder,
    ACCOUNT_PODMAN_RECORD_NAME,
  );
  /**
   The fresh name the record is written under before the rename puts it in place.
   */
  const temporary = join(
    folder,
    `.${ACCOUNT_PODMAN_RECORD_NAME}.${randomUUID()}`,
  );
  await writeFile(
    temporary,
    `${JSON.stringify({ podman, } satisfies AccountPodmanRecord,)}
`,
    { mode: ACCOUNT_PODMAN_RECORD_MODE, },
  );
  await rename(
    temporary,
    file,
  );
}

/**
 Reads what the record file holds, or the absence symbol when there is no record file.

 @param file - the record file

 @returns its text, or the absence symbol
 */
async function textOfAccountPodmanRecord({ file, }: { readonly file: string },): Promise<string | typeof NO_ACCOUNT_PODMAN_RECORD> {
  try {
    return await readFile(
      file,
      'utf8',
    );
  }
  catch (error) {
    if (errorCodeOf(error,) === MISSING_PATH_CODE) {
      return NO_ACCOUNT_PODMAN_RECORD;
    }
    throw error;
  }
}

/**
 Parses the JSON a record file holds.

 @param file - the record file, named in the error when it holds no JSON

 @param text - what the file holds

 @returns what the text parses to

 @throws Error when the text holds no JSON
 */
function parsedJsonOf({
  file,
  text,
}: {
  readonly file: string;
  readonly text: string;
},): unknown {
  try {
    return JSON.parse(text,);
  }
  catch (error) {
    throw new Error(
      `${file} holds no JSON, so this program cannot read the account podman the launcher recorded beside its link: ${String(error,)}`,
      { cause: error, },
    );
  }
}

/**
 Checks that what a record file parsed to names the account podman.

 @param file - the record file, named in the error

 @param parsed - what the file's text parsed to

 @returns the record

 @throws Error when the parsed value is not a record with a non-empty podman string
 */
function recordOfParsedJson({
  file,
  parsed,
}: {
  readonly file: string;
  readonly parsed: unknown;
},): AccountPodmanRecord {
  if (!isRecord(parsed,)) {
    throw new Error(
      `${file} holds no record of the account podman: it must be a JSON object with a non-empty string field podman, and this program cannot hand the run's command to podman without it.`,
    );
  }
  /**
   The field the record names the account podman in.
   */
  const value = parsed.podman;
  if ((typeof value) !== 'string') {
    throw new Error(
      `${file} holds no record of the account podman: it must be a JSON object with a non-empty string field podman, and this program cannot hand the run's command to podman without it.`,
    );
  }
  if (value === '') {
    throw new Error(
      `${file} holds no record of the account podman: it must be a JSON object with a non-empty string field podman, and this program cannot hand the run's command to podman without it.`,
    );
  }
  return { podman: value, };
}

/**
 Reads the account podman's path from the record beside the run's `podman` link.

 @param folder - the folder holding the run's `podman` link

 @returns the record, or the absence symbol when the launcher wrote none

 @throws Error when the record is there but cannot be read as one
 */
async function readAccountPodmanRecord({ folder, }: { readonly folder: string },): Promise<AccountPodmanRecord | typeof NO_ACCOUNT_PODMAN_RECORD> {
  /**
   The record file.
   */
  const file = join(
    folder,
    ACCOUNT_PODMAN_RECORD_NAME,
  );
  /**
   What the file holds.
   */
  const text = await textOfAccountPodmanRecord({ file, },);
  if ((typeof text) === 'symbol') {
    return NO_ACCOUNT_PODMAN_RECORD;
  }
  /**
   What the text parses to.
   */
  const parsed = parsedJsonOf({
    file,
    text,
  },);
  return recordOfParsedJson({
    file,
    parsed,
  },);
}

/**
 The folders of a search path, without the one holding this program's link.

 @param path - the search path

 @param ownFolder - the folder holding this program's link

 @returns the folders in search-path order, with empty entries and the program's own folder left out
 */
function foldersOtherThanOurs({
  path,
  ownFolder,
}: AccountPodmanRequest,): readonly string[] {
  return path.split(':',)
    .filter(function isNotOurs(folder,) {
      return (folder !== '') && (resolve(folder,) !== resolve(ownFolder,));
    },);
}

/**
 Says whether a candidate resolves to the hand-over program itself, which it must never call as the account's podman.

 @param candidate - the candidate path to judge

 @param ownFolder - the folder holding this program's link

 @returns whether they are the same file or the same link path
 */
async function isTheHandOverItself({
  candidate,
  ownFolder,
}: {
  readonly candidate: string;
  readonly ownFolder: string;
},): Promise<boolean> {
  /**
   This program's own link path.
   */
  const ownLink = join(
    ownFolder,
    'podman',
  );
  if (resolve(candidate,) === resolve(ownLink,)) {
    return true;
  }
  try {
    /**
     What this program's link and the candidate resolve to, read together.
     */
    const [ours, theirs,] = await Promise.all([
      realpath(ownLink,),
      realpath(candidate,),
    ],);
    return ours === theirs;
  }
  catch (error) {
    if (errorCodeOf(error,) === MISSING_PATH_CODE) {
      return false;
    }
    throw error;
  }
}

/**
 Finds the account's own `podman` on a search path, skipping the folder this program's own link is in and any candidate that
 resolves to this program itself.

 Why: the run's `podman` is this program, so a service that searched the run's path would run this program again, which would ask for
 another service from inside a service, for ever.

 @param request - the search path to look through, and the folder this program's own link is in

 @returns the account podman and the search path without this program's folder, or the absence symbol when no other podman is on
 the path

 @example
 ```ts
 const account = await accountPodmanOnPathIfAny({ path: '/runs/a-1/bin:/usr/bin:/bin', ownFolder: '/runs/a-1/bin', });
 ```
 */
export async function accountPodmanOnPathIfAny(request: AccountPodmanRequest,): Promise<AccountPodmanOnPath | typeof NO_ACCOUNT_PODMAN> {
  /**
   The folders of the search path, without the one holding this program.
   */
  const folders = foldersOtherThanOurs(request,);
  /**
   Each candidate, and whether it is an executable other than this program itself.
   */
  const checked = await Promise.all(folders.map(async function isExecutable(folder,) {
    /**
     A candidate this folder holds.
     */
    const candidate = join(
      folder,
      'podman',
    );
    try {
      await access(
        candidate,
        constants.X_OK,
      );
    }
    catch (error) {
      // A folder without a podman is what the search is looking past; any other failure would hide what it meant to check.
      if (errorCodeOf(error,) !== MISSING_PATH_CODE) {
        throw error;
      }
      return '';
    }
    if (await isTheHandOverItself({
      candidate,
      ownFolder: request.ownFolder,
    },)) {
      return '';
    }
    return candidate;
  },),);
  /**
   The first candidate that is there.
   */
  const found = checked.find(function isThere(candidate,) {
    return candidate !== '';
  },);
  if (found === undefined) {
    return NO_ACCOUNT_PODMAN;
  }
  return {
    podman: found,
    path: folders.join(':',),
  };
}

/**
 Says whether a recorded podman is still an executable other than this program itself.

 @param candidate - the path the record names

 @param ownFolder - the folder holding this program's link

 @returns whether the hand-over may run it as the account podman
 */
async function recordedPodmanIsUsable({
  candidate,
  ownFolder,
}: {
  readonly candidate: string;
  readonly ownFolder: string;
},): Promise<boolean> {
  try {
    await access(
      candidate,
      constants.X_OK,
    );
  }
  catch (error) {
    if (errorCodeOf(error,) === MISSING_PATH_CODE) {
      return false;
    }
    throw error;
  }
  return !(await isTheHandOverItself({
    candidate,
    ownFolder,
  },));
}

/**
 Finds the account's own `podman`, from the record the launcher wrote beside this program's link or else on a search path,
 skipping the folder this program's own link is in.

 Why: the run's `podman` is this program, so a service that searched the run's path would run this program again, which would ask for
 another service from inside a service, for ever. The record lets a hand-over started with no `PATH`, as Pants fingerprints a
 `system_binary` candidate, still reach the account's podman.

 @param request - the search path to look through, and the folder this program's own link is in

 @returns the absolute path of the account's `podman`, and the search path without this program's folder

 @throws Error when no other `podman` is on the path, naming the path it looked through

 @example
 ```ts
 const account = await accountPodmanOf({ path: '/runs/a-1/bin:/usr/bin:/bin', ownFolder: '/runs/a-1/bin', });
 ```
 */
export async function accountPodmanOf(request: AccountPodmanRequest,): Promise<{
  readonly podman: string;
  readonly path: string
}> {
  /**
   The folders of the search path, without the one holding this program.
   */
  const folders = foldersOtherThanOurs(request,);
  /**
   What the launcher recorded beside this program's link, when it wrote one.
   */
  const record = await readAccountPodmanRecord({ folder: request.ownFolder, },);
  if ((record !== NO_ACCOUNT_PODMAN_RECORD) && await recordedPodmanIsUsable({
    candidate: record.podman,
    ownFolder: request.ownFolder,
  },)) {
    return {
      podman: record.podman,
      path: folders.join(':',),
    };
  }
  /**
   What the search path found.
   */
  const found = await accountPodmanOnPathIfAny(request,);
  if (found !== NO_ACCOUNT_PODMAN) {
    return found;
  }
  throw new Error(
    `no podman of the account's own is on the search path ${folders.join(':')}, so this program cannot hand the run's command to it: install podman, or put its folder on the path this run's unit gets.`,
  );
}
