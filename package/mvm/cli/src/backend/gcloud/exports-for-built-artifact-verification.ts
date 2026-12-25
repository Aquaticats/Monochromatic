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
  DESTROY_POLL_ENV as GCLOUD_DESTROY_POLL_ENV,
  DESTROY_POLL_MS as GCLOUD_DESTROY_POLL_MS,
  DESTROY_TIMEOUT_MS as GCLOUD_DESTROY_TIMEOUT_MS,
  gcloudDestroyPollMs,
  GCLOUD_BOOT_DISK_SIZE_GB,
  GCLOUD_COMMAND_ENV,
  GCLOUD_DEFAULT_IMAGE_FAMILY,
  GCLOUD_DEFAULT_IMAGE_PROJECT,
  GCLOUD_GUEST_ACCOUNT,
  GCLOUD_MACHINE_TYPE_ENV,
  GCLOUD_NETWORK_ENV,
  GCLOUD_RUN_COMMIT_DISK_SIZE_GB,
  GCLOUD_PROJECT_ENV,
  GCLOUD_ZONES_ENV,
  gcloudCommand,
  gcloudMachineTypeOverride,
  gcloudNetworkRoute,
  gcloudProjectOverride,
  gcloudZonesOverride,
  LIST_TIMEOUT_MS,
  MACHINE_TYPES_LIST_TIMEOUT_MS,
  NO_PRICE_ROW,
  parseGcloudZoneList,
  SETTLED_GONE_READS as GCLOUD_SETTLED_GONE_READS,
  validateGcloudName,
  type GcloudBootDiskType,
  type GcloudNetworkRoute,
  type GcloudPriceRow,
} from './config.ts';
export {
  gcloudPriceListClause,
  gcloudPriceListInfoOf,
  gcloudPriceRowOf,
  type GcloudPriceListInfo,
} from './price-rows.ts';
/**
 Google Cloud masking, exposed for built-artifact verification.

 @internal
 */
export {
  maskGcloudText,
  shortProjectForm,
} from './masking.ts';
export { projectIdMaskingWriter, } from './project-id-masking-writer.ts';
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
  GcloudCreateFailureError,
  gcloudFailureText,
  isNameTakenRefusal,
  isQuotaExceededRefusal,
  isZoneCapacityRefusal,
  kindOfGcloudCreateFailure,
  NO_OPTION_QUOTA_REFUSAL,
  optionQuotaRefusalOf,
  type GcloudCreateFailureKind,
  type GcloudRegionQuotaRefusal,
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
export * from './exports-of-answer-reading-for-built-artifact-verification.ts';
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
export * from './exports-for-listing-and-operations-for-built-artifact-verification.ts';
