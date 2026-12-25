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
