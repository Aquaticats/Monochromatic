/**
 Whole-call failure carrying every model attempt.

 @module
 */

import type {
  AdvisorReviewerErrorKind,
  ReviewerAttempt,
} from './reviewer-types.ts';

//region Error

/**
 Failure of a whole reviewer call,
 carrying every attempt made before it ended.

 @example
 ```ts
 throw new AdvisorReviewerError({
   kind: 'exhausted',
   attempts: [],
   message: 'advisor reviewer: no model answered',
 });
 ```
 */
export class AdvisorReviewerError extends Error {
  /**
   Whether the call exhausted every model, its deadline, or was cancelled.
   */
  public readonly kind: AdvisorReviewerErrorKind;
  /**
   Every attempt made in order before the call ended.
   */
  public readonly attempts: readonly ReviewerAttempt[];

  /**
   Build a whole-call reviewer failure.

   @param kind - whole-call failure kind
   
   @param attempts - every attempt made before the failure
   
   @param message - diagnostic failure message
   */
  public constructor(
    {
      kind,
      attempts,
      message,
    }: {
      readonly kind: AdvisorReviewerErrorKind;
      readonly attempts: readonly ReviewerAttempt[];
      readonly message: string;
    },
  ) {
    super(message,);
    this.name = 'AdvisorReviewerError';
    this.kind = kind;
    this.attempts = attempts;
  }
}

//endregion Error
