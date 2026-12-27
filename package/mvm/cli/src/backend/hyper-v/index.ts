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
  createHyperVRunCommitWindowsPort,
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
export * from './windows-exports.ts';
