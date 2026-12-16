/**
 Escape one character of a cache-key part.
 
 @param character - single character from the argument key or salt
 
 @returns `%25` for `%`, `%3A` for `:`, or the character unchanged
 */
function encodeCharacter(character: string,): string {
  if (character === '%')
    return '%25';
  if (character === ':')
    return '%3A';
  return character;
}

/**
 Escape one cache-key part so it carries no bare colon or percent sequence.
 
 @param part - raw argument key or salt
 
 @returns part with `%` and `:` escaped
 */
function encodePart(part: string,): string {
  return Array.from(
    part,
    encodeCharacter,
  )
    .join('',);
}

/**
 Build full cache key from keyFn output and resolved salt.
 
 The composite is injective: the decimal argKey length and following `x` delimit the
 argument key without a character that can appear inside either part, and `%` and `:`
 are escaped so the result contains no colon. Every key written by the former
 `argKey:salt` join contains a colon, so an entry from it can never equal a key this
 builder produces and is seen as a miss instead of another pair's value.
 
 Internal helper shared by sync and async memoization; not part of the package public API.
 
 @param argKey - key derived from function arguments via keyFn
 
 @param salt - salt value appended for cache invalidation
 
 @returns composite cache key in `${argKey.length}x${encodedArgKey}${encodedSalt}` form
 
 @example
 ```ts
 buildCacheKey({ argKey: 'arg-key', salt: 'v1' }); // '7xarg-keyv1'
 ```
 */
export function buildCacheKey({
  argKey,
  salt,
}: Readonly<{
  argKey: string;
  salt: string;
}>,): string {
  return `${String(argKey.length,)}x${encodePart(argKey,)}${encodePart(salt,)}`;
}
