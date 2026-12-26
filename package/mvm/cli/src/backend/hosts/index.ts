/**
 The host backends and what they share: the hosts file, the kept SSH connection,
 the note before a machine, the hold while one is made, and `list` and
 `leftovers` that ask the hosts.

 @module
 */

import type { Backend, } from '../types.ts';
import { hostBackend, } from './host-backend.ts';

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
export {
  hostConnectionBroke,
  hostWasNeverSent,
  runHostSsh,
} from './ssh-client.ts';
export {
  askHostConnection,
  endHostConnection,
  HostConnectionBrokeError,
  HostNoAnswerError,
  runOnHost,
  type HostCommandAnswer,
} from './ssh-command-run.ts';
export {
  hostSocketFolder,
  hostSocketNamePrefix,
  hostSocketPath,
  NO_HOST_SOCKET_FOLDER,
} from './socket.ts';
export {
  createHostFileExclusively,
  HOST_ROOT_FOLDER_ENV,
  hostHoldPath,
  hostNotesPath,
  hostRootFolder,
  hostTempFilePath,
  listHostFolder,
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
  hostBackend,
  refuseHostBackendOperation,
  type HostBackendOperations,
} from './host-backend.ts';

/**
 The Hyper-V host backend.
 */
/**
 The Hyper-V host backend.
 */
/**
 The Hyper-V host backend.
 */
export const hyperVBackend: Backend = hostBackend({ backend: 'hyper-v', },);
/**
 The Windows Sandbox host backend.
 */
/**
 The Windows Sandbox host backend.
 */
export const windowsSandboxBackend: Backend = hostBackend({ backend: 'windows-sandbox', },);
export { parser, } from '../../index-parsers.ts';
