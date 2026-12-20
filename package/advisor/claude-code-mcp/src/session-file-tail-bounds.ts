/**
 Stated bounds of the calling-conversation finder's tail reading: the recent
 file window, the first tail window, the search limit and window growth.

 @module
 */

//region Constants

/**
 Milliseconds before the finder's current time within which a session file must
 have changed to be opened.

 Shipped bound sized from the measured workload, as rule `LQM` requires: on
 2026-12-20 a real project's session folder held 170 files of about 18 GB
 together, the largest 6.7 GB, and two of the 170 files had changed in the two
 minutes before the finder ran. The live call's own record appears between
 11 ms and about one second into the call (probes one, two, four and six).
 Two minutes therefore covers every file of the calling process while older
 conversations are not opened at all.
 */
const CALLING_CONVERSATION_RECENT_FILE_WINDOW_MS = 120_000;

/**
 Bytes of the first tail window read from one session file's end.

 Shipped size sized from the measured record shapes, as rule `LQM` requires:
 the cost-dismissal reader reads the last 262,144 bytes of a Claude Code
 session file (`TAIL_BYTES` in its transcript reader), and the measured
 example assistant records in
 `shapes-of-the-records-in-an-interactive-code-mode-session.txt` carry strings
 of at most 3,784 characters. One 256 KiB window holds many recent records,
 including an assistant record that carries a tool call.
 */
const CALLING_CONVERSATION_TAIL_WINDOW_BYTES = 262_144;

/**
 Greatest number of bytes read from any one session file's end.

 Shipped bound sized from the measured workload, as rule `LQM` requires: the
 measured session folder holds a file of 6.7 GB whose whole read exhausted a
 four-gigabyte heap after 24 seconds, while the measured example assistant
 records carry strings under four thousand characters and the longest example
 record string is 51,099 characters. Four mebibytes is sixteen times the first
 window, enough for a long assistant record and its neighbours, and bounds one
 file's tail read far below its size.
 */
const CALLING_CONVERSATION_TAIL_SEARCH_LIMIT_BYTES = 4_194_304;

//endregion Constants

//region Bounds

/**
 Reports whether a file's modification time falls inside the recent-file window.

 @param mtimeMs - file modification time in milliseconds

 @param nowMs - finder's current time in milliseconds

 @returns whether the file changed no longer ago than the recent-file window

 @example
 ```ts
 isRecentlyModified({ mtimeMs: Date.now(), nowMs: Date.now() }); // true
 ```
 */
function isRecentlyModified({
  mtimeMs,
  nowMs,
}: {
  readonly mtimeMs: number;
  readonly nowMs: number;
},): boolean {
  return (nowMs - mtimeMs) <= CALLING_CONVERSATION_RECENT_FILE_WINDOW_MS;
}

/**
 Clamps one tail window to the file size and the search limit.

 @param size - file size in bytes

 @param requestedBytes - wanted tail byte count

 @returns byte count to read from the file's end

 @example
 ```ts
 clampedTailWindowBytes({ size: 1024, requestedBytes: 262_144 }); // 1024
 ```
 */
function clampedTailWindowBytes({
  size,
  requestedBytes,
}: {
  readonly size: number;
  readonly requestedBytes: number;
},): number {
  return Math.min(
    size,
    CALLING_CONVERSATION_TAIL_SEARCH_LIMIT_BYTES,
    requestedBytes,
  );
}

/**
 Grows one tail window by doubling, bounded by the file size and search limit.

 @param size - file size in bytes

 @param currentBytes - bytes read in the current window

 @returns next window size, never above the current one once a bound is reached

 @example
 ```ts
 nextTailWindowBytes({ size: 1_000_000, currentBytes: 262_144 }); // 524_288
 ```
 */
function nextTailWindowBytes({
  size,
  currentBytes,
}: {
  readonly size: number;
  readonly currentBytes: number;
},): number {
  return clampedTailWindowBytes({
    size,
    requestedBytes: currentBytes * 2,
  },);
}

//endregion Bounds

export {
  CALLING_CONVERSATION_RECENT_FILE_WINDOW_MS,
  CALLING_CONVERSATION_TAIL_SEARCH_LIMIT_BYTES,
  CALLING_CONVERSATION_TAIL_WINDOW_BYTES,
  clampedTailWindowBytes,
  isRecentlyModified,
  nextTailWindowBytes,
};
