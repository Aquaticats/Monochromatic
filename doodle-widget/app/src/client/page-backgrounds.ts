/**
 Parses the embedded page-backgrounds JSON data block into the SVG background
 strings the page initializer consumes.
 */

/**
 Parses and narrows the embedded page-backgrounds script text.
 
 @param textContent - raw JSON text from the page-backgrounds script element
 
 @returns one background string per page
 
 @throws Error when the parsed value is not an array
 
 @example
 ```ts
 const backgrounds = parsePageBackgrounds('["<svg></svg>"]');
 ```
 */
export function parsePageBackgrounds(textContent: string,): readonly string[] {
  /**
   Untyped JSON tree narrowed before assigning to the returned array.
   */
  const parsed: unknown = JSON.parse(textContent,);
  if (!Array.isArray(parsed,))
    throw new Error('Page backgrounds data is not an array',);
  /**
   Validated string entries copied into a string array for consumers.
   */
  const backgrounds: string[] = [];
  for (const entry of parsed) {
    if ((typeof entry) !== 'string')
      throw new Error('Page backgrounds data contains a non-string entry',);
    backgrounds.push(entry,);
  }
  return backgrounds;
}
