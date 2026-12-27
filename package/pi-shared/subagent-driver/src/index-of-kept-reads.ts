/**
 The library surface of the two readers that keep what they read while the file has not changed: the finished runs' evidence and a
 run's feed while the driver waits for work the run left running.

 @module
 */

export {
  NO_FEED_FILE_STAMP,
  feedTextReaderOf,
} from './feed-text-kept-while-the-file-is-unchanged.ts';
export type {
  ReadATextFile,
  StampATextFile,
} from './feed-text-kept-while-the-file-is-unchanged.ts';
export {
  evidenceFromFinishedRunsKept,
  evidenceKeptOfFinishedRuns,
} from './finished-run-evidence-kept-in-a-cache-file.ts';
export {
  type FinishedRunNumbers,
  closedCallTimesIn,
  evidenceOfFinishedRunNumbers,
} from './overdue-limits.ts';
