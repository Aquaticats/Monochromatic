/**
 Shared text export configuration for the doodle widget.
 
 Centralizes constants, color values, and DOM reading logic
 used by SVG, PDF, and PNG exporters.
 */

import type { TextEntryData, } from './text-page.ts';

//region Constants

/**
 Font size for text inputs in rem, matching `.text-input` CSS
 */
export const TEXT_FONT_SIZE_REM = 1.25;

/**
 Fallback root font size in pixels when computed value is unavailable
 */
export const DEFAULT_ROOT_FONT_SIZE_PX = 16;

/**
 Divisor for converting percentage positions to the 0..1 range
 */
export const PERCENT_DIVISOR = 100;

/**
 Text fill color as oklch string, matching `.text-input` CSS
 */
export const TEXT_COLOR = 'oklch(0.3 0 0)';

/**
 Approximate sRGB components for oklch(0.3 0 0), used by jsPDF
 */
export const TEXT_COLOR_RGB = {
  r: 46,
  g: 46,
  b: 46,
} as const;

//endregion Constants

//region Percentage position parsing

/**
 Error raised when a stored text position is not a finite percentage.

 @example
 ```ts
 parsePercentagePosition('not-a-percent');
 // throws InvalidTextPositionError
 ```
 */
export class InvalidTextPositionError extends Error {
  /**
   The name printed with the message.
   */
  override readonly name = 'InvalidTextPositionError';

  /**
   The stored position text that was rejected.
   */
  readonly rawPosition: string;

  /**
   Builds the failure naming the rejected position and the expected grammar.

   @param rawPosition - stored position text that is not a finite percentage

   @example
   ```ts
   throw new InvalidTextPositionError({ rawPosition: 'not-a-percent', });
   ```
   */
  constructor({ rawPosition, }: { readonly rawPosition: string; },) {
    super(
      `Text position ${JSON.stringify(rawPosition,)} is not a finite percentage; `
        + 'expected a decimal number followed by "%" such as "0%" or "50%".',
    );
    this.rawPosition = rawPosition;
  }
}

/**
 Reads one decimal digit slot in a percentage's numeric part.

 @param character - character at the current parser position, empty past the end

 @returns whether the character is an ASCII decimal digit

 @example
 ```ts
 isDecimalDigit('7'); // true
 isDecimalDigit('%'); // false
 ```
 */
function isDecimalDigit(character: string,): boolean {
  return (character >= '0')
    && (character <= '9');
}

/**
 Counts consecutive decimal digits starting at one text position.

 @param text - text being scanned

 @param start - index to start counting from

 @returns number of decimal digits from that index

 @example
 ```ts
 digitRunLengthAt({ text: '125px', start: 0, }); // 3
 ```
 */
function digitRunLengthAt({
  text,
  start,
}: {
  readonly text: string;
  readonly start: number;
},): number {
  /**
   Substring whose leading digits are counted.
   */
  const remaining = text.slice(start,);
  for (let index = 0; index < remaining.length; index += 1) {
    if (!isDecimalDigit(remaining.charAt(index,),))
      return index;
  }
  return remaining.length;
}

/**
 Checks whether the text is exactly one decimal number, with optional sign and exponent.

 @param text - numeric text before the percent suffix

 @returns whether the text matches the decimal-number grammar

 @example
 ```ts
 isDecimalNumberText('12.5'); // true
 isDecimalNumberText('12.5px'); // false
 ```
 */
function isDecimalNumberText(text: string,): boolean {
  /**
   Offset after an optional leading sign.
   */
  const signLength = (text.startsWith('+',) || text.startsWith('-',)) ? 1 : 0;
  /**
   Count of integer-part digits after the sign.
   */
  const integerDigits = digitRunLengthAt({
    text,
    start: signLength,
  },);
  /**
   Offset where the integer part ends and a fraction or exponent may begin.
   */
  const integerEnd = signLength + integerDigits;
  /**
   Whether a decimal point follows the integer part.
   */
  const hasDot = text.charAt(integerEnd,) === '.';
  /**
   Offset where the fractional digit run starts.
   */
  const fractionStart = hasDot ? integerEnd + 1 : integerEnd;
  /**
   Count of fractional-part digits after the decimal point.
   */
  const fractionDigits = hasDot
    ? digitRunLengthAt({
      text,
      start: fractionStart,
    },)
    : 0;
  if (hasDot && (fractionDigits === 0))
    return false;
  if ((integerDigits === 0) && (fractionDigits === 0))
    return false;
  /**
   Offset where the mantissa ends and an exponent may begin.
   */
  const mantissaEnd = fractionStart + fractionDigits;
  if (mantissaEnd === text.length)
    return true;

  /**
   Character expected to be an exponent marker after the mantissa.
   */
  const exponentMarker = text.charAt(mantissaEnd,);
  if ((exponentMarker !== 'e') && (exponentMarker !== 'E'))
    return false;
  /**
   Offset after the exponent marker, where an optional sign may stand.
   */
  const exponentSignStart = mantissaEnd + 1;
  /**
   Offset after an optional exponent sign.
   */
  const exponentStart = ((text.charAt(exponentSignStart,) === '+')
    || (text.charAt(exponentSignStart,) === '-'))
    ? exponentSignStart + 1
    : exponentSignStart;
  /**
   Count of exponent digits after the optional sign.
   */
  const exponentDigits = digitRunLengthAt({
    text,
    start: exponentStart,
  },);
  return (exponentDigits > 0)
    && ((exponentStart + exponentDigits) === text.length);
}

/**
 Parses a CSS percentage position into a fraction for export coordinates.

 Accepts only a finite decimal number followed by `%`, rejecting malformed
 input instead of letting `Number()` produce `NaN`.

 @param rawPosition - stored CSS percentage string, such as `50%`

 @returns position as a 0..1 fraction, or the equivalent outside that range for signed percentages

 @throws InvalidTextPositionError when the position is not a finite percentage

 @example
 ```ts
 parsePercentagePosition('25%'); // 0.25
 parsePercentagePosition('12.5%'); // 0.125
 ```
 */
export function parsePercentagePosition(rawPosition: string,): number {
  /**
   Stored position without surrounding whitespace.
   */
  const trimmedPosition = rawPosition.trim();
  if (!trimmedPosition.endsWith('%',))
    throw new InvalidTextPositionError({ rawPosition, });
  /**
   Numeric text before the percent suffix.
   */
  const numberText = trimmedPosition.slice(
    0,
    -1,
  );
  if (!isDecimalNumberText(numberText,))
    throw new InvalidTextPositionError({ rawPosition, });
  /**
   Parsed percentage value before conversion to a fraction.
   */
  const percentage = Number(numberText,);
  if (!Number.isFinite(percentage,))
    throw new InvalidTextPositionError({ rawPosition, });
  return percentage / PERCENT_DIVISOR;
}

//endregion Percentage position parsing

/**
 Returns the computed root font size in pixels.
 
 Falls back to {@link DEFAULT_ROOT_FONT_SIZE_PX} when the computed
 style is unavailable or zero.
 
 @returns root font size in pixels
 
 @example
 ```ts
 const rootPx = getRootFontSizePx();
 const textSizePx = TEXT_FONT_SIZE_REM * rootPx;
 ```
 */
export function getRootFontSizePx(): number {
  return Number(
    getComputedStyle(document.documentElement,)
      .fontSize,
  )
    || DEFAULT_ROOT_FONT_SIZE_PX;
}

//region Text entry reading

/**
 Parsed text entry data ready for export rendering.
 
 @example
 ```ts
 const entries = readTextEntries({ textLayer });
 for (const e of entries) {
   ctx.fillText(e.value, e.xFraction * cw, e.yFraction * ch);
 }
 ```
 */
export type ExportTextEntry = {
  /**
   Non-empty text content
   */
  readonly value: string;
  /**
   Horizontal position as 0..1 fraction
   */
  readonly xFraction: number;
  /**
   Vertical position as 0..1 fraction
   */
  readonly yFraction: number;
  /**
   Font size in pixels
   */
  readonly fontSizePx: number;
  /**
   CSS color string
   */
  readonly color: string;
};

/**
 Raw text entry fields needed to build an {@link ExportTextEntry}.
 
 Abstracts over DOM inputs and serialized data so the resolution
 logic runs once in {@link resolveExportEntry}.
 */
type RawEntryFields = {
  /**
   Text content
   */
  readonly value: string;
  /**
   CSS percentage string for horizontal position
   */
  readonly insetInlineStart: string;
  /**
   CSS percentage string for vertical position
   */
  readonly insetBlockStart: string;
  /**
   Font size in pixels as numeric string; absent when unset
   */
  readonly fontSize?: string;
  /**
   CSS color string; absent when unset
   */
  readonly color?: string;
};

/**
 Resolves raw text entry fields into an export-ready entry.
 
 Applies font size and color fallbacks, parses percentage positions
 to fractions, and returns a normalized {@link ExportTextEntry}.
 
 @param raw - raw entry fields from DOM or serialized data
 
 @param defaultFontSizePx - fallback font size in pixels
 
 @returns resolved export entry
 */
function resolveExportEntry(
  {
    raw,
    defaultFontSizePx,
  }: {
    readonly raw: RawEntryFields;
    readonly defaultFontSizePx: number;
  },
): ExportTextEntry {
  /**
   Per-entry font size, falling back to CSS default
   */
  const fontSizePx = ((raw.fontSize
    !== undefined) && (raw.fontSize
      !== ''))
    ? Number(raw.fontSize,)
    : defaultFontSizePx;
  /**
   Per-entry color, falling back to CSS default
   */
  const color = ((raw.color
    !== undefined) && (raw.color
      !== ''))
    ? raw.color
    : TEXT_COLOR;

  return {
    value: raw.value,
    xFraction: parsePercentagePosition(raw.insetInlineStart,),
    yFraction: parsePercentagePosition(raw.insetBlockStart,),
    fontSizePx,
    color,
  };
}

/**
 Filters and resolves raw entry fields into export-ready entries.
 
 Computes the default font size once, skips empty entries, and
 delegates to {@link resolveExportEntry} for each valid entry.
 
 @param raws - iterable of raw entry fields
 
 @returns array of parsed text entries ready for export
 */
function resolveExportEntries(raws: Iterable<RawEntryFields>,): ExportTextEntry[] {
  /**
   Default text font size in pixels
   */
  const defaultFontSizePx = TEXT_FONT_SIZE_REM * getRootFontSizePx();
  /**
   Output array filled as raws stream through, so empty entries can be silently dropped.
   */
  const entries: ExportTextEntry[] = [];

  for (const raw of raws) {
    if (raw.value
      .trim()
      === '')
      continue;
    entries.push(resolveExportEntry({
      raw,
      defaultFontSizePx,
    },),);
  }

  return entries;
}

/**
 Reads finalized text entries from the text layer DOM.
 
 Parses percentage positions to fractions, resolves per-input
 font size and color (falling back to defaults), and filters
 out empty entries.
 
 @param textLayer - text layer div containing `.text-input` elements
 
 @returns array of parsed text entries ready for export
 
 @example
 ```ts
 const entries = readTextEntries({ textLayer });
 ```
 */
export function readTextEntries({ textLayer, }: {
  readonly textLayer: HTMLDivElement;
},): ExportTextEntry[] {
  /**
   Live `NodeList` captured here so {@link Array.from} can map each entry to its raw shape.
   */
  const inputs = textLayer.querySelectorAll<HTMLInputElement>('.text-input',);

  return resolveExportEntries(
    Array.from(
      inputs,
      function toRaw(input,): RawEntryFields {
        /**
         Pulled out so each dataset value can be spread in only when present (exactOptionalPropertyTypes).
         */
        const {
          fontSize,
          color,
        } = input.dataset;
        return {
          value: input.value,
          insetInlineStart: input.style
            .insetInlineStart,
          insetBlockStart: input.style
            .insetBlockStart,
          ...((fontSize === undefined) ? {} : { fontSize, }),
          ...((color === undefined) ? {} : { color, }),
        };
      },
    ),
  );
}

/**
 Converts serialized text entry data to export-ready entries.
 
 Used by multi-page PDF export where text entries are read from
 saved page state rather than the live DOM.
 
 @param serialized - serialized text entry data from page state
 
 @returns array of parsed text entries ready for export
 
 @example
 ```ts
 const entries = textEntriesToExport(page.textEntries);
 ```
 */
export function textEntriesToExport(
  serialized: readonly TextEntryData[],
): ExportTextEntry[] {
  return resolveExportEntries(
    serialized.map(function toRaw(entry,): RawEntryFields {
      return {
        value: entry.value,
        insetInlineStart: entry.insetInlineStart,
        insetBlockStart: entry.insetBlockStart,
        ...(entry.fontSize ? { fontSize: entry.fontSize, } : {}),
        ...(entry.color ? { color: entry.color, } : {}),
      };
    },),
  );
}

//endregion Text entry reading
