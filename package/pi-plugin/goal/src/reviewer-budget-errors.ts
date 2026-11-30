/**
 Candidate-specific refusals of a reviewer prompt this plugin cannot size.
 
 @module
 */

//region Budget errors

/**
 Candidate cannot be sized: no usable output cap, or no room left beside it.
 
 The cap is the candidate's own published figure, so a record without one is
 passed over rather than given a typed reserve.
 
 @example
 ```ts
 throw new ReviewerOutputCapacityError('model publishes no output cap');
 ```
 */
class ReviewerOutputCapacityError extends Error {
  /**
   Create candidate-specific output-capacity failure.
   
   @param message - output capacity diagnostic
   */
  constructor(message: string,) {
    super(message,);
    this.name = 'ReviewerOutputCapacityError';
  }
}

/**
 Candidate reviewer lacks enough context for its framing and the evidence.
 
 The same refusal ends an attempt whose provider would not take the evidence
 even after every shortening the plugin can make.
 
 @example
 ```ts
 throw new ReviewerContextTooLargeError('model context too small');
 ```
 */
class ReviewerContextTooLargeError extends Error {
  /**
   Create candidate-specific context-budget failure.
   
   @param message - context budget diagnostic
   */
  constructor(message: string,) {
    super(message,);
    this.name = 'ReviewerContextTooLargeError';
  }
}

//endregion Budget errors

export {
  ReviewerContextTooLargeError,
  ReviewerOutputCapacityError,
};
