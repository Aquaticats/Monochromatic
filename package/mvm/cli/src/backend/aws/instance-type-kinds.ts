/**
 Which instance types a request may get at all: those whose speed does not fall
 under steady work, that an image of the asked processor boots on, and that are
 counted against the quota mvm reads.

 @module
 */

import type { AwsInstanceType, } from './records.ts';

/**
 Family letters counted against Amazon's "Standard" vCPU quotas,
 "Running On-Demand Standard (A, C, D, H, I, M, R, T, Z) instances" and
 "All Standard (A, C, D, H, I, M, R, T, Z) Spot Instance Requests"
 (https://docs.aws.amazon.com/ec2/latest/instancetypes/ec2-instance-quotas.html,
 read on 2026-12-25). `im` and `is` are series of the I family
 (https://docs.aws.amazon.com/ec2/latest/instancetypes/instance-type-names.html).
 Every other family has a quota of its own.
 */
const STANDARD_SERIES: ReadonlySet<string> = new Set([
  'a',
  'c',
  'd',
  'h',
  'i',
  'im',
  'is',
  'm',
  'r',
  't',
  'z',
],);

/**
 The letters an instance type name begins with, its series.

 @param name - instance type name, such as `is4gen.xlarge`

 @returns the leading lowercase letters

 @example
 ```ts
 seriesOf('inf2.xlarge'); // 'inf'
 ```
 */
function seriesOf(name: string,): string {
  /**
   Where the first character that is no lowercase letter stands.
   */
  const end = name.split('',)
    .findIndex(function notLetter(c,) {
      return (c < 'a') || (c > 'z');
    },);
  return name.slice(
    0,
    (end === (-1)) ? name.length : end,
  );
}

/**
 Whether the quotas mvm reads count this instance type.

 @param name - instance type name

 @returns whether it belongs to a Standard series

 @example
 ```ts
 countsAgainstStandardQuota('g6.xlarge'); // false
 ```
 */
export function countsAgainstStandardQuota(name: string,): boolean {
  return STANDARD_SERIES.has(seriesOf(name,),);
}

/**
 Whether a type's speed falls under steady work.

 Burstable types run on CPU credits. A flex type "running at a high CPU
 utilization that is consistently above the baseline for long periods of time
 might see a gradual reduction in the maximum burst CPU throughput"
 (https://docs.aws.amazon.com/ec2/latest/instancetypes/instance-types.html,
 read on 2026-12-25), though Amazon does not mark it burstable.

 @param type - instance type

 @returns whether it is burstable or a flex type

 @example
 ```ts
 slowsUnderSteadyWork({ ...type, name: 'm7i-flex.xlarge' }); // true
 ```
 */
export function slowsUnderSteadyWork(type: AwsInstanceType,): boolean {
  /**
   Family word before the dot.
   */
  const family = type.name
    .split('.',)[0]
    ?? '';
  return type.burstable || family.includes('-flex',);
}

/**
 Whether an image of this processor boots on the type. Every image mvm uses is
 an HVM image.

 @param architecture - the image's processor, as `imageArchitectureOf` names it

 @param type - instance type

 @returns whether it fits

 @example
 ```ts
 bootsImage({ architecture: 'ARM64', type });
 ```
 */
export function bootsImage({
  architecture,
  type,
}: {
  readonly architecture: 'ARM64' | 'X86_64';
  readonly type: AwsInstanceType;
},): boolean {
  return type.virtualization
    .includes('hvm',)
    && type.architectures
      .includes(architecture.toLowerCase(),);
}

/**
 Families of Amazon instance types whose guests can have `/dev/kvm`: the eighth
 generation Intel types the EC2 API's `CpuOptions.NestedVirtualization` accepts
 (c8i, m8i and r8i, and their flex variants), read from AWS CLI 2.37.9's
 botocore service model for EC2 on 2026-12-25.
 */
const KVM_CAPABLE_FAMILIES: ReadonlySet<string> = new Set([
  'c8i',
  'c8i-flex',
  'm8i',
  'm8i-flex',
  'r8i',
  'r8i-flex',
],);

/**
 Whether an instance type's guest can have `/dev/kvm`.

 @param name - instance type name, such as `c8i.xlarge`

 @returns whether Amazon enables nested virtualization on it

 @example
 ```ts
 typeOffersKvm('c8i.xlarge'); // true
 typeOffersKvm('m7i.xlarge'); // false
 ```
 */
export function typeOffersKvm(name: string,): boolean {
  /**
   Where the type's size begins in its name, or absent.
   */
  const dot = name.indexOf('.',);
  /**
   Family letters of the type name.
   */
  const family = (dot === (-1))
    ? name
    : name.slice(
      0,
      dot,
    );
  return KVM_CAPABLE_FAMILIES.has(family,);
}
