/**
 * Fixture for index classification parity between arrays and index signatures.
 *
 * @module
 */

/**
 * Row exposing no writable property.
 */
type SealedRow = {
  readonly label: string;
};

/**
 * Row exposing one writable property.
 */
type MutableRow = {
  label: string;
};

/**
 * Reads a mutable array of sealed rows.
 *
 * @param mutableArrayValues - Mutable array whose elements are deeply readonly.
 *
 * @returns element count.
 *
 * @example
 * ```ts
 * readMutableSealedArray([]);
 * ```
 */
export function readMutableSealedArray(mutableArrayValues: SealedRow[],): number {
  return mutableArrayValues.length;
}

/**
 * Reads a readonly array of sealed rows.
 *
 * @param readonlyArrayValues - Readonly array whose elements are deeply readonly.
 *
 * @returns element count.
 *
 * @example
 * ```ts
 * readReadonlySealedArray([]);
 * ```
 */
export function readReadonlySealedArray(readonlyArrayValues: readonly SealedRow[],): number {
  return readonlyArrayValues.length;
}

/**
 * Reads a readonly array of mutable rows.
 *
 * @param readonlyArrayMutableValues - Readonly array whose elements remain mutable.
 *
 * @returns element count.
 *
 * @example
 * ```ts
 * readReadonlyMutableArray([{ label: '' }]);
 * ```
 */
export function readReadonlyMutableArray(
  readonlyArrayMutableValues: readonly MutableRow[],
): number {
  return readonlyArrayMutableValues.length;
}

/**
 * Reads a mutable index signature.
 *
 * @param mutableIndexValues - Object with writable index signature.
 *
 * @returns first key.
 *
 * @example
 * ```ts
 * readMutableIndexSignature({});
 * ```
 */
export function readMutableIndexSignature(
  mutableIndexValues: { [key: string]: SealedRow },
): string {
  return Object.keys(mutableIndexValues,)[0] ?? '';
}

/**
 * Reads a readonly index signature.
 *
 * @param readonlyIndexValues - Object with readonly index signature.
 *
 * @returns first key.
 *
 * @example
 * ```ts
 * readReadonlyIndexSignature({});
 * ```
 */
export function readReadonlyIndexSignature(
  readonlyIndexValues: { readonly [key: string]: SealedRow },
): string {
  return Object.keys(readonlyIndexValues,)[0] ?? '';
}

/**
 * Reads a mutable index signature whose values are also mutable.
 *
 * The writable index slot is reported instead of descending to the element.
 *
 * @param mutableIndexMutableValues - Object with writable index signature and mutable values.
 *
 * @returns first key.
 *
 * @example
 * ```ts
 * readMutableIndexWithMutableValues({});
 * ```
 */
export function readMutableIndexWithMutableValues(
  mutableIndexMutableValues: { [key: string]: MutableRow },
): string {
  return Object.keys(mutableIndexMutableValues,)[0] ?? '';
}
