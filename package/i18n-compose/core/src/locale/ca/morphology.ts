/**
 Catalan regular morphology fallbacks.
 
 @module
 */

/**
 Named-parameter object for Catalan morphology helpers.
 */
type CatalanMorphologyOptions = {
  /**
   Verb infinitive used to derive a regular fallback form.
   */
  readonly infinitive: string;
};

/**
 Number of trailing infinitive-ending characters replaced by the gerund suffix.
 */
const INFINITIVE_ENDING_LENGTH = 2;

/**
 Derives a regular Catalan gerund from the infinitive ending.
 
 The three conjugation endings map to their gerund suffix: `-ar` to `-ant`,
 `-er`/`-re` to `-ent`, and `-ir` to `-int`. Irregular verbs remain
 caller-overridable through the verb entry's explicit `gerund` field.
 
 @param options - verb infinitive wrapped for named-parameter calls
 
 @returns regular gerund fallback
 
 @throws Error when the infinitive ends in none of the Catalan endings
 
 @example
 ```ts
 catalanGerund({ infinitive: 'desar' }); // 'desant'
 catalanGerund({ infinitive: 'voler' }); // 'volent'
 catalanGerund({ infinitive: 'tenir' }); // 'tenint'
 ```
 */
export function catalanGerund(options: CatalanMorphologyOptions,): string {
  /**
   Infinitive form used for ending checks and stem slicing.
   */
  const { infinitive, } = options;
  /**
   Lowercase infinitive for case-insensitive ending checks.
   */
  const lowerInfinitive = infinitive.toLowerCase();
  /**
   Stem left after removing the two-character infinitive ending.
   */
  const stem = infinitive.slice(
    0,
    -INFINITIVE_ENDING_LENGTH,
  );
  if (lowerInfinitive.endsWith('ar',))
    return `${stem}ant`;
  if (lowerInfinitive.endsWith('er',) || lowerInfinitive.endsWith('re',))
    return `${stem}ent`;
  if (lowerInfinitive.endsWith('ir',))
    return `${stem}int`;
  throw new Error(
    `Cannot derive a Catalan gerund from infinitive '${infinitive}'; supply gerund on the verb entry.`,
  );
}
