/**
 Reading what `gcloud` answered, re-exported for tests that read the built entry
 rather than the sources.

 @module
 */

/**
 Google Cloud record reading, exposed for built-artifact verification.

 @internal
 */
export {
  diskOfRecord,
  disksFromListAnswer,
  machineOfRecord as gcloudMachineOfRecord,
  machineTypeOfRecord,
  machineTypesFromListAnswer,
  zoneOfRecord,
  zonesFromListAnswer,
} from './records.ts';
export {
  GcloudAnswerNotWholeError,
  parseGcloudJson,
} from './gcloud-answer-json.ts';
export {
  machinesFromListAnswer as gcloudMachinesFromListAnswer,
} from './instance-list-records.ts';
