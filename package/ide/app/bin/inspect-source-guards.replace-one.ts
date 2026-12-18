// replace one for inspect-source-guards.
/**
 `text` with one occurrence of `before` replaced by `after`.





 @returns the edited text

 @throws when `before` occurs fewer than `occurrence` + 1 times
 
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
  occurrence = 0
}: {
  readonly text: string;
  readonly before: string;
  readonly after: string;
  readonly occurrence?: number;
}): string {
  /**
   The start value.
   */
  const start = (function findOccurrence(): number {
    /**
     The offset value.
     */
    let offset = 0;
    /**
     The position value.
     */
    let position = -1;
    for (let index = 0; index <= occurrence; index++) {
      position = text.indexOf(
        before,
        offset
      );
      if (position < 0) throw new Error(`Mutation source anchor is absent: ${  before}`);
      offset = position + before.length;
    }
    return position;
  })();
  return text.slice(
    0,
    start
  ) + after
    + text.slice(start + before.length);
}
