/**
 * Fixture where a shorthand argument holds a primitive call result derived from a parameter.
 *
 * @module
 */

/**
 * Configuration carrying writable fields and a readonly list of labels.
 */
type PrimitiveShorthandConfig = {
  label: string;
  labels: readonly string[];
};

/**
 * Picks one item from the supplied array.
 *
 * @param items - Items to pick from.
 *
 * @returns one item or absent when the array is empty.
 *
 * @example
 * ```ts
 * pickShorthandItem(['first']);
 * ```
 */
function pickShorthandItem<T,>(items: readonly T[],): T | undefined {
  return items[0];
}

/**
 * Accepts one label field.
 *
 * @param input - Object holding the picked label.
 *
 * @example
 * ```ts
 * consumeShorthandLabel({ label: undefined });
 * ```
 */
function consumeShorthandLabel(input: { readonly label: string | undefined; },): void {
  void input;
}

/**
 * Hands a primitive call result through a shorthand argument property.
 *
 * @param primitiveShorthandConfig - Configuration whose writable fields make it a readonly candidate.
 *
 * @example
 * ```ts
 * readShorthandPrimitiveArgument({ label: '', labels: [] });
 * ```
 */
export function readShorthandPrimitiveArgument(
  primitiveShorthandConfig: PrimitiveShorthandConfig,
): void {
  /**
   * Label picked from the parameter's readonly string list.
   */
  const label = pickShorthandItem(primitiveShorthandConfig.labels,);
  consumeShorthandLabel({ label, },);
}
