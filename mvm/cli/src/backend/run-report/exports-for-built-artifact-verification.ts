/**
 Run-report pieces exposed for built-artifact verification.

 @internal
 */

export {
  GUEST_METRICS_SAMPLE_SECONDS,
  RUN_COMMIT_CHECKOUT_MARK_PATH,
  RUN_COMMIT_MARK_PATH,
  RUN_COMMIT_METRICS_PATH,
  RUN_METRICS_CHECKOUT_ENV,
  RUN_METRICS_MARK_ENV,
  guestMetricsSampleIntervalMs,
  runCommitGuestScript,
  runOneShotGuestScript,
} from './guest-metrics.ts';
export {
  COMMIT_PLACEHOLDER,
  MACHINE_PLACEHOLDER,
  jobKeyOf,
  jobOfRun,
  normalisedCommand,
  type RunJob,
} from './job.ts';
export type {
  RunMachineHourlyPrice,
  RunMachineSize,
} from './machine-facts.ts';
export {
  RUN_METRICS_READ_COMMAND,
  execWithGuestMetrics,
} from './measured-exec.ts';
export {
  SPOT_MACHINE_LOG_DIR_ENV,
  SPOT_MACHINE_LOG_FILE_NAME,
  SPOT_MACHINE_LOG_MAX_BYTES,
  SPOT_MACHINE_LOG_OLDER_FILE_NAME,
  SPOT_PROVIDER_NAUGHTY_WINDOW_MS,
  appendSpotMachineEnd,
  spotProviderVerdictAt,
  type SpotMachineEndLine,
  type SpotProviderVerdict,
} from './spot-machine-log.ts';
export {
  RUN_RECORDS_DIR_ENV,
  RUN_RECORDS_FOLDER_NAME,
  RUN_RECORDS_KEPT_PER_JOB,
  RUN_RECORD_VERSION,
  readRunRecordsForJob,
  runRecordsDir,
  saveRunRecord,
  type RunRecord,
} from './run-record-store.ts';
export {
  chooseSizeForJobFromRunRecords,
} from './recorded-size-choice.ts';
export {
  MINIMUM_CHOSEN_VCPUS,
  MEMORY_AFTER_KILL_FACTOR,
  MEMORY_HEADROOM_SHARE,
  NEARLY_EQUAL_COST_SHARE,
  chooseSizeFromRunRecords,
  isUsableRunRecord,
  medianOf,
  type SizeChoiceReason,
} from './size-choice-from-run-records.ts';
export type {
  ProviderSize,
  RunSizeChoice,
} from './run-size-choice-types.ts';
export {
  AFTER_COMMAND_NOTABLE_SECONDS,
  LARGER_SIZE_AVERAGE_SHARE,
  SMALLER_SIZE_HIGHEST_SHARE,
  buildRunReport,
  buildRunReportFromUsage,
  buildRunSizeAdviceLine,
  buildRunSummaryLine,
  emitRunReport,
  formatCost,
  reportRunIfMeasured,
} from './run-report.ts';
export {
  memoryKillLineIfAny,
  NO_MEMORY_KILL_LINE,
} from './memory-kill-line.ts';
export {
  GUEST_METRICS_VERSION,
  NO_GUEST_METRICS,
  PROCESSOR_PEAK_WINDOW_SECONDS,
  parseGuestMetrics,
  runUsageFromGuestMetrics,
  type GuestMetricsReading,
  type RunUsage,
} from './run-usage.ts';
export { secondsFromMilliseconds, } from './command-spans.ts';
