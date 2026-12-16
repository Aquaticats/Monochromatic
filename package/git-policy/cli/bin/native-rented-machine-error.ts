/**
 The one error a rented machine's steps throw for a refusal a person can act on.

 A refusal names the machine, the command that refused or the answer a step gave, and what a person does next. It
 carries no stack of this package's own frames into the log a coordinator reads, for the reason the guest drivers'
 `GuestDriverError` gives: every way a rented-machine run stops is a sentence about one machine rather than a defect in
 this package.

 Unapproved and non-final: the owner declares completion.
 */

/**
 Failures of the rented machine's own steps.
 */
export class RentedMachineError extends Error {
  /**
   Stable class name that tells a rented machine's refusal apart from an unrelated error in a log.
   */
  override name = 'RentedMachineError';
}
