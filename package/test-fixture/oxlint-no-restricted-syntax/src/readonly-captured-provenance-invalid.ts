/**
 * Fixture where a capture is both handed to an unresolved method and returned.
 *
 * @module
 */

/**
 * Row carrying one mutable label.
 */
type CapturedRow = {
  label: string;
};

/**
 * Configuration holding one row.
 */
type CapturedConfig = {
  row: CapturedRow;
};

/**
 * Registry whose method keeps the callback it receives.
 */
class CapturedRegistry {
  /**
   * Registers one callback.
   *
   * @param callback - Callback retained by registry.
   */
  register(callback: () => CapturedRow,): void {
    void callback;
  }
}

/**
 * Hands a closure to an overridable method and returns the same closure.
 *
 * @param capturedConfig - Configuration whose row the closure hands out.
 *
 * @param registry - Registry receiving the closure.
 *
 * @returns closure carrying caller state.
 *
 * @example
 * ```ts
 * handAndReturnCaptured({ row: { label: '', } }, new CapturedRegistry());
 * ```
 */
export function handAndReturnCaptured(
  capturedConfig: CapturedConfig,
  registry: CapturedRegistry,
): () => CapturedRow {
  /**
   * Closure reading the caller's row.
   */
  const closure = (): CapturedRow => capturedConfig.row;
  registry.register(closure,);
  return closure;
}
