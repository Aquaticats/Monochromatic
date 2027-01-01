/**
 Neuralwatt listing recording: the reduced catalog a start serves only when its
 live read fails, times out or maps to no serviceable model.

 The recording is generated at build by
 `pants --no-pantsd export-codegen //package/agent-harness-shared/neuralwatt-listing:generate.listing-recording`,
 which reads the provider's live listing, and Git ignores it. It is not a
 checked-in copy of the provider's catalog, so no window, output cap or model id
 in it is typed by a person. The owner's answer of 2026-11-30 ("Both, build and
 read",
 `doc/decision/owner-answers-of-2026-11-29-the-zram-rule-mvm-backends-the-old-nvme-and-memory-tests.md`)
 decided this, replacing the answer of 2026-11-07 that a checked-in snapshot
 serves first.
 @module
 */

//region Public API

/**
 The recorded listing, in endpoint order, as the last build read it: the
 fallback `package/pi-plugin/neuralwatt` serves when its live read does not
 answer. Its windows and output caps come from the endpoint, never from a
 literal in this repository.
 */
export {
  NEURALWATT_LISTING_RECORDING_FETCHED_AT,
  neuralWattListingRecording,
} from './generated/neuralwatt-listing-recording.ts';

//endregion Public API
