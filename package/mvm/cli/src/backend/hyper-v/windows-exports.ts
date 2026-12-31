/**
 The Hyper-V backend's Windows base, dev-tools bake and Windows machine exports.

 @module
 */

export {
  HYPERV_WINDOWS_BASE_FILE_PREFIX,
  HYPERV_WINDOWS_TOOLS_MAKING_FILE,
  HYPERV_WINDOWS_BASE_IMAGE_INDEX,
  HYPERV_WINDOWS_BASE_MACHINE_NAME,
  HYPERV_WINDOWS_EVALUATION_DAYS,
  HYPERV_WINDOWS_GUEST_USER,
  HYPERV_WINDOWS_ISO_FILE_NAME,
  HYPERV_WINDOWS_BASE_MAX_AGE_DAYS,
  baseFileNameAtWindows,
  MS_PER_DAY,
  makeWindowsBasePassword,
  parseWindowsCredentials,
  windowsBaseNeedsRenewal,
  windowsBaseRanOut,
  windowsCredentialsPathOf,
  windowsIsoPathOf,
  windowsToolsMakingPathOf,
} from './windows-base-facts.ts';
export {
  windowsBaseAnswerFile,
} from './windows-base-answer.ts';
export {
  downloadWindowsIsoScript,
  probeWindowsBaseRightsScript,
  storeWindowsBaseCredentialsScript,
} from './windows-base-scripts.ts';
export {
  buildWindowsBaseScript,
  WINDOWS_BASE_DISK_GIB,
  WINDOWS_BASE_MIN_FREE_GIB,
  type WindowsBaseBuild,
} from './windows-base-build-script.ts';
export {
  finishWindowsBaseScript,
  shutdownWindowsGuestScript,
  startWindowsBaseMachineScript,
} from './windows-base-machine-scripts.ts';
export {
  cleanWindowsBaseAttemptScript,
  type WindowsBaseAttemptPaths,
} from './windows-base-clean-script.ts';
export {
  waitWindowsDirectScript,
} from './windows-base-wait-script.ts';
export {
  DIRECT_LOOK_MILLISECONDS,
  keepStallPicture,
  parseWindowsBaseReadySize,
  parseWindowsBuildReport,
  parseWindowsDirectLook,
  parseWindowsInstallMachineId,
  parseWindowsStallLines,
  readHostFileBytes,
  WINDOWS_BASE_INSTALL_BOUND_MILLISECONDS,
  WINDOWS_INSTALL_MEMORY_GIB,
  WINDOWS_INSTALL_VCPUS,
  WINDOWS_STALL_SECONDS,
  type WindowsBuildReport,
  type WindowsDirectLook,
  type WindowsStallLines,
} from './windows-base-progress.ts';
export {
  HYPERV_WINDOWS_DIRECT_MILLISECONDS,
  WINDOWS_BASE_COMPUTER_NAME,
  makeWindowsBase,
} from './windows-base-making.ts';
export {
  clearWindowsBaseLeftovers,
  clearWindowsToolsLeftovers,
} from './windows-base-clearing.ts';
export {
  windowsBaseBakeNote,
  windowsBaseDevToolsDigestOf,
  windowsBaseDevToolsRecipeOf,
  type WindowsBaseDevToolsPlain,
} from './windows-base-dev-tools-recipe.ts';
export {
  HYPER_V_WINDOWS_BASE_BAKE_HOST_ENV,
  HYPER_V_WINDOWS_BASE_BAKE_START_ENV,
  HYPER_V_WINDOWS_BASE_BAKE_UNIT,
  startHyperVWindowsBaseBake,
} from './windows-base-dev-tools-start.ts';
export {
  bakeWindowsBaseDevTools,
  WINDOWS_TOOLS_INSTALL_TIMEOUT_MS,
} from './windows-base-dev-tools-bake-entry.ts';
export {
  windowsToolsBakeCopyScript,
  windowsToolsBakeFinishScript,
  windowsToolsBakeMachineScript,
  windowsToolsInstallGuestScript,
  windowsToolsInstallHostScript,
  windowsToolsShutdownScript,
} from './windows-base-dev-tools-scripts.ts';
export {
  watchWindowsFirstStart,
} from './windows-base-first-start-watch.ts';
export {
  listWindowsBaseCandidates,
  windowsBaseOf,
} from './windows-base.ts';
export {
  NOT_WINDOWS_EXEC_RESULT,
  NOT_WINDOWS_GUEST_FILE_FACTS,
  NOT_WINDOWS_MACHINE_MARKER,
  parseWindowsExecResult,
  parseWindowsGuestFileFacts,
  parseWindowsMachineMarker,
  parseWindowsPictureLines,
  windowsMachineComputerName,
  windowsMachineMarker,
  WINDOWS_MACHINE_MARKER_FILE,
  WINDOWS_MACHINE_PICTURE_FILE,
  type WindowsMachineMarker,
} from './windows-machine-facts.ts';
export {
  isWindowsMachineFolder,
  windowsMachineChildPath,
  windowsMachineFolder,
  windowsMachineMarkerPath,
} from './windows-machine-paths.ts';
export {
  windowsGuestHostScript,
  windowsMachineCommandBody,
  windowsMachineCreateScript,
  windowsMachineStartScript,
} from './windows-machine-scripts.ts';
export {
  windowsMachineDirectScript,
  windowsMachineExecScript,
  windowsMachineRenameScript,
} from './windows-machine-guest-scripts.ts';
export {
  dataLinesText,
  windowsMachinePullScript,
  windowsMachinePushScript,
} from './windows-machine-transfer-scripts.ts';
export { createWindowsHyperVMachine, } from './windows-machine.ts';
export {
  HYPERV_WINDOWS_DIRECT_TIMEOUT_ENV,
  waitForWindowsMachineDirect,
  windowsMachineDirectBoundMilliseconds,
} from './windows-machine-wait.ts';
export { registerMachineDeadline, } from './windows-machine-deadline.ts';
export {
  windowsMachineMarkerOf,
  windowsMachinePullFile,
  windowsMachinePushFile,
} from './windows-machine-host.ts';
export {
  WINDOWS_RUN_COMMIT_COMMAND_PATH,
  WINDOWS_RUN_COMMIT_GIT_CONFIG_PATH,
  WINDOWS_RUN_COMMIT_GIT_CONFIG_TEXT,
  WINDOWS_RUN_COMMIT_REPOSITORY_DIR,
  WINDOWS_RUN_COMMIT_SETUP_PATH,
  windowsRunCommitCommand,
  windowsRunCommitScriptBytes,
  windowsRunCommitSetupScript,
} from './windows-run-commit-scripts.ts';
export { requireWindowsRunCommitBase, } from './windows-run-commit-base.ts';
export { RUN_COMMIT_CONNECTION_LOST_EXIT_STATUS, } from '../run-commit/connection-gave-up.ts';
export { resultTargetsForOs, } from '../run-commit/run-commit-results.ts';
export { runCommitInAMachine, } from '../../run-commit-command.ts';
export { createHyperVRunCommitWindowsPort, } from './run-commit-port.ts';
export { hyperVScreenshot, } from './screenshot.ts';
export {
  hyperVScreenScript,
  parseHyperVScreenAnswer,
  type HyperVScreenAnswer,
} from './screen-thumbnail.ts';
export { windowsNativeArgumentText, } from './windows-machine-scripts.ts';
export { windowsMachineStopScript, } from './windows-machine-guest-scripts.ts';
export {
  WINDOWS_MACHINE_EXEC_RETRY_DELAY_ENV,
  WINDOWS_MACHINE_EXEC_START_TIMEOUT_ENV,
  windowsMachineExecRetryDelayMs,
  windowsMachineExecStartTimeoutMs,
} from './windows-machine-exec-bounds.ts';
export {
  WindowsMachineCommandLostError,
  windowsMachineExec,
} from './windows-machine-exec.ts';
export { runWindowsMachineHostScriptLines, } from './windows-machine-host-script.ts';
