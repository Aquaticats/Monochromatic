/*
 The in-page probe is one function the browser evaluates as source text
 ({@link measurePageCallSource}), so it cannot be split across files without breaking what travels
 to the page: every helper it needs is declared inside it. That is why this file waives the code
 line budget, and `sweep/README.md` section "Why the probe carries a line-limit suppression" says
 the same to a reader; every other rule still applies.
 */
/* oxlint-disable eslint/max-lines */

/**
 The in-page probe the sweep evaluates in each loaded page.

 The browser cannot load a module, so {@link measurePage} travels to it as source text
 ({@link measurePageCallSource}): it reads nothing outside its own body and its parameters, and
 every helper it needs is declared inside it. Node strips this file's types before the string is
 built, so what the page receives is plain JavaScript, and every type below is erased.

 What one load measures, each item the design's step 10 names:
 horizontal overflow and the elements that cause it,
 every text run's computed colour beside the background painted behind it, with the contrast
 ratio and the ratio its font size needs,
 the colour custom properties the document itself declares,
 and accessible names that more than one element carries.

 @module
 */

/**
 One element whose painted box runs past the viewport.

 @internal
 */
export type OverflowOffender = {
  /**
   Lower-case tag name.
   */
  readonly tag: string;
  /**
   First 80 characters of the class attribute, empty for an SVG element's object value.
   */
  readonly className: string;
  /**
   First 60 characters of the element's own text, whitespace collapsed.
   */
  readonly text: string;
  /**
   Left edge in CSS pixels, rounded.
   */
  readonly left: number;
  /**
   Right edge in CSS pixels, rounded.
   */
  readonly right: number;
};

/**
 One text run whose measured contrast falls short of what its font size needs.

 @internal
 */
export type LowContrastReading = {
  /**
   Lower-case tag name.
   */
  readonly tag: string;
  /**
   First 80 characters of the class attribute.
   */
  readonly className: string;
  /**
   First 50 characters of the run's text, whitespace collapsed.
   */
  readonly text: string;
  /**
   Contrast ratio, rounded to two decimals.
   */
  readonly ratio: number;
  /**
   Ratio the run needs: 3 for large text, 4.5 otherwise.
   */
  readonly needed: number;
  /**
   Computed font size in CSS pixels.
   */
  readonly fontSizePx: number;
  /**
   Whether the computed font weight reaches 700, which lowers the large-text threshold.
   */
  readonly bold: boolean;
  /**
   The computed colour, as the browser serializes it.
   */
  readonly colour: string;
  /**
   The opaque colour painted behind the run, as `rgb(r, g, b)`.
   */
  readonly background: string;
};

/**
 One colour custom property the document declares on its root element.

 @internal
 */
export type TokenColour = {
  /**
   The property name, leading dashes included.
   */
  readonly name: string;
  /**
   The computed value, trimmed.
   */
  readonly value: string;
};

/**
 One accessible name that more than one element of the page carries.

 @internal
 */
export type DuplicateName = {
  /**
   The shared name, whitespace collapsed and cut to 80 characters.
   */
  readonly name: string;
  /**
   How many elements carry it.
   */
  readonly count: number;
  /**
   Up to four of those elements, as `tag.class-name`.
   */
  readonly elements: readonly string[];
};

/**
 One image the browser could not decode.

 A file whose bytes no image decoder reads, such as a Git LFS pointer served as an `.avif`, answers its
 request with 200 and leaves no console line, so neither the request list nor the console shows it: the
 publish of 2026-12-04 served every image of the site that way. The image element's `decode()` is the one
 place the failure shows.

 @internal
 */
export type BrokenImage = {
  /**
   The address the element fetched, cut to 200 characters.
   */
  readonly source: string;
  /**
   The element's alternative text, which a visitor sees in the picture's place.
   */
  readonly alternative: string;
  /**
   What `decode()` rejected with.
   */
  readonly reason: string;
};

/**
 One colour as sRGB bytes with an alpha from 0 to 1.

 Declared here rather than written beside each helper, because the probe's helpers take one colour
 shape; a type is erased before the probe travels to the page.

 @internal
 */
export type RgbaColour = {
  /**
   Red byte, 0 to 255.
   */
  readonly r: number;
  /**
   Green byte, 0 to 255.
   */
  readonly g: number;
  /**
   Blue byte, 0 to 255.
   */
  readonly b: number;
  /**
   Alpha, 0 to 1.
   */
  readonly a: number;
};

/**
 One opaque colour as sRGB bytes.

 @internal
 */
export type RgbColour = {
  /**
   Red byte, 0 to 255.
   */
  readonly r: number;
  /**
   Green byte, 0 to 255.
   */
  readonly g: number;
  /**
   Blue byte, 0 to 255.
   */
  readonly b: number;
};

/**
 Everything one page load measured.

 @internal
 */
export type PageMetrics = {
  /**
   Path the page was loaded at, as the browser reports it.
   */
  readonly path: string;
  /**
   Document title.
   */
  readonly title: string;
  /**
   The `lang` attribute of the root element.
   */
  readonly lang: string;
  /**
   The colour scheme the page itself reports, which must match the arm's.
   */
  readonly colourScheme: 'light' | 'dark';
  /**
   Viewport width the page itself reports, in CSS pixels.
   */
  readonly viewportWidth: number;
  /**
   Scroll width of the scrolling element, or -1 when the page has none.
   */
  readonly scrollWidth: number;
  /**
   How far the page runs past the viewport; 0 or less means it does not.
   */
  readonly overflowPx: number;
  /**
   Up to twelve offenders, widest first.
   */
  readonly overflowOffenders: readonly OverflowOffender[];
  /**
   Every offender found, which can exceed the listed ones.
   */
  readonly overflowOffenderCount: number;
  /**
   How many text runs the contrast pass looked at.
   */
  readonly textRunsMeasured: number;
  /**
   Up to forty runs below their needed ratio.
   */
  readonly lowContrast: readonly LowContrastReading[];
  /**
   Every run below its needed ratio, which can exceed the listed ones.
   */
  readonly lowContrastCount: number;
  /**
   Colour custom properties the root element declares, at most eighty.
   */
  readonly tokens: readonly TokenColour[];
  /**
   Up to ten names carried by more than one element.
   */
  readonly duplicateNames: readonly DuplicateName[];
  /**
   Every such name, which can exceed the listed ones.
   */
  readonly duplicateNameCount: number;
  /**
   Up to twenty images the browser could not decode, in document order.
   */
  readonly brokenImages: readonly BrokenImage[];
  /**
   Every such image, which can exceed the listed ones.
   */
  readonly brokenImageCount: number;
  /**
   `document.fonts.status` when the probe ran.
   */
  readonly fontsStatus: string;
};

/**
 How many offenders, low-contrast runs, tokens and duplicate names a measurement keeps.

 Counts are carried beside the lists, so a page with more offenders than a list holds still says
 how many it found. The probe receives these through its call, because it is serialized alone and
 could read no module-level constant.

 @internal
 */
export const PROBE_LIST_LIMITS = {
  offenders: 12,
  lowContrast: 40,
  tokens: 80,
  duplicateNames: 10,
  brokenImages: 20,
} as const;

/**
 How the sweep calls {@link measurePage}.

 @internal
 */
export type ProbeOptions = {
  /**
   How long layout and fonts get to settle before the measuring starts.
   */
  readonly settleMilliseconds: number;
  /**
   How many of each list the measurement keeps.
   */
  readonly listLimits: typeof PROBE_LIST_LIMITS;
};

/**
 Builds the source text that calls {@link measurePage} in the page with the given options.

 @param options - Settle time and list limits the page is measured under.

 @returns One expression the browser evaluates.

 @example
 ```ts
 const source = measurePageCallSource({ settleMilliseconds: 250, listLimits: PROBE_LIST_LIMITS });
 ```
 */
export function measurePageCallSource(options: ProbeOptions,): string {
  return `(${measurePage.toString()})(${JSON.stringify(options,)})`;
}

/**
 Measures one loaded page.

 Sent to the browser as source by {@link measurePageCallSource}, so it stays self-contained: no
 import, no module-level helper, and no type that survives the stripping.

 @param options - Settle time and list limits the page is measured under.

 @returns What the page measured.

 @example
 ```ts
 const metrics = await measurePage({ settleMilliseconds: 250, listLimits: PROBE_LIST_LIMITS });
 ```
 */
export async function measurePage(options: ProbeOptions,): Promise<PageMetrics> {
  /*
   These limits are declared inside the probe rather than beside the file, because the probe
   travels to the page alone: a module-level constant would be a name the page cannot resolve.
   */
  /**
   How many characters of an element's class attribute a reading keeps.
   */
  const CLASS_NAME_LIMIT = 80;
  /**
   How many characters of an element's text an offender line keeps.
   */
  const OFFENDER_TEXT_LIMIT = 60;
  /**
   How many characters of a text run a contrast reading keeps.
   */
  const RUN_TEXT_LIMIT = 50;
  /**
   The smallest font size, in CSS pixels, at which text counts as large for contrast.
   */
  const LARGE_TEXT_PIXELS = 24;
  /**
   The smallest font size, in CSS pixels, at which bold text counts as large for contrast.
   */
  const LARGE_BOLD_TEXT_PIXELS = 18.66;
  /**
   The contrast a large text run needs, from WCAG 1.4.3.
   */
  const LARGE_TEXT_CONTRAST = 3;
  /**
   The contrast every other text run needs, from WCAG 1.4.3.
   */
  const BODY_TEXT_CONTRAST = 4.5;

  /**
   How many characters of an image's address a reading keeps.
   */
  const IMAGE_SOURCE_LIMIT = 200;

  /**
   The index of a pixel's alpha byte among the four a canvas reports, after red, green and blue.
   */
  const ALPHA_BYTE_INDEX = 3;

  /**
   The channel value, scaled to 0 to 1, below which an sRGB channel is linear rather than gamma-encoded.

   WCAG 2.1 states the knee as 0.03928 in its definition of relative luminance, below which a channel is divided by
   12.92 and above which it is offset by 0.055, divided by 1.055 and raised to 2.4.
   */
  const SRGB_LINEAR_KNEE = 0.03928;

  /**
   The divisor of an sRGB channel at or below the knee, from the same definition.
   */
  const SRGB_LINEAR_DIVISOR = 12.92;

  /**
   The offset an sRGB channel above the knee carries before it is gamma-encoded, from the same definition.
   */
  const SRGB_GAMMA_OFFSET = 0.055;

  /**
   The divisor that offset channel carries, from the same definition.
   */
  const SRGB_GAMMA_DIVISOR = 1.055;

  /**
   The exponent an sRGB channel above the knee is raised to, from the same definition.
   */
  const SRGB_GAMMA_EXPONENT = 2.4;

  /**
   How much a red channel counts towards relative luminance, from WCAG 2.1's own coefficients.
   */
  const LUMINANCE_RED_WEIGHT = 0.2126;

  /**
   How much a green channel counts towards relative luminance, from the same coefficients.
   */
  const LUMINANCE_GREEN_WEIGHT = 0.7152;

  /**
   How much a blue channel counts towards relative luminance, from the same coefficients.
   */
  const LUMINANCE_BLUE_WEIGHT = 0.0722;

  /**
   What each luminance carries before it is compared, from WCAG 2.1's definition of a contrast ratio.
   */
  const CONTRAST_RATIO_OFFSET = 0.05;

  /**
   The alpha at which a background counts as opaque, so the layers behind it change nothing.

   A canvas reports an opaque colour as 255 of 255, so the threshold only has to sit above the rounding the byte
   division leaves, and below any alpha a page can write.
   */
  const OPAQUE_ALPHA = 0.999;

  /**
   The font weight at which a run counts as bold, which lowers the size at which text counts as large.
   */
  const BOLD_FONT_WEIGHT = 700;

  /**
   How many of a duplicated name's elements one reading names.
   */
  const DUPLICATE_NAME_ELEMENTS_LIMIT = 4;

  /**
   Every character a run of whitespace may hold, each of which collapses to one space.
   */
  const WHITESPACE_CHARACTERS: readonly string[] = [
    '\n',
    '\r',
    '\t',
    '\u000B',
    '\f',
    '\u00A0',
  ];

  /**
   The settle wait's settlement, which the timer below resolves once layout and fonts have had their time.
   */
  const settled = Promise.withResolvers<void>();
  setTimeout(
    settled.resolve,
    options.settleMilliseconds,
  );
  await settled.promise;

  /*
   Every image is asked to load now, those below the fold included, and then to decode, so an image
   the page would only fetch on scrolling is judged too.
   */
  /**
   Every image element of the page, in document order.
   */
  const images = [...document.images,];
  for (const image of images)
    image.loading = 'eager';
  /**
   Each image's readings: none for one that decoded, one for one that did not.
   */
  const imageReadings = await Promise.all(images.map(async function judgeImage(image,): Promise<readonly BrokenImage[]> {
    try {
      await image.decode();
      return [];
    }
    catch (error) {
      return [
        {
          source: (image.currentSrc === '' ? image.src : image.currentSrc).slice(
            0,
            IMAGE_SOURCE_LIMIT,
          ),
          alternative: image.alt,
          reason: String(error,),
        },
      ];
    }
  },),);
  /**
   The images that did not decode, in document order.
   */
  const brokenImages = imageReadings.flat();

  /**
   Root element, whose `lang` and custom properties the measurement reports.
   */
  const root = document.documentElement;
  /**
   Scrolling element, whose width says whether the page runs past the viewport.
   */
  const scrolling = document.scrollingElement;
  /**
   Viewport width the page itself reports.
   */
  const viewportWidth = window.innerWidth;
  /**
   Scroll width of the page, or -1 when it has no scrolling element.
   */
  const scrollWidth = scrolling === null ? -1 : scrolling.scrollWidth;
  /**
   How far the page runs past the viewport, negative when it does not.
   */
  const overflowPx = scrolling === null ? -1 : scrollWidth - viewportWidth;

  /**
   Collapses runs of whitespace to single spaces without a regular expression.

   @param value - Text as an element holds it, with whatever whitespace it was written with.

   @returns The text with every run of whitespace turned into one space, and none at either end.
   */
  function normalizedText(value: string,): string {
    /**
     The text with every non-space whitespace character turned into a space.
     */
    const singleSpaced = WHITESPACE_CHARACTERS.reduce(
      function withSpaces(
        text,
        character,
      ) {
        return text.replaceAll(
          character,
          ' ',
        );
      },
      value,
    );
    return singleSpaced.split(' ',)
      .filter(function hasText(word,) {
        return word !== '';
      },)
      .join(' ',);
  }

  /**
   Describes an element the report has to name.

   @param element - The element a reading or a finding is about.

   @returns Its lower-case tag name, its class attribute and the start of its text.
   */
  function describe(element: Element,): {
    readonly tag: string;
    readonly className: string;
    readonly text: string
  } {
    /**
     The class attribute as written, which an SVG element keeps as an object.
     */
    const rawClassName = element.className;
    /**
     The class attribute when it is a string, empty otherwise.
     */
    const className = (typeof rawClassName) === 'string' ? rawClassName.slice(
      0,
      CLASS_NAME_LIMIT,
    ) : '';
    return {
      tag: element.tagName
        .toLowerCase(),
      className,
      text: normalizedText(element.textContent ?? '',)
        .slice(
        0,
        OFFENDER_TEXT_LIMIT,
        ),
    };
  }

  /* oxlint-disable unicorn/consistent-function-scoping -- the probe travels to the page as source text, so a helper declared outside it would be a name the page cannot resolve */
  /**
   Whether an element paints at all, so hidden furniture is left out of every count.

   @param element - The element to judge.

   @returns Whether its box has an area and its computed style paints it.
   */
  function paintsBox(element: Element,): boolean {
    /**
     The element's painted box.
     */
    const box = element.getBoundingClientRect();
    if ((box.width === 0) && (box.height === 0)) return false;
    /**
     The element's computed style.
     */
    const style = getComputedStyle(element,);
    return (style.visibility !== 'hidden') && (style.display !== 'none')
      && (style.opacity !== '0');
  }
  /* oxlint-enable unicorn/consistent-function-scoping */

  /**
   One-pixel canvas that turns any CSS colour syntax into sRGB bytes.
   */
  const colourCanvas = document.createElement('canvas',);
  colourCanvas.width = 1;
  colourCanvas.height = 1;
  /**
   The canvas's 2d context, or nothing when the platform refuses one.
   */
  const maybeColourContext = colourCanvas.getContext(
    '2d',
    { willReadFrequently: true, },
  );
  if (maybeColourContext === null) {
    throw new Error('a 2d canvas context is needed to read computed colours',);
  }
  /**
   The canvas's 2d context, non-null so the helpers below can close over it.
   */
  const colourContext = maybeColourContext;
  /**
   Colours already read, so one page reads each distinct colour once.
   */
  const colourCache = new Map<string, RgbaColour>();

  /**
   Reads any CSS colour syntax to sRGB bytes and an alpha in 0 to 1, through the canvas.

   @param colour - The colour as the browser serializes it, such as `rgb(0, 0, 0)`.

   @returns Its three channel bytes and its alpha.
   */
  function shadeOf(colour: string,): RgbaColour {
    /**
     The colour's bytes when this page has already read it.
     */
    const cached = colourCache.get(colour,);
    if (cached !== undefined) return cached;
    colourContext.clearRect(
      0,
      0,
      1,
      1,
    );
    colourContext.fillStyle = '#000000';
    colourContext.fillStyle = colour;
    colourContext.fillRect(
      0,
      0,
      1,
      1,
    );
    /**
     The one painted pixel's four channels.
     */
    const bytes = colourContext.getImageData(
      0,
      0,
      1,
      1,
    )
      .data;
    /**
     The colour as bytes with an alpha, which every ratio is computed from.
     */
    const shade = {
      r: bytes[0] ?? 0,
      g: bytes[1] ?? 0,
      b: bytes[2] ?? 0,
      a: (bytes[ALPHA_BYTE_INDEX] ?? 0) / 255,
    };
    colourCache.set(
      colour,
      shade,
    );
    return shade;
  }

  /**
   One channel's contribution to WCAG relative luminance.

   @param value - The channel as the canvas reports it, 0 to 255.

   @returns The channel's contribution, linear below the knee and gamma-encoded above it.
   */
  function channel(value: number,): number {
    /**
     The channel scaled to 0 to 1, which the luminance curve takes.
     */
    const scaled = value / 255;
    if (scaled <= SRGB_LINEAR_KNEE) return scaled / SRGB_LINEAR_DIVISOR;
    return ((scaled + SRGB_GAMMA_OFFSET) / SRGB_GAMMA_DIVISOR) ** SRGB_GAMMA_EXPONENT;
  }

  /**
   WCAG relative luminance of an opaque colour.

   @param shade - The colour's three channel bytes.

   @returns Its luminance, from 0 for black to 1 for white.
   */
  function luminance(shade: RgbColour,): number {
    return (LUMINANCE_RED_WEIGHT * channel(shade.r,)) + (LUMINANCE_GREEN_WEIGHT * channel(shade.g,))
      + (LUMINANCE_BLUE_WEIGHT * channel(shade.b,));
  }

  /**
   Contrast ratio between two opaque colours, from 1 to 21.

   @returns The ratio the two luminances reach.
   */
  function contrastRatio(
    {
      one,
      other,
    }: {
      readonly one: RgbColour;
      readonly other: RgbColour;
    },
  ): number {
    /**
     Luminance of the first colour.
     */
    const oneLuminance = luminance(one,);
    /**
     Luminance of the second colour.
     */
    const otherLuminance = luminance(other,);
    /**
     The brighter of the two luminances.
     */
    const lighter = Math.max(
      oneLuminance,
      otherLuminance,
    );
    /**
     The darker of the two luminances.
     */
    const darker = Math.min(
      oneLuminance,
      otherLuminance,
    );
    return (lighter + CONTRAST_RATIO_OFFSET) / (darker + CONTRAST_RATIO_OFFSET);
  }

  /**
   Composites one translucent shade over an opaque one.

   @returns The colour the page paints where the two meet.
   */
  function over(
    {
      foreground,
      background,
    }: {
      readonly foreground: RgbaColour;
      readonly background: RgbColour;
    },
  ): RgbColour {
    return {
      r: (foreground.r * foreground.a) + (background.r * (1 - foreground.a)),
      g: (foreground.g * foreground.a) + (background.g * (1 - foreground.a)),
      b: (foreground.b * foreground.a) + (background.b * (1 - foreground.a)),
    };
  }

  /**
   The background layers painted behind an element, nearest first, which stops at the page's own
   opaque background or at the root.

   @param element - The element whose background stack is read.

   @returns Every layer that shows through, nearest first.
   */
  function backgroundLayersOf(element: Element,): RgbaColour[] {
    /**
     The element's computed style.
     */
    const style = getComputedStyle(element,);
    /**
     The element's own background, transparent when it paints none.
     */
    const own = shadeOf(style.backgroundColor,);
    /**
     The element's own layer, empty when it paints no background.
     */
    const mine = own.a > 0 ? [own,] : [];
    /**
     The element whose background lies behind this one's, absent at the root.
     */
    const parent = element.parentElement;
    if ((own.a >= OPAQUE_ALPHA) || (parent === null)) return mine;
    return [
      ...mine,
      ...backgroundLayersOf(parent,),
    ];
  }

  /**
   Composites one layer of the background stack over everything behind it.

   @returns The opaque colour the layers from this depth out reach.
   */
  function compositedOver(
    {
      layers,
      index,
    }: {
      readonly layers: readonly RgbaColour[];
      readonly index: number;
    },
  ): RgbColour {
    /**
     The layer at this depth, absent once the stack is exhausted.
     */
    const layer = layers[index];
    /**
     The page's own white, which a page that paints nothing shows.
     */
    const base = {
      r: 255,
      g: 255,
      b: 255,
    };
    if (layer === undefined) return base;
    return over({
      foreground: layer,
      background: compositedOver({
        layers,
        index: index + 1,
      },),
    },);
  }

  /**
   The opaque colour painted behind an element: its own background layers composited over the page's.

   @param element - The element whose background is painted.

   @returns The colour a run inside it is read against.
   */
  function backgroundBehind(element: Element,): RgbColour {
    return compositedOver({
      layers: backgroundLayersOf(element,),
      index: 0,
    },);
  }

  /* oxlint-disable unicorn/consistent-function-scoping -- the probe travels to the page as source text, so a helper declared outside it would be a name the page cannot resolve */
  /**
   Whether an element paints direct text of its own, which is what a contrast reading needs.

   @param element - The element to judge.

   @returns Whether a text node of its own carries anything but whitespace.
   */
  function paintsText(element: Element,): boolean {
    for (const node of element.childNodes) {
      if ((node.nodeType === Node.TEXT_NODE) && ((node.textContent ?? '').trim() !== '')) return true;
    }
    return false;
  }
  /* oxlint-enable unicorn/consistent-function-scoping */

  /**
   Every element whose box runs past the viewport, widest first.
   */
  const overflowOffenders: OverflowOffender[] = [];
  if (overflowPx > 0) {
    for (const element of document.querySelectorAll<HTMLElement>('body *',)) {
      /**
       The element's painted box.
       */
      const box = element.getBoundingClientRect();
      if ((box.width === 0) && (box.height === 0)) continue;
      if ((box.right <= (viewportWidth
        + 1)) && (box.left >= (-1))) continue;
      overflowOffenders.push({
        ...describe(element,),
        left: Math.round(box.left,),
        right: Math.round(box.right,),
      },);
    }
    overflowOffenders.sort(function widestFirst(
      one,
      other,
    ) {
      return other.right - one.right;
    },);
  }

  /**
   Every text run measured below the ratio its size needs, lowest ratio first.
   */
  const lowContrast: LowContrastReading[] = [];
  /**
   Every text run the contrast pass looked at, which its count is read from.
   */
  const textRuns = new Set<Element>();
  for (const element of document.querySelectorAll<HTMLElement>('body *',)) {
    if ((!paintsText(element,)) || (!paintsBox(element,))) continue;
    textRuns.add(element,);
    /**
     The element's computed style.
     */
    const style = getComputedStyle(element,);
    /**
     The colour the run is painted in, with its alpha.
     */
    const foreground = shadeOf(style.color,);
    /**
     The opaque colour painted behind the run.
     */
    const background = backgroundBehind(element,);
    /**
     The contrast the run actually reaches.
     */
    const ratio = contrastRatio({
      one: over({
        foreground,
        background,
      },),
      other: background,
    },);
    /* oxlint-disable unicorn/prefer-number-coercion -- the computed font size arrives with its unit, and Number('16px') is NaN where the leading number is the size */
    /**
     The run's computed font size in CSS pixels.

     The browser serializes a computed length with its unit (`16px`), and this reads the number in front of it.
     */
    const fontSizePx = Number.parseFloat(style.fontSize,);
    /* oxlint-enable unicorn/prefer-number-coercion */
    /**
     Whether the run's computed weight reaches what this probe calls bold.
     */
    const bold = Math.trunc(Number(style.fontWeight,),) >= BOLD_FONT_WEIGHT;
    /**
     Whether the run counts as large text, which needs less contrast.
     */
    const large = (fontSizePx >= LARGE_TEXT_PIXELS)
      || ((fontSizePx >= LARGE_BOLD_TEXT_PIXELS) && bold);
    /**
     The ratio this run needs, from WCAG 1.4.3.
     */
    const needed = large ? LARGE_TEXT_CONTRAST : BODY_TEXT_CONTRAST;
    if (ratio >= needed) continue;
    lowContrast.push({
      ...describe(element,),
      text: normalizedText(element.textContent ?? '',)
        .slice(
        0,
        RUN_TEXT_LIMIT,
        ),
      ratio: Math.round(ratio * 100,) / 100,
      needed,
      fontSizePx: Math.round(fontSizePx * 10,) / 10,
      bold,
      colour: style.color,
      background: `rgb(${Math.round(background.r,)}, ${Math.round(background.g,)}, ${Math.round(background.b,)})`,
    },);
  }
  lowContrast.sort(function lowestFirst(
    one,
    other,
  ) {
    return one.ratio - other.ratio;
  },);

  /**
   The accessible name an element carries, approximated from its own attributes or its text.

   This is not the accessibility tree's own computation: it reads `aria-label`,
   `aria-labelledby`, `alt` and the element's text, and ignores the role and description rules
   that would only shorten a name.

   @param element - The element whose name is read.

   @returns The name it carries, or an empty string when it carries none.
   */
  function accessibleName(element: Element,): string {
    /**
     The element's own `aria-label`, when it has one.
     */
    const label = element.getAttribute('aria-label',);
    if ((label !== null) && (label.trim() !== '')) return normalizedText(label,)
      .slice(
      0,
      CLASS_NAME_LIMIT,
      );
    /**
     The ids whose text composes the element's `aria-labelledby`.
     */
    const labelledBy = element.getAttribute('aria-labelledby',);
    if (labelledBy !== null) {
      /**
       The text of each element `aria-labelledby` names.
       */
      const parts: string[] = [];
      for (const id of labelledBy.split(' ',)) {
        /**
         The element that id names, absent when the page has none.
         */
        const target = document.querySelector<HTMLElement>(`#${CSS.escape(id,)}`,);
        if (target !== null) parts.push(normalizedText(target.textContent ?? '',),);
      }
      /**
       The named elements' text as one name.
       */
      const joined = normalizedText(parts.join(' ',),);
      if (joined !== '') return joined.slice(
        0,
        CLASS_NAME_LIMIT,
      );
    }
    /**
     The element's `alt` text, when it has one.
     */
    const alternative = element.getAttribute('alt',);
    if ((alternative !== null) && (alternative.trim() !== '')) {
      return normalizedText(alternative,)
        .slice(
        0,
        CLASS_NAME_LIMIT,
        );
    }
    return normalizedText(element.textContent ?? '',)
      .slice(
      0,
      CLASS_NAME_LIMIT,
      );
  }

  /**
   Every element that carries a name, by the name it carries.
   */
  const nameCarriers = new Map<string, string[]>();
  for (const element of document.querySelectorAll<HTMLElement>(
    'a[href], button, summary, h1, h2, h3, h4, h5, h6, [role="button"], input[type="submit"], input[type="button"]',
  )) {
    if (!paintsBox(element,)) continue;
    /**
     The name this element carries.
     */
    const name = accessibleName(element,);
    if (name === '') continue;
    /**
     The elements already known to carry this name.
     */
    const carriers = nameCarriers.get(name,);
    /**
     What the report calls this element.
     */
    const described = describe(element,);
    /**
     The element as `tag.class-name`, which the report names.
     */
    const label = described.className === '' ? described.tag : `${described.tag}.${described.className}`;
    if (carriers === undefined) nameCarriers.set(
      name,
      [label,],
    );
    else carriers.push(label,);
  }
  /**
   Every name that more than one element carries, most carried first.
   */
  const duplicateNames: DuplicateName[] = [];
  for (const [name, carriers,] of nameCarriers) {
    if (carriers.length < 2) continue;
    duplicateNames.push({
      name,
      count: carriers.length,
      elements: carriers.slice(
        0,
        DUPLICATE_NAME_ELEMENTS_LIMIT,
      ),
    },);
  }
  duplicateNames.sort(function mostCarriedFirst(
    one,
    other,
  ) {
    return other.count - one.count;
  },);

  /**
   Every colour custom property the root element declares.
   */
  const tokens: TokenColour[] = [];
  /**
   The root element's computed style, which holds the custom properties it declares.
   */
  const rootStyle = getComputedStyle(root,);
  for (const propertyName of Array.from(rootStyle,)) {
    if (!propertyName.startsWith('--',)) continue;
    /**
     The property name in lower case, which decides whether it holds a colour.
     */
    const lowered = propertyName.toLowerCase();
    if ((!lowered.includes('color',)) && (!lowered.includes('colour'))) continue;
    tokens.push({
      name: propertyName,
      value: rootStyle.getPropertyValue(propertyName,)
        .trim(),
    },);
  }

  return {
    path: location.pathname,
    title: document.title,
    lang: root.lang,
    colourScheme: globalThis.matchMedia('(prefers-color-scheme: dark)',)
      .matches ? 'dark' : 'light',
    viewportWidth,
    scrollWidth,
    overflowPx,
    overflowOffenders: overflowOffenders.slice(
      0,
      options.listLimits
        .offenders,
    ),
    overflowOffenderCount: overflowOffenders.length,
    textRunsMeasured: textRuns.size,
    lowContrast: lowContrast.slice(
      0,
      options.listLimits
        .lowContrast,
    ),
    lowContrastCount: lowContrast.length,
    tokens: tokens.slice(
      0,
      options.listLimits
        .tokens,
    ),
    duplicateNames: duplicateNames.slice(
      0,
      options.listLimits
        .duplicateNames,
    ),
    duplicateNameCount: duplicateNames.length,
    brokenImages: brokenImages.slice(
      0,
      options.listLimits
        .brokenImages,
    ),
    brokenImageCount: brokenImages.length,
    fontsStatus: document.fonts
      .status,
  };
}
