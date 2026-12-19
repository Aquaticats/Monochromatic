/**
 Which of a session's keys name an agent that has ended, and which long names a key cannot tell apart: the keys, handled and
 twin-name rules `wait-leaving-out-the-ended.py` gave.

 A key is the first forty characters of a run's name. A handled entry names the run folder it handled and leaves the key alone
 only while that run folder is the newest run of its name, while a legacy entry naming only the key still leaves it alone; a
 word in `ended-and-not-merged-yet.txt` leaves its key alone too. A key whose text appears in the manager's listing of running
 units is still running. When two runs share their first forty characters, their short key stands in the listing for as long as
 either runs, so each ended one is named by its whole name as a twin, once its own unit and launch unit are gone and its summary
 is less than a day old.

 @module
 */

import {
  readdir,
  stat,
} from 'node:fs/promises';
import { join, } from 'node:path';
import type { HandledEntry, } from './agent-watch-state-files.ts';
import { errorCodeOf, } from './error-code-of.ts';
import { isDigitsOnly, } from './text-of-an-option.ts';
import {
  RUN_NAME_KEY_CHARACTERS,
  keyOfRunName,
} from './send-back-of-an-ended-agent.ts';
import { SUMMARY_FILE_NAME, } from './newest-finished-run-of-a-name.ts';

//region Constants

/**
 The code the operating system gives a path that is not there.
 */
const MISSING_PATH_CODE = 'ENOENT';

/**
 Milliseconds in one day, which a twin's summary must have been written inside.
 */
export const TWIN_SUMMARY_FRESH_DAYS = 1;

/**
 Seconds in a minute.
 */
const SECONDS_PER_MINUTE = 60;

/**
 Minutes in an hour.
 */
const MINUTES_PER_HOUR = 60;

/**
 Hours in a day.
 */
const HOURS_PER_DAY = 24;

/**
 Milliseconds in a second.
 */
const MILLISECONDS_PER_SECOND = 1_000;

/**
 Milliseconds in one day.
 */
const MILLISECONDS_PER_DAY = SECONDS_PER_MINUTE * MINUTES_PER_HOUR
  * HOURS_PER_DAY
  * MILLISECONDS_PER_SECOND;

/**
 The unit suffix every service unit name carries.
 */
const SERVICE_SUFFIX = '.service';

/**
 The start of every unit a run's launch is started as.
 */
const LAUNCH_UNIT_PREFIX = 'launch-';

/**
 A folder that names no numbered run attempt, as a symbol so no folder's answer can be mistaken for one.
 */
const NOT_A_RUN_FOLDER: unique symbol = Symbol('folder that names no numbered run attempt');

//endregion Constants

/**
 Reads the keys that name an agent whose unit has ended, leaving out the handled keys and those of units still listed.

 @param keys - the keys the session started

 @param leave - the keys the session handled or left for a merge

 @param unitsText - what the manager printed for the active units

 @returns the ended keys, in the order the keys file named them, each once

 @example
 ```ts
 const ended = endedKeysOf({ keys: ['a', 'b'], leave: ['a'], unitsText: 'pi-c.service active' },);
 ```
 */
export function endedKeysOf({
  keys,
  leave,
  unitsText,
}: {
  readonly keys: readonly string[];
  readonly leave: ReadonlySet<string>;
  readonly unitsText: string;
},): readonly string[] {
  /**
   The keys already kept, so a key written twice is named once.
   */
  const seen = new Set<string>();
  /**
   The ended keys found so far.
   */
  const ended: string[] = [];
  for (const key of keys) {
    if (seen.has(key,) || leave.has(key,)
      || unitsText.includes(key,)) {
      continue;
    }
    seen.add(key,);
    ended.push(key,);
  }
  return ended;
}

/**
 Reads one run folder name as the run's name and its attempt's number, or nothing when the folder names no numbered attempt.

 @param folder - a run folder's name

 @returns the run's name and attempt number, or nothing

 @example
 ```ts
 const attempt = attemptOfRunFolder('copy-route-4',);
 ```
 */
function attemptOfRunFolder(folder: string,): {
  readonly name: string;
  readonly number: number;
} | typeof NOT_A_RUN_FOLDER {
  /**
   Where the attempt's number starts.
   */
  const split = folder.lastIndexOf('-',);
  if (split <= 0) {
    return NOT_A_RUN_FOLDER;
  }
  /**
   The attempt's number text.
   */
  const written = folder.slice(split + 1,);
  if (!isDigitsOnly(written,)) {
    return NOT_A_RUN_FOLDER;
  }
  return {
    name: folder.slice(
      0,
      split,
    ),
    number: Number(written,),
  };
}

/**
 Reads the keys and names the session still leaves alone because their handled entry names the newest run of that name, or
 names no run folder at all as a legacy entry does.

 @param handled - the entries of `handled.txt`

 @param runsFolder - the folder the driver writes one run folder per run into

 @returns the keys and names a handled entry still leaves out

 @example
 ```ts
 const leave = await handledLeaveOf({ handled: [{ key: 'a', runFolder: 'a-1' }], runsFolder: '/runs' },);
 ```
 */
export async function handledLeaveOf({
  handled,
  runsFolder,
}: {
  readonly handled: readonly HandledEntry[];
  readonly runsFolder: string;
},): Promise<readonly string[]> {
  /**
   The entries of the runs folder, or none for a folder that is not there yet.
   */
  const entries = await entriesOrNothingIn(runsFolder,);
  /**
   The highest attempt number of each run name in the runs folder.
   */
  const latest = new Map<string, number>();
  for (const entry of entries) {
    /**
     The run name and attempt number this folder names.
     */
    const attempt = attemptOfRunFolder(entry,);
    if (attempt === NOT_A_RUN_FOLDER) {
      continue;
    }
    /**
     The highest attempt number seen for this name before.
     */
    const earlier = latest.get(attempt.name,);
    if ((earlier === undefined) || (attempt.number > earlier)) {
      latest.set(
        attempt.name,
        attempt.number,
      );
    }
  }
  /**
   The handled keys and names that still leave their runs alone.
   */
  const leave: string[] = [];
  for (const entry of handled) {
    if (entry.runFolder === undefined) {
      leave.push(entry.key,);
      continue;
    }
    /**
     The run name and attempt number the handled entry names.
     */
    const handledRun = attemptOfRunFolder(entry.runFolder,);
    if (handledRun === NOT_A_RUN_FOLDER) {
      leave.push(entry.key,);
      continue;
    }
    /**
     The newest attempt number of that run name in the runs folder.
     */
    const newest = latest.get(handledRun.name,);
    if ((newest === undefined) || (newest <= handledRun.number)) {
      leave.push(entry.key,);
    }
  }
  return leave;
}

/**
 Reads the whole names of ended agents whose first forty characters another agent shares.

 @param runsFolder - the folder the driver writes one run folder per run into

 @param keys - the keys the session started

 @param leave - the keys or names the session handled or left for a merge

 @param unitsText - what the manager printed for the active units

 @param now - the clock reading the day-old summary is measured from, in milliseconds since the epoch

 @returns the twin names, sorted by name

 @example
 ```ts
 const twins = await twinNamesOf({ runsFolder: '/runs', keys: ['long-name-shared-prefix-of-forty-char'], leave: new Set(), unitsText: '', now: Date.now() },);
 ```
 */
export async function twinNamesOf({
  runsFolder,
  keys,
  leave,
  unitsText,
  now,
}: {
  readonly runsFolder: string;
  readonly keys: readonly string[];
  readonly leave: ReadonlySet<string>;
  readonly unitsText: string;
  readonly now: number;
},): Promise<readonly string[]> {
  /**
   The keys the session started, as a set.
   */
  const known = new Set(keys,);
  /**
   The entries of the runs folder, or none for a folder that is not there yet.
   */
  const entries = await entriesOrNothingIn(runsFolder,);
  /**
   Each long run name's highest attempt number, among the names whose key the session holds.
   */
  const latest = new Map<string, number>();
  for (const entry of entries) {
    /**
     Where the attempt's number starts.
     */
    const split = entry.lastIndexOf('-',);
    if (split <= 0) {
      continue;
    }
    /**
     The run's whole name.
     */
    const name = entry.slice(
      0,
      split,
    );
    /**
     The attempt's number text.
     */
    const written = entry.slice(split + 1,);
    if ((!isDigitsOnly(written,)) || (name.length <= RUN_NAME_KEY_CHARACTERS)
      || (!known.has(keyOfRunName({ name, },)))) {
      continue;
    }
    /**
     The attempt's number.
     */
    const number = Number(written,);
    /**
     The highest number seen for this name before.
     */
    const earlier = latest.get(name,);
    if ((earlier === undefined) || (number > earlier)) {
      latest.set(
        name,
        number,
      );
    }
  }
  /**
   How many long names share each key.
   */
  const keysShared = new Map<string, number>();
  for (const name of latest.keys()) {
    /**
     The name's key.
     */
    const key = keyOfRunName({ name, },);
    keysShared.set(
      key,
      (keysShared.get(key,) ?? 0) + 1,
    );
  }
  /**
   Each name that shares its key, sorted by name.
   */
  const shared = [...latest.keys()].toSorted()
    .filter(function sharesItsKey(name,) {
      return (keysShared.get(keyOfRunName({ name, },),) ?? 0) > 1;
    },);
  /**
   Each shared name's newest attempt's summary timestamp, or nothing for a name whose summary is too old or not there.
   */
  const fresh = await Promise.all(shared.map(async function summaryOf(name,) {
    if (leave.has(name,) || leave.has(keyOfRunName({ name, },))) {
      return '';
    }
    if (unitsText.includes(`pi-${name}${SERVICE_SUFFIX}`,)
      || unitsText.includes(`${LAUNCH_UNIT_PREFIX}${name}-`,)) {
      return '';
    }
    /**
     The newest attempt's folder name.
     */
    const folder = `${name}-${String(latest.get(name,) ?? 0,)}`;
    try {
      /**
       The summary's metadata.
       */
      const metadata = await stat(join(
        runsFolder,
        folder,
        SUMMARY_FILE_NAME,
      ),);
      return ((now - metadata.mtimeMs) < (TWIN_SUMMARY_FRESH_DAYS * MILLISECONDS_PER_DAY)) ? name : '';
    }
    catch (error) {
      // A twin whose newest attempt left no summary has not ended, which is no ended agent this names.
      if (errorCodeOf(error,) === MISSING_PATH_CODE) {
        return '';
      }
      throw error;
    }
  },));
  return fresh.filter(function isAFreshName(name,) {
    return name !== '';
  },);
}

/**
 Reads the entries of the runs folder, or none for a folder that is not there yet.

 @param runsFolder - the folder to list

 @returns its entries, or none when it is not there

 @example
 ```ts
 const entries = await entriesOrNothingIn('/runs',);
 ```
 */
async function entriesOrNothingIn(runsFolder: string,): Promise<readonly string[]> {
  try {
    return await readdir(runsFolder,);
  }
  catch (error) {
    if (errorCodeOf(error,) === MISSING_PATH_CODE) {
      return [];
    }
    throw error;
  }
}

/**
 Reads the run folders that share one key, each with its attempt number.

 @param folders - the entries of the runs folder

 @param key - the ended key or twin name

 @returns the folders whose names share the key, each with its attempt number

 @example
 ```ts
 const folders = runFoldersOfKey({ folders: ['a-1', 'a-2'], key: 'a' },);
 ```
 */
export function runFoldersOfKey({
  folders,
  key,
}: {
  readonly folders: readonly string[];
  readonly key: string;
},): readonly {
  readonly folder: string;
  readonly name: string;
  readonly number: number
}[] {
  /**
   The key being compared.
   */
  const keyText = keyOfRunName({ name: key, },);
  /**
   The folders found so far.
   */
  const found: {
    readonly folder: string;
    readonly name: string;
    readonly number: number
  }[] = [];
  for (const folder of folders) {
    /**
     Where the attempt's number starts.
     */
    const split = folder.lastIndexOf('-',);
    if (split <= 0) {
      continue;
    }
    /**
     The run's whole name.
     */
    const name = folder.slice(
      0,
      split,
    );
    /**
     The attempt's number text.
     */
    const written = folder.slice(split + 1,);
    if ((!isDigitsOnly(written,)) || (keyOfRunName({ name, },) !== keyText)) {
      continue;
    }
    found.push({
      folder,
      name,
      number: Number(written,),
    },);
  }
  return found;
}

//endregion The keys, handled and twin-name rules
