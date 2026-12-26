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
  childParentPathsScript,
  HOST_SCP_COMMAND_ENV,
  HYPERV_BASE_FOLDER_NAME,
  HYPERV_BASE_FILE_PREFIX,
  HYPERV_BASE_FILE_SUFFIX,
  HYPERV_BASE_IMAGE_URL_ENV,
  HYPERV_BASE_MAKING_FILE,
  HYPERV_BASE_MAX_AGE_DAYS,
  hashBaseScript,
  hyperVBaseOf,
  inspectBaseScript,
  markBaseReadOnlyScript,
  NOT_HYPERV_BASE_RECORD,
  parseHyperVBaseRecord,
  removeBaseScript,
  type HyperVBaseMaking,
  type HyperVBaseRecord,
} from './base-image.ts';
export {
  cutOffCreateCleared,
  cutOffCreateCleanUpScript,
  DEFAULT_MAKER_WAIT_MILLISECONDS,
  DEFAULT_SETTLE_MILLISECONDS,
  parseCutOffCreateOutcome,
  type CutOffCreateOutcome,
} from './cut-off-create.ts';
