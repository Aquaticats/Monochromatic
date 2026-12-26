/**
 Parts of the AWS backend the built-artifact tests call directly.

 @module
 */

export {
  awsKeepsNoTemplateNote,
  listAwsChainOffers,
  type AwsChainOffer,
  type AwsChainOffers,
} from './chain-offers.ts';
export {
  awsCallsAtOnce,
  AWS_CALL_MEMORY_BYTES,
} from './aws-calls-that-fit-memory.ts';
export { createCallLine, } from './calls-in-line.ts';
export {
  AWS_CALL_ATTEMPTS,
  AWS_OWN_PROFILE,
} from './config.ts';
export {
  nextFleetTurn,
  offersAfterRefusal,
  TYPES_PER_REQUEST,
} from './create-offers.ts';
export {
  awsUserData,
  durationSeconds,
  machineOfSchedule,
  scheduleNameOf,
} from './machine-end.ts';
export {
  KEPT_INSTANCE_TYPES_MAX_AGE_MS,
  KEPT_ON_DEMAND_PRICES_MAX_AGE_MS,
  KEPT_QUOTAS_MAX_AGE_MS,
  KEPT_SPOT_PRICES_MAX_AGE_MS,
  keptOffersDir,
  keptOffersPath,
  readKeptOffers,
  type KeptAwsOffers,
} from './kept-offers-file.ts';
export {
  forgetAwsKeptInstanceTypes,
  forgetAwsKeptOnDemandPrices,
  forgetAwsKeptQuota,
  forgetAwsKeptSpotPrices,
  noteAwsFleetRefusals,
} from './forget-aws-kept-offers.ts';
export { createFleetOfOne, } from './fleet-request.ts';
export { AWS_DEFAULT_DELETE_AFTER, } from './machine-settings.ts';
export { maskAwsText, } from './masking.ts';
export {
  amazonCodeOf,
  AwsCreateFailureError,
  kindOfAwsCreateFailure,
  refusalKindOfCode,
} from './refusal-kinds.ts';
export {
  kindOfAwsRunCommitFailure,
  isRecoverableAwsRunCommitFailure,
  type AwsRunCommitFailureKind,
} from './run-commit-failure.ts';
export {
  awsRunCommitAttempt,
  createAwsRunCommitPort,
} from './run-commit-port.ts';
export { awsProxyCommand, } from './session-manager-connection.ts';
export { AwsSignInError, } from './failure.ts';
export type {
  AwsMarket,
  AwsOffer,
} from './sizes-candidates.ts';
