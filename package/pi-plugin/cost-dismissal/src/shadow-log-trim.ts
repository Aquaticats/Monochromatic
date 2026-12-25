/**
 Keeps the shared shadow log to the newest whole records under a measured size
 bound.

 The owner's answer of 2026-12-07 keeps the log to hits only and trims it at a
 size the session measures
 (`doc/decision/owner-answers-of-2026-11-29-the-zram-rule-mvm-backends-the-old-nvme-and-memory-tests.md`,
 "The shadow log keeps only records with a new hit, under a size bound").

 The trim rewrites the log through a temporary file and a rename, so a reader
 either sees the old file or the kept records and never a half-written one. It
 runs only while it holds the lock the appends take, and the Claude Code `cccd`
 handler of the same log takes that same lock, so an append beside it is
 serialized rather than dropped. When that lock cannot be taken in time the trim
 does not run and leaves the log as it is; a trim never renames a log it did not
 lock. Immediately before the rename the trim still asks what the path holds now,
 so a log another writer changed outside the lock is left exactly as that writer
 left it and this trim's temporary file is removed.

 The lock is the Claude Code handler's module, which this package imports. The
 trim is not shared, so this module repeats that handler's bound and its
 derivation
 (`package/claude-code-plugin/source/src/handler/cost-dismissal/shadow-log-trim.ts`);
 the two must keep the same numbers, and that module names the measurement both
 rest on.

 @module
 */

import {
  type ShadowLogLockBounds,
  withShadowLogLock,
} from '@monochromatic-dev/claude-code-plugin-source/handler/cost-dismissal/log-lock';
import { tagged, } from '@monochromatic-dev/logger-core/ts';
import { DEFAULT_LOG_MAX_AGE_DAYS, } from '@monochromatic-dev/logger-core/ts/sink/file-retention-policy.ts';
import { randomUUID, } from 'node:crypto';
import {
  mkdir,
  open,
  rename,
  stat,
  unlink,
  writeFile,
} from 'node:fs/promises';
import { dirname, } from 'node:path';

/**
 Module logger for shadow-log trims.
 */
const loggerForTrim = tagged({ tag: 'pi-cost-dismissal-log-trim', },);

/**
 Bytes one day of hits-only records took in the log the growth was measured on.

 Measured on 2026-12-07 by one pass over the set-aside log
 (`~/.local/state/monochromatic/cost-dismissal/shadow.jsonl.set-aside-2026-12-02T22-00-because-its-whole-read-took-846-mib-per-hook`),
 which holds 1,597,436 records written between 2026-11-17T18:15:57.487Z and
 2026-12-03T02:58:18.752Z, a span of 15.362746 days:
 5,417 of those records carry a hit and take 1,485,513 bytes,
 274.2 bytes each, 212 the smallest and 917 the largest, which is
 96,695.8 bytes a day, ceiled here so the bound leans towards keeping history.
 */
const MEASURED_HITS_ONLY_BYTES_PER_DAY: number = 96_696;

/**
 Whole days of hit records a trim leaves in place.

 The same two weeks of history the shared logger keeps its own log trees for,
 `DEFAULT_LOG_MAX_AGE_DAYS` of
 `package/logger/core/src/sink/file-retention-policy.ts`.
 */
const SHADOW_LOG_KEPT_DAYS: number = DEFAULT_LOG_MAX_AGE_DAYS;

/**
 Bytes of the newest whole records a trim keeps: {@link SHADOW_LOG_KEPT_DAYS}
 days of hit records at {@link MEASURED_HITS_ONLY_BYTES_PER_DAY}.
 */
const SHADOW_LOG_KEPT_BYTES: number = MEASURED_HITS_ONLY_BYTES_PER_DAY * SHADOW_LOG_KEPT_DAYS;

/**
 Bytes past which the log is trimmed.

 One day of grown records above {@link SHADOW_LOG_KEPT_BYTES}, so a trim leaves
 room for a day's hits before the next one: at the measured rate the log holds
 14 to 15 days of records and is rewritten once a day.
 */
const SHADOW_LOG_MAX_BYTES: number = MEASURED_HITS_ONLY_BYTES_PER_DAY * (SHADOW_LOG_KEPT_DAYS + 1);

/**
 Suffix of the temporary file one trim writes before it renames it over the log.
 */
const TRIM_TEMPORARY_SUFFIX = '.trim' as const;

/**
 What one trim did to the log.
 */
type ShadowLogTrim = {
  /**
   Bytes the log held before the trim.
   */
  readonly bytesBefore: number;

  /**
   Bytes the log holds after the trim.
   */
  readonly bytesAfter: number;

  /**
   Whether the file was rewritten, false when it was already inside the bound.
   */
  readonly trimmed: boolean;
};

/**
 What the path of the log holds, as a trim takes it just before its rename.
 */
type ShadowLogIdentity = {
  /**
   Byte size of the file standing at the path.
   */
  readonly size: number;

  /**
   Device the file lives on.
   */
  readonly device: number;

  /**
   Inode number of the file.
   */
  readonly inode: number;
};

/**
 Reads the file standing at the log's path.

 The trim asks through this function so a caller can answer for the path itself,
 and so a test can report what it left there.
 */
type ShadowLogIdentityReader = (
  options: { readonly logPath: string },
) => Promise<ShadowLogIdentity>;

/**
 Answers the size and identity of the file standing at the log's path.

 @param logPath - Path whose file to inspect

 @returns size and identity of the file at the path

 @example
 ```ts
 await readLogIdentity({ logPath: '/state/shadow.jsonl' });
 ```
 */
async function readLogIdentity(
  {
    logPath,
  }: {
    readonly logPath: string;
  },
): Promise<ShadowLogIdentity> {
  /**
   Metadata of the file standing at the path now.
   */
  const fileStat = await stat(logPath,);
  return {
    size: fileStat.size,
    device: fileStat.dev,
    inode: fileStat.ino,
  };
}


/**
 Keeps the newest whole records of a window, dropping a partial one at each end.

 A window read from a byte offset starts mid-record, so its first partial line
 goes. A line without its newline at the end is a write that never finished, so
 it goes too: what the trim writes is whole records only.

 @param window - Text of the window, oldest record first

 @param start - Offset the window began at, zero only when it began at the file's first byte

 @returns the kept records, empty when the window holds none whole

 @example
 ```ts
 keptRecords({ window: 'a\nb\n', start: 0 }); // => 'a\nb\n'
 ```
 */
function keptRecords(
  {
    window,
    start,
  }: {
    readonly window: string;
    readonly start: number;
  },
): string {
  /**
   Offset just past the partial record a window read mid-file starts with.
   */
  const afterPartialRecord = window.indexOf('\n',) + 1;
  /**
   Window text from its first whole record onward.
   */
  const fromFirstWhole = (start === 0) ? window : window.slice(afterPartialRecord,);
  /**
   Bytes of the window that end on a whole record, which drops a write that never
   finished: a window with no newline left answers zero bytes.
   */
  const closesAt = Math.max(
    0,
    fromFirstWhole.lastIndexOf('\n',) + 1,
  );
  return fromFirstWhole.slice(
    0,
    closesAt,
  );
}

/**
 What reading a log for a trim found.

 A log inside the bound needs no window; a larger one carries its kept window
 text and the file identity it was read from.
 */
type TrimWindowRead =
  | {
    readonly overBound: false;
    readonly bytesBefore: number;
    readonly deviceRead: number;
    readonly inodeRead: number;
  }
    | {
      readonly overBound: true;
      readonly bytesBefore: number;
      readonly deviceRead: number;
      readonly inodeRead: number;
      readonly start: number;
      readonly text: string;
    };

/**
 Reads a log's identity and, when it is past the bound, its kept window.

 The open handle is closed before this helper returns, so a later rename does
 not free the old file's blocks with a live handle on it.

 @param logPath - Shadow log to inspect

 @returns the identity read and the window text when past the bound

 @example
 ```ts
 await readTrimWindow({ logPath: '/state/shadow.jsonl' });
 ```
 */
async function readTrimWindow(
  {
    logPath,
  }: {
    readonly logPath: string;
  },
): Promise<TrimWindowRead> {
  /**
   Open log handle, closed by scope exit before this helper returns.
   */
  await using handle = await open(
    logPath,
    'r',
  );
  /**
   Byte size and identity of the log as it stands, before anything is written.
   */
  const {
    size: bytesBefore,
    dev: deviceRead,
    ino: inodeRead,
  } = await handle.stat();
  if (bytesBefore <= SHADOW_LOG_MAX_BYTES) {
    return {
      overBound: false,
      bytesBefore,
      deviceRead,
      inodeRead,
    };
  }
  /**
   Offset the kept window is read from, clamped so a log inside it reads whole.
   */
  const start = Math.max(
    0,
    bytesBefore - SHADOW_LOG_KEPT_BYTES,
  );
  /**
   Buffer holding the window and nothing before it.
   */
  const buffer = Buffer.alloc(bytesBefore - start,);
  await handle.read(
    buffer,
    0,
    buffer.length,
    start,
  );
  return {
    overBound: true,
    bytesBefore,
    deviceRead,
    inodeRead,
    start,
    text: buffer.toString('utf8',),
  };
}

/**
 Trims an open log to its newest whole records.

 @param logPath - Shadow log to trim

 @param readCurrentIdentity - Reader of the file at the log's path, asked just before the rename

 @returns what the trim did

 @example
 ```ts
 await trimOpenedLog({ logPath: '/state/shadow.jsonl' });
 ```
 */
async function trimOpenedLog(
  {
    logPath,
    readCurrentIdentity = readLogIdentity,
  }: {
    readonly logPath: string;
    readonly readCurrentIdentity?: ShadowLogIdentityReader;
  },
): Promise<ShadowLogTrim> {
  /**
   What the log holds and its kept window when past the bound; the helper
   closes its handle before this trim writes or renames anything.
   */
  const read = await readTrimWindow({ logPath, },);
  /**
   Byte size and identity of the log as it stands, before anything is written.
   */
  const {
    bytesBefore,
    deviceRead,
    inodeRead,
  } = read;
  if (!read.overBound) {
    return {
      bytesBefore,
      bytesAfter: bytesBefore,
      trimmed: false,
    };
  }
  /**
   Offset the kept window was read from.
   */
  const {start} = read;
  /**
   Text of the kept window, oldest record first.
   */
  const windowText = read.text;
  /**
   The newest whole records the window holds.
   */
  const kept = keptRecords({
    window: windowText,
    start,
  },);
  if (kept === '') {
    loggerForTrim.warn(
      `the shadow log ${logPath} holds no whole record inside ${String(SHADOW_LOG_KEPT_BYTES,)} bytes; leaving it untrimmed`,
    );
    return {
      bytesBefore,
      bytesAfter: bytesBefore,
      trimmed: false,
    };
  }
  /**
   Temporary file this trim writes, renamed over the log once it is whole.

   A fresh identifier per call keeps two trims that met outside the lock from
   writing one temporary file.
   */
  const temporaryPath = `${logPath}${TRIM_TEMPORARY_SUFFIX}-${randomUUID()}`;
  await writeFile(
    temporaryPath,
    kept,
    'utf8',
  );
  /**
   What the log's path holds now, asked immediately before the rename.
   */
  const identityNow = await readCurrentIdentity({ logPath, },);
  /**
   Whether the path still holds the file the window was read from, at the size it
   was read. Size alone is not enough: another trim of the same log replaces the
   file without appending to it, and its kept records can add up to the same byte
   count.
   */
  const stillTheSameLog = (identityNow.size === bytesBefore)
    && (identityNow.device === deviceRead)
    && (identityNow.inode === inodeRead);
  if (!stillTheSameLog) {
    await unlink(temporaryPath,);
    loggerForTrim.warn(
      `the shadow log ${logPath} changed from ${String(bytesBefore,)} to ${String(identityNow.size,)} bytes between this trim's read and its rename; leaving it as the other writer left it`,
    );
    return {
      bytesBefore,
      bytesAfter: identityNow.size,
      trimmed: false,
    };
  }
  await rename(
    temporaryPath,
    logPath,
  );
  /**
   Bytes the trimmed log holds.
   */
  const bytesAfter = Buffer.byteLength(
    kept,
    'utf8',
  );
  loggerForTrim.info(`trimmed the shadow log ${logPath} from ${String(bytesBefore,)} to ${String(bytesAfter,)} bytes`,);
  return {
    bytesBefore,
    bytesAfter,
    trimmed: true,
  };
}

/**
 Trims the shadow log to its newest whole records, under the caller's lock.

 @param logPath - Shadow log to trim

 @param readCurrentIdentity - Reader of the file at the log's path, asked just before the rename

 @returns what the trim did, and no change when no log exists yet

 @example
 ```ts
 await trimShadowLogUnderLock({ logPath: '/state/shadow.jsonl' });
 ```
 */
async function trimShadowLogUnderLock(
  {
    logPath,
    readCurrentIdentity = readLogIdentity,
  }: {
    readonly logPath: string;
    readonly readCurrentIdentity?: ShadowLogIdentityReader;
  },
): Promise<ShadowLogTrim> {
  try {
    return await trimOpenedLog({
      logPath,
      readCurrentIdentity,
    },);
  } catch (error) {
    loggerForTrim.debug(`no shadow log to trim yet: ${String(error,)}`,);
    return {
      bytesBefore: 0,
      bytesAfter: 0,
      trimmed: false,
    };
  }
}

/**
 Trims the shadow log to its newest whole records, under the log's lock.

 The log's folder is made first, so a trim of a path nothing has written yet
 takes the lock beside it in one step instead of waiting out a lock whose folder
 does not exist.

 @param logPath - Shadow log to trim

 @param readCurrentIdentity - Reader of the file at the log's path, asked just before the rename

 @returns what the trim did, and no change when it could not run

 @example
 ```ts
 await trimShadowLog({ logPath: '/state/shadow.jsonl' });
 ```
 */
async function trimShadowLog(
  {
    logPath,
    readCurrentIdentity = readLogIdentity,
    bounds,
  }: {
    readonly logPath: string;
    readonly readCurrentIdentity?: ShadowLogIdentityReader;
    readonly bounds?: ShadowLogLockBounds;
  },
): Promise<ShadowLogTrim> {
  try {
    await mkdir(
      dirname(logPath,),
      { recursive: true, },
    );
    return await withShadowLogLock({
      logPath,
      ...(bounds === undefined ? {} : { bounds, }),
      work: async function trimUnderTheLogLock() {
        return await trimShadowLogUnderLock({
          logPath,
          readCurrentIdentity,
        },);
      },
    },);
  } catch (error) {
    loggerForTrim.warn(`shadow log ${logPath} left untrimmed: ${String(error,)}`,);
    return {
      bytesBefore: 0,
      bytesAfter: 0,
      trimmed: false,
    };
  }
}

export type {
  ShadowLogIdentity,
  ShadowLogIdentityReader,
  ShadowLogTrim,
};

export {
  MEASURED_HITS_ONLY_BYTES_PER_DAY,
  readLogIdentity,
  SHADOW_LOG_KEPT_BYTES,
  SHADOW_LOG_KEPT_DAYS,
  SHADOW_LOG_MAX_BYTES,
  trimShadowLog,
  trimShadowLogUnderLock,
};
