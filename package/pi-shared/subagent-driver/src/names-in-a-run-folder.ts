/**
 The two names inside a run folder that a steering note and its delivery record live under.

 Both are the driver's own: `what-a-run-settles-before-it-starts-pi.ts` makes `inbox/` under the run folder, and `feed-of-a-run.ts`
 writes `feed.jsonl` beside it. A command that publishes a note and a command that reads back whether Pi took one spell neither name
 themselves, so a run folder that moves one of them moves both readers.

 @module
 */

/**
 The folder a run is steered through, which the driver makes before it starts Pi.
 */
export const RUN_INBOX_FOLDER_NAME = 'inbox';

/**
 The record of what a run did, which is where a delivered note's line stands.
 */
export const RUN_FEED_FILE_NAME = 'feed.jsonl';
