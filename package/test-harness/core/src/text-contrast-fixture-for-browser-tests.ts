/**
 Reads how readable one element's text is against what is painted behind it, in a real browser.

 A browser test hands the function to `locator.evaluate`, which sends its source to the page,
 so the function holds everything it uses and imports nothing.

 It reads background colours only: a background image, a gradient, a sibling painted underneath
 and `opacity` are not seen.

 @module
 */

/**
 What one element's text looks like against what is painted behind it.
 */
export type TextContrast = {
  /**
   WCAG 2 contrast ratio, from one for text that cannot be told from what is behind it
   to twenty-one for black on white.
   */
  readonly ratio: number;
  /**
   Whether what is behind the text is darker than the text, as a dark scheme paints it.
   */
  readonly backgroundIsDarker: boolean;
};

/**
 Measures the contrast of one element's text colour against the background colours behind it,
 following slots and shadow roots out to the document and mixing translucent layers.

 @param element - element whose text is judged

 @returns contrast ratio and which side is darker

 @throws Error when no canvas is available, or when nothing opaque is painted behind the text

 @example
 ```ts
 const { ratio } = await page.getByRole('heading').evaluate(textContrastAgainstItsBackground);
 expect(ratio).toBeGreaterThanOrEqual(4.5);
 ```
 */
export function textContrastAgainstItsBackground(element: Element,): TextContrast {
  /**
   One-pixel canvas on which the browser itself parses and mixes the colours.
   */
  const canvas = document.createElement('canvas',);
  canvas.width = 1;
  canvas.height = 1;
  /**
   Drawing context of that pixel, absent where the browser gives none.
   */
  const context = canvas.getContext(
    '2d',
    { willReadFrequently: true, },
  );
  if (context === null)
    throw new Error('this browser gives no 2d canvas to mix colours on',);
  /**
   The same context under a type that stays narrowed inside the helper.
   */
  const surface: CanvasRenderingContext2D = context;

  /**
   Background colours from the element outwards.
   */
  const backgrounds: string[] = [];
  /**
   The element and every box it is painted in, grown outwards while it is walked.
   */
  const boxes: Element[] = [element,];
  for (const current of boxes) {
    /**
     Colours the browser computed for this box.
     */
    const style = getComputedStyle(current,);
    backgrounds.push(style.backgroundColor,);
    /**
     Box this one is painted in: its slot or its parent, absent for the top of a tree.
     */
    const parent = current.assignedSlot
      ?? current.parentElement;
    /**
     Tree the current element lives in, which is a shadow root inside a web component.
     */
    const root = current.getRootNode();
    if (parent !== null)
      boxes.push(parent,);
    else if (root instanceof ShadowRoot)
      boxes.push(root.host,);
  }

  /**
   Paints one colour over what the pixel already holds.

   @param color - any colour the browser computed
   */
  function paint(color: string,): void {
    surface.fillStyle = color;
    surface.fillRect(
      0,
      0,
      1,
      1,
    );
  }

  /**
   Reads the pixel back.

   @returns red, green, blue and alpha
   */
  function pixel(): number[] {
    /**
     Channels of the pixel as painted so far.
     */
    const { data, } = surface.getImageData(
      0,
      0,
      1,
      1,
    );
    return [...data,];
  }

  /**
   Channel value of an opaque or full pixel.
   */
  const FULL = 255;
  // The outermost background goes down first.
  for (const color of backgrounds.toReversed())
    paint(color,);
  /**
   Mix of every background.
   */
  const behind = pixel();
  if (behind.at(-1,) !== FULL)
    throw new Error('nothing opaque is painted behind the text, so its contrast is not known',);
  /**
   Text colour of the judged element.
   */
  const { color: textColor, } = getComputedStyle(element,);
  paint(textColor,);
  /**
   Text colour mixed over those backgrounds.
   */
  const ink = pixel();

  /**
   Relative luminance of one opaque pixel, as WCAG 2 defines it from sRGB channels.

   @param channels - red, green, blue and alpha

   @returns luminance from zero for black to one for white
   */
  function luminance(channels: readonly number[],): number {
    /**
     Largest channel fraction that sRGB maps to linear light by division alone.
     */
    const LINEAR_THRESHOLD = 0.04045;
    /**
     Divisor of that dark part of the curve.
     */
    const LINEAR_DIVISOR = 12.92;
    /**
     Offset of the power part of the curve.
     */
    const GAMMA_OFFSET = 0.055;
    /**
     Divisor of the power part of the curve.
     */
    const GAMMA_DIVISOR = 1.055;
    /**
     Exponent of the power part of the curve.
     */
    const GAMMA = 2.4;
    /**
     Share of red in luminance.
     */
    const RED_WEIGHT = 0.2126;
    /**
     Share of green in luminance.
     */
    const GREEN_WEIGHT = 0.7152;
    /**
     Share of blue in luminance.
     */
    const BLUE_WEIGHT = 0.0722;
    /**
     Red, green and blue in linear light; a pixel always has all three.
     */
    const [
      red = 0,
      green = 0,
      blue = 0,
    ] = channels.map(function toLinear(channel: number,): number {
      /**
       Channel as a fraction of full.
       */
      const fraction = channel / FULL;
      return fraction <= LINEAR_THRESHOLD
        ? fraction / LINEAR_DIVISOR
        : ((fraction + GAMMA_OFFSET) / GAMMA_DIVISOR) ** GAMMA;
    },);
    return (RED_WEIGHT * red)
      + (GREEN_WEIGHT * green)
      + (BLUE_WEIGHT * blue);
  }

  /**
   Luminance behind the text.
   */
  const behindLuminance = luminance(behind,);
  /**
   Luminance of the text itself.
   */
  const inkLuminance = luminance(ink,);
  /**
   Flare term WCAG 2 adds to both sides.
   */
  const FLARE = 0.05;
  /**
   Luminance of the lighter side with the flare.
   */
  const lighter = Math.max(
    behindLuminance,
    inkLuminance,
  ) + FLARE;
  /**
   Luminance of the darker side with the flare.
   */
  const darker = Math.min(
    behindLuminance,
    inkLuminance,
  ) + FLARE;
  return {
    ratio: lighter / darker,
    backgroundIsDarker: behindLuminance < inkLuminance,
  };
}
