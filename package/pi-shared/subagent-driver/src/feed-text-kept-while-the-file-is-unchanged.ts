/**
 Reads a run's feed text once while the feed file's metadata is unchanged, so a driver waiting for work the run left running does
 not read the whole feed on every watch tick.

 The feed is appended to by the driver and by nothing else, so its size and modification time change on every write. A file this
 account may not read as an ordinary file, or one that is not there, answers empty text as before.

 @module
 */

import {
  stat,
} from 'node:fs/promises';
import { errorCodeOf, } from './error-code-of.ts';
import {
  NotAnOrdinaryFileError,
  readOrdinaryFile,
} from './read-ordinary-file.ts';

//region Constants

/**
 The code the operating system gives a path that is not there.
 */
const MISSING_PATH_CODE = 'ENOENT';

/**
 The stamp a feed file that is not there gives, as its own symbol so no text can be mistaken for it.
 */
export const NO_FEED_FILE_STAMP: unique symbol = Symbol('feed file is not there, so it has no metadata stamp',);

//endregion Constants

//region Types

/**
 How the feed is read, which a test replaces so it can count the reads.
 */
export type ReadATextFile = () => Promise<string>;

/**
 How the feed's metadata is read, which a test replaces so it controls when the file counts as changed.
 */
export type StampATextFile = () => Promise<string | typeof NO_FEED_FILE_STAMP>;

//endregion Types

//region The reader

/**
 A stamp of the feed's metadata, or the symbol of a file that is not there.

 @param feedFile - the run's feed file

 @returns a text that changes whenever the file changes, or {@link NO_FEED_FILE_STAMP} for a file that is not there

 @throws whatever the look gave other than a file that is not there

 @example
 ```ts
 const stamp = await stampOfFeedFile({ feedFile: '/runs/a-1/feed.jsonl', });
 ```
 */
async function stampOfFeedFile({ feedFile, }: { readonly feedFile: string },): Promise<string | typeof NO_FEED_FILE_STAMP> {
  try {
    /**
     The feed's metadata, whose inode, size and modification time change when it is written.
     */
    const found = await stat(
      feedFile,
      { bigint: true, },
    );
    return `${String(found.dev,)}:${String(found.ino,)}:${String(found.size,)}:${String(found.mtimeNs,)}`;
  }
  catch (error) {
    if (errorCodeOf(error,) === MISSING_PATH_CODE) {
      return NO_FEED_FILE_STAMP;
    }
    throw error;
  }
}

/**
 The feed's text, or empty text when it is not an ordinary file to read.

 @param feedFile - the run's feed file

 @returns what the feed holds, or empty text

 @throws whatever the read gave other than a missing or non-ordinary file

 @example
 ```ts
 const text = await readFeedText({ feedFile: '/runs/a-1/feed.jsonl', });
 ```
 */
async function readFeedText({ feedFile, }: { readonly feedFile: string },): Promise<string> {
  try {
    return await readOrdinaryFile(feedFile,);
  }
  catch (error) {
    if ((errorCodeOf(error,) === MISSING_PATH_CODE) || (error instanceof NotAnOrdinaryFileError)) {
      return '';
    }
    throw error;
  }
}

/**
 Builds a reader of one run's feed that keeps the last text it read and answers it again while the file's metadata is unchanged.

 @param feedFile - the run's feed file

 @param read - how the text is read, which a test replaces

 @param stamp - how the metadata is read, which a test replaces

 @returns a reader that reads the file only when its metadata changed since the last read

 @example
 ```ts
 const readTheFeed = feedTextReaderOf({ feedFile: '/runs/a-1/feed.jsonl' });
 ```
 */
export function feedTextReaderOf({
  feedFile,
  read = function readTheFeedFile(): Promise<string> {
    return readFeedText({ feedFile, },);
  },
  stamp = function stampTheFeedFile(): Promise<string | typeof NO_FEED_FILE_STAMP> {
    return stampOfFeedFile({ feedFile, },);
  },
}: {
  readonly feedFile: string;
  readonly read?: ReadATextFile;
  readonly stamp?: StampATextFile;
},): () => Promise<string> {
  /**
   The last text read and the stamp of the file it came from, empty before the first read.
   */
  const kept: {
    stamp?: string | typeof NO_FEED_FILE_STAMP;
    text: string;
  } = { text: '', };
  return async function readTheFeedWhenChanged(): Promise<string> {
    /**
     The file's metadata at this moment.
     */
    const now = await stamp();
    if (
      (kept.stamp !== undefined)
      && (kept.stamp === now)
    ) {
      return kept.text;
    }
    /**
     The feed's text, read once for this stamp.
     */
    const text = await read();
    kept.stamp = now;
    kept.text = text;
    return text;
  };
}

//endregion The reader
