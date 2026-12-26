/**
 The seven Amazon reads of these steps, asked directly over HTTPS and answered
 in the shape the AWS CLI prints for each, all pages followed.

 No caller uses these yet: the switch is the next step.

 @module
 */

//region Public API

export type {
  AwsDirectReadOptions,
  AwsInstanceFilter,
  AwsPriceFilter,
} from './aws-direct-read-types.ts';
export {
  describeAwsInstanceTypes,
  describeAwsInstances,
  describeAwsRegions,
  describeAwsSpotPriceHistory,
} from './aws-direct-ec2-reads.ts';
export {
  getAwsDefaultServiceQuota,
  getAwsProducts,
  listAwsServiceQuotas,
} from './aws-direct-json-reads.ts';

//endregion Public API
