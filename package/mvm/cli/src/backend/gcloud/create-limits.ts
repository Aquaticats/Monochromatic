/**
 The time bounds the Google Cloud create and clone paths share.

 @module
 */

//region Constants

/**
 Longest one `gcloud compute instances create` command may take before mvm stops
 it and removes what it may have made.

 The probe measured a real create at 9.892 s on 2026-12-19
 (`package/mvm/cli/doc/what-the-google-cloud-probe-measured.md`, section `2.
 Startup`); the five-minute bound matches the Beam backend's create bound
 (`package/mvm/cli/src/backend/beam/create.ts`, `CREATE_TIMEOUT_MS`).
 */
export const GCLOUD_CREATE_TIMEOUT_MS = 300_000;

//endregion Constants
