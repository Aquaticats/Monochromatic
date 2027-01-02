/**
 The stored dev-tools image rules and Google Cloud pieces, re-exported for tests
 that read the built entry rather than the sources.

 @module
 */

/**
 The provider-neutral stored-image rules, exposed for built-artifact
 verification.

 @internal
 */
export * from '../stored-cloud-images/index.ts';
/**
 The Google Cloud bake arguments, labels, records, store and bake, exposed for
 built-artifact verification.

 @internal
 */
export {
  bakeImageCreateArgs,
  bakeInstanceCreateArgs,
  BAKE_MACHINE_TYPE,
} from './stored-image-bake-arguments.ts';
export { BAKE_HELPER_MAX_RUN_SECONDS, } from './stored-image-bake-steps.ts';
export { waitForBakeMachineHalt, } from './stored-image-bake-halt.ts';
export {
  GCLOUD_SSH_READY_TIMEOUT_MS,
  READY_PROBE_TIMEOUT_MS,
} from './run-commit-ssh-ready.ts';
export {
  bakeGcloudDevToolsImage,
  GCLOUD_BAKE_ROOT_ENV,
  GCLOUD_BAKE_ZONE_ENV,
  type GcloudStoredImageBakeOutcome,
  type GcloudStoredImageBakeOptions,
} from './stored-image-bake.ts';
export {
  CACHYOS_MACHINE_CLEARING_SCRIPT,
  clearBakeMachine,
  MACHINE_CLEARING_SCRIPT,
} from './stored-image-guest-steps.ts';
export { CACHYOS_DEV_TOOLS_BAKE_LOCK_NAME, } from './stored-image-bake.ts';
export {
  GCLOUD_BAKE_UNIT,
  GCLOUD_CACHYOS_BAKE_UNIT,
  startGcloudDevToolsImageBake,
} from './stored-image-bake-start.ts';
export {
  gcloudBootImageOf,
  gcloudUbuntuDevToolsDigestOf,
  lookUpGcloudStoredImages,
  type GcloudBootImageChoice,
  type GcloudStoredImageListing,
} from './dev-tools-image-choice.ts';
export {
  bakeMachineNameOf,
  MVM_IMAGE_LABEL_KEY,
  STORED_IMAGE_DIGEST_LABEL as GCLOUD_STORED_IMAGE_DIGEST_LABEL,
  STORED_IMAGE_MADE_AT_LABEL as GCLOUD_STORED_IMAGE_MADE_AT_LABEL,
  STORED_IMAGE_NAME_PREFIX,
  storedImageFitsBootDisk,
  storedImageLabels,
  storedImageNameOf,
} from './stored-image-labels.ts';
export { storedImageOfRecord, } from './stored-image-records.ts';
export {
  deleteGcloudStoredImage,
  listGcloudStoredImages,
  readGcloudStoredImagesAt,
  type ExpiredImageRemovalFailure,
  type GcloudStoredImagesState,
} from './stored-image-store.ts';
export { isStoredImageRefusal, } from './stored-image-refusal.ts';
export { gcloudRemoveStoredImage, } from './remove-image.ts';
export { CACHYOS_DISK_WRITE_SCRIPT, } from './cachyos-disk-write-script.ts';
export {
  CACHYOS_BAKE_LOCK_NAME,
  CACHYOS_HELPER_MAX_RUN_SECONDS,
} from './cachyos-image-bake.ts';
export { CACHYOS_DISK_SIZE_GB, } from './cachyos-image-disk.ts';
export { GCLOUD_IMAGE_WAIT_POLL_ENV, } from './cachyos-image-for-create.ts';
export {
  cachyosDevToolsImageLabels,
  CACHYOS_DEV_TOOLS_IMAGE_LABEL_VALUE,
  CACHYOS_DEV_TOOLS_IMAGE_NAME_PREFIX,
  cachyosImageLabels,
  CACHYOS_IMAGE_LABEL_VALUE,
  CACHYOS_IMAGE_NAME_PREFIX,
} from './cachyos-image-labels.ts';
export { repositoryRootFrom, } from '../../repository-root.ts';
export { GCLOUD_PLAIN_IMAGE_NAME, } from './config.ts';
