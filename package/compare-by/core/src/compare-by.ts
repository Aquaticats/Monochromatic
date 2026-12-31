/**
 Builds a comparator over named keys.

 Each key states how it orders values and which way it runs,
 and a key over text must state how text is compared,
 so no call site gets a silent default.

 @module
 */

//region Shapes

/**
 How a key over text compares two strings.

 - `locale`: the machine's locale ordering, as `String#localeCompare` gives it;
 - `code-unit`: UTF-16 code-unit order, as `<` on strings gives it;
 - `code-point`: Unicode code-point order, where a character past U+FFFF sorts
   after every BMP character rather than by its leading surrogate.
 */
export type CompareByStringOrder = 'code-point' | 'code-unit' | 'locale';

/**
 Which way a key orders its values.
 */
export type CompareByDirection = 'ascending' | 'descending';

/**
 One key of a comparator built by {@link compareBy}.

 A numeric selector takes no string order;
 a string selector must carry one.
 */
export type CompareByKey<TValue> =
  | {
    /**
     Reads the key's value from one item.
     */
    readonly select: (value: TValue) => string;
    /**
     How the two strings are compared.
     */
    readonly strings: CompareByStringOrder;
    /**
     Which way this key orders, ascending when omitted.
     */
    readonly direction?: CompareByDirection;
  }
    | {
      /**
       Reads the key's value from one item.
       */
      readonly select: (value: TValue) => number;
      /**
       No string order applies to a numeric key.
       */
      readonly strings?: never;
      /**
       Which way this key orders, ascending when omitted.
       */
      readonly direction?: CompareByDirection;
    };

//endregion Shapes

//region Text comparison

/**
 Compares two strings in Unicode code-point order.

 @param left - first string

 @param right - second string

 @returns a negative value, zero or a positive value in code-point order

 @example
 ```ts
 compareCodePoints({ left: '\uE000', right: '😀' }); // negative
 ```
 */
function compareCodePoints({
  left,
  right,
}: {
  readonly left: string;
  readonly right: string;
},): number {
  /**
   Characters of the left string, one code point each.

   Code points are the unit this order compares, so grapheme clusters are not
   the unit here.
   */
  const leftCharacters = Array.from(left,);
  /**
   Characters of the right string, one code point each.
   */
  const rightCharacters = Array.from(right,);
  /**
   Characters both strings hold.
   */
  const shared = Math.min(
    leftCharacters.length,
    rightCharacters.length,
  );
  for (let index = 0; index < shared; index += 1) {
    /**
     Left character at this position.
     */
    const leftCharacter = leftCharacters[index] ?? '';
    /**
     Right character at this position.
     */
    const rightCharacter = rightCharacters[index] ?? '';
    /**
     Difference of the two code points, zero when equal.
     */
    const order = (leftCharacter.codePointAt(0,) ?? 0)
      - (rightCharacter.codePointAt(0,) ?? 0);
    if (order !== 0) return order;
  }
  return leftCharacters.length - rightCharacters.length;
}

/**
 Compares two strings in the stated order.

 @param left - first string

 @param order - how text is compared

 @param right - second string

 @returns a negative value, zero or a positive value in that order
 */
function compareText({
  left,
  order,
  right,
}: {
  readonly left: string;
  readonly order: CompareByStringOrder;
  readonly right: string;
},): number {
  if (order === 'locale') return left.localeCompare(right,);
  if (order === 'code-point') {
    return compareCodePoints({
      left,
      right,
    },);
  }
  if (left === right) return 0;
  return (left < right) ? -1 : 1;
}

//endregion Text comparison

/**
 Builds a comparator over the given key selectors, applied in order, so the
 ordering rule exists once instead of per call site.

 @param keys - keys applied in order

 @param label - name the returned comparator carries

 @returns a comparator suitable for `toSorted`, named by `label` so stack traces
   and debugger frames still show what is being ordered

 @example
 ```ts
 const byName = compareBy({
   keys: [{ select: (item) => item.name, strings: 'locale' }],
   label: 'byName',
 });
 ```
 */
export function compareBy<const TValue>({
  keys,
  label = 'compareBy',
}: {
  /**
   Keys applied in order.
   */
  readonly keys: readonly CompareByKey<TValue>[];
  /**
   Name the returned comparator carries.
   */
  readonly label?: string;
},): (
  left: TValue,
  right: TValue,
) => number {
  return Object.defineProperty(
    function compare(
      left: TValue,
      right: TValue,
    ): number {
      for (const key of keys) {
        if (key.strings === undefined) {
          /**
           Left numeric value.
           */
          const leftNumber = key.select(left,);
          /**
           Right numeric value.
           */
          const rightNumber = key.select(right,);
          if (leftNumber !== rightNumber) {
            /**
             Difference of the two numbers.
             */
            const order = leftNumber - rightNumber;
            return (key.direction === 'descending') ? -order : order;
          }
          continue;
        }
        /**
         Left text value.
         */
        const leftText = key.select(left,);
        /**
         Right text value.
         */
        const rightText = key.select(right,);
        /**
         Order of the two texts in the stated string order.
         */
        const order = compareText({
          left: leftText,
          order: key.strings,
          right: rightText,
        },);
        if (order !== 0) return (key.direction === 'descending') ? -order : order;
      }
      return 0;
    },
    'name',
    { value: label, },
  );
}
