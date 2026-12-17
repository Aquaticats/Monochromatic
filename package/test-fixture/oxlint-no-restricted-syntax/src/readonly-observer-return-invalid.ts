/**
 * Fixture proving observer-returned receiver state is retention rather than an unknown effect.
 *
 * @module
 */

/**
 * Element carrying mutable state, so retaining it withholds a readonly preference.
 */
type Labelled = {
  label: string;
};

/**
 * Maps each element to itself, handing receiver state back through the result.
 *
 * @param identityRows - Rows whose elements the result retains.
 *
 * @example
 * ```ts
 * identityMap([]);
 * ```
 */
export function identityMap(identityRows: Labelled[],): void {
  void identityMapRelation(identityRows,);
}

/**
 * Helper whose own observer returns its element unchanged.
 *
 * @param mappedRows - Rows handed to the identity map.
 *
 * @returns fresh container holding the receiver's own rows.
 */
function identityMapRelation(mappedRows: Labelled[],): Labelled[] {
  return mappedRows.map((row) => { return row; },);
}

/**
 * Wraps each row and then unwraps it, retaining receiver state through two observers.
 *
 * @param wrappedRows - Rows retained through wrapper objects.
 *
 * @example
 * ```ts
 * wrappedMap([]);
 * ```
 */
export function wrappedMap(wrappedRows: Labelled[],): void {
  void wrappedRows
    .map((row) => { return { row, }; },)
    .map((entry) => { return entry.row; },);
}

/**
 * Combines a retaining observer, sorting, and a second retaining observer.
 *
 * @param sortedRows - Rows retained through sorting and unwrapping.
 *
 * @example
 * ```ts
 * sortedMap([]);
 * ```
 */
export function sortedMap(sortedRows: Labelled[],): void {
  void sortedRows
    .map((row) => { return { row, }; },)
    .toSorted((left, right) => { return left.row.label.localeCompare(right.row.label,); },)
    .map((entry) => { return entry.row; },);
}

/**
 * Flattens receiver elements that are themselves arrays of receiver state.
 *
 * @param flattenedRows - Nested rows whose inner elements the result retains.
 *
 * @example
 * ```ts
 * flatMapIdentity([]);
 * ```
 */
export function flatMapIdentity(flattenedRows: Labelled[][],): void {
  void flattenedRows.flatMap((row) => { return row; },);
}

/**
 * Caller whose owned helper retains its parameter through an observer result.
 *
 * @param nestedRows - Rows retained through an owned callee.
 *
 * @example
 * ```ts
 * nestedOwnedCaller([]);
 * ```
 */
export function nestedOwnedCaller(nestedRows: Labelled[][],): void {
  void nestedOwnedHelper(nestedRows,);
}

/**
 * Owned helper returning an observer-derived container.
 *
 * @param helperRows - Nested rows retained by the helper.
 *
 * @returns fresh container holding the receiver's own inner rows.
 */
function nestedOwnedHelper(helperRows: Labelled[][],): Labelled[][] {
  return helperRows.map((row) => { return row; },);
}

/**
 * Observer performing a genuinely unresolved operation while handing no state back.
 *
 * @param opaqueRows - Rows whose observer performs an unknown effect.
 *
 * @example
 * ```ts
 * opaqueObserver([]);
 * ```
 */
export function opaqueObserver(opaqueRows: Labelled[],): void {
  void opaqueRows.map((row) => {
    void JSON.stringify(row,);
  },);
}

/**
 * Flattens a nested collection through a member without verified provenance.
 *
 * @param flatEntries - Nested entries flattened by the member.
 *
 * @example
 * ```ts
 * flatRows([]);
 * ```
 */
export function flatRows(flatEntries: Labelled[][],): void {
  void flatEntries.flat();
}
