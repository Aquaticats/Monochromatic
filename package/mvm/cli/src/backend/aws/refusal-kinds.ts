/**
 Which class a refusal of Amazon's belongs to: full, a limit, an outage, or not
 signed in, so that a caller can go on to another provider or stop.

 The codes are those of Amazon's "Error codes for the Amazon EC2 API"
 (https://docs.aws.amazon.com/AWSEC2/latest/APIReference/errors-overview.html,
 from documentation: no run of mvm has met them), and the shape of the line
 that carries a code is the one AWS CLI 2.37.9 printed on 2026-12-25.

 @module
 */

import { AwsSignInError, } from './failure.ts';

//region Kinds

/**
 What a create of an AWS machine failed with.

 `capacity` is full, `quota` is a limit of the account, `outage` is Amazon not
 answering or refusing for a reason of its own, and `signed-out` is no sign-in.
 */
export type AwsCreateFailureKind =
  | 'capacity'
    | 'interrupted'
    | 'name-taken'
    | 'outage'
    | 'quota'
    | 'signed-out';

/**
 A create of an AWS machine that failed, carrying the kind of refusal.

 @example
 ```ts
 throw new AwsCreateFailureError({ kind: 'capacity', message: 'no zone had one' });
 ```
 */
export class AwsCreateFailureError extends Error {
  /**
   Kind of refusal.
   */
  readonly kind: AwsCreateFailureKind;

  /**
   @param cause - underlying error, when there was one

   @param kind - kind of refusal

   @param message - what a person reads, identifiers masked
   */
  constructor({
    cause,
    kind,
    message,
  }: {
    readonly cause?: unknown;
    readonly kind: AwsCreateFailureKind;
    readonly message: string;
  },) {
    super(
      message,
      (cause === undefined) ? undefined : { cause, },
    );
    this.name = 'AwsCreateFailureError';
    this.kind = kind;
  }
}

/**
 The kind of a failure an AWS create threw. An error of no kind of its own reads
 as an outage, which moves a caller on.

 @param error - caught value

 @returns the kind

 @example
 ```ts
 kindOfAwsCreateFailure(new AwsSignInError('nobody is signed in')); // 'signed-out'
 ```
 */
export function kindOfAwsCreateFailure(error: unknown,): AwsCreateFailureKind {
  if (error instanceof AwsCreateFailureError)
    return error.kind;
  return (error instanceof AwsSignInError) ? 'signed-out' : 'outage';
}

//endregion Kinds

//region Codes

/**
 What one code of Amazon's says about the next request: `capacity` and `quota`
 send it elsewhere, `outage` leaves the region, and `request` would fail
 anywhere.
 */
export type AwsRefusalKind = 'capacity' | 'outage' | 'quota' | 'request';

/**
 Codes saying Amazon has none to give here.
 */
const CAPACITY_CODES: ReadonlySet<string> = new Set([
  'InsufficientAddressCapacity',
  'InsufficientCapacity',
  'InsufficientFreeAddressesInSubnet',
  'InsufficientHostCapacity',
  'InsufficientInstanceCapacity',
  'SpotMaxPriceTooLow',
  'UnfulfillableCapacity',
  'Unsupported',
],);

/**
 Codes saying a limit of the account is reached.
 */
const QUOTA_CODES: ReadonlySet<string> = new Set([
  'InstanceLimitExceeded',
  'MaxSpotInstanceCountExceeded',
  'VcpuLimitExceeded',
  'VolumeLimitExceeded',
],);

/**
 Codes saying Amazon could not serve the request at all.
 */
const OUTAGE_CODES: ReadonlySet<string> = new Set([
  'InternalError',
  'InternalFailure',
  'RequestLimitExceeded',
  'ServiceUnavailable',
  'Throttling',
  'ThrottlingException',
  'Unavailable',
],);

/**
 Words the command puts before Amazon's code.
 */
const CODE_OPENING = 'An error occurred (';

/**
 The code Amazon refused a call with, read from the words the `aws` command
 printed.

 @param message - message holding the command's words

 @returns the code, or empty text when Amazon refused nothing: the call then
 failed here, and what Amazon did with it is not known

 @example
 ```ts
 amazonCodeOf('An error occurred (NoSuchEntity) when calling the GetRole operation: ...'); // 'NoSuchEntity'
 ```
 */
export function amazonCodeOf(message: string,): string {
  /**
   Where the opening words stand.
   */
  const start = message.indexOf(CODE_OPENING,);
  if (start === (-1))
    return '';
  /**
   Where the code ends.
   */
  const end = message.indexOf(
    ')',
    start + CODE_OPENING.length,
  );
  return (end === (-1))
    ? ''
    : message.slice(
      start + CODE_OPENING.length,
      end,
    );
}

/**
 What one code of Amazon's says about the next request.

 @param code - Amazon's code

 @returns the kind

 @example
 ```ts
 refusalKindOfCode('VcpuLimitExceeded'); // 'quota'
 ```
 */
export function refusalKindOfCode(code: string,): AwsRefusalKind {
  if (CAPACITY_CODES.has(code,))
    return 'capacity';
  if (QUOTA_CODES.has(code,))
    return 'quota';
  return OUTAGE_CODES.has(code,) ? 'outage' : 'request';
}

//endregion Codes
