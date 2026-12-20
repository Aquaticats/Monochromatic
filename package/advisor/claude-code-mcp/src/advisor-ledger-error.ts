/**
 Error type for call ledger failures.

 @module
 */

//region Error type

/**
 Call ledger failure naming the ledger file.

 @example
 ```ts
 throw new AdvisorLedgerError({ filePath, message: `${filePath}: cannot read ledger` });
 ```
 */
export class AdvisorLedgerError extends Error {
  /**
   Call ledger file at fault.
   */
  public readonly filePath: string;

  /**
   Build a call ledger failure.

   @param filePath - ledger file path named in the diagnostic

   @param message - plain diagnostic naming the file and the problem

   @param cause - underlying filesystem or parse failure, when one exists
   */
  public constructor(
    {
      filePath,
      message,
      cause,
    }: {
      readonly filePath: string;
      readonly message: string;
      readonly cause?: unknown;
    },
  ) {
    super(
      message,
      cause === undefined ? undefined : { cause, },
    );
    this.name = 'AdvisorLedgerError';
    this.filePath = filePath;
  }
}

//endregion Error type
