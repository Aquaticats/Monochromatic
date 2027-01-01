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
export {
  awsLaunchTemplateData,
  createFleetOfOne,
} from './fleet-request.ts';
export {
  AWS_DEFAULT_DELETE_AFTER,
  awsDiskGiB,
} from './machine-settings.ts';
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
export {
  AwsCallError,
  AwsSignInError,
  AwsUncertainError,
} from './failure.ts';
export {
  awsCredentialsProvider,
  createAwsCredentialsProvider,
  type AwsCredentials,
  type AwsCredentialsProvider,
} from './aws-credentials.ts';
export {
  AWS_API_URL_ENV,
  AWS_DIRECT_READS_AT_ONCE,
  awsRetryPauseMs,
  sendAwsRequest,
  type AwsRequestOptions,
} from './aws-request.ts';
export {
  readAws,
  type AwsRead,
} from './read-aws.ts';
export {
  tellWriteAws,
  writeAws,
  type AwsWrite,
} from './write-aws.ts';
export {
  refusalWords,
  type AwsRefusalWords,
} from './aws-refusal-parser.ts';
export { parseEc2Answer, } from './ec2-answer.ts';
export { ensureAwsRoles, } from './aws-machine-roles.ts';
export {
  describeAwsInstances,
  describeAwsInstanceTypes,
  describeAwsRegions,
  describeAwsSpotPriceHistory,
  getAwsDefaultServiceQuota,
  getAwsProducts,
  listAwsServiceQuotas,
  type AwsDirectReadOptions,
  type AwsInstanceFilter,
  type AwsPriceFilter,
} from './aws-direct-reads.ts';
export type {
  AwsMarket,
  AwsOffer,
} from './sizes-candidates.ts';
