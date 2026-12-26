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
  listHostFolder,
  readHostText,
  removeHostFile,
  removeHostFileIfMatches,
  writeHostText,
} from './host-files.ts';
export {
  describeGiB,
  hostAvailableMemoryBytes,
  parseMacVmStat,
  parseWindowsMemory,
} from './host-memory.ts';
export {
  parseHostNotes,
  readHostNotes,
  removeHostNote,
  writeHostNoteBeforeMachine,
  type HostNote,
} from './host-note.ts';
export {
  acquireHostHold,
  HOST_HOLD_WAIT_ENV,
  releaseHostHold,
  withHostHold,
} from './host-hold.ts';
export {
  leftoversOnHosts,
  listMachinesOnHost,
  listOnHosts,
  hostLeftoversOnHost,
} from './host-list.ts';
export {
  beginHostMachine,
  refuseMachineOverHalfMemory,
  type HostMachinePlace,
} from './host-machine.ts';
export {
  hostBackend,
  refuseHostBackendOperation,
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
export const hyperVBackend: Backend = hostBackend('hyper-v',);
/**
 The UTM host backend.
 */
/**
 The UTM host backend.
 */
export const utmBackend: Backend = hostBackend('utm',);
/**
 The Windows Sandbox host backend.
 */
/**
 The Windows Sandbox host backend.
 */
export const windowsSandboxBackend: Backend = hostBackend('windows-sandbox',);
export { parser, } from '../../index-parsers.ts';
