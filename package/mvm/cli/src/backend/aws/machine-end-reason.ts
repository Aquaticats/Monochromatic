/**
 Turning Amazon's reported reason for an ended machine into plain words: the
 `StateReason.Code` of `ec2 describe-instances` and the `Status.Code` of the
 machine's spot instance request.

 The codes are those Amazon documents:
 https://docs.aws.amazon.com/AWSEC2/latest/APIReference/API_StateReason.html
 and
 https://docs.aws.amazon.com/AWSEC2/latest/UserGuide/spot-request-status.html

 @module
 */

import type { RunCommitMachineGoneReason, } from '../run-commit/machine-gone.ts';

//region Constants

/**
 Amazon's code for a spot machine ended because its capacity or price was
 taken back.
 */
const SPOT_TERMINATION_CODE = 'Server.SpotInstanceTermination';

/**
 Codes of a machine shut down from inside its own operating system, which an
 mvm end timer does.
 */
const INSTANCE_INITIATED_SHUTDOWN_CODE = 'Client.InstanceInitiatedShutdown';

/**
 Codes of a machine ended through the Amazon EC2 API, which mvm destroy and the
 one-time schedule use.
 */
const API_SHUTDOWN_CODE = 'Client.UserInitiatedShutdown';

/**
 Spot request status codes saying Amazon took back the spot capacity.
 */
const SPOT_CAPACITY_STATUS_CODES: ReadonlySet<string> = new Set([
  'instance-stopped-no-capacity',
  'instance-terminated-no-capacity',
],);

//endregion Constants

//region Reading

/**
 Amazon's reason for one machine's end, or that it gave none that is known.

 @param stateReason - `StateReason.Code` from `ec2 describe-instances`, empty or omitted when absent

 @param spotStatus - `Status.Code` of the machine's spot request, empty or omitted when absent

 @returns the reason in the shape the gone sentence takes

 @example
 ```ts
 awsMachineEndReason({ stateReason: 'Server.SpotInstanceTermination' }); // { kind: 'spot-taken-back' }
 ```
 */
export function awsMachineEndReason({
  spotStatus = '',
  stateReason = '',
}: {
  readonly spotStatus?: string;
  readonly stateReason?: string;
},): RunCommitMachineGoneReason {
  if (stateReason === SPOT_TERMINATION_CODE)
    return { kind: 'spot-taken-back', };
  if (stateReason === INSTANCE_INITIATED_SHUTDOWN_CODE) {
    return {
      kind: 'because',
      words: 'the machine shut itself down from inside',
    };
  }
  if (stateReason === API_SHUTDOWN_CODE) {
    return {
      kind: 'because',
      words: 'Amazon recorded that it was shut down through the EC2 API',
    };
  }
  if (stateReason === 'Server.SpotInstanceShutdown') {
    return {
      byProvider: true,
      kind: 'because',
      words: 'Amazon stopped the spot machine because spot capacity or price changed',
    };
  }
  if (stateReason === 'Server.ScheduledStop') {
    return {
      byProvider: true,
      kind: 'because',
      words: 'Amazon stopped it for a scheduled retirement',
    };
  }
  if (stateReason === 'Server.InsufficientInstanceCapacity') {
    return {
      kind: 'because',
      words: 'Amazon had insufficient capacity to launch it',
    };
  }
  if (stateReason === 'Server.InternalError') {
    return {
      byProvider: true,
      kind: 'because',
      words: 'an Amazon internal error ended it',
    };
  }
  if (stateReason === 'Client.InstanceTerminated') {
    return {
      kind: 'because',
      words: 'it was terminated or rebooted during AMI creation',
    };
  }
  if (stateReason === 'Client.InternalError') {
    return {
      kind: 'because',
      words: 'a client error ended it during launch',
    };
  }
  if (stateReason === 'Client.InvalidSnapshot.NotFound') {
    return {
      kind: 'because',
      words: 'the snapshot it named was not found',
    };
  }
  if (stateReason === 'Client.UserInitiatedHibernate') {
    return {
      kind: 'because',
      words: 'hibernation was started on it',
    };
  }
  if (stateReason === 'Client.VolumeLimitExceeded') {
    return {
      kind: 'because',
      words: 'the EBS volume limit was exceeded',
    };
  }
  if (stateReason !== '') {
    return {
      kind: 'because',
      words: `Amazon gave the reason code ${stateReason}`,
    };
  }
  if (SPOT_CAPACITY_STATUS_CODES.has(spotStatus,))
    return { kind: 'spot-taken-back', };
  if (spotStatus === 'instance-terminated-by-price') {
    return {
      kind: 'because',
      words: 'the spot price rose above its maximum price',
    };
  }
  if (spotStatus === 'instance-stopped-by-price') {
    return {
      kind: 'because',
      words: 'Amazon stopped it because the spot price rose above its maximum price',
    };
  }
  if (spotStatus === 'instance-terminated-by-schedule') {
    return {
      kind: 'because',
      words: 'its scheduled spot duration ended',
    };
  }
  if ((spotStatus === 'instance-terminated-by-user')
    || (spotStatus === 'spot-instance-terminated-by-user')
    || (spotStatus === 'instance-stopped-by-user')) {
    return {
      kind: 'because',
      words: 'it was stopped or terminated by a user or through the AWS API',
    };
  }
  if (spotStatus === 'instance-terminated-by-service') {
    return {
      kind: 'because',
      words: 'a service terminated it from a stopped state',
    };
  }
  if (spotStatus === 'instance-terminated-launch-group-constraint') {
    return {
      kind: 'because',
      words: 'another machine of its launch group ended',
    };
  }
  if (spotStatus === 'instance-terminated-by-experiment') {
    return {
      kind: 'because',
      words: 'a fault injection experiment terminated it',
    };
  }
  if (spotStatus === 'system-error') {
    return {
      kind: 'because',
      words: 'Amazon reported a system error',
    };
  }
  if (spotStatus !== '') {
    return {
      kind: 'because',
      words: `Amazon gave the spot request status ${spotStatus}`,
    };
  }
  return { kind: 'unknown', };
}

//endregion Reading
