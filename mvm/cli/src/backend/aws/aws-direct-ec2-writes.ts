/**
 Direct EC2 Query changes over HTTPS, re-exported by their kind.

 @module
 */

export type {
  Ec2Tag,
  Ec2TagSpecification,
} from './aws-direct-ec2-write-params.ts';
export {
  createAwsFleet,
  createAwsLaunchTemplate,
  deleteAwsLaunchTemplate,
  terminateAwsInstances,
} from './aws-direct-ec2-template-fleet-writes.ts';
export {
  createAwsDefaultVpc,
  createAwsSecurityGroup,
} from './aws-direct-ec2-network-writes.ts';
export {
  createAwsImage,
  deleteAwsSnapshot,
  deregisterAwsImage,
} from './aws-direct-ec2-image-writes.ts';
