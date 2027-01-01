/**
 Google Cloud run-commit kept-disk expiry, quota read and the destroy of its
 machine, exposed for built-artifact verification.

 @module
 */

/**
 Google Cloud run-commit kept template disk expiry, quota, the destroy of its
 machine, and the state that destroy reads, exposed for built-artifact
 verification.

 @internal
 */
export {
  endExpiredKeptDisksInBackground,
  isExpiredKeptTemplateDisk,
  isExpiredUnusedKeptRunCommitDisk,
  isKeptRunCommitTemplateDisk,
  keptDiskAgeWords,
  lastUsedAtMsOf,
  RUN_COMMIT_KEPT_DISK_LIFETIME_MS,
} from './run-commit-kept-disk-expiry.ts';
export {
  GCLOUD_HYPERDISK_QUOTA_METRIC,
  GCLOUD_PERSISTENT_DISK_QUOTA_METRIC,
  isGcloudRegionDiskQuotaNear,
  readGcloudRegionDiskQuota,
  type GcloudRegionDiskQuota,
} from './run-commit-disk-quota.ts';
export {
  GcloudRunCommitFailureError,
  kindOfGcloudRunCommitFailure,
  type GcloudRunCommitFailureKind,
} from './run-commit-failure.ts';
export {
  destroyGcloudRunCommitMachine,
} from './run-commit-machine-destroy.ts';
export type {
  GcloudRunCommitMachineState,
} from './run-commit-machine-state.ts';
