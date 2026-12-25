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
   Drawing context of that pixel.
   */
  const context = canvas.getContext(
    '2d',
    { willReadFrequently: true, },
  );
  if (context === null)
    throw new Error('this browser gives no 2d canvas to mix colours on',);

  /**
   Background colours from the element outwards.
   */
  const backgrounds: string[] = [];
  for (let current: Element | null = element; current !== null;) {
    backgrounds.push(getComputedStyle(current,).backgroundColor,);
    /**
     Tree the current element lives in, which is a shadow root inside a web component.
     */
    const root: Node = current.getRootNode();
    current = current.assignedSlot
      ?? current.parentElement
      ?? ((root instanceof ShadowRoot) ? root.host : null);
  }

  /**
   Paints one colour over the pixel and reads the mix back as red, green, blue and alpha.
   */
  function paintedOver(color: string,): Uint8ClampedArray {
    /* oxlint-disable typescript/no-non-null-assertion -- narrowed to non-null before this function was declared */
    context!.fillStyle = color;
    context!.fillRect(
      0,
      0,
      1,
      1,
    );
    return context!.getImageData(
      0,
      0,
      1,
      1,
    ).data;
    /* oxlint-enable typescript/no-non-null-assertion */
  }

  /**
   Channel value of an opaque pixel.
   */
  const OPAQUE = 255;
  /**
   Mix of every background, the outermost painted first.
   */
  let behind = new Uint8ClampedArray([0, 0, 0, 0,],);
  for (const color of backgrounds.toReversed())
    behind = new Uint8ClampedArray(paintedOver(color,),);
  if (behind[3] !== OPAQUE)
    throw new Error('nothing opaque is painted behind the text, so its contrast is not known',);
  /**
   Text colour mixed over those backgrounds.
   */
  const ink = paintedOver(getComputedStyle(element,).color,);

  /**
   Relative luminance of one opaque pixel, as WCAG 2 defines it from sRGB channels.
   */
  function luminance(pixel: Uint8ClampedArray,): number {
    /**
     Linear-light value of red, green and blue.
     */
    const [red = 0, green = 0, blue = 0,] = [...pixel.subarray(0, 3,),].map(function linear(channel: number,): number {
      /**
       Channel as a fraction of full.
       */
      const fraction = channel / OPAQUE;
      return fraction <= 0.040_45 ? fraction / 12.92 : ((fraction + 0.055) / 1.055) ** 2.4;
    },);
    return (0.212_6 * red) + (0.715_2 * green) + (0.072_2 * blue);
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
  return {
    ratio: (Math.max(behindLuminance, inkLuminance,) + FLARE) / (Math.min(behindLuminance, inkLuminance,) + FLARE),
    backgroundIsDarker: behindLuminance < inkLuminance,
  };
}
