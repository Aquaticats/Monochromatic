/**
 The UTM host backend: Linux and macOS machines on a Mac, Linux machines made
 as copies of one base on the external drive and put into UTM's list with
 `open -g -a`, run and ended through `utmctl`, reached by SSH through the Mac;
 macOS machines copied from the kept base and run by mvm's helper on the Mac.

 @module
 */

export { utmBackend, } from './utm-operations.ts';
export { posixQuote as utmPosixQuote, } from './utmctl.ts';
export {
  macAddressFor,
  newUtmUuid,
  utmConfigPlist,
  utmDisplayName,
} from './utm-bundle.ts';
export {
  utmBaseFolder,
  utmDataDir,
  utmctlCommand,
  utmctlTimeoutMs,
} from './config.ts';
export {
  deleteAgentLabel,
  stopAgentLabel,
  utmAgentPlist,
  utmDeleteAfterLine,
  type UtmCalendarTime,
} from './utm-delete-after-agent.ts';
export {
  assertUtmDeleteAfterFitsCalendar,
  parseMacCalendarFields,
  readMacCalendar,
  readMacClockSeconds,
  scheduleUtmDeleteAfter,
  utmDeleteTimes,
} from './utm-delete-after.ts';
export {
  basePrepareCommand,
  NETPLAN_HARDWARE_ADDRESS_SED_ARGS,
  UTM_QEMU_IMG_HELPER_RPATH,
  utmBaseBuildScript,
} from './utm-base-build-script.ts';
export {
  ensureUtmBase,
  type UtmBaseRecord,
} from './utm-base.ts';
export {
  makeUtmMachine,
  utmCopyMakerScript,
} from './utm-copy.ts';
export { endUtmMachine, } from './utm-end.ts';
export {
  ensureMacosGuestHelper,
  MACOS_BASE_BUNDLE_ENV,
  MACOS_HELPER_FOLDER_NAME,
  macosBaseBundle,
  macosHelperBinary,
  macosHelperFolder,
} from './macos-guest-helper.ts';
export {
  MACOS_GUEST_HELPER_ENTITLEMENTS,
  MACOS_GUEST_HELPER_SWIFT_SOURCE,
} from './macos-guest-virtualization-helper-source.ts';
export {
  ensureMacosBaseKey,
  ensureMacosBasePassword,
  ensureMacosMachineKey,
  MACOS_GUEST_USER,
  macosMachineKeyPath,
} from './macos-guest-secrets.ts';
export {
  MACOS_LEASES_PATH_ENV,
  macosGuestAddressFromLease,
} from './macos-guest-address.ts';
export {
  installMacosMachineKey,
  macosGuestExec,
  macosGuestPullFile,
  macosGuestPushFile,
  shutdownMacosGuest,
  waitForMacosGuestSsh,
} from './macos-guest-ssh-commands.ts';
export { waitForMacosGuestAddress, } from './macos-guest-address.ts';
export {
  macosHelperProcessPath,
  readMacosHelperProcess,
} from './macos-helper-process.ts';
export {
  createMacosMachine,
  isMacosNote,
  MACOS_MAX_MEMORY_GIB,
  MACOS_MAX_VCPUS,
  macosAttemptFolder,
  macosMachineSize,
} from './utm-macos-machine.ts';
export {
  askUtmAndMacosMachineStates,
  clearGoneMacosNotes,
} from './utm-macos-listing-states.ts';
export { endMacosMachine, } from './utm-macos-end.ts';
export {
  parseUtmList,
  utmIpAddress,
  utmList,
  type UtmListRow,
} from './utm-list.ts';
export { stateOfUtmStatus, } from './utm-states.ts';
export { findNotedMachine, } from './utm-target.ts';
export {
  runUtmctl,
  UtmCommandFailedError,
  UtmNoAnswerError,
  utmctlOrThrow,
  type UtmctlAnswer,
} from './utmctl.ts';
export {
  baseKeyDir,
  machineKeyDir,
  MACHINE_KEY_FOLDER_GRACE_MS,
} from './utm-ssh-keys.ts';
