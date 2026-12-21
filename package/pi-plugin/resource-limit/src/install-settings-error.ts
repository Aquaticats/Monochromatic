/**
 The error this package raises when settings installation or rollback refuses an unsafe change.

 Messages name the affected path and the failed operation but never include the text of a
 settings file, because those files can hold unrelated account data.
 */

//region The error

/**
 A refusal or failure of the settings installer with the operation that failed.

 @example
 ```ts
 throw new SettingsInstallationError({ operation: 'validate', message: 'The path is not absolute.' });
 ```
 */
export class SettingsInstallationError extends Error {
  /**
   The operation that failed, such as `validate`, `read`, `write` or `rollback`.
   */
  readonly operation: string;

  /**
   @param operation - the operation that failed

   @param message - the diagnostic shown to the caller

   @param cause - the underlying failure when one exists
   */
  constructor({
    operation,
    message,
    cause,
  }: {
    readonly operation: string;
    readonly message: string;
    readonly cause?: unknown;
  },) {
    super(
      message,
      { cause, },
    );
    this.name = 'SettingsInstallationError';
    this.operation = operation;
  }
}

//endregion The error

//region Checks

/**
 Reads an error code from a caught filesystem failure without coercing the failure to text.

 @param error - value a catch bound

 @param code - error code to match

 @returns whether the caught value carries that code

 @example
 ```ts
 const absent = isErrorCode({ error, code: 'ENOENT' });
 ```
 */
export function isErrorCode({
  error,
  code,
}: {
  readonly error: unknown;
  readonly code: string;
},): boolean {
  if (((typeof error) !== 'object') || (error === null)) {
    return false;
  }
  /**
   Value produced by the operation.
   */
  const value: unknown = Reflect.get(
    error,
    'code',
  );
  return value === code;
}

/**
 The account whose files this run may own and change.

 @returns the current process's user identifier

 @example
 ```ts
 const uid = currentUserId();
 ```
 */
export function currentUserId(): number {
  /**
   readUserId value for this operation.
   */
  const readUserId = process.getuid;
  if (readUserId === undefined) {
    throw new SettingsInstallationError({
      operation: 'validate',
      message: 'This system does not expose a numeric user identifier; nothing was changed.',
    },);
  }
  return readUserId();
}

//endregion Checks
