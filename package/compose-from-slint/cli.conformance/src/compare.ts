/**
 Comparing what Slint reported with what Compose reported: numbers first, then the screen reader's facts. Every
 difference over the stated tolerance becomes one failure line naming the file, the element, and both sides.
 */

import type {
  ElementMeasurement,
  SideMeasurement,
} from './measurement.ts';

/**
 Largest difference in logical pixels allowed between the two sides for a box's place and size.
 *
 * Measured on 2026-12-31 on `examples/right/right.slint` and its hand-written Compose screen under Robolectric:
 * the rectangle at `panel` and the button at `play` had the same place and size on both sides to the hundredth of a
 * pixel (largest box delta 0.00 px). A box is laid out by arithmetic, not shaped, so only rounding is allowed.
 */
export const BOX_TOLERANCE_PX = 0.5;

/**
 Largest difference in logical pixels allowed for a text element's size.
 *
 * Measured on 2026-12-31 on `examples/right/right.slint` and `examples/status/status.slint` with their hand-written
 * Compose screens at 100, 130 and 200 percent text, in Roboto Flex: the earlier width gap of 3 px for
 * "Hello world" and 5 px for "42% done" at 130 percent was Android's default whole-pixel glyph advances against
 * Slint's fractional ones. With `TextMotion.Animated` on the Compose side the width gap is 0 px; the height gap
 * stays 1 px, so 1 px is allowed; a box gets no such slack.
 */
export const TEXT_SIZE_TOLERANCE_PX = 1;

/**
 Largest difference in logical pixels allowed for any element's left or top edge.
 *
 * Measured on 2026-12-31 on the same example: both sides placed the text at exactly (16, 16) and the boxes at exactly
 * their fixed offsets (largest place delta 0.00 px). Layout arithmetic is shared, so only rounding is allowed.
 */
export const PLACE_TOLERANCE_PX = 0.5;

/**
 What comparing one variant found.
 */
export type VariantComparison = {
  /** Example name. */
  readonly example: string;
  /** File path of the Slint source, for failure lines. */
  readonly slintFile: string;
  /** Variant name. */
  readonly variant: string;
  /** Failure lines, empty when the variant passed. */
  readonly failures: readonly string[];
  /** True when no failure line was produced. */
  readonly passed: boolean;
  /** Slint's measurement, with its elapsed time removed, for the report. */
  readonly slint: SideMeasurement;
  /** Compose's measurement, for the report. */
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
 Normalizes a role for comparison: case and punctuation that the two toolkits spell differently go, so
 Slint's `CheckBox` and Compose's `Checkbox` agree.

 @param role - the role string or null

 @returns the normalized role or null

 @example
 ```ts
 normalizeRole('CheckBox'); // 'checkbox'
 ```
 */
export function normalizeRole(role: string | null,): string | null {
  if (role === null) return null;
  const normalized = role.replaceAll(/[^\p{L}\p{N}]/gu, '',).toLowerCase();
  if (normalized === '' || normalized === 'none') return null;
  return normalized;
}

/**
 Compares two role, label, value, state and action sets and collects the fields that differ.

 @param slint - Slint element

 @param compose - Compose element

 @returns readable reasons, empty when equal

 @example
 ```ts
 compareSemantics(slintElement, composeElement);
 ```
 */
export function compareSemantics({
  slint,
  compose,
}: {
  readonly slint: ElementMeasurement;
  readonly compose: ElementMeasurement;
},): string[] {
  /** Reasons collected in a fixed field order. */
  const reasons: string[] = [];
  const slintRole = normalizeRole(slint.role,);
  const composeRole = normalizeRole(compose.role,);
  if (slintRole !== composeRole) {
    reasons.push(`role Slint=${String(slintRole)} Compose=${String(composeRole)}`,);
  }
  if (slint.label !== compose.label) {
    reasons.push(`name Slint=${JSON.stringify(slint.label)} Compose=${JSON.stringify(compose.label)}`,);
  }
  if (slint.value !== compose.value) {
    reasons.push(`value Slint=${JSON.stringify(slint.value)} Compose=${JSON.stringify(compose.value)}`,);
  }
  if (slint.description !== compose.description) {
    reasons.push(`description Slint=${JSON.stringify(slint.description)} Compose=${JSON.stringify(compose.description)}`,);
  }
  if (slint.checked !== compose.checked) {
    reasons.push(`checked Slint=${String(slint.checked)} Compose=${String(compose.checked)}`,);
  }
  if (slint.enabled !== compose.enabled) {
    reasons.push(`enabled Slint=${String(slint.enabled)} Compose=${String(compose.enabled)}`,);
  }
  if (slint.selected !== compose.selected) {
    reasons.push(`selected Slint=${String(slint.selected)} Compose=${String(compose.selected)}`,);
  }
  const slintActions = [...slint.actions,].sort().join(',',);
  const composeActions = [...compose.actions,].sort().join(',',);
  if (slintActions !== composeActions) {
    reasons.push(`actions Slint=[${slintActions}] Compose=[${composeActions}]`,);
  }
  return reasons;
}

/**
 Formats the failure line for one element: file, element, variant, both places, both sizes, then what differs.

 @param details - what the line names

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
  readonly slint: ElementMeasurement | undefined;
  readonly compose: ElementMeasurement | undefined;
  readonly reasons: readonly string[];
},): string {
  /** Slint's place and size, or a marker when Slint has no such element. */
  const slintPlace = slint === undefined
    ? 'missing'
    : `place=(${formatNumber(slint.x,)}, ${formatNumber(slint.y,)}) size=(${formatNumber(slint.width,)}, ${formatNumber(slint.height,)})`;
  /** Compose's place and size, or a marker when Compose has no such element. */
  const composePlace = compose === undefined
    ? 'missing'
    : `place=(${formatNumber(compose.x,)}, ${formatNumber(compose.y,)}) size=(${formatNumber(compose.width,)}, ${formatNumber(compose.height,)})`;
  return `FAIL ${slintFile} element=${element} variant=${variant}: Slint ${slintPlace}; Compose ${composePlace}; ${reasons.join('; ',)}`;
}

/**
 Compares one variant's Slint and Compose measurements in place order, then name order for any that differ.

 @param input - the two measurements and the source path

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
  /** Failure lines collected for this variant. */
  const failures: string[] = [];
  /** Compose's elements by name, for lookup. */
  const composeByName = new Map(compose.elements.map(function entry(element,) {
    return [element.name, element,] as const;
  },),);
  /** Slint's elements by name, so extra Compose elements can be reported. */
  const slintNames = new Set(slint.elements.map(function nameOf(element,) {
    return element.name;
  },),);
  for (const slintElement of slint.elements) {
    const composeElement = composeByName.get(slintElement.name,);
    if (composeElement === undefined) {
      failures.push(failureLine({
        slintFile,
        element: slintElement.name,
        variant: slint.variant,
        slint: slintElement,
        compose: undefined,
        reasons: ['Compose has no element with this name',],
      },),);
      continue;
    }
    /** Everything that differs for this element, geometry first. */
    const reasons: string[] = [];
    const isText = slintElement.kind.toLowerCase().includes('text',)
      || composeElement.kind.toLowerCase().includes('text',)
      || normalizeRole(slintElement.role,) === 'text'
      || normalizeRole(composeElement.role,) === 'text';
    const sizeTolerance = isText ? TEXT_SIZE_TOLERANCE_PX : BOX_TOLERANCE_PX;
    // A text anchored to the end edge has its left edge moved by the width the two engines shaped differently.
    const xTolerance = isText ? TEXT_SIZE_TOLERANCE_PX : PLACE_TOLERANCE_PX;
    const placeDx = Math.abs(slintElement.x - composeElement.x,);
    const placeDy = Math.abs(slintElement.y - composeElement.y,);
    if (placeDx > xTolerance || placeDy > PLACE_TOLERANCE_PX) {
      reasons.push(
        `place differs by (${formatNumber(placeDx,)}, ${formatNumber(placeDy,)}) px (tolerance ${formatNumber(xTolerance,)}, ${formatNumber(PLACE_TOLERANCE_PX,)} px)`,
      );
    }
    const sizeDw = Math.abs(slintElement.width - composeElement.width,);
    const sizeDh = Math.abs(slintElement.height - composeElement.height,);
    if (sizeDw > sizeTolerance || sizeDh > sizeTolerance) {
      reasons.push(
        `size differs by (${formatNumber(sizeDw,)}, ${formatNumber(sizeDh,)}) px (${isText ? 'text' : 'box'} tolerance ${formatNumber(sizeTolerance,)} px)`,
      );
    }
    reasons.push(...compareSemantics({ slint: slintElement, compose: composeElement, },),);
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
  for (const composeElement of compose.elements) {
    if (!slintNames.has(composeElement.name,)) {
      failures.push(failureLine({
        slintFile,
        element: composeElement.name,
        variant: slint.variant,
        slint: undefined,
        compose: composeElement,
        reasons: ['Slint has no element with this name',],
      },),);
    }
  }
  const slintOrder = slint.elements.map(function nameOf(element,) {
    return element.name;
  },).join(',',);
  const composeOrder = compose.elements.map(function nameOf(element,) {
    return element.name;
  },).join(',',);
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
