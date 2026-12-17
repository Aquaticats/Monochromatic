/**
 * Clears caller-owned set through cross-file helper.
 *
 * @param values - Shared set cleared by helper.
 */
export function clearSemanticEffectFixture(values: Set<string>,): void {
  values.clear();
}

/**
 * Invokes callback with caller-owned value.
 *
 * @param options - Value and callback receiving it.
 */
export function visitSemanticEffectFixture<T>({
  value,
  visitor,
}: {
  readonly value: T;
  readonly visitor: (value: T) => void;
},): void {
  visitor(value,);
}
