/**
 Failure of a value to be usable as a command-line argument.
 */
export class ShellArgumentError extends Error {
  /**
   Carries a diagnostic message describing why a value cannot be used as a shell argument.

   @param message - diagnostic text carried as the error message
   */
  public constructor(message: string) {
    super(message);
    this.name = 'ShellArgumentError';
  }
}
