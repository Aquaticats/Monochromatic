/**
 The drawing variants every example is drawn in: three system text scales, light and dark, and right to left
 where the example asks for it. Both sides read the same list, so a variant name means the same setting in Slint
 and in Compose.
 */

/**
 One drawing setting of an example.
 */
export type Variant = {
  /**
   Name in reports, failure lines and file paths.
   */
  readonly name: string;
  /**
   System text scale as a factor; 100 percent is 1.
   */
  readonly textScale: number;
  /**
   Whether the dark palette is drawn.
   */
  readonly dark: boolean;
  /**
   Whether the reading direction is right to left.
   */
  readonly rtl: boolean;
};

/**
 Text scale percentage of the base drawing.
 */
export const TEXT_SCALE_PERCENT_100 = 100;

/**
 Text scale percentage Android's large-text table calls 130 percent.
 */
export const TEXT_SCALE_PERCENT_130 = 130;

/**
 Text scale percentage Android's large-text table calls 200 percent.
 */
export const TEXT_SCALE_PERCENT_200 = 200;

/**
 Text scales the bench draws, as percentages: 100, 130 and 200.
 */
export const TEXT_SCALE_PERCENTAGES: readonly [
  number,
  number,
  number,
] = [
  TEXT_SCALE_PERCENT_100,
  TEXT_SCALE_PERCENT_130,
  TEXT_SCALE_PERCENT_200,
];

/**
 Makes the variant name from its parts.

 @param scalePercentage - the text scale percentage

 @param dark - whether dark is drawn

 @param rtl - whether right to left is drawn

 @returns `text-130-dark-rtl` and the like

 @example
 ```ts
 variantName({ scalePercentage: 130, dark: true, rtl: false }); // 'text-130-dark-ltr'
 ```
 */
export function variantName({
  scalePercentage,
  dark,
  rtl,
}: {
  readonly scalePercentage: number;
  readonly dark: boolean;
  readonly rtl: boolean;
},): string {
  return `text-${String(scalePercentage)}-${dark ? 'dark' : 'light'}-${rtl ? 'rtl' : 'ltr'}`;
}

/**
 Every variant one example asks for: all three text scales in light and dark, left to right, and the same right
 to left when the example asks for right to left.

 @param asksRightToLeft - whether the example's case file sets `rtl: true`

 @returns the variants in a fixed order

 @example
 ```ts
 variantsFor({ asksRightToLeft: false }).length; // 6
 ```
 */
export function variantsFor({ asksRightToLeft, }: {
  readonly asksRightToLeft: boolean;
},): readonly Variant[] {
  /**
   Variants collected in draw order.
   */
  const variants: Variant[] = [];
  for (const dark of [
    false,
    true,
  ]) {
    for (const rtl of asksRightToLeft ? [
      false,
      true,
    ] : [false,]) {
      for (const scalePercentage of TEXT_SCALE_PERCENTAGES) {
        variants.push({
          name: variantName({
            scalePercentage,
            dark,
            rtl,
          },),
          textScale: scalePercentage / 100,
          dark,
          rtl,
        },);
      }
    }
  }
  return variants;
}
