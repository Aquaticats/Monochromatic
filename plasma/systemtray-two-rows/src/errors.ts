/**
 Custom error classes for the System Tray two-row plasmoid installer, so
 callers distinguish failure kinds by type rather than string matching.

 @module
 */

//region Failure kinds

/**
 Thrown when an install or uninstall step cannot inspect or reconcile a path,
 carrying the caught failure text so operators see the underlying fault.

 @example
 ```ts
 throw new InstallError('cannot inspect /path: EACCES');
 ```
 */
export class InstallError extends Error {
  /**
   @param message - Step that failed and the underlying error text
   */
  constructor(message: string,) {
    super(message,);
    this.name = 'InstallError';
  }
}

//endregion Failure kinds
