// The refusal of a suite that could not rent a machine, and the status it ends with.

//region Constants

/**
 The exit status the suite ends with when no machine could be rented for its archive, which is the status
 `mvm run-commit` ends with when it rents no machine (`package/mvm/cli/src/backend/run-commit/machine-gone.ts:46`,
 copied in `package/monorepo-task/core-exec/src/ci-rented-machine-rules.ts`). The GitHub job reads it to run the parts
 on GitHub's own machines instead.
 */
export const NO_MACHINE_TO_RENT_EXIT_STATUS = 120;

//endregion Constants

//region Error

/**
 A suite run that stopped because no machine could be rented for its archive, so no guest or test ran.
 */
export class NoMachineToRentError extends Error {
  /**
   @param message - what could not be rented, in mvm's own words
   */
  constructor(message: string,) {
    super(message,);
    this.name = 'NoMachineToRentError';
  }
}

//endregion Error
