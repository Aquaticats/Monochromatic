/**
 Which kind an AWS `run-commit` create failure is, in the words the combined
 provider reads: capacity, quota or outage, a name already taken, and a signal
 that interrupted the create.

 The kinds come from the AWS create's own tagged failures
 (`./refusal-kinds.ts`), so a caller can move the job to the next provider
 without parsing a thrown message.

 @module
 */

import { kindOfAwsCreateFailure, } from './refusal-kinds.ts';

//region Kinds

/**
 What kind of failure one AWS `run-commit` create ended with.
 */
export type AwsRunCommitFailureKind =
  | 'capacity'
    | 'interrupted'
    | 'name-taken'
    | 'outage'
    | 'quota';

//endregion Kinds

//region Reading

/**
 Reads the kind one AWS `run-commit` create failure carries. A sign-in refusal
 and any unclassified error read as an outage, which moves a caller on.

 @param error - caught value

 @returns the refusal kind

 @example
 ```ts
 kindOfAwsRunCommitFailure(new AwsCreateFailureError({ kind: 'quota', message: 'no room' })); // 'quota'
 ```
 */
export function kindOfAwsRunCommitFailure(error: unknown,): AwsRunCommitFailureKind {
  /**
   Kind the AWS create itself gave the failure.
   */
  const kind = kindOfAwsCreateFailure(error,);
  if (kind === 'capacity')
    return 'capacity';
  if (kind === 'quota')
    return 'quota';
  if (kind === 'name-taken')
    return 'name-taken';
  if (kind === 'interrupted')
    return 'interrupted';
  return 'outage';
}

/**
 Whether one `run-commit` create refusal may move the run to the next offer: a
 lack of room, a full quota of the account, or an outage. A name another machine
 holds, a missing sign-in and a signal end the run instead.

 @param error - what the create threw

 @returns whether the next offer is tried

 @example
 ```ts
 isRecoverableAwsRunCommitFailure(error); // true for a capacity refusal
 ```
 */
export function isRecoverableAwsRunCommitFailure(error: unknown,): boolean {
  /**
   Kind of this refusal.
   */
  const kind = kindOfAwsRunCommitFailure(error,);
  return (kind === 'capacity') || (kind === 'quota')
    || (kind === 'outage');
}

//endregion Reading
