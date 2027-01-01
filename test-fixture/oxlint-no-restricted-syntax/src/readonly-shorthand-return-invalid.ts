/**
 * Fixture for shorthand-property value reach.
 *
 * @module
 */

/**
 * Row carrying one mutable label.
 */
type ShorthandRow = {
  label: string;
};

/**
 * Configuration holding one row.
 */
type ShorthandConfig = {
  row: ShorthandRow;
};

/**
 * Hands back a closure through a shorthand property.
 *
 * @param shorthandConfig - Configuration whose row the returned closure hands out.
 *
 * @returns closure carrying caller state.
 *
 * @example
 * ```ts
 * returnShorthandClosure({ row: { label: '', } });
 * ```
 */
export function returnShorthandClosure(
  shorthandConfig: ShorthandConfig,
): { next: () => ShorthandRow } {
  /**
   * Closure reading the caller's row.
   */
  const next = (): ShorthandRow => shorthandConfig.row;
  return { next, };
}

/**
 * Hands back a closure through an explicit property.
 *
 * @param explicitConfig - Configuration whose row the returned closure hands out.
 *
 * @returns closure carrying caller state.
 *
 * @example
 * ```ts
 * returnExplicitClosure({ row: { label: '', } });
 * ```
 */
export function returnExplicitClosure(
  explicitConfig: ShorthandConfig,
): { next: () => ShorthandRow } {
  return { next: (): ShorthandRow => explicitConfig.row, };
}
