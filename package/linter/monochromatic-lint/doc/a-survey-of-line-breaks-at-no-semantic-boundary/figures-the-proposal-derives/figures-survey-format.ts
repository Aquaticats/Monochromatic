// figures-survey-format.ts
// Number formatting shared by the printed figures of `figures-for-each-kinds-answer.ts`.

/**
 Characters in a thousands group.
 */
const THOUSANDS_GROUP = 3;

/**
 Number of decimal places shares print with.
 */
const SHARE_DECIMALS = 2;

/**
 One hundred, the multiplier turning a ratio into a percent.
 */
const PERCENT = 100;

/**
 A count with thousands separators, as Python's `{:,}` writes it.

 @param value - count to print

 @returns the separated count

 @internal
 */
export function commas(value: number,): string {
  /**
   Digits of the absolute value.
   */
  const digits: string = Math.abs(value,)
    .toString();
  /**
   Printed digits and separators.
   */
  const parts: string[] = [];
  for (let index = 0; index < digits.length; index += 1) {
    /**
     Digits remaining including this one.
     */
    const remaining: number = digits.length - index;
    if (((index > 0) && ((remaining % THOUSANDS_GROUP) === 0))) {
      parts.push(',',);
    }
    /**
     One digit of the absolute value.
     */
    const digit = digits[index];
    if (digit === undefined) {
      throw new Error(`digit ${index} is outside ${digits.length}`,);
    }
    parts.push(digit,);
  }
  /**
   Separated absolute value.
   */
  const text: string = parts.join('',);
  return value < 0 ? `-${  text}` : text;
}

/**
 A share of a whole as two decimals, as Python's `{:.2f}` writes it.

 @param numerator - part of the whole

 @param denominator - whole

 @returns the share as two decimals

 @internal
 */
export function percent({
  numerator,
  denominator,
}: {
  readonly numerator: number;
  readonly denominator: number;
},): string {
  return ((numerator / denominator) * PERCENT).toFixed(SHARE_DECIMALS,);
}
