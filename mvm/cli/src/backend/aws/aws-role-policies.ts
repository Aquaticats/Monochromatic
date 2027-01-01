/**
 The trust policies and inline permission policies of mvm's two standing AWS
 roles.

 @module
 */

import {
  AWS_MARK_TAG,
  AWS_MARK_VALUE,
} from './machine-settings.ts';

/**
 The policy naming who may take a role.

 @param service - Amazon service that takes it

 @returns the policy's JSON text

 @example
 ```ts
 trustOf('ec2.amazonaws.com');
 ```
 */
export function trustOf(service: string,): string {
  return JSON.stringify({
    Statement: [{
      Action: 'sts:AssumeRole',
      Effect: 'Allow',
      Principal: { Service: service, },
    },],
    Version: '2012-10-17',
  },);
}

/**
 What a machine's role lets it do: Amazon's smallest Session Manager role.
 */
export const MACHINE_MAY: string = JSON.stringify({
  Statement: [{
    Action: [
      'ssm:UpdateInstanceInformation',
      'ssmmessages:CreateControlChannel',
      'ssmmessages:CreateDataChannel',
      'ssmmessages:OpenControlChannel',
      'ssmmessages:OpenDataChannel',
    ],
    Effect: 'Allow',
    Resource: '*',
  },],
  Version: '2012-10-17',
},);

/**
 What the scheduler's role lets it do: end a machine mvm marked.
 */
export const SCHEDULER_MAY: string = JSON.stringify({
  Statement: [{
    Action: 'ec2:TerminateInstances',
    Condition: { StringEquals: { [`aws:ResourceTag/${AWS_MARK_TAG}`]: AWS_MARK_VALUE, }, },
    Effect: 'Allow',
    Resource: 'arn:aws:ec2:*:*:instance/*',
  },],
  Version: '2012-10-17',
},);
