/**
 Content to time memory of the Namespace cache volume: it records for every tracked checkout file its content id and the
 time that content was first seen, and the watched system library folder as one more entry, so a file whose content did
 not change keeps a time older than every build that has seen it while changed content gets the present time.

 Imports only `node:` modules and sibling files that do, because the action runs right after checkout with the runner's
 Node and no installed dependencies.

 @module
 */

import { createHash, } from 'node:crypto';
import {
  access,
  lstat,
  mkdir,
  readFile,
  readdir,
  rm,
  utimes,
  writeFile,
} from 'node:fs/promises';
import { join, } from 'node:path';

import {
  failWith,
  runProgram,
  runProgramOrEnd,
  say,
} from './github-actions-step-support.ts';

//region Where the list lives and what it holds

/**
 Folder below the runner's home folder, beside the Cargo build folder, whose bind mount keeps the list on the cache
 volume.
 */
export const FILE_TIMES_FOLDER = '.cargo/file-times';

/**
 File inside {@link FILE_TIMES_FOLDER} that holds the list.
 */
const FILE_TIMES_FILE = 'files.json';

/**
 System library folder Cargo's fontconfig build script watches, which every job's package install touches.
 */
const WATCHED_SYSTEM_FOLDER = '/usr/lib/x86_64-linux-gnu';

/**
 Environment variable a test sets to point the watched system folder at a disposable directory.
 */
const WATCHED_SYSTEM_FOLDER_VARIABLE = 'NAMESPACE_WATCHED_SYSTEM_FOLDER';

/**
 Milliseconds in one second, for converting stored times to seconds.
 */
const MILLISECONDS_PER_SECOND = 1_000;

/**
 Fields before the tab in a `git ls-files --stage` record: mode, blob id and stage.
 */
const STAGED_RECORD_FIELDS_BEFORE_PATH = 3;

/**
 Decimal places kept in a timestamp handed to `sudo touch --date=@...`.
 */
const TOUCH_TIME_DECIMAL_PLACES = 3;

/**
 One content and the time it was first seen beside the cache's builds.
 */
type FileTimeEntry = {
  /**
   The content id: the Git blob id of a tracked file, or the hash of a system folder's entries and their sizes.
   */
  readonly id: string;
  /**
   Milliseconds since the Unix epoch at which this content was first seen beside the cache's builds.
   */
  readonly time: number;
};

/**
 What reading the list found.
 */
export type FileTimesState =
  | {
    /**
     The file folder had no list yet.
     */
    readonly kind: 'missing';
  }
  | {
    /**
     The list could not be read as a list of content ids and times.
     */
    readonly kind: 'broken';
  }
  | {
    /**
     The list parsed.
     */
    readonly kind: 'ok';
    /**
     Path to content id and first-seen time.
     */
    readonly entries: ReadonlyMap<string, FileTimeEntry>;
  };

/**
 Path of the list file below the runner's home folder.

 @param home - The runner's home folder

 @returns Absolute path of the list file

 @example
 ```ts
 fileTimesPathOf('/home/runner'); // '/home/runner/.cargo/file-times/files.json'
 ```
 */
export function fileTimesPathOf(home: string,): string {
  return join(
    home,
    FILE_TIMES_FOLDER,
    FILE_TIMES_FILE,
  );
}

/**
 Whether a value is a parsed content-time entry.

 @param value - Parsed JSON value

 @returns Whether it holds a non-empty content id and a whole non-negative time

 @example
 ```ts
 isFileTimeEntry({ id: 'abc', time: 1 }); // true
 ```
 */
function isFileTimeEntry(value: unknown,): value is FileTimeEntry {
  if ((typeof value) !== 'object' || (value === null) || Array.isArray(value,)) return false;
  /**
   The parsed entry read by property name.
   */
  const record = value as Record<string, unknown>;
  if ((typeof record.id) !== 'string' || record.id === '') return false;
  return (typeof record.time) === 'number'
    && Number.isSafeInteger(record.time,)
    && record.time >= 0;
}

/**
 Reads the list beside the build folder.

 @param home - The runner's home folder

 @returns Missing, broken or the parsed entries

 @throws When the list exists but reading it fails for a reason other than absence or bad JSON

 @example
 ```ts
 const state = await readFileTimes({ home: '/home/runner' });
 ```
 */
export async function readFileTimes({ home, }: { readonly home: string; },): Promise<FileTimesState> {
  /**
   The list file's text.
   */
  let text: string;
  try {
    text = await readFile(
      fileTimesPathOf(home,),
      'utf8',
    );
  }
  catch (error) {
    if (((typeof error) === 'object') && (error !== null)
      && ('code' in error)
      && (error.code === 'ENOENT'))
      return { kind: 'missing', };
    throw error;
  }
  /**
   The parsed JSON, of any type.
   */
  let parsed: unknown;
  try {
    parsed = JSON.parse(text,);
  }
  catch {
    return { kind: 'broken', };
  }
  if ((typeof parsed) !== 'object' || (parsed === null) || Array.isArray(parsed,)) return { kind: 'broken', };
  /**
   Every parsed entry that passed validation.
   */
  const entries = new Map<string, FileTimeEntry>();
  for (const [path, value,] of Object.entries(parsed,)) {
    if (path === '' || !isFileTimeEntry(value,)) return { kind: 'broken', };
    entries.set(
      path,
      {
        id: value.id,
        time: value.time,
      },
    );
  }
  return {
    kind: 'ok',
    entries,
  };
}

/**
 Writes the list beside the build folder, with entries sorted by path.

 @param home - The runner's home folder

 @param entries - Path to content id and first-seen time

 @example
 ```ts
 await writeFileTimes({ home: '/home/runner', entries: new Map(), });
 ```
 */
export async function writeFileTimes({
  home,
  entries,
}: {
  readonly home: string;
  readonly entries: ReadonlyMap<string, FileTimeEntry>;
},): Promise<void> {
  /**
   Folder holding the list on the cache volume.
   */
  const folder = join(
    home,
    FILE_TIMES_FOLDER,
  );
  await mkdir(
    folder,
    { recursive: true, },
  );
  /**
   The entries as an object with sorted keys.
   */
  const object: Record<string, FileTimeEntry> = {};
  for (const path of [...entries.keys(),].toSorted()) {
    /**
     The entry under that path.
     */
    const entry = entries.get(path,);
    if (entry !== undefined) object[path] = entry;
  }
  await writeFile(
    fileTimesPathOf(home,),
    `${JSON.stringify(object,)}\n`,
    'utf8',
  );
}

/**
 Removes the list, as the cache does whenever it clears the build folder.

 @param home - The runner's home folder

 @example
 ```ts
 await clearFileTimes({ home: '/home/runner', });
 ```
 */
export async function clearFileTimes({ home, }: { readonly home: string; },): Promise<void> {
  await rm(
    fileTimesPathOf(home,),
    { force: true, },
  );
}

/**
 Whether a path exists.

 @param path - Path to check

 @returns Whether it can be accessed

 @example
 ```ts
 await pathExists('/cache');
 ```
 */
async function pathExists(path: string,): Promise<boolean> {
  try {
    await access(path,);
    return true;
  }
  catch {
    return false;
  }
}

/**
 One tracked file's path and content id.

 @example
 ```ts
 const file = { path: 'src/lib.rs', id: '0123456789abcdef0123456789abcdef01234567' };
 ```
 */
type TrackedFile = {
  /**
   Checkout-relative path.
   */
  readonly path: string;
  /**
   Git blob id of the staged content.
   */
  readonly id: string;
};

/**
 Runs `git ls-files --stage -z` in the checkout and reads each staged file's path and blob id.

 @param cwd - The checkout

 @returns Tracked files with their staged content ids

 @throws {@link StepExitError} When Git refuses the listing

 @example
 ```ts
 const files = await stagedTrackedFilesOf({ cwd: process.cwd() });
 ```
 */
async function stagedTrackedFilesOf({ cwd, }: { readonly cwd: string; },): Promise<readonly TrackedFile[]> {
  /**
   Git's answer.
   */
  const answer = await runProgram({
    file: 'git',
    args: [
      'ls-files',
      '--stage',
      '-z',
    ],
    cwd,
    captureStdout: true,
    captureStderr: true,
  },);
  if (answer.status !== 0) {
    failWith({
      message: `::error::namespace-machine-setup: git ls-files --stage -z failed (${answer.stderr.trim()}); the cache's file-time list cannot be updated.`,
      status: answer.status,
    },);
  }
  /**
   The staged files without the empty piece after the last NUL byte.
   */
  const files: TrackedFile[] = [];
  for (const record of answer.stdout.split('\0',)) {
    if (record === '') continue;
    /**
     Where the metadata ends and the path begins.
     */
    const tabAt = record.indexOf('\t',);
    if (tabAt === (-1)) continue;
    /**
     Mode, blob id and stage.
     */
    const fields = record.slice(
      0,
      tabAt,
    )
      .split(' ',);
    if (fields.length < STAGED_RECORD_FIELDS_BEFORE_PATH || fields[2] !== '0') continue;
    /**
     The staged blob id.
     */
     const id = fields[1];
    if (id === undefined || id === '') continue;
    files.push({
      path: record.slice(tabAt + 1,),
      id,
    },);
  }
  return files;
}

/**
 Gives every tracked file the time its current content was first seen beside the cache's builds, or the present time
 when that content is new to the list, and rewrites the list with only the tracked files still present and the system
 folder entries that stay.

 @param cwd - The checkout the step runs in

 @param home - The runner's home folder

 @param now - The moment new content is first seen

 @throws {@link StepExitError} When Git refuses the listing

 @example
 ```ts
 await syncCheckoutFileTimes({ cwd: process.cwd(), home: '/home/runner', now: new Date() });
 ```
 */
export async function syncCheckoutFileTimes({
  cwd,
  home,
  now = new Date(),
}: {
  readonly cwd: string;
  readonly home: string;
  readonly now?: Date;
},): Promise<void> {
  if (!(await pathExists(join(
    cwd,
    '.git',
  ),))) return;
  /**
   When the sync started, for the setup-time line.
   */
  const startedAt = performance.now();
  /**
   The list as it stands before this checkout's files are added.
   */
  const state = await readFileTimes({ home, },);
  /**
   The listed entries, or none when the list was missing or broken.
   */
  const previous = state.kind === 'ok' ? state.entries : new Map<string, FileTimeEntry>();
  /**
   The tracked files with their staged content ids.
   */
  const files = await stagedTrackedFilesOf({ cwd, },);
  /**
   The list after this step.
   */
  const next = new Map<string, FileTimeEntry>();
  // A system folder entry is absolute and is kept here until the post-install sync updates it; tracked files are
  // checkout-relative and every one absent from Git now leaves the list.
  for (const [path, entry,] of previous) {
    if (path.startsWith('/',)) next.set(
      path,
      entry,
    );
  }
  /**
   The present time in milliseconds, given to content the list has not seen.
   */
  const nowMilliseconds = now.getTime();
  /**
   How many files kept their listed time.
   */
  let kept = 0;
  /**
   How many files got the present time.
   */
  let fresh = 0;
  await Promise.all(files.map(async function setOne(file: TrackedFile,) {
    /**
     The entry the list holds for this path, when its content matches.
     */
    const listed = previous.get(file.path,);
    /**
     Whether the current content was already in the list.
     */
    const same = listed !== undefined && listed.id === file.id;
    /**
     The time this content gets.
     */
    const time = same ? listed.time : nowMilliseconds;
    if (same) kept += 1;
    else fresh += 1;
    next.set(
      file.path,
      {
        id: file.id,
        time,
      },
    );
    /**
     The time as a Date.
     */
    const date = new Date(time,);
    try {
      await utimes(
        join(
          cwd,
          file.path,
        ),
        date,
        date,
      );
    }
    catch (error) {
      if (((typeof error) === 'object') && (error !== null)
        && ('code' in error)
        && (error.code === 'ENOENT')) return;
      throw error;
    }
  },),);
  await writeFileTimes({
    home,
    entries: next,
  },);
  /**
   How long the sync over every tracked file took, in seconds.
   */
  const seconds = ((performance.now() - startedAt) / MILLISECONDS_PER_SECOND).toFixed(2,);
  say(`namespace-machine-setup: gave ${String(kept,)} tracked files their listed content time and ${String(fresh,)} the present time in ${seconds} seconds`,);
}

//endregion

//region The watched system library folder

/**
 Content id of a folder: the sorted list of its entries with their sizes, hashed. Changing an entry's name or size
 changes the id, while a new job's package install that rewrites the folder's time leaves it unchanged.

 @param folder - The folder to describe

 @returns A hash of the folder's entries and their sizes

 @example
 ```ts
 const id = await systemFolderContentIdOf('/usr/lib/x86_64-linux-gnu');
 ```
 */
export async function systemFolderContentIdOf(folder: string,): Promise<string> {
  /**
   The folder's entries.
   */
  const entries = await readdir(
    folder,
    { withFileTypes: true, },
  );
  /**
   Each entry's name and size.
   */
  const described = await Promise.all(entries.map(async function describe(entry: { readonly name: string; },) {
    /**
     The entry's own metadata, so a symbolic link's size is the link's.
     */
    const stats = await lstat(join(
      folder,
      entry.name,
    ),);
    return {
      name: entry.name,
      size: stats.size,
    };
  },),);
  /**
   The hash over the sorted entries.
   */
  const hash = createHash('sha256',);
  for (const entry of described.toSorted(function byName(left, right,) {
    return left.name < right.name ? (-1) : left.name > right.name ? 1 : 0;
  },)) {
    hash.update(`${entry.name}\0${String(entry.size,)}\n`,);
  }
  return `sha256:${hash.digest('hex',)}`;
}

/**
 Gives the watched system library folder the time its current content was first seen beside the cache's builds, or the
 present time when its content changed, and touches it there through `sudo` so Cargo's build-script mtime check sees the
 same answer in every job of unchanged packages.

 Does nothing when the cache holds no usable list, as on a machine without the cache volume.

 @param home - The runner's home folder

 @param cwd - The checkout the step runs in

 @param folder - Folder to sync; the watched system library folder unless a test names another

 @param now - The moment changed content is first seen

 @throws {@link StepExitError} When `sudo touch` fails

 @example
 ```ts
 await syncWatchedSystemFolderTime({ home: '/home/runner', cwd: process.cwd() });
 ```
 */
export async function syncWatchedSystemFolderTime({
  home,
  cwd,
  folder = process.env[WATCHED_SYSTEM_FOLDER_VARIABLE] ?? WATCHED_SYSTEM_FOLDER,
  now = new Date(),
}: {
  readonly home: string;
  readonly cwd: string;
  readonly folder?: string;
  readonly now?: Date;
},): Promise<void> {
  /**
   The list, absent when this job has no cache volume list.
   */
  const state = await readFileTimes({ home, },);
  if (state.kind !== 'ok') return;
  /**
   The folder's current content id.
   */
  const id = await systemFolderContentIdOf(folder,);
  /**
   The entries with room for the folder's new time.
   */
  const entries = new Map(state.entries,);
  /**
   The entry the list holds for the folder.
   */
  const listed = entries.get(folder,);
  /**
   Whether the folder's content is already in the list.
   */
  const same = listed !== undefined && listed.id === id;
  /**
   The time this content gets.
   */
  const time = same ? listed.time : now.getTime();
  entries.set(
    folder,
    {
      id,
      time,
    },
  );
  await writeFileTimes({
    home,
    entries,
  },);
  /**
   The time as seconds with milliseconds, as GNU touch's `@` form reads it.
   */
  const seconds = (time / MILLISECONDS_PER_SECOND).toFixed(TOUCH_TIME_DECIMAL_PLACES,);
  await runProgramOrEnd({
    file: 'sudo',
    args: [
      'touch',
      '--no-dereference',
      `--date=@${seconds}`,
      folder,
    ],
    cwd,
  },);
  say(`namespace-machine-setup: gave ${folder} ${same ? 'its listed' : 'the present'} content time ${seconds}`,);
}

//endregion
