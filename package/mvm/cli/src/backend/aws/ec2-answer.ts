/**
 Reading one EC2 Query XML answer into the CLI's JSON shape.

 EC2 is one of the Query XML services; the parsing and model tables live in
 `query-answer.ts`.

 @module
 */

import { parseQueryAnswer, } from './query-answer.ts';

/**
 The EC2 operations whose answers mvm reads directly.
 */
export type Ec2AnswerOperation =
  | 'CreateDefaultVpc'
    | 'CreateFleet'
    | 'CreateImage'
    | 'CreateLaunchTemplate'
    | 'CreateSecurityGroup'
    | 'DeregisterImage'
    | 'DeleteLaunchTemplate'
    | 'DeleteSnapshot'
    | 'DescribeImages'
    | 'DescribeInstances'
    | 'DescribeInstanceTypes'
    | 'DescribeLaunchTemplates'
    | 'DescribeRegions'
    | 'DescribeSecurityGroups'
    | 'DescribeSpotPriceHistory'
    | 'DescribeVpcs'
    | 'TerminateInstances';

/**
 Reads one EC2 Query answer into the JSON value the AWS CLI prints for it.

 @param operation - the EC2 operation whose answer this is

 @param text - response body

 @param what - the call, as messages name it

 @returns the CLI's JSON value

 @throws {@link AwsCallError} when the body is not the expected XML answer

 @example
 ```ts
 const answer = parseEc2Answer({ operation: 'DescribeRegions', text, what: 'ec2 describe-regions in us-east-1' });
 ```
 */
export function parseEc2Answer({
  operation,
  text,
  what,
}: {
  readonly operation: Ec2AnswerOperation;
  readonly text: string;
  readonly what: string;
},): unknown {
  return parseQueryAnswer({
    operation,
    service: 'ec2',
    text,
    what,
  },);
}
