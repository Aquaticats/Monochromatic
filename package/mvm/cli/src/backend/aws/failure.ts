/**
 Saying why a call of the `aws` command failed: a sign-in that is missing or has
 ended becomes one line saying what to type, and every other failure names the
 call, Amazon's code and Amazon's words with identifiers masked.

 The command's words matched here are those AWS CLI 2.37.9 printed on
 2026-12-25 against a server on the same computer, except where a line says it
 was read from the CLI's own source.

 @module
 */

import { isOpaqueIdentifierChar, } from '../mask-provider-identifiers.ts';
import {
  AWS_OWN_PROFILE,
  AWS_PROFILE_ENV,
} from './config.ts';
import {
  maskAwsText,
  withoutAccountNumbers,
} from './masking.ts';

//region Errors

/**
 Nobody is signed in to AWS, or the sign-in has ended. The message is one line
 saying what to type.

 @example
 ```ts
 if (error instanceof AwsSignInError) throw error;
 ```
 */
export class AwsSignInError extends Error {
  /**
   @param message - the one line a person reads
   */
  constructor(message: string,) {
    super(message,);
    this.name = 'AwsSignInError';
  }
}

/**
 One call of the `aws` command failed for a reason other than the sign-in.

 @example
 ```ts
 if (error instanceof AwsCallError) notes.push(error.message);
 ```
 */
export class AwsCallError extends Error {
  /**
   @param message - the call and why it failed, identifiers masked
   */
  constructor(message: string,) {
    super(message,);
    this.name = 'AwsCallError';
  }
}

/**
 A change whose request provably never reached Amazon: no attempt called
 `fetch`, so the `aws` program may send it instead.

 @example
 ```ts
 if (error instanceof AwsNotSentError) await runAws(write);
 ```
 */
export class AwsNotSentError extends AwsCallError {
  /**
   @param message - the call and why it was not sent, identifiers masked
   */
  constructor(message: string,) {
    super(message,);
    this.name = 'AwsNotSentError';
  }
}

/**
 A change whose request may have reached Amazon and whose answer was lost,
 timed out or could not be read. Nothing may send it again unless Amazon takes
 one idempotency token, or the caller first asks what stands.

 @example
 ```ts
 if (error instanceof AwsUncertainError) await lookWhatStands();
 ```
 */
export class AwsUncertainError extends AwsCallError {
  /**
   @param message - the call and why its outcome is not known, identifiers masked
   */
  constructor(message: string,) {
    super(message,);
    this.name = 'AwsUncertainError';
  }
}

//endregion Errors

//region Recognizing

/**
 What the command prints when it finds no sign-in at all. The `login` words are
 from `botocore/exceptions.py`, class `LoginTokenLoadError`, read from the
 installed CLI and not printed by a run.
 */
const NOBODY_SIGNED_IN: readonly string[] = [
  'Unable to locate credentials',
  'Error loading SSO Token',
  'Error loading login session token',
];

/**
 What the command prints when a sign-in has ended or Amazon no longer takes it.
 `UnauthorizedSSOTokenError` and `LoginRefreshTokenExpired` are from
 `botocore/exceptions.py`, read from the installed CLI and not printed by a run.
 `ExpiredToken`, `InvalidClientTokenId` and `UnrecognizedClientException` are
 Amazon's codes, and no run here printed them.
 */
const SIGN_IN_ENDED: readonly string[] = [
  'Token has expired and refresh failed',
  'The SSO session associated with this profile has expired',
  'Your session has expired',
  '(RequestExpired)',
  '(ExpiredToken)',
  '(ExpiredTokenException)',
  '(AuthFailure)',
  '(InvalidClientTokenId)',
  '(UnrecognizedClientException)',
];

/**
 How a profile's name is written into a command a person types. A name is typed
 as it is only when it holds letters, digits, hyphens, underscores and dots and
 no account number, which the names `aws configure sso` suggests do hold. Any
 other name is written as the quoted variable that holds it, so that no shell
 reads a part of it as a command of its own.

 @param profile - profile every call names

 @returns the `--profile` words with their leading space

 @example
 ```ts
 profileWords('mvm'); // ' --profile mvm'
 ```
 */
export function profileWords(profile: string,): string {
  /**
   Whether the name can stand in the command unquoted and unmasked.
   */
  const typedAsItIs = (withoutAccountNumbers(profile,) === profile)
    && profile.split('',)
      .every(function plainCharacter(c,) {
        return isOpaqueIdentifierChar(c,);
      },);
  return typedAsItIs
    ? ` --profile ${profile}`
    : ` --profile "$${AWS_PROFILE_ENV}"`;
}

/**
 Whether the command printed any of these words.

 @param said - what the command wrote

 @param words - words looked for

 @returns whether one of them is there
 */
function saidAnyOf({
  said,
  words,
}: {
  readonly said: string;
  readonly words: readonly string[];
},): boolean {
  return words.some(function isSaid(word,) {
    return said.includes(word,);
  },);
}

/**
 The error one failed call of the `aws` command becomes.

 @param profile - profile the call named

 @param said - what the command wrote on standard error

 @param status - its exit status, absent when a signal ended it

 @param what - the call, such as `ec2 describe-regions in us-east-1`

 @returns a sign-in error saying what to type, or a call error

 @example
 ```ts
 throw awsFailureOf({ profile: 'mvm', said: answer.stderr, what: 'ec2 describe-regions' });
 ```
 */
export function awsFailureOf({
  profile,
  said,
  status,
  what,
}: {
  readonly profile: string;
  readonly said: string;
  readonly status?: number;
  readonly what: string;
},): AwsSignInError | AwsCallError {
  /**
   The `--profile` words of the lines below.
   */
  const named = profileWords(profile,);
  if (saidAnyOf({
    said,
    words: NOBODY_SIGNED_IN,
  },)) {
    return new AwsSignInError(
      `nobody is signed in to AWS: type \`aws sso login${named}\`, or first \`aws configure sso${named}\` if this computer was never set up for it`,
    );
  }
  if (said.includes('config profile',) && said.includes('could not be found',)) {
    return new AwsSignInError(
      `no AWS profile of the asked name is set up: type \`aws configure sso${named}\` (mvm uses ${AWS_OWN_PROFILE} unless ${AWS_PROFILE_ENV} names another)`,
    );
  }
  if (saidAnyOf({
    said,
    words: SIGN_IN_ENDED,
  },))
    return new AwsSignInError(`the AWS sign-in has ended: type \`aws sso login${named}\``,);
  /**
   Amazon's words, masked.
   */
  const masked = maskAwsText(said.replaceAll(
    'aws: [ERROR]: ',
    '',
  ),);
  return new AwsCallError(
    `aws ${what} ${(status === undefined) ? 'was ended by a signal' : `exited ${String(status,)}`}${(masked === '') ? '' : `: ${masked}`}; check the sign-in with \`aws sso login${named}\`, check what the account may do at package/mvm/cli/src/backend/aws/permissions/README.md, and run the command again`,
  );
}

//endregion Recognizing
