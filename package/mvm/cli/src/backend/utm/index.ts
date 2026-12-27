/**
 The UTM host backend: Linux, macOS and Windows for Arm machines on a Mac.
 Linux machines are copies of one base on the external drive put into UTM's
 list with `open -g -a`, run and ended through `utmctl`, reached by SSH through
 the Mac; macOS and Windows for Arm machines are copies of their kept base run
 by mvm's own starter of that guest kind on the Mac.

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
  bakeUtmBase,
  bakeUtmBaseFromEnvironment,
  UTM_BASE_BUILD_ESTIMATE,
} from './utm-base-bake.ts';
export {
  UTM_BASE_BAKE_HOST_ENV,
  UTM_BASE_BAKE_START_ENV,
  UTM_BASE_BAKE_UNIT,
  startUtmBaseBake,
} from './utm-base-bake-start.ts';
export {
  chooseUtmBase,
  UTM_BASE_MAX_AGE_MS,
  utmBaseNeedsRebuild,
  type UtmBaseChoice,
  type UtmBaseForChoice,
} from './utm-base-freshness.ts';
export {
  baseFolderStands,
  removeOldBases,
} from './utm-base-folders.ts';
export { standingBaseForCopy, } from './utm-base-before-copy.ts';
export {
  BASE_RECORD_FILE,
} from './utm-base-record.ts';
export {
  deleteBaseRows,
  UTM_BASE_DISPLAY_NAME,
} from './utm-base-rows.ts';
export {
  makeUtmMachine,
  UTM_COPY_RESIZE_COMMAND,
  utmCopyMakerScript,
} from './utm-copy.ts';
export { endUtmMachine, } from './utm-end.ts';
export {
  createUtmRunCommitPort,
  UTM_RUN_COMMIT_DELETE_AFTER,
} from './run-commit-port.ts';
export { utmRunCommit, } from './run-commit.ts';
export {
  MACOS_BASE_BUNDLE_ENV,
  macosBaseBundle,
  WINDOWS_BASE_BUNDLE_ENV,
  windowsBaseBundle,
} from './mac-guest-bases.ts';
export {
  ensureMacosGuestHelper,
  ensureMacStarter,
  ensureWindowsGuestStarter,
  MACOS_HELPER_FOLDER_NAME,
  macStarterBinary,
  macStarterFolder,
  macosHelperBinary,
  macosHelperFolder,
  WINDOWS_STARTER_FOLDER_NAME,
  type MacGuestKind,
} from './mac-guest-starter.ts';
export {
  MACOS_GUEST_HELPER_ENTITLEMENTS,
  MACOS_GUEST_HELPER_SWIFT_SOURCE,
} from './macos-guest-virtualization-helper-source.ts';
export {
  WINDOWS_GUEST_QEMU_STARTER_C_SOURCE,
  WINDOWS_GUEST_QEMU_STARTER_ENTITLEMENTS,
} from './windows-guest-qemu-starter-source.ts';
export {
  ensureMacMachineKey,
  ensureMacosBaseKey,
  ensureMacosBasePassword,
  ensureWindowsBaseKey,
  MACOS_GUEST_USER,
  macMachineKeyPath,
  macosBaseSecretDir,
  macosMachineKeyPath,
  WINDOWS_GUEST_USER,
} from './mac-guest-secrets.ts';
export {
  MACOS_LEASES_PATH_ENV,
  macosGuestAddressFromLease,
  waitForMacosGuestAddress,
  windowsGuestLoopback,
  windowsGuestPortFor,
} from './mac-guest-address.ts';
export {
  installMacosMachineKey,
  macosGuestExec,
  macosGuestPullFile,
  macosGuestPushFile,
  shutdownMacosGuest,
  waitForMacosGuestSsh,
} from './macos-guest-ssh-commands.ts';
export {
  installWindowsMachineKey,
  runWindowsGuestScript,
  shutdownWindowsGuest,
  waitForWindowsGuestSsh,
  windowsGuestExec,
  windowsGuestPullFile,
  windowsGuestPushFile,
} from './windows-guest-ssh-commands.ts';
export {
  windowsPowerShellEncoded,
  windowsPowerShellQuoted,
  windowsPowerShellScriptFromWords,
} from './windows-guest-ssh-script.ts';
export {
  macGuestSshArgs,
  runMacGuestSsh,
  type MacGuestSshTarget,
} from './mac-guest-ssh-transport.ts';
export { describeWindowsGuestSshFailure, } from './windows-guest-ssh-failure.ts';
export { captureWindowsGuestScreen, } from './windows-guest-screendump.ts';
export { screenshot as utmScreenshot, } from './utm-screenshot.ts';
export {
  MACOS_SCREENSHOT_WAIT_ENV,
  saveMacosGuestScreenshot,
} from './macos-guest-screenshot.ts';
export {
  macStarterProcessPath,
  macosHelperProcessPath,
  readMacStarterProcess,
  readMacosHelperProcess,
} from './mac-starter-process.ts';
export { createMacMachine, } from './utm-mac-machine.ts';
export {
  createMacosMachine,
  createWindowsMachine,
} from './mac-guest-create-images.ts';
export {
  MACOS_MAX_MEMORY_GIB,
  MACOS_MAX_VCPUS,
  macMachineSize,
  macosMachineSize,
} from './mac-guest-size.ts';
export {
  isMacStarterNote,
  isMacosNote,
  isWindowsNote,
  macGuestAttemptFolder,
  macGuestKindOfNote,
  macosAttemptFolder,
} from './mac-guest-note-kind.ts';
export {
  askUtmAndMacMachineStates,
  askUtmAndMacosMachineStates,
  clearGoneMacNotes,
  clearGoneMacosNotes,
} from './utm-mac-listing-states.ts';
export {
  endMacMachine,
  endMacosMachine,
} from './utm-mac-end.ts';
export {
  folderStands,
  recordedProcessAlive,
} from './mac-recorded-process.ts';
export { stateOfUtmStatus, } from './utm-states.ts';
export {
  parseUtmList,
  utmIpAddress,
  utmList,
  type UtmListRow,
} from './utm-list.ts';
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
