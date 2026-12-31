/**
 Terminal recording recorder: committed TypeScript scenarios recorded into
 asciinema `.cast` files inside a throwaway Podman container, scanned for
 private data and compared with declared masks.
 */

export {
  BASH_COMMAND_COLORS,
  colorTypedBashCommands,
  type BashCommandPart,
  type BashCommandPartKind,
  type BashCommandPartsReader,
} from './bash-command-coloring.ts';
export {
  bashCommandPartsOf,
  createBashCommandPartsReader,
} from './bash-command-parts-program.ts';
export { createColorChangeRemover, } from './color-change-remover.ts';
export { finishedCastText, } from './finished-cast-text.ts';
export {
  containerFieldOf,
  containerRequirementArguments,
  isContainerCapability,
  isContainerKernelModule,
  isContainerPackage,
  isContainerSysctl,
  KNOWN_CONTAINER_CAPABILITIES,
  KNOWN_CONTAINER_KERNEL_MODULES,
  KNOWN_CONTAINER_PACKAGES,
  KNOWN_CONTAINER_SYSCTLS,
  NO_CONTAINER_REQUIREMENTS,
  validateContainerRequirements,
  type ContainerCapability,
  type ContainerKernelModule,
  type ContainerPackage,
  type ContainerRequirements,
  type ContainerSysctl,
} from './container-requirements.ts';
export {
  isContainerServiceManager,
  KNOWN_CONTAINER_SERVICE_MANAGERS,
  type ContainerPreparationStep,
  type ContainerServiceManager,
} from './container-service-manager-requirements.ts';
export {
  buildPreparationExecArguments,
  buildRecorderExecArguments,
  SYSTEMD_CONTAINER_PODMAN_ARGUMENTS,
  SYSTEMD_CONTAINER_START_COMMAND,
} from './container-service-manager-commands.ts';
export {
  CONTAINER_PROBE_ENVIRONMENT,
  type ProbeCommandRequest,
  type ProbeCommandResult,
  type RequirementProbeEnvironment,
} from './container-requirement-command.ts';
export {
  checkContainerRequirements,
} from './container-requirement-probe.ts';
export {
  MISSING_CONTAINER_REQUIREMENT_FILE,
  NO_MISSING_CONTAINER_REQUIREMENT,
  readMissingContainerRequirementReport,
  writeMissingContainerRequirementReport,
  type MissingContainerRequirementRead,
  type MissingContainerRequirementReport,
} from './container-requirement-report.ts';
export {
  CastFormatError,
  CliUsageError,
  isMissingContainerRequirementError,
  MissingContainerRequirementError,
  PrivateDataError,
  type ContainerRequirementKind,
  RecordingBuildError,
  RecordingEnvironmentError,
  RecordingInterruptedError,
  RecordingPathError,
  RecordingsManifestError,
  ScenarioError,
  ScenarioStepError,
} from './errors.ts';
export {
  exitStatusOf,
  outputTextOf,
  parseCast,
  type Cast,
  type CastEvent,
  type CastHeader,
  type CastHeaderTerm,
} from './cast.ts';
export {
  applyMasks,
  CLOCK_MASK,
  COMPARISON_MASKS,
  DURATION_MASK,
  FS_ID_MASK,
  LOG_FILE_MASK,
  PROCESS_MASK,
  SPAWN_ID_MASK,
  stagedCommandPositionMask,
  VERSION_MASK,
  type TextMask,
} from './masks.ts';
export {
  compareCasts,
  type CastComparison,
} from './compare.ts';
export type {
  CastDifference,
  DefectLineAbsence,
} from './comparison-difference.ts';
export {
  environmentWithoutGithubToken,
  GITHUB_TOKEN_VARIABLE,
} from './child-environment.ts';
export {
  packageDirectoryOf,
  stageCliDependencies,
} from './cli-dependencies.ts';
export {
  stripModuleComments,
} from './module-text-without-comments.ts';
export {
  INSTALLED_HOME_DIRECTORY_NAME,
  placeInstalledHomePackage,
  stageInstalledHomePackage,
} from './installed-home-package.ts';
export {
  packageNameOf,
} from './package-manifest-dependencies.ts';
export {
  isRecordedShellName,
  RECORDED_SHELL_NAMES,
  RECORDED_SHELLS,
  recordedShellOf,
  type RecordedShell,
  type RecordedShellName,
  type RecordedShellStartupFile,
} from './recorded-shell.ts';
export {
  CAPTURED_ENVIRONMENT_VARIABLES,
  ASCIINEMA_PROGRAM,
  buildAsciinemaArguments,
  createNodePtySpawner,
  RECORDED_SHELL_COMMAND,
  runScenarioInContainer,
  stringEnvironmentOf,
} from './container-run.ts';
export {
  buildPodmanRunArguments,
  createPodmanRecordingEnvironment,
  createStagingDirectory,
  DEFAULT_CONTAINER_LIMITS,
  INVENTED_CONTAINER_GID,
  INVENTED_CONTAINER_UID,
  INVENTED_IDENTITY,
  INVENTED_PROMPT,
  INVENTED_RUNTIME_DIRECTORY,
  isSafeCommandName,
  resolveImageReference,
  type EnvironmentRecordingRequest,
  type EnvironmentRecordingResult,
  type RecordingEnvironment,
} from './environment.ts';
export * from './recording-image.ts';
export {
  assertNoPrivateData,
  describePrivateDataFindings,
  scanCastFile,
  scanCastText,
  writeScannedCast,
  type ForbiddenValue,
  type PrivateDataFinding,
  type PrivateDataFindingKind,
  type PrivateDataScanOptions,
} from './private-data-scan.ts';
export {
  driveScenario,
  type ScenarioSleep,
} from './pty-driver.ts';
export {
  createTerminalCursorAnswerer,
  type TerminalCursorAnswerer,
} from './terminal-cursor-position.ts';
export type {
  ScenarioCaptionWriter,
} from './pty-write-file.ts';
export {
  writeCaptionToRecordedTerminal,
} from './recorded-terminal.ts';
export {
  exitWords,
  stepFailure,
  type PtyDisposable,
  type PtyExit,
  type PtyLike,
  type PtySpawner,
  type PtySpawnOptions,
} from './pty-types.ts';
export {
  recordingCacheBase,
  stageInputs,
} from './environment-process.ts';
export {
  createRecordingStagingFolder,
  defaultHostPrivateValues,
  defaultPrivateDataScanOptions,
  loadScenarioFile,
  readmeCastPath,
  recordScenarioToReadme,
  validateReadmeCastPath,
  type RecordedCast,
  type RecordScenarioOptions,
} from './record.ts';
export {
  README_RECORDINGS_MANIFEST_FILE,
  loadReplayManifest,
  parseReplayManifest,
  replayManifestPath,
  type ReplayBuildStep,
  type ReplayManifest,
} from './replay-manifest.ts';
export {
  README_SCENARIO_SUFFIX,
  discoverRecordingPackages,
  type RecordingPackage,
} from './replay-discovery.ts';
export {
  parseCliArguments,
  type ContainerCommand,
  type ParsedCommand,
  type RecordCommand,
  type ReplayCommand,
} from './cli-arguments.ts';
export {
  defaultReplayConcurrency,
  parseReplayConcurrencyText,
  validateReplayConcurrency,
} from './replay-concurrency.ts';
export {
  recordingContainerName,
} from './recording-container-name.ts';
export {
  replayScenarioToCastText,
  type ReplayScenarioRequest,
} from './replay-scenario.ts';
export {
  describeReplayResult,
} from './replay-result.ts';
export {
  checkVideoScenarioSentences,
} from './video-sentences.ts';
export {
  isAbortSignalAborted,
} from './abort-signal-state.ts';
export {
  replayRecordings,
  replayReportHasProblems,
  type RecordingReplayResult,
  type ReplayRecordingsOptions,
  type ReplayReport,
} from './recordings-replay.ts';
export {
  DEFAULT_GITHUB_API_BASE_URL,
} from './recordings-issue-api.ts';
export {
  updateRecordingsIssue,
  type RecordingsIssueUpdate,
  type UpdateRecordingsIssueOptions,
} from './recordings-issue.ts';
export {
  README_RECORDINGS_ISSUE_MARKER,
  README_RECORDINGS_ISSUE_TITLE,
  README_RECORDING_ISSUE_TEXT_LIMIT,
  renderRecordingsIssueBody,
} from './recordings-issue-body.ts';
export {
  placeScenarioSampleFiles,
  readStagedSampleFiles,
  resolveScenarioSampleFiles,
  SAMPLE_FILES_MANIFEST_FILE,
  writeSampleFilesManifest,
  type ResolvedScenarioSampleFile,
} from './sample-files.ts';
export {
  DEFAULT_END_PAUSE_MS,
  DEFAULT_READING_PAUSE_MS,
  DEFAULT_STEP_TIMEOUT_MS,
  DEFAULT_TYPE_CHARACTER_INTERVAL_MS,
  DEFAULT_TYPE_ENTER_PAUSE_MS,
  validateScenario,
  type KeyStep,
  type Scenario,
  type ScenarioSampleFile,
  type ScenarioStep,
  type TypeStep,
  type WaitForExitStep,
  type WaitForStep,
  type WriteFileStep,
} from './scenario.ts';
export {
  type ScenarioDefectLine,
} from './scenario-defect-lines.ts';
export {
  DEFAULT_COLUMNS,
  DEFAULT_ROWS,
  scenarioColumns,
  scenarioRows,
} from './scenario-dimensions.ts';
export {
  keyBytesOf,
  SCENARIO_KEYS,
  type ScenarioKey,
} from './scenario-keys.ts';
export {
  describeScenarioStep,
} from './scenario-step-description.ts';
