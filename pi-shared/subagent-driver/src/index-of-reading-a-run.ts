/**
 The library surface of reading a run's own records: the lines of a feed that a writer has finished, and what one answer of the
 run's `process` tool says it holds. Kept in a file of its own so `index.ts` stays inside the line budget it is held to, the way
 the surfaces of starting and reviewing a run are.

 @module
 */

/**
 What one answer of the run's own `process` tool says it holds, and the feed record that keeps it whole. The feed's own `tool_end`
 line carries only a preview of that answer, and text cut inside a JSON string can never be read back.
 */
export {
  PROCESS_TOOL_NAME,
  PROCESSES_RECORD_KIND,
  type WorkOfARun,
  processesInToolAnswer,
  processesNamedIn,
} from './processes-a-tool-answer-names.ts';

/**
 The lines of a feed a writer has finished, for a reader that opens a file another process is still appending to.
 */
export { wholeLinesOf, } from './whole-lines-of-a-feed.ts';

/**
 The reads the driver makes inside one process's folder, which a test replaces so that a process ending between the folder being
 listed and a record being read can be told from a read that truly failed.
 */
export {
  READS_OF_A_PROCESS_FOLDER,
  type ReadsAProcessRecord,
  type ReadsOfAProcessFolder,
} from './reads-of-a-process-folder.ts';

/**
 The line a start that ended without a run leaves: the wait that ended it, the bound that wait is given, how long it had waited, why
 no run happened, and what to do next, in the words the summary, the run folder and the launcher all carry. A launcher prints it from
 the folder, which is what makes a start that wrote no summary say how it ended.
 */
export {
  lineOfAStartThatEndedWithoutARun,
  linesOfAStartThatEndedWithoutARun,
  reportAStartThatEndedWithoutARun,
  sentenceOfAStartThatEndedWithoutARun,
  START_WITHOUT_A_RUN_FILE_NAME,
  type StartThatEndedWithoutARun,
  type WaitThatEndedAStart,
  startWithCpuThrottlingOf,
  startWithThrottlingOfItsUnit,
  writeAStartThatEndedWithoutARun,
} from './a-start-that-ended-without-a-run.ts';

/**
 The CPU quota, CPU use and throttling counters a start reads from its own unit's control group, which the ending line and the
 summary carry when the unit was throttled and which the feed records when Pi first answers.
 */
export {
  CGROUP_ROOT,
  type CpuQuota,
  type CpuStatCounters,
  type CpuThrottlingOfAStart,
  cgroupFolderOfThisProcess,
  cgroupPathInSelfCgroup,
  cpuThrottlingInCgroup,
  cpuThrottlingOfThisProcess,
  cpuUsageMicrosecondsOfThisProcess,
  parseCpuMax,
  parseCpuStat,
} from './cpu-of-a-start.ts';

/**
 The smallest CPU share a Pi run may be started with and the measurement it rests on, which the launcher, the batch list's reader
 and the frame command refuse a smaller value with.
 */
export {
  MEASURED_START_CPU_MICROSECONDS,
  MINIMUM_CPU_PERCENT_BASIS,
  MINIMUM_CPU_PERCENT_MEASUREMENT,
  MINIMUM_CPU_PERCENT_OF_A_RUN,
  cpuPercentIsTooSmall,
  cpuPercentTooSmallOf,
  oldCpuFieldRefusalOf,
  oldCpuOptionRefusalOf,
} from './minimum-cpu-percent-of-a-run.ts';
export {
  carriedOverOldCpuOptionIn,
} from './old-cpu-option-of-a-resumed-run.ts';
export {
  type BatchListRewrite,
  rewriteBatchListAt,
  rewriteBatchListsInFolder,
} from './rewriting-batch-lists-from-cpu-to-cpu-percent.ts';

/**
 The record a run writes of the Pi session file it keeps, as soon as Pi names it, and the reader a start takes it from: a run whose
 unit was killed wrote no summary, and this is what a later start continues that conversation from
 (`the-record-of-a-runs-session-file.ts`, and the section "Continuing a run whose unit was killed" of this package's README).
 */
export {
  SESSION_FILE_RECORD_NAME,
  type RecordedSessionFile,
  sessionFileInTheRecordOf,
  writeTheRecordOfASessionFile,
  writeTheRecordOrNoteTheProblem,
} from './the-record-of-a-runs-session-file.ts';

/**
 The round a run folder belongs to, which is the name its unit carries: `pi-<the round's name>.service`.
 */
export { roundNameOfRunFolder, } from './run-folder-of-an-option-value.ts';
