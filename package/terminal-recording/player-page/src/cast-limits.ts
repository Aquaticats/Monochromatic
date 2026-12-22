/**
 Measured resource limits for a cast the page accepts.
 
 Each limit cites the measurement or arithmetic in its doc comment (rule LQM).
 
 @module
 */

/**
 Largest cast file the page accepts, 512 KiB.
 
 Measured on 2026-12-21 on three sample recordings of 100 columns by 30 rows:
 3.8 kB, 95 kB and 154 kB (`doc/planning/terminal-recordings-in-every-cli-readme.md`,
 section "What was measured"). The largest is 154 kB, so 512 KiB leaves more
 than three times its room.
 */
export const MAX_CAST_BYTES: number = 2 ** (10 + 2
  + 2
  + 2
  + 2
  + 1);

/**
 Most terminal columns accepted in a header or resize event, 200.
 
 The measured sample recordings are 100 columns wide
 (`doc/planning/terminal-recordings-in-every-cli-readme.md`, section
 "What was measured"); 200 gives twice their width.
 */
export const MAX_CAST_COLUMNS: number = 2 * 100;

/**
 Most terminal rows accepted in a header or resize event, 60.
 
 The measured sample recordings are 30 rows tall, so 60 gives twice their
 height.
 */
export const MAX_CAST_ROWS: number = 10 * (2 + 2
  + 2);

/**
 Most events accepted in one cast, 20000.
 
 The largest measured sample is 154 kB. The shortest ASCII cast event line
 `[0,"o",""]` is nine bytes, so fewer than 17500 events fit in that sample;
 20000 cannot refuse a cast that the byte cap already accepts.
 */
export const MAX_CAST_EVENTS: number = 2 * 100
  * 100;

/**
 Smallest accepted terminal dimension.
 */
export const MINIMUM_TERMINAL_SIZE: number = 1;

/**
 Smallest accepted event time in seconds.
 */
export const MINIMUM_EVENT_TIME: number = 0;

/**
 Asciicast version 2 magic number.
 */
export const ASCIICAST_VERSION_2: number = 2;

/**
 Asciicast version 3 magic number.
 */
export const ASCIICAST_VERSION_3: number = 2 + 1;
