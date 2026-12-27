// replace one for inspect-source-guards.
import { replaceGuardCaseAnchor } from './guard-case-anchor.ts';
/**
 `text` with one occurrence of `before` replaced by `after`.





 @returns the edited text

 @throws when `before` is absent, repeats without `occurrence`, or occurs fewer than `occurrence` + 1 times
 
 @param text - source of the file to mutate
 
 @param before - anchor that the guard exists to protect; absence means the guard moved with its code
 
 @param after - replacement that removes the guard
 
 @param occurrence - zero-based match to replace, for anchors that repeat

 @internal
 */
export function replaceOne({
  text,
  before,
  after,
  occurrence
}: {
  readonly text: string;
  readonly before: string;
  readonly after: string;
  readonly occurrence?: number;
}): string {
  return replaceGuardCaseAnchor({
    text,
    before,
    after,
    ...(occurrence === undefined ? {} : { occurrence })
  });
}
