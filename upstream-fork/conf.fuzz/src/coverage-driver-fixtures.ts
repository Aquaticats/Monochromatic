/**
 Fixed inputs and internal sanity checks shared by the deterministic conf
 coverage driver and its scenario modules.
 
 @module
 */

//region Fixtures

/**
 Fresh item value the round-trip fixtures write.
 */
export const FRESH_VALUE = 'dark';

/**
 Value the encrypted-store fixture writes and must read back.
 */
export const ENCRYPTED_VALUE = 'encrypted';

/**
 Encryption key the encrypted-store fixture uses.
 */
export const ENCRYPTION_KEY = 'coverage-driver-key';

/**
 Garbage ciphertext forcing the decryption-failure path:
 longer than the initialization vector,
 without the separator byte at its fixed offset.
 */
export const GARBAGE_CIPHERTEXT = 'garbage-ciphertext-without-separator';

/**
 Framed `aes-256-gcm` payload whose separator sits at the framing offset while
 its five-byte ciphertext payload is shorter than the sixteen-byte tag,
 reaching the authentication-tag length refusal.
 */
export const TRUNCATED_FRAMED_GCM_CIPHERTEXT = '0123456789abcdef:short';

/**
 Project version the migration fixtures migrate to.
 */
export const MIGRATED_VERSION = '2.0.0';

/**
 Project version the seed migration fixture starts at.
 */
export const SEED_VERSION = '1.0.0';

/**
 Item value the successful migration step writes.
 */
export const MIGRATION_VALUE = 'two';

/**
 Failure thrown by the failing migration fixture.
 */
export const MIGRATION_FAILURE: Error = new Error('migration boom',);

/**
 Numeric value fed where the static contract expects a string or schema object.
 */
const INVALID_SCALAR_INPUT = 5;

/* oxlint-disable typescript/no-unsafe-type-assertion -- invalid runtime inputs mirror a mis-typed caller */

/**
 Non-string key fed past the static type,
 driving the invalid-key paths.
 */
export const NON_STRING_KEY = INVALID_SCALAR_INPUT as never;

/**
 Non-object `schema` option fed past the static type,
 driving the invalid-schema path.
 */
export const NON_OBJECT_SCHEMA = INVALID_SCALAR_INPUT as never;

/**
 Unsupported encryption algorithm fed past the static type,
 driving the invalid-algorithm path.
 */
export const UNSUPPORTED_ALGORITHM = 'bogus' as never;

/**
 Non-function callback fed past the static type,
 driving the invalid-callback path.
 */
export const NON_FUNCTION_CALLBACK = undefined as never;

/**
 Root schema carrying the forbidden `properties` key fed past the static
 type,
 driving the root-schema rejection path.
 */
export const ROOT_SCHEMA_WITH_PROPERTIES = {
  properties: {},
} as never;

/* oxlint-enable typescript/no-unsafe-type-assertion */

/**
 Function value fed past the static type,
 driving the unsupported-value-type paths.
 
 @example
 ```ts
 swallow(function unsupported() {
   config.set({ key: 'theme', value: functionValue, });
 },);
 ```
 */
export function functionValue(): void {
  // Intentionally returns no value; callers exercise the unsupported-value path.
}

/**
 Callback attached to `onDidChange` and `onDidAnyChange`,
 observing nothing and keeping the subscription surface exercised.
 
 @example
 ```ts
 config.onDidChange({ key: 'theme', callback: observeChange, });
 ```
 */
export function observeChange(): void {
  // Intentionally ignores change notifications.
}

/**
 Migration handler marking the seed step without changing items.
 
 @example
 ```ts
 createConf({ cwd, migrations: { '1.0.0': seedMigrationStep, }, });
 ```
 */
export function seedMigrationStep(): void {
  // Intentionally leaves the store unchanged.
}

//endregion Fixtures

//region Helpers

/**
 Runs a thunk that is expected to throw,
 swallowing `Error` outcomes so the driver keeps exercising remaining paths.
 Re-throws anything that is not an `Error`.
 
 @param thunk - Operation expected to throw.
 
 @example
 ```ts
 swallow(function bad() {
   createConf({});
 });
 ```
 */
export function swallow(thunk: () => void,): void {
  try {
    thunk();
  }
  catch (error: unknown) {
    if (!(Error.isError(error,)))
      throw error;
  }
}

/**
 Throws when a driver-internal sanity expectation fails,
 keeping stale driver inputs from silently freezing a weaker baseline.
 
 @param holds - Whether the expectation held.
 
 @param label - Name of the expectation that failed.
 
 @throws Error naming the failed expectation.
 
 @example
 ```ts
 ensure({ holds: roundTrip === FRESH_VALUE, label: 'encrypted round-trip', });
 ```
 */
export function ensure({
  holds,
  label,
}: {
  readonly holds: boolean;
  readonly label: string;
},): void {
  if (!holds)
    throw new Error(`coverage driver ${label} diverged; driver inputs are stale`,);
}

//endregion Helpers
