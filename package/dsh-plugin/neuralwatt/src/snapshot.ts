/**
 NeuralWatt listing recording: re-exports the shared reduced listing the DSH
 plugin serves while the mount fetch cannot reach the endpoint. The recording is
 generated at build by the listing package and Git ignores it, so no catalog
 number of the provider's is typed in this repository. @module
 */

export {
  NEURALWATT_LISTING_RECORDING_FETCHED_AT,
  neuralWattListingRecording,
} from '@monochromatic-dev/agent-harness-shared-neuralwatt-listing/ts';
