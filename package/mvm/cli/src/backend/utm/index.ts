/**
 The UTM host backend: Linux machines on a Mac, made as copies of one base on
 the external drive, put into UTM's list with `open -g -a`, run and ended
 through `utmctl`, reached by SSH through the Mac.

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
  parseUtmList,
  utmIpAddress,
  utmList,
  type UtmListRow,
} from './utm-list.ts';
export {
  stateOfUtmStatus,
} from './utm-states.ts';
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
