// Typed boundaries for JSON decoded from external tool output.

/**
 Whether a decoded value is a non-null, non-array object.

 @param value - The decoded JSON value.

 @returns Whether the value is a plain JSON object.

 @internal
 */
export function isJsonObject(value: unknown): value is Record<string, unknown> {
  return ((typeof value) === 'object') && (value !== null)
    && (!Array.isArray(value));
}

/**
 Parse one JSON text after proving its shape with a guard.

 @param text - The JSON text.

 @param guard - The assertion that validates the decoded value.

 @returns The validated value.

 @internal
 */
export function parseJsonAs<T>({
  text,
  guard
}: {
  readonly text: string;
  readonly guard: (value: unknown) => value is T
}): T {
  /**
   The decoded JSON value.
   */
  const value: unknown = JSON.parse(text);
  if (!guard(value)) throw new Error('JSON value has an unexpected shape');
  return value;
}
