/**
 The seven Amazon reads of these steps, asked directly over HTTPS and answered
 in the shape the AWS CLI prints for each, all pages followed.

 Callers ask them through `read-aws.ts`, which decides how each read goes.

 @module
 */

//region Public API

export type {
  AwsDirectReadOptions,
  AwsInstanceFilter,
  AwsPriceFilter,
} from './aws-direct-read-types.ts';
export {
  describeAwsImages,
  describeAwsLaunchTemplates,
  describeAwsSecurityGroups,
  describeAwsVpcs,
} from './aws-direct-ec2-network-image-template-reads.ts';
export {
  describeAwsInstances,
  describeAwsInstanceTypes,
  describeAwsRegions,
  describeAwsSpotPriceHistory,
} from './aws-direct-ec2-reads.ts';
export {
  getAwsDefaultServiceQuota,
  getAwsProducts,
  listAwsServiceQuotas,
} from './aws-direct-json-reads.ts';
export { listAwsSchedules, } from './aws-direct-scheduler.ts';

//endregion Public API
