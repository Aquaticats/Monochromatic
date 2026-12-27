/**
 The Hyper-V backend's own pieces on the Windows host, beside the shared host
 layer in `../hosts/`.

 The base is an Ubuntu cloud image converted to VHDX and never started; a
 machine is a differencing child disk with a seed ISO and its own SSH key,
 reached through the PowerShell relay the evidence page describes. Linux first.

 @module
 */

export {
  endMakerProcessScript,
  isSameMakerProcess,
  MAKER_IDENTITY_FILE,
  makerIdentityFirstActScript,
  makerIdentityPath,
  NOT_MAKER_IDENTITY,
  parseMakerIdentity,
  powerShellSingleQuoted,
  type MakerIdentity,
} from './maker-identity.ts';
export {
  DEADLINE_TASK_NAME_PREFIX,
  DEADLINE_TASK_SETTINGS_SWITCHES,
  deadlineTaskName,
  parseDeadlineTaskSettings,
  readDeadlineTaskSettingsScript,
  registerDeadlineTaskScript,
  removeDeadlineTaskScript,
  type DeadlineTaskSettings,
} from './scheduled-task.ts';
export {
  HOST_SCP_COMMAND_ENV,
  HYPERV_BASE_FOLDER_NAME,
  HYPERV_BASE_FILE_PREFIX,
  HYPERV_BASE_FILE_SUFFIX,
  HYPERV_BASE_IMAGE_URL_ENV,
  HYPERV_BASE_LIFETIME_HOURS,
  baseFileNameAt,
  HYPERV_BASE_MAKING_FILE,
  HYPERV_BASE_MAX_AGE_DAYS,
  NOT_HYPERV_BASE_RECORD,
  parseHyperVBaseRecord,
  type HyperVBaseMaking,
  type HyperVBaseRecord,
} from './base-image-facts.ts';
export {
  hyperVBaseOf,
} from './base-image.ts';
export {
  bakeHyperVDevToolsBase,
} from './base-image-bake-on-host.ts';
export {
  HYPER_V_BASE_BAKE_HOST_ENV,
  HYPER_V_BASE_BAKE_START_ENV,
  HYPER_V_BASE_BAKE_UNIT,
  startHyperVDevToolsBaseBake,
} from './base-image-bake-on-host-start.ts';
export {
  hyperVBaseBakeNote,
  hyperVBaseDigestOf,
  hyperVBaseRecipeOf,
} from './base-image-dev-tools-recipe.ts';
export {
  baseBakeSeedBytes,
  baseBakeUserData,
} from './base-image-dev-tools-seed.ts';
export {
  bakeMachineCreateScript,
  bakeMachineStateScript,
  bakeStatusScript,
  baseLengthScript,
  parseBakeWatchAnswer,
} from './base-image-dev-tools-scripts.ts';
export {
  hashBaseOnHost,
  isStaleBase,
  isStalePlainBase,
  markReadOnlyOnHost,
} from './base-image-host.ts';
export {
  cutOffCreateCleared,
  cutOffCreateCleanUpScript,
  DEFAULT_MAKER_WAIT_MILLISECONDS,
  DEFAULT_SETTLE_MILLISECONDS,
  parseCutOffCreateOutcome,
  type CutOffCreateOutcome,
} from './cut-off-create.ts';
export {
  endHyperVMachine,
  HYPER_V_BASE_DISK_ENV,
  HYPER_V_DATA_DIR_ENV,
  HYPER_V_GUEST_SSH_COMMAND_ENV,
  hyperVBaseDiskPath,
  hyperVHostAlias,
  hyperVMachineFolder,
  hyperVMachineStates,
  machineStatesScript,
  parseMachineStates,
  powerShellEncodedCommand,
  readHyperVNotes,
  runHostPowerShell,
} from './operations.ts';
export {
  HYPER_V_DESTROY_SCRIPT_FILE,
  HYPER_V_DISK_FILE,
  HYPER_V_SEED_FILE,
  createHyperVMachine,
  createMachineScript,
  deadlineDestroyScript,
  ensureMachineKeypair,
  parseCreatedMachineId,
  parseStartedMachineMac,
  seedIsoBytes,
  startMachineScript,
} from './create.ts';
export {
  createHyperVRunCommitPort,
  HYPER_V_RUN_COMMIT_DELETE_AFTER,
} from './run-commit-port.ts';
export { hyperVRunCommit, } from './run-commit.ts';
export {
  HYPER_V_SSH_READY_MILLISECONDS,
  HyperVRelayEndedError,
  NO_RELAY_LISTENING,
  RELAY_GUEST_CONNECT_TIMEOUT_MILLISECONDS,
  findGuestAddress,
  guestAddressLookupScript,
  guestAddressOf,
  guestCommandLine,
  guestSshCommand,
  guestSshOptions,
  hyperVExec,
  hyperVPullFile,
  hyperVPushFile,
  hyperVStreamExec,
  machinePrivateKeyPath,
  parseGuestAddressLookup,
  parseRelayListening,
  readyNoteOf,
  relayScript,
  runGuestSsh,
  sshConnectionFailedText,
  startRelay,
  waitForHyperVSshReady,
  type GuestAddressLookup,
  type GuestSshRunAnswer,
  type HyperVRelay,
  type RelayListening,
} from './run-command.ts';
export { HYPER_V_GUEST_USER, } from './guest-user.ts';
export {
  hyperVDataDir,
  hyperVMachineKeyDir,
} from './local-paths.ts';
export {
  NO_DESTROY_LEFTOVER,
  destroyAllHyperVMachines,
  destroyHyperVMachine,
  destroyMachineScript,
  endOneNotedMachine,
  parseDestroyOutcome,
} from './destroy.ts';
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
} from './windows-base-dev-tools-bake.ts';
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
  windowsMachineExec,
  windowsMachineMarkerOf,
  windowsMachinePullFile,
  windowsMachinePushFile,
} from './windows-machine-host.ts';
export { hyperVScreenshot, } from './screenshot.ts';
export {
  hyperVScreenScript,
  parseHyperVScreenAnswer,
  type HyperVScreenAnswer,
} from './screen-thumbnail.ts';
