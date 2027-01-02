/**
 The host backends and what they share: the hosts file, the kept SSH connection,
 the note before a machine, the hold while one is made, and `list` and
 `leftovers` that ask the hosts.

 @module
 */

export {
  HOSTS_FILE_ENV,
  HOST_BACKEND_KINDS,
  hostOsFor,
  hostAliasForKind,
  hostsFilePath,
  hostsForBackend,
  isHostBackendKind,
  isValidHostAlias,
  parseHostsFile,
  readHostsFile,
  type HostBackendKind,
  type HostEntry,
  type HostOs,
} from './config.ts';
export {
  answeringAddressOfName,
  hostKeyLookupName,
  hostReach,
  lookupHostAddresses,
  NO_HOST_ADDRESS_ANSWERED,
  type HostAddressAttempt,
  type HostAddressPlan,
  type HostReach,
} from './host-address-that-answers.ts';
export { hostPowerShellCall, } from './host-powershell.ts';
export {
  HOST_CONNECTION_IDLE_ENV,
  HOST_CONNECTION_PROBE_ENV,
  HOST_COMMAND_TIMEOUT_ENV,
  HOST_SSH_COMMAND_ENV,
  hostCommandTimeoutMs,
  hostConnectionIdleSeconds,
  hostDirectOptions,
  hostKeptOnlyOptions,
  hostKeptOptions,
  hostProbeTimeoutMs,
  hostSshCommand,
} from './ssh-command.ts';
export { ownScopeWords, } from '../kept-ssh-connection-scope.ts';
export {
  hostCommandFailureDetail,
  hostFileReadFailureDetail,
} from './host-command-failure-detail.ts';
export {
  hostConnectionBroke,
  hostWasNeverSent,
  runHostSsh,
} from './ssh-client.ts';
export {
  runHostSshStream,
  type HostSshStreamAnswer,
} from './ssh-stream-client.ts';
export {
  HostConnectionBrokeError,
  HostNoAnswerError,
} from './host-command-errors.ts';
export {
  runOnHost,
  type HostCommandAnswer,
} from './ssh-command-run.ts';
export {
  askHostConnection,
  endHostConnection,
} from './host-connection-probe.ts';
export { runOnHostLines, } from './ssh-command-run-lines.ts';
export {
  hostSocketFolder,
  hostSocketNamePrefix,
  hostSocketPath,
  NO_HOST_SOCKET_FOLDER,
} from './socket.ts';
export {
  createHostFileExclusively,
  HOST_ROOT_FOLDER_ENV,
  hostFolderChildPath,
  hostHoldPath,
  hostNotesPath,
  hostRootFolder,
  hostTempFilePath,
  listHostFolder,
  readHostBytes,
  readHostText,
  removeHostFile,
  removeHostFileIfMatches,
  writeHostText,
} from './host-files.ts';
export {
  hostNotePath,
  hostNotesFolderPath,
  readHostNoteFiles,
  writeHostFileWhole,
} from './host-note-files.ts';
export {
  describeGiB,
  hostAvailableMemoryBytes,
  parseMacVmStat,
  parseWindowsMemory,
  splitWhitespace,
} from './host-memory.ts';
export {
  makerProcessPath,
  NO_MAKER_PROCESS,
  parseMakerProcess,
  readMakerProcess,
  type MakerProcess,
} from './host-maker-process.ts';
export {
  markHostNoteReady,
  readHostNotes,
  removeHostNote,
  writeHostNoteBeforeMachine,
} from './host-note.ts';
export {
  parseHostNotes,
  type HostNote,
  type HostNoteBase,
  type HostNoteMaking,
  type HostNoteReady,
} from './host-note-json.ts';
export {
  acquireHostHold,
  HOST_HOLD_WAIT_ENV,
  holdWaitMs,
  releaseHostHold,
  withHostHold,
} from './host-hold.ts';
export {
  holderIsAliveHere,
  processStartOf,
} from './host-hold-holder.ts';
export {
  askEveryHost,
  leftoversOnHosts,
  listMachinesOnHost,
  listOnHosts,
  hostLeftoversOnHost,
} from './host-list.ts';
export {
  beginHostMachine,
  refuseMachineOverHalfMemory,
  type HostAskMachineStates,
  type HostEndMachine,
  type HostEndOutcome,
  type HostMadeMachine,
  type HostMachinePlace,
  type HostMachineState,
  type HostMachineStateAnswer,
} from './host-machine.ts';
export {
  createMacosJobUser,
  type CreateJobUserOptions,
} from './create-macos-job-user.ts';
export {
  DEFAULT_JOB_USER_ROOT,
  DEFAULT_MARKER_DIR,
  isJobUserName,
  type JobUserMarker,
} from './macos-job-user-marker.ts';
export {
  defaultRunner,
  type CommandAnswer,
  type CommandRunner,
} from './run-a-macos-job-user-command.ts';
export {
  DIRECTORY_RECORD_POLL_MS,
  GROUP_RECORD_WAIT_MS,
  USER_RECORD_WAIT_MS,
  type DirectoryRecordWait,
} from './macos-job-user-directory-record.ts';
export { jobUserSandboxProfile, } from './macos-job-user-sandbox-profile.ts';
export { macosJobUserRunnerCommand, } from './macos-job-runner-command.ts';
export { endMacosJobAndRemoveFolder, } from './one-macos-job-folder.ts';
export { endMacosJobUserProcesses, } from './end-macos-job-user-processes.ts';
export {
  removeMacosJobUser,
  type RemoveJobUserOptions,
} from './remove-macos-job-user.ts';
export {
  setUpMacosJobUser,
  type SetUpJobUserOptions,
} from './set-up-macos-job-user.ts';
export { verifyMacosJobUser, } from './verify-macos-job-user.ts';
export {
  removeTheJobUser,
  type RemoveTheJobUserOptions,
} from './remove-the-job-user.ts';
export {
  JOB_USER_REMOVAL_SCRIPT_NAMES,
  jobUserInstalledNode,
  jobUserRemoveCommandPath,
  jobUserToolsFolder,
} from './macos-job-user-tools.ts';
export {
  hostBackend,
  refuseHostBackendOperation,
  type HostBackendOperations,
} from './host-backend.ts';

export { isWholePng, } from './whole-png.ts';

/**
 The Hyper-V host backend.
 */
export { hyperVBackend, } from '../hyper-v/operations.ts';
export { parser, } from '../../index-parsers.ts';
export * from '../hyper-v/index.ts';
export {
  windowsSandboxBackend,
} from '../windows-sandbox/index.ts';
export * from '../windows-sandbox/index.ts';
