/**
 Checks that the picture of one variant really shows the setting its name states: the dark variant paints a
 different background corner than the light one, and a larger text-scale variant measures at least one text
 differently, on Slint's side and on Compose's side each.

 A screen whose wrapper forgets to read the bench scale or the dark flag draws the same picture in both
 variants, so the comparison against the other side can still pass while the picture means nothing.
 */

import {
  TEXT_SIZE_TOLERANCE_PX,
} from './compare.ts';
import type {
  ElementMeasurement,
  SideMeasurement,
} from './measurement.ts';
import type {
  Picture,
} from './png.ts';
import {
  normalizeRole,
} from './semantics.ts';
import {
  TEXT_SCALE_PERCENT_100,
  type Variant,
} from './variants.ts';

/**
 One variant's drawings on both sides, kept for the cross-variant checks.
 */
export type VariantDrawing = {
  /**
   Variant the drawing belongs to.
   */
  readonly variant: Variant;
  /**
   Slint's measurement of the variant.
   */
  readonly slint: SideMeasurement;
  /**
   Compose's measurement of the variant.
   */
  readonly compose: SideMeasurement;
  /**
   Slint's picture of the variant.
   */
  readonly slintPicture: Picture;
  /**
   Compose's picture of the variant.
   */
  readonly composePicture: Picture;
};

/**
 Corner pixel offset of the background colour checked between light and dark.
 */
const CORNER_X = 0;

/**
 Corner row of the background colour checked between light and dark.
 */
const CORNER_Y = 0;

/**
 Bytes in one RGBA pixel.
 */
const PIXEL_BYTES = 4;

/**
 Reads the red, green and blue bytes of one pixel.

 @param x - pixel column

 @param y - pixel row

 @param picture - decoded picture

 @returns the pixel's red, green and blue values

 @example
 ```ts
 pixelColour({ picture, x: 0, y: 0 });
 ```
 */
function pixelColour({
  picture,
  x,
  y,
}: {
  readonly picture: Picture;
  readonly x: number;
  readonly y: number;
},): string {
  /**
   Offset of the pixel inside the RGBA buffer.
   */
  const offset = ((y * picture.width) + x) * PIXEL_BYTES;
  return `${String(picture.rgba[offset] ?? 0)}, ${String(picture.rgba[offset + 1] ?? 0)}, ${String(picture.rgba[offset + 2] ?? 0)}`;
}

/**
 Tells whether an element draws text.

 @param element - one measured element

 @returns whether the element's kind or screen-reader role is text

 @example
 ```ts
 isText({ ...element, kind: 'Text' }); // true
 ```
 */
function isText(element: ElementMeasurement,): boolean {
  return element.kind
    .toLowerCase()
    .includes('text',)
    || (normalizeRole(element.role,) === 'text');
}

/**
 Indexes one side's measured elements by name and occurrence, as the comparison pairs them.

 @param measurement - one side's measurement

 @returns every element keyed by name and occurrence

 @example
 ```ts
 elementsByName(measurement);
 ```
 */
function elementsByName(measurement: SideMeasurement,): ReadonlyMap<string, ElementMeasurement> {
  /**
   Elements collected so far.
   */
  const indexed = new Map<string, ElementMeasurement>();
  /**
   Occurrences of each name already collected.
   */
  const occurrences = new Map<string, number>();
  for (const element of measurement.elements) {
    if (element.name === 'root') continue;
    /**
     Occurrence number of this element's name.
     */
    const occurrence = occurrences.get(element.name,)
      ?? 0;
    occurrences.set(
      element.name,
      occurrence + 1,
    );
    indexed.set(
      `${element.name}#${String(occurrence)}`,
      element,
    );
  }
  return indexed;
}

/**
 Keys of the elements that draw text on either side of one drawing pair.

 @param base - both sides' measurements at 100 percent text

 @param scaled - both sides' measurements at a larger text scale

 @returns keys of elements that are text on either side

 @example
 ```ts
 textElementKeys({ base, scaled });
 ```
 */
/**
 Both sides' measurements of one drawing pair.
 */
type DrawingMeasurements = {
  readonly slint: SideMeasurement;
  readonly compose: SideMeasurement
};

/**
 Keys of the elements that draw text on either side of one drawing pair.

 @param base - both sides' measurements at 100 percent text

 @param scaled - both sides' measurements at a larger text scale

 @returns keys of elements that are text on either side

 @example
 ```ts
textElementKeys({ base, scaled });
```
 */
function textElementKeys({
  base,
  scaled,
}: {
  readonly base: Readonly<DrawingMeasurements>;
  readonly scaled: Readonly<DrawingMeasurements>;
},): Set<string> {
  /**
   Keys that draw text on either side.
   */
  const keys = new Set<string>();
  for (const measurement of [
    base.slint,
    base.compose,
    scaled.slint,
    scaled.compose,
  ]) {
    /**
     Occurrences of each name already collected.
     */
    const occurrences = new Map<string, number>();
    for (const element of measurement.elements) {
      if (element.name === 'root') continue;
      /**
       Occurrence number of this element's name.
       */
      const occurrence = occurrences.get(element.name,)
        ?? 0;
      occurrences.set(
        element.name,
        occurrence + 1,
      );
      if (isText(element,)) keys.add(`${element.name}#${String(occurrence)}`,);
    }
  }
  return keys;
}

/**
 Tells whether at least one text element measured at a larger text scale differs in size from the same
 element at 100 percent on one side.

 @param base - the side's measurement at 100 percent text

 @param scaled - the side's measurement at a larger text scale

 @param keys - keys of the elements that draw text on either side

 @returns whether any text element's width or height differs beyond the text-size tolerance

 @example
 ```ts
 textSizeChanged({ base: base.slint, scaled: scaled.slint, keys });
 ```
 */
function textSizeChanged({
  base,
  scaled,
  keys,
}: {
  readonly base: SideMeasurement;
  readonly scaled: SideMeasurement;
  readonly keys: ReadonlySet<string>;
},): boolean {
  /**
   Base elements by name and occurrence.
   */
  const baseElements = elementsByName(base,);
  /**
   Text elements measured at both scales with a positive base size.
   */
  const measuredText: {
    readonly baseElement: ElementMeasurement;
    readonly scaledElement: ElementMeasurement
  }[] = [];
  for (const [key, scaledElement,] of elementsByName(scaled,)) {
    if (!keys.has(key,)) continue;
    /**
     Matching base element, absent when the names differ between the variants.
     */
    const baseElement = baseElements.get(key,);
    if (baseElement === undefined) continue;
    if ((baseElement.width <= 0) || (baseElement.height <= 0)) continue;
    measuredText.push({
      baseElement,
      scaledElement,
    },);
  }
  if (measuredText.length === 0) return true;
  return measuredText.some(function changedFromBase(entry,): boolean {
    /**
     Base and scaled element of this pair.
     */
    const {
      baseElement,
      scaledElement,
    } = entry;
    /**
     Width difference beyond the text-size tolerance.
     */
    const widthDifference = Math.abs(scaledElement.width - baseElement.width);
    /**
     Height difference beyond the text-size tolerance.
     */
    const heightDifference = Math.abs(scaledElement.height - baseElement.height);
    return (widthDifference > TEXT_SIZE_TOLERANCE_PX)
      || (heightDifference > TEXT_SIZE_TOLERANCE_PX);
  },);
}

/**
 Stands for an example that did not ask for a matching drawing.
 */
const NO_DRAWING: unique symbol = Symbol('No drawing matched the asked text scale, palette and reading direction',);

/**
 Finds drawings with one text scale, palette and direction.

 @param drawings - the example's drawings

 @param textScale - text scale to match

 @param dark - whether the matching drawing is dark

 @param rtl - whether the matching drawing is right to left

 @returns the matching drawing, or {@link NO_DRAWING} when the example did not ask for it

 @example
 ```ts
 findDrawing({ drawings, textScale: 1, dark: false, rtl: false });
 ```
 */
function findDrawing({
  drawings,
  textScale,
  dark,
  rtl,
}: {
  readonly drawings: readonly VariantDrawing[];
  readonly textScale: number;
  readonly dark: boolean;
  readonly rtl: boolean;
},): VariantDrawing | typeof NO_DRAWING {
  return drawings.find(function matches(drawing,) {
    /**
     Variant of this drawing.
     */
    const { variant } = drawing;
    return (variant.textScale === textScale)
      && (variant.dark === dark)
      && (variant.rtl === rtl);
  },) ?? NO_DRAWING;
}

/**
 Checks every variant drawing of one example against its light or 100 percent partner on both sides.

 @param slintFile - Slint source path for failure lines

 @param drawings - the example's drawings, one per variant

 @returns failure lines keyed by variant name, empty when every variant shows its setting

 @example
 ```ts
 variantFailures({ slintFile, drawings });
 ```
 */
export function variantFailures({
  slintFile,
  drawings,
}: {
  readonly slintFile: string;
  readonly drawings: readonly VariantDrawing[];
},): ReadonlyMap<string, string[]> {
  /**
   Failure lines collected per variant name.
   */
  const failures = new Map<string, string[]>();
  /**
   Adds one failure line to its variant's list.
   */
  function addFailure({
    variantName,
    line,
  }: {
    readonly variantName: string;
    readonly line: string;
  },): void {
    /**
     List already collected for the variant.
     */
    const list = failures.get(variantName,)
      ?? [];
    list.push(line,);
    failures.set(
      variantName,
      list,
    );
  }
  /**
   100 percent text scale as a factor.
   */
  const baseScale = TEXT_SCALE_PERCENT_100 / 100;
  for (const drawing of drawings) {
    /**
     Variant of this drawing.
     */
    const drawingVariant = drawing.variant;
    /**
     Name of this drawing's variant for failure lines.
     */
    const drawingName = drawingVariant.name;
    /**
     The light partner at the same text scale and direction, for a dark variant.
     */
    const lightPartner = drawingVariant.dark
      ? findDrawing({
        drawings,
        textScale: drawingVariant.textScale,
        dark: false,
        rtl: drawingVariant.rtl,
      },)
      : NO_DRAWING;
    if (lightPartner !== NO_DRAWING) {
      /**
       Slint's light corner colour.
       */
      const slintLight = pixelColour({
        picture: lightPartner.slintPicture,
        x: CORNER_X,
        y: CORNER_Y,
      },);
      /**
       Slint's dark corner colour.
       */
      const slintDark = pixelColour({
        picture: drawing.slintPicture,
        x: CORNER_X,
        y: CORNER_Y,
      },);
      if (slintLight === slintDark) {
        /**
         Light partner's variant.
         */
        const { variant: lightPartnerVariant } = lightPartner;
        /**
         Name of the light partner's variant for the failure line.
         */
        const lightPartnerName = lightPartnerVariant.name;
        addFailure({
          variantName: drawingName,
          line: `FAIL ${slintFile} element=background variant=${drawingName}: Slint background corner (${slintDark}) is the same as ${lightPartnerName}; the dark palette changed no background`,
        },);
      }
      /**
       Compose's light corner colour.
       */
      const composeLight = pixelColour({
        picture: lightPartner.composePicture,
        x: CORNER_X,
        y: CORNER_Y,
      },);
      /**
       Compose's dark corner colour.
       */
      const composeDark = pixelColour({
        picture: drawing.composePicture,
        x: CORNER_X,
        y: CORNER_Y,
      },);
      if (composeLight === composeDark) {
        /**
         Light partner's variant.
         */
        const { variant: lightPartnerVariant } = lightPartner;
        /**
         Name of the light partner's variant for the failure line.
         */
        const lightPartnerName = lightPartnerVariant.name;
        addFailure({
          variantName: drawingName,
          line: `FAIL ${slintFile} element=background variant=${drawingName}: Compose background corner (${composeDark}) is the same as ${lightPartnerName}; the dark palette changed no background`,
        },);
      }
    }
    if (drawingVariant.textScale > baseScale) {
      /**
       The 100 percent partner in the same palette and direction.
       */
      const basePartner = findDrawing({
        drawings,
        textScale: baseScale,
        dark: drawingVariant.dark,
        rtl: drawingVariant.rtl,
      },);
      if (basePartner !== NO_DRAWING) {
        /**
         100 percent partner's variant.
         */
        const { variant: basePartnerVariant } = basePartner;
        /**
         Name of the 100 percent partner's variant for failure lines.
         */
        const basePartnerName = basePartnerVariant.name;
        /**
         Keys of the elements that draw text on either side.
         */
        const keys = textElementKeys({
          base: {
            slint: basePartner.slint,
            compose: basePartner.compose,
          },
          scaled: {
            slint: drawing.slint,
            compose: drawing.compose,
          },
        },);
        if (!textSizeChanged({
          base: basePartner.slint,
          scaled: drawing.slint,
          keys,
        },)) {
          addFailure({
            variantName: drawingName,
            line: `FAIL ${slintFile} element=text variant=${drawingName}: Slint shows no text whose measured size changes from ${basePartnerName}; the larger text scale changed no text`,
          },);
        }
        if (!textSizeChanged({
          base: basePartner.compose,
          scaled: drawing.compose,
          keys,
        },)) {
          addFailure({
            variantName: drawingName,
            line: `FAIL ${slintFile} element=text variant=${drawingName}: Compose shows no text whose measured size changes from ${basePartnerName}; the larger text scale changed no text`,
          },);
        }
      }
    }
  }
  return failures;
}
