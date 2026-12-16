/**
 Regression coverage for issue 328: the column notes rendered in
 `COLOR_FAINT` at lightness 0.6, about 3.95 to 1 against the white page, below
 WCAG AA's 4.5 to 1 contrast floor for normal-size text.
 */

import { readFile, } from 'node:fs/promises';

import {
  describe,
  expect,
  it,
} from '@monochromatic-dev/test-harness-core/ts';

/**
 Built self-contained page whose inlined stylesheet supplies the real generated
 color and background values.
 */
const BUILT_PAGE = new URL('../dist/final/index.html', import.meta.url);

/**
 Relative luminance offset that anchors the WCAG contrast ratio formula.
 */
const WCAG_LUMINANCE_OFFSET = 0.05;

/**
 Minimum contrast ratio WCAG AA requires for normal-size text.
 */
const WCAG_AA_NORMAL_TEXT_MIN_CONTRAST = 4.5;

/**
 Chroma value whose neutral OKLCH color has relative luminance equal to the
 cube of its lightness.
 */
const NEUTRAL_CHROMA = 0;

/**
 Exponent mapping neutral OKLCH lightness to relative luminance.
 */
const NEUTRAL_OKLCH_LUMINANCE_EXPONENT = 3;

/**
 Reads the CSS text inside the generated page's single style element.
 
 @param html - complete built document text
 
 @returns generated stylesheet text
 
 @throws when the page has no style element
 */
function generatedStylesheetText(html: string,): string {
  /**
   Opening marker of the inline style element.
   */
  const styleOpen = html.indexOf('<style>',);
  if (styleOpen === (-1))
    throw new Error('built page has no style element',);
  /**
   Start of the stylesheet after the opening tag.
   */
  const contentStart = styleOpen + '<style>'.length;
  /**
   Closing marker of the inline style element.
   */
  const styleClose = html.indexOf(
    '</style>',
    contentStart,
  );
  if (styleClose === (-1))
    throw new Error('built page style element has no closing tag',);
  return html.slice(
    contentStart,
    styleClose,
  );
}

/**
 Reads the declaration value for one property inside one generated CSS rule.
 
 @param css - generated stylesheet text
 
 @param selector - exact rule selector as rendered
 
 @param property - CSS property whose value is read
 
 @returns trimmed property value
 
 @throws when the rule or property is absent
 */
function generatedDeclarationValue(
  css: string,
  selector: string,
  property: string,
): string {
  /**
   Opening marker of the exact rule.
   */
  const ruleMarker = `${selector}{`;
  /**
   Offset of the rule marker in the stylesheet.
   */
  const ruleStart = css.indexOf(ruleMarker,);
  if (ruleStart === (-1))
    throw new Error(`generated stylesheet has no ${selector} rule`,);
  /**
   Offset where the rule declarations begin.
   */
  const declarationsStart = ruleStart + ruleMarker.length;
  /**
   Offset of the rule's closing brace.
   */
  const ruleEnd = css.indexOf(
    '}',
    declarationsStart,
  );
  if (ruleEnd === (-1))
    throw new Error(`generated ${selector} rule has no closing brace`,);
  /**
   Declaration text inside the rule.
   */
  const declarations = css.slice(
    declarationsStart,
    ruleEnd,
  );
  /**
   Marker introducing the requested declaration.
   */
  const propertyMarker = `${property}:`;
  /**
   Offset of the property inside the rule declarations.
   */
  const propertyStart = declarations.indexOf(propertyMarker,);
  if (propertyStart === (-1))
    throw new Error(`generated ${selector} rule has no ${property} declaration`,);
  /**
   Start of the property value after its colon.
   */
  const valueStart = propertyStart + propertyMarker.length;
  /**
   End of the property value at the next semicolon or rule end.
   */
  const semicolon = declarations.indexOf(
    ';',
    valueStart,
  );
  /**
   Value text up to the next declaration boundary.
   */
  const rawValue = semicolon === (-1)
    ? declarations.slice(valueStart,)
    : declarations.slice(
      valueStart,
      semicolon,
    );
  return rawValue.trim();
}

/**
 Parses one generated neutral OKLCH color into relative luminance.
 
 @param value - generated CSS color declaration value
 
 @returns relative luminance of the color
 
 @throws when the value is not a neutral OKLCH color
 */
function neutralOklchLuminance(value: string,): number {
  /**
   Opening parenthesis after the OKLCH function name.
   */
  const functionStart = value.indexOf('(',);
  /**
   Closing parenthesis of the color function.
   */
  const functionEnd = value.lastIndexOf(')',);
  if ((functionStart === (-1)) || (functionEnd === (-1)) || (functionEnd < functionStart))
    throw new Error(`unexpected color value ${value}`,);
  /**
   Numeric components inside the OKLCH function separated by spaces.
   */
  const components = value.slice(
    functionStart + 1,
    functionEnd,
  )
    .trim()
    .split(' ',);
  /**
   Lightness component between 0 and 1.
   */
  const lightness = Number(components[0],);
  /**
   Chroma component, which must be neutral for this page background.
   */
  const chroma = Number(components[1],);
  if ((!Number.isFinite(lightness,)) || (chroma !== NEUTRAL_CHROMA))
    throw new Error(`expected a neutral OKLCH color, got ${value}`,);
  return lightness ** NEUTRAL_OKLCH_LUMINANCE_EXPONENT;
}

/**
 Computes the WCAG contrast ratio between two relative luminances.
 
 @param first - relative luminance of one color
 
 @param second - relative luminance of the other color
 
 @returns contrast ratio from 1 to 21
 */
function contrastRatio(first: number, second: number,): number {
  /**
   Lighter of the two relative luminances.
   */
  const lighter = Math.max(
    first,
    second,
  );
  /**
   Darker of the two relative luminances.
   */
  const darker = Math.min(
    first,
    second,
  );
  return (lighter + WCAG_LUMINANCE_OFFSET)
    / (darker + WCAG_LUMINANCE_OFFSET);
}

await describe({
  name: 'generated page stylesheet',
  children: [
    it({
      name: 'keeps the base output box at overflow-wrap normal so strategy columns do not break at fallback points',
      fn: async () => {
        /**
        Complete built page text read from the package build output.
        */
        const html = await readFile(
          BUILT_PAGE,
          'utf8',
        );
        /**
        Generated stylesheet embedded in the built page.
        */
        const css = generatedStylesheetText(html,);

        expect(
          generatedDeclarationValue(
            css,
            '.output-box',
            'overflow-wrap',
          ),
        ).toBe('normal',);
        expect(
          generatedDeclarationValue(
            css,
            '.output-box.plain',
            'overflow-wrap',
          ),
        ).toBe('normal',);
      },
    },),
    it({
      name: 'keeps column notes at or above WCAG AA contrast against the page background',
      fn: async () => {
        /**
         Complete built page text read from the package build output.
         */
        const html = await readFile(
          BUILT_PAGE,
          'utf8',
        );
        /**
         Generated stylesheet embedded in the built page.
         */
        const css = generatedStylesheetText(html,);
        /**
         Generated note text color.
         */
        const noteColor = generatedDeclarationValue(
          css,
          '.column p.note',
          'color',
        );
        /**
         Generated page background color.
         */
        const pageBackground = generatedDeclarationValue(
          css,
          'body',
          'background-color',
        );
        /**
         Relative luminance of the note text.
         */
        const noteLuminance = neutralOklchLuminance(noteColor,);
        /**
         Relative luminance of the page background.
         */
        const backgroundLuminance = neutralOklchLuminance(pageBackground,);

        expect(
          contrastRatio(noteLuminance, backgroundLuminance,),
        ).toBeGreaterThanOrEqual(WCAG_AA_NORMAL_TEXT_MIN_CONTRAST,);
      },
    },),
  ],
},);
