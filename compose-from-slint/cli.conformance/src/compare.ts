/**
 Comparing what Slint reported with what Compose reported: numbers first, then the screen reader's facts. Every
 difference over the stated tolerance becomes one failure line naming the file, the element, and both sides.
 */

import type {
  ElementMeasurement,
  SideMeasurement,
} from './measurement.ts';
import {
  compareSemantics,
  normalizeRole,
} from './semantics.ts';

export {
  compareSemantics,
  normalizeRole,
} from './semantics.ts';

/**
 Largest difference in logical pixels allowed between the two sides for a box's place and size.
 
 Measured on 2026-12-31 on `examples/right/right.slint` and its hand-written Compose screen under Robolectric:
 the rectangle at `panel` and the button at `play` had the same place and size on both sides to the hundredth of a
 pixel (largest box delta 0.00 px). A box is laid out by arithmetic, not shaped, so only rounding is allowed.
 */
export const BOX_TOLERANCE_PX = 0.5;

/**
 Largest difference in logical pixels allowed for a text element's size.
 
 Measured on 2026-12-31 on `examples/right/right.slint` and `examples/status/status.slint` with their hand-written
 Compose screens at 100, 130 and 200 percent text, in Roboto Flex: the earlier width gap of 3 px for
 "Hello world" and 5 px for "42% done" at 130 percent was Android's default whole-pixel glyph advances against
 Slint's fractional ones. With `TextMotion.Animated` on the Compose side the width gap is 0 px; the height gap
 stays 1 px, so 1 px is allowed; a box gets no such slack.
 */
export const TEXT_SIZE_TOLERANCE_PX = 1;

/**
 Largest difference in logical pixels allowed for any element's left or top edge.
 
 Measured on 2026-12-31 on the same example: both sides placed the text at exactly (16, 16) and the boxes at exactly
 their fixed offsets (largest place delta 0.00 px). Layout arithmetic is shared, so only rounding is allowed.
 */
export const PLACE_TOLERANCE_PX = 0.5;

/**
 What comparing one variant found.
 */
export type VariantComparison = {
  /**
   Example name.
   */
  readonly example: string;
  /**
   File path of the Slint source, for failure lines.
   */
  readonly slintFile: string;
  /**
   Variant name.
   */
  readonly variant: string;
  /**
   Failure lines, empty when the variant passed.
   */
  readonly failures: readonly string[];
  /**
   True when no failure line was produced.
   */
  readonly passed: boolean;
  /**
   Slint's measurement, with its elapsed time removed, for the report.
   */
  readonly slint: SideMeasurement;
  /**
   Compose's measurement, for the report.
   */
  readonly compose: SideMeasurement;
};

/**
 Formats one logical pixel measurement compactly: integers without a decimal tail, others to two places.

 @param value - the number

 @returns text a person can read

 @example
 ```ts
 formatNumber(16); // '16'
 formatNumber(16.256); // '16.26'
 ```
 */
export function formatNumber(value: number,): string {
  return String(Math.round(value * 100,) / 100,);
}

/**
 Formats the failure line for one element: file, element, variant, both places, both sizes, then what differs.

 @param slintFile - path of the Slint source

 @param element - element name

 @param variant - variant name

 @param slint - Slint's measurement, absent when Slint has no such element

 @param compose - Compose's measurement, absent when Compose has no such element

 @param reasons - what differs

 @returns one line, without a trailing newline

 @example
 ```ts
 failureLine({ slintFile: 'examples/right/right.slint', element: 'panel', variant: 'text-100-light-ltr', slint, compose, reasons: ['place x differs by 10 px'] });
 ```
 */
function failureLine({
  slintFile,
  element,
  variant,
  slint,
  compose,
  reasons,
}: {
  readonly slintFile: string;
  readonly element: string;
  readonly variant: string;
  readonly slint?: ElementMeasurement;
  readonly compose?: ElementMeasurement;
  readonly reasons: readonly string[];
},): string {
  /**
   Slint's place and size, or a marker when Slint has no such element.
   */
  const slintPlace = slint === undefined
    ? 'missing'
    : `place=(${formatNumber(slint.x,)}, ${formatNumber(slint.y,)}) size=(${formatNumber(slint.width,)}, ${formatNumber(slint.height,)})`;
  /**
   Compose's place and size, or a marker when Compose has no such element.
   */
  const composePlace = compose === undefined
    ? 'missing'
    : `place=(${formatNumber(compose.x,)}, ${formatNumber(compose.y,)}) size=(${formatNumber(compose.width,)}, ${formatNumber(compose.height,)})`;
  return `FAIL ${slintFile} element=${element} variant=${variant}: Slint ${slintPlace}; Compose ${composePlace}; ${reasons.join('; ',)}`;
}

/**
 Compares one variant's Slint and Compose measurements in place order, then name order for any that differ.

 @param slint - Slint's measurement

 @param compose - Compose's measurement

 @param slintFile - path of the Slint source

 @returns the comparison with its failure lines

 @example
 ```ts
 const result = compareVariant({ slint, compose, slintFile: 'examples/right/right.slint' });
 ```
 */
export function compareVariant({
  slint,
  compose,
  slintFile,
}: {
  readonly slint: SideMeasurement;
  readonly compose: SideMeasurement;
  readonly slintFile: string;
},): VariantComparison {
  /**
   Failure lines collected for this variant.
   */
  const failures: string[] = [];
  /**
   Names of the generated component roots, which the generator does not tag on nested components and which
   Slint repeats for every component instance.
   */
  const ROOT_ELEMENT_NAME = 'root';
  /**
   Slint's comparable elements in tree order, leaving out the generated component roots.
   */
  const slintElements = slint.elements
    .filter(function isNotRoot(element,) {
      return element.name !== ROOT_ELEMENT_NAME;
    },);
  /**
   Compose's comparable elements in tree order, leaving out the generated component roots.
   */
  const composeElements = compose.elements
    .filter(function isNotRoot(element,) {
      return element.name !== ROOT_ELEMENT_NAME;
    },);
  /**
   Compose's elements by name, in tree order, so repeated written ids pair by occurrence.
   */
  const composeByName = new Map<string, ElementMeasurement[]>();
  for (const element of composeElements) {
    /**
     Occurrences of this name already collected.
     */
    const occurrences = composeByName.get(element.name,)
      ?? [];
    occurrences.push(element,);
    composeByName.set(
      element.name,
      occurrences,
    );
  }
  /**
   How many occurrences of each name have been paired so far.
   */
  const pairedByName = new Map<string, number>();
  /**
   Compose elements already paired with a Slint element.
   */
  const pairedCompose = new Set<ElementMeasurement>();
  for (const slintElement of slintElements) {
    /**
     Index of this occurrence among Slint's elements of the same name.
     */
    const occurrenceIndex = pairedByName.get(slintElement.name,)
      ?? 0;
    pairedByName.set(
      slintElement.name,
      occurrenceIndex + 1,
    );
    /**
     Compose's element with the same name and occurrence, when present.
     */
    const composeElement = composeByName.get(slintElement.name,)?.[occurrenceIndex];
    if (composeElement === undefined) {
      failures.push(failureLine({
        slintFile,
        element: slintElement.name,
        variant: slint.variant,
        slint: slintElement,
        reasons: ['Compose has no element with this name',],
      },),);
      continue;
    }
    pairedCompose.add(composeElement,);
    /**
     Everything that differs for this element, geometry first.
     */
    const reasons: string[] = [];
    /**
     Whether the element draws text, which gets the text tolerance.
     */
    const isText = slintElement.kind
      .toLowerCase()
      .includes('text',)
      || composeElement.kind
        .toLowerCase()
        .includes('text',)
      || (normalizeRole(slintElement.role,) === 'text')
      || (normalizeRole(composeElement.role,) === 'text');
    /**
     Tolerance for the element's size.
     */
    const sizeTolerance = isText ? TEXT_SIZE_TOLERANCE_PX : BOX_TOLERANCE_PX;
    /**
     Tolerance for the element's left edge, which may follow its width when anchored to the end.
     */
    const xTolerance = isText ? TEXT_SIZE_TOLERANCE_PX : PLACE_TOLERANCE_PX;
    /**
     Difference in left edge.
     */
    const placeDx = Math.abs(slintElement.x - composeElement.x,);
    /**
     Difference in top edge.
     */
    const placeDy = Math.abs(slintElement.y - composeElement.y,);
    if ((placeDx > xTolerance) || (placeDy > PLACE_TOLERANCE_PX)) {
      reasons.push(
        `place differs by (${formatNumber(placeDx,)}, ${formatNumber(placeDy,)}) px (tolerance ${formatNumber(xTolerance,)}, ${formatNumber(PLACE_TOLERANCE_PX,)} px)`,
      );
    }
    /**
     Difference in width.
     */
    const sizeDw = Math.abs(slintElement.width - composeElement.width,);
    /**
     Difference in height.
     */
    const sizeDh = Math.abs(slintElement.height - composeElement.height,);
    if ((sizeDw > sizeTolerance) || (sizeDh > sizeTolerance)) {
      reasons.push(
        `size differs by (${formatNumber(sizeDw,)}, ${formatNumber(sizeDh,)}) px (${isText ? 'text' : 'box'} tolerance ${formatNumber(sizeTolerance,)} px)`,
      );
    }
    reasons.push(...compareSemantics({
      slint: slintElement,
      compose: composeElement,
    },),);
    if (reasons.length > 0) {
      failures.push(failureLine({
        slintFile,
        element: slintElement.name,
        variant: slint.variant,
        slint: slintElement,
        compose: composeElement,
        reasons,
      },),);
    }
  }
  for (const composeElement of composeElements) {
    if (!pairedCompose.has(composeElement,)) {
      failures.push(failureLine({
        slintFile,
        element: composeElement.name,
        variant: slint.variant,
        compose: composeElement,
        reasons: ['Slint has no element with this name',],
      },),);
    }
  }
  /**
   Slint's element names in tree order.
   */
  const slintOrder = slintElements
    .map(function nameOf(element,) {
      return element.name;
    },)
    .join(',',);
  /**
   Compose's element names in tree order.
   */
  const composeOrder = composeElements
    .map(function nameOf(element,) {
      return element.name;
    },)
    .join(',',);
  if (slintOrder !== composeOrder) {
    failures.push(
      `FAIL ${slintFile} element=order variant=${slint.variant}: Slint order=[${slintOrder}]; Compose order=[${composeOrder}]`,
    );
  }
  return {
    example: slint.example,
    slintFile,
    variant: slint.variant,
    failures,
    passed: failures.length === 0,
    slint,
    compose,
  };
}
