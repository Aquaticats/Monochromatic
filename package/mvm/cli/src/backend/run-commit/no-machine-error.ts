/**
 The error of a `run-commit` that gave up because no machine could be rented.
 It stands in a file of its own that imports nothing: the failure report of every
 `mvm` command reads it, and must load no provider for that.

 @module
 */

//region Error

/**
 A `run-commit` refusal that gave up before any machine was rented, so the
 caller's command never started and may run elsewhere.

 The core throws it only from the create phase, before `runOnChosenPort` starts
 the command, so no command status is ever turned into this error.
 */
export class RunCommitNoMachineError extends Error {
  /**
   @param message - what refused and why, in words a person reads

   @param cause - provider error the refusal was made from, when there was one
   */
  constructor({
    cause,
    message,
  }: {
    readonly cause?: unknown;
    readonly message: string;
  },) {
    super(
      message,
      cause === undefined ? undefined : { cause, },
    );
    this.name = 'RunCommitNoMachineError';
  }
}

//endregion Error
