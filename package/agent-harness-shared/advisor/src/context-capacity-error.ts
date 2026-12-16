/**
 Advisor candidate whose model record cannot size a review request.

 The output reserve is the candidate model's own published output cap, so a
 record that publishes none, or one whose cap leaves no room beside the framing
 allowance, is passed over or refused instead of being given a typed reserve.

 @module
 */

/**
 Candidate model record that cannot size a review request.
 
 @example
 ```ts
 throw new AdvisorOutputCapacityError('model record publishes no usable output cap');
 ```
 */
export class AdvisorOutputCapacityError extends Error {
  /**
   Create candidate-specific capacity failure.
   
   @param message - capacity diagnostic naming the candidate record
   */
  constructor(message: string,) {
    super(message,);
    this.name = 'AdvisorOutputCapacityError';
  }
}
