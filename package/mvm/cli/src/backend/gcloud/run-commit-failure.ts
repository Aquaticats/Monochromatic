/**
 Tagged failures of a Google Cloud `run-commit` create, so the virtual provider
 can tell a capacity, quota, outage or busy-template refusal apart without
 parsing a thrown message.

 @module
 */

//region Kinds

/**
 What kind of failure one Google Cloud `run-commit` create ended with.
 */
export type GcloudRunCommitFailureKind =
  | 'busy-template'
    | 'capacity'
    | 'interrupted'
    | 'malformed-config'
    | 'machine-did-not-answer'
    | 'name-taken'
    | 'outage'
    | 'quota';

/**
 A Google Cloud `run-commit` create failure carrying its kind.
 */
export class GcloudRunCommitFailureError extends Error {
  /**
   Kind of refusal this error carries.
   */
  readonly kind: GcloudRunCommitFailureKind;

  /**
   @param kind - kind of refusal

   @param message - message a person reads

   @param cause - underlying error, when there was one
   */
  constructor({
    cause,
    kind,
    message,
  }: {
    readonly cause?: unknown;
    readonly kind: GcloudRunCommitFailureKind;
    readonly message: string;
  },) {
    super(
      message,
      cause === undefined ? undefined : { cause, },
    );
    this.name = 'GcloudRunCommitFailureError';
    this.kind = kind;
  }
}

/**
 Reads the kind one Google Cloud `run-commit` create failure carries.

 @param error - caught value

 @returns the refusal kind

 @example
 ```ts
 kindOfGcloudRunCommitFailure(new Error('quota exceeded')); // 'quota'
 ```
 */
export function kindOfGcloudRunCommitFailure(error: unknown,): GcloudRunCommitFailureKind {
  if (error instanceof GcloudRunCommitFailureError)
    return error.kind;
  if (Error.isError(error,) && (error.name === 'ToolCommandConfigError'))
    return 'malformed-config';
  return 'outage';
}

//endregion Kinds
