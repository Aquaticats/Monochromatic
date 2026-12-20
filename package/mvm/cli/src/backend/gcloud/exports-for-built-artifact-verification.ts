/**
 Google Cloud configuration, record reading, failure words and listing helpers
 re-exported for tests that read the built entry rather than the sources.

 @module
 */

/**
 Google Cloud configuration, naming and pinned price table, exposed for
 built-artifact verification.

 @internal
 */
export {
  bootDiskTypeForMachineType,
  DEFAULT_NETWORK_ROUTE,
  DELETE_TIMEOUT_MS,
  DESTROY_POLL_MS as GCLOUD_DESTROY_POLL_MS,
  DESTROY_TIMEOUT_MS as GCLOUD_DESTROY_TIMEOUT_MS,
  GCLOUD_BOOT_DISK_SIZE_GB,
  GCLOUD_COMMAND_ENV,
  GCLOUD_DEFAULT_IMAGE_FAMILY,
  GCLOUD_DEFAULT_IMAGE_PROJECT,
  GCLOUD_GUEST_ACCOUNT,
  GCLOUD_MACHINE_TYPE_ENV,
  GCLOUD_NETWORK_ENV,
  GCLOUD_PRICE_ROWS,
  GCLOUD_PROJECT_ENV,
  GCLOUD_RATES_READ_ON,
  GCLOUD_ZONES_ENV,
  gcloudCommand,
  gcloudMachineTypeOverride,
  gcloudNetworkRoute,
  gcloudPriceRowOf,
  gcloudProjectOverride,
  gcloudZonesOverride,
  LIST_TIMEOUT_MS,
  NO_PRICE_ROW,
  parseGcloudZoneList,
  SETTLED_GONE_READS as GCLOUD_SETTLED_GONE_READS,
  validateGcloudName,
  type GcloudBootDiskType,
  type GcloudNetworkRoute,
  type GcloudPriceRow,
} from './config.ts';
/**
 Google Cloud masking, exposed for built-artifact verification.

 @internal
 */
export {
  maskGcloudText,
  shortProjectForm,
} from './masking.ts';
/**
 Google Cloud runner and project resolution, exposed for built-artifact
 verification.

 @internal
 */
export {
  resolveGcloudProject,
  runGcloud,
  type GcloudAnswer,
  type GcloudProject,
} from './runner.ts';
/**
 Google Cloud failure words and classifiers, exposed for built-artifact
 verification.

 @internal
 */
export {
  gcloudFailureText,
  isNameTakenRefusal,
  isQuotaExceededRefusal,
  isZoneCapacityRefusal,
} from './failure.ts';
/**
 Google Cloud record fields, exposed for built-artifact verification.

 @internal
 */
export {
  isRecord as isGcloudRecord,
  regionOfZone,
  zoneNameOf,
} from './record-fields.ts';
/**
 Google Cloud record reading, exposed for built-artifact verification.

 @internal
 */
export {
  diskOfRecord,
  disksFromListAnswer,
  machineOfRecord as gcloudMachineOfRecord,
  machinesFromListAnswer as gcloudMachinesFromListAnswer,
  machineTypeOfRecord,
  machineTypesFromListAnswer,
  parseGcloudJson,
  zoneOfRecord,
  zonesFromListAnswer,
} from './records.ts';
/**
 Google Cloud record shapes, exposed for built-artifact verification.

 @internal
 */
export type {
  GcloudDisk,
  GcloudMachine,
  GcloudMachineType,
  GcloudZone,
} from './types.ts';
/**
 Google Cloud zones, exposed for built-artifact verification.

 @internal
 */
export {
  listGcloudZones,
  resolveGcloudZones,
} from './zones.ts';
/**
 Google Cloud listing reads and destroy confirmation, exposed for built-artifact
 verification.

 @internal
 */
export {
  destroyNotConfirmedMessage as gcloudDestroyNotConfirmedMessage,
  listGcloudDisks,
  listGcloudMachines,
  listGcloudMachineTypes,
  waitUntilGcloudGone,
  type GcloudLog,
} from './machine-presence.ts';
/**
 Google Cloud sizes and listing, exposed for built-artifact verification.

 @internal
 */
export { gcloudSizes, } from './sizes.ts';
export {
  gcloudDestroy,
  gcloudDestroyAll,
  gcloudLeftovers,
  gcloudList,
} from './destroy-and-list.ts';
