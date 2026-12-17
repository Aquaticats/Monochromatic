// replace one for inspect-ignored-guards.
/**
 `text` with the one occurrence of `before` replaced by `after`.




 @returns the edited text

 @throws when `before` is absent or occurs more than once, since either way the guard may be aimed at the wrong code
 
 @param text - source of the file to mutate
 
 @param before - anchor that the guard exists to protect; absence means the guard moved with its code
 
 @param after - replacement that removes the guard

 @internal
 */
export function replaceOne({
  text,
  before,
  after
}: {
  readonly text: string;
  readonly before: string;
  readonly after: string;
}): string {
  /**
   The start value.
   */
  const start = text.indexOf(before);
  if (start === (-1)) throw new Error(`Mutation source anchor is absent: ${  before}`);
  if (text.includes(
    before,
    start + before.length
  )) throw new Error(`Mutation source anchor is ambiguous: ${  before}`);
  return text.slice(
    0,
    start
  ) + after
    + text.slice(start + before.length);
}
