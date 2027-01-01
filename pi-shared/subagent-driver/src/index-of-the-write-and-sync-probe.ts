/**
 The library surface of the write-and-sync probe of the search for how many agents this machine carries, kept in a file of its own
 so that the package's index stays within the line budget a file is allowed.

 The probe's program is `write-four-kibibytes-and-sync-it/main.rs`, which `build-write-four-kibibytes-and-sync-it` builds. The loop
 that times it is `a-reading-a-minute-of-a-four-kibibyte-write-and-sync.ts`, and the command that holds the loop is
 `hold-the-write-and-sync-probe.ts`.

 @module
 */

export {
  type DatasetAsFound,
  type ProbeDataset,
  DatasetUnreadableError,
  HOME_DATASET_NAME,
  PROBE_FILE_STEM,
  SNAPSHOT_FREE_DATASET_NAME,
  datasetsAsFoundAtRunTime,
  datasetsLineOf,
  datasetsOfTheReading,
} from './the-two-datasets-a-reading-is-taken-on.ts';
export {
  type Arm,
  type ArmMilliseconds,
  type ReadingLine,
  AReadingFailedError,
  NO_SYNC_ARM,
  SYNC_ARM,
  armMillisecondsOfARound,
  failedOn,
  hyperfineJsonFolderOf,
  hyperfineJsonPathOf,
  millisecondsOfAHyperfineJson,
  readingLineOf,
  streaksAfter,
} from './a-round-of-the-write-and-sync-probe.ts';
export {
  type TheReadingOptions,
  DEFAULT_BOUND_MILLISECONDS,
  DEFAULT_PERIOD_SECONDS,
  ReadingOptionsError,
  USAGE,
  parseTheReadingOptions,
} from './the-options-a-reading-takes.ts';
export {
  isoSecondsOf,
  unitStampOf,
} from './the-clock-a-reading-carries.ts';
export {
  type KernelReadings,
  LOAD_AVERAGE_RECORD,
  PRESSURE_IO_RECORD,
  loadAverageOf,
  pressureOf,
} from './what-the-kernel-says-about-waiting.ts';
export {
  type TheReadingRequest,
  FAILED_LEVEL_EXIT_STATUS,
  appendToFile,
  makeFolder,
  readTextFile,
  startLineOf,
  startTheReadingMinute,
  waitMilliseconds,
} from './a-reading-a-minute-of-a-four-kibibyte-write-and-sync.ts';
