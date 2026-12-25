/**
 Google Cloud run-commit kept-disk expiry and quota read, exposed for
 built-artifact verification.

 @module
 */

/**
 Google Cloud run-commit kept template disk expiry and quota, exposed for
 built-artifact verification.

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
