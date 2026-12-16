/**
 The generated global stylesheet resolves its secondary text color in both schemes.

 `--medium` once mapped to `var(--medium)`, so every placeholder and empty-state
 color declaration using it was invalid at computed-value time and fell back to
 the inherited foreground. These tests read the generated stylesheet the client
 injects, reject any custom property whose value references itself, and check
 that `--medium` resolves to different light- and dark-scheme colors meeting
 WCAG AA contrast for normal-size text against the page background.

 @module
 */

import { readFile, } from 'node:fs/promises';

import {
  describe,
  expect,
  it,
} from '@monochromatic-dev/test-harness-core/ts';

/**
 At-rule introducing the dark color-scheme overrides.
 */
const DARK_MEDIA_PREFIX = '@media (prefers-color-scheme: dark)';

/**
 Custom property whose color carries placeholder and empty-state text.
 */
const MEDIUM_PROPERTY = '--medium';

/**
 Custom property holding the page background the medium text sits on.
 */
const BACKGROUND_PROPERTY = '--bg';

/**
 CSS `var()` function prefix.
 */
const VAR_PREFIX = 'var(';

/**
 Maximum reference hops followed while resolving one token.
 */
const MAX_VAR_HOPS = 16;

/**
 WCAG 2.x relative luminance threshold between linear and gamma segments.
 */
const LINEAR_SEGMENT_LIMIT = 0.04045;

/**
 Divisor of the linear segment of the sRGB transfer function.
 */
const LINEAR_SEGMENT_DIVISOR = 12.92;

/**
 Offset added to the sRGB transfer function and the luminance before gamma exponentiation.
 */
const GAMMA_OFFSET = 0.055;

/**
 Divisor of the gamma segment of the sRGB transfer function.
 */
const GAMMA_DIVISOR = 1.055;

/**
 Exponent of the sRGB transfer function's gamma segment.
 */
const GAMMA_EXPONENT = 2.4;

/**
 Luminance offset used by the WCAG contrast ratio.
 */
const LUMINANCE_OFFSET = 0.05;

/**
 WCAG AA minimum contrast ratio for normal-size text.
 */
const WCAG_AA_NORMAL_TEXT = 4.5;

/**
 Radix for parsing hex color channels.
 */
const HEX_RADIX = 16;

/**
 Largest value of one 8-bit color channel.
 */
const CHANNEL_MAX = 255;

/**
 Number of hex digits in a short color literal.
 */
const SHORT_HEX_LENGTH = 3;

/**
 Weight of the red channel in WCAG relative luminance.
 */
const RED_LUMINANCE_WEIGHT = 0.2126;

/**
 Weight of the green channel in WCAG relative luminance.
 */
const GREEN_LUMINANCE_WEIGHT = 0.7152;

/**
 Weight of the blue channel in WCAG relative luminance.
 */
const BLUE_LUMINANCE_WEIGHT = 0.0722;

/**
 Value `indexOf` returns when the searched text is absent.
 */
const NOT_FOUND = -1;

/**
 Number of hex digits in a full color literal.
 */
const FULL_HEX_LENGTH = SHORT_HEX_LENGTH * 2;

/**
 One custom-property declaration read from the stylesheet text.
 */
type CustomPropertyDeclaration = {
  readonly name: string;
  readonly value: string;
};

/**
 Built stylesheet compiled from `src/client/styles.css` and inlined by the client
 entry scripts' text imports.
 */
const STYLESHEET_URL = new URL('../../dist/css/styles.css', import.meta.url,);

/**
 Compiled stylesheet text.
 */
const globalStyles = await readFile(STYLESHEET_URL, 'utf8',);

/**
 Removes CSS comments so separators and braces inside prose are not read as declarations.

 @param css - stylesheet text to clean

 @returns stylesheet text with all block comments removed

 @example
 ```ts
 stripComments('/* note *\/ :root { --a: red; }');
 ```
 */
function stripComments({ css, }: { readonly css: string; },): string {
  const segments = css.split('/*',);
  const head = segments[0] ?? '';
  const rest = segments
    .slice(1,)
    .map((segment,) => {
      const close = segment.indexOf('*/',);
      return close === NOT_FOUND
        ? ''
        : segment.slice(close + '*/'.length,);
    },)
    .join('',);
  return `${head}${rest}`;
}

/**
 Lists every custom-property declaration in a stylesheet, in source order.

 @param css - stylesheet text to read

 @returns custom-property declarations with trimmed names and values

 @example
 ```ts
 declarationsOf(':root{--a:#111;--b:var(--a)}');
 ```
 */
function declarationsOf({ css, }: { readonly css: string; },): CustomPropertyDeclaration[] {
  const declarations: CustomPropertyDeclaration[] = [];
  const fragments = stripComments({ css, },)
    .replaceAll('{', ';',)
    .replaceAll('}', ';',)
    .split(';',);
  for (const fragment of fragments) {
    const trimmed = fragment.trim();
    if (!trimmed.startsWith('--',))
      continue;
    const colon = trimmed.indexOf(':',);
    if (colon === NOT_FOUND)
      continue;
    declarations.push({
      name: trimmed.slice(0, colon,).trim(),
      value: trimmed.slice(colon + 1,).trim(),
    },);
  }
  return declarations;
}

/**
 Splits the stylesheet into its base declarations and its dark-scheme overrides.

 @param css - stylesheet text to split

 @returns declaration lists outside and inside the dark-scheme media block

 @throws Error when the dark-scheme media block is absent or unterminated

 @example
 ```ts
 declarationSetsOf(globalStyles);
 ```
 */
function declarationSetsOf({ css, }: { readonly css: string; },): {
  readonly light: CustomPropertyDeclaration[];
  readonly dark: CustomPropertyDeclaration[];
} {
  const mediaStart = css.indexOf(DARK_MEDIA_PREFIX,);
  if (mediaStart === NOT_FOUND)
    throw new Error('Global stylesheet has no dark-scheme media block',);
  const openBrace = css.indexOf('{', mediaStart,);
  if (openBrace === NOT_FOUND)
    throw new Error('Dark-scheme media block has no body',);
  const closeBrace = (function findBlockEnd(): number {
    let depth = 0;
    for (let index = openBrace; index < css.length; index += 1) {
      const character = css[index];
      if (character === '{')
        depth += 1;
      else if (character === '}') {
        depth -= 1;
        if (depth === 0)
          return index;
      }
    }
    throw new Error('Dark-scheme media block is unterminated',);
  })();
  return {
    light: declarationsOf({
      css: `${css.slice(0, mediaStart,)}${css.slice(closeBrace + 1,)}`,
    },),
    dark: declarationsOf({
      css: css.slice(openBrace + 1, closeBrace,),
    },),
  };
}

/**
 Maps custom-property names to their last declared value.

 @param declarations - custom-property declarations in source order

 @returns map from property name to declared value

 @example
 ```ts
 tokenMap({ declarations: declarationSetsOf(globalStyles).light });
 ```
 */
function tokenMap(
  { declarations, }: { readonly declarations: readonly CustomPropertyDeclaration[]; },
): Map<string, string> {
  const tokens = new Map<string, string>();
  for (const declaration of declarations)
    tokens.set(declaration.name, declaration.value,);
  return tokens;
}

/**
 Resolves one custom property through nested `var()` references to a literal value.

 @param tokens - token map for one color scheme

 @param name - custom property to resolve

 @returns literal value after following every reference

 @throws Error when the property is missing or its reference chain cycles or is too deep

 @example
 ```ts
 resolveToken({ tokens, name: '--medium' });
 ```
 */
function resolveToken(
  { tokens, name, }: { readonly tokens: ReadonlyMap<string, string>; readonly name: string; },
): string {
  const start = tokens.get(name,);
  if (start === undefined)
    throw new Error(`Custom property ${name} is not defined`,);
  return (function followReferences(): string {
    let value = start.trim();
    for (let hop = 0; hop < MAX_VAR_HOPS; hop += 1) {
      if (!value.startsWith(VAR_PREFIX,))
        return value;
      const close = value.indexOf(')', VAR_PREFIX.length,);
      if (close === NOT_FOUND)
        throw new Error(`Custom property ${name} has an unterminated var() reference`,);
      const referencedName = value.slice(VAR_PREFIX.length, close,).trim();
      const referenced = tokens.get(referencedName,);
      if (referenced === undefined)
        throw new Error(`Custom property ${name} references undefined ${referencedName}`,);
      value = referenced.trim();
    }
    throw new Error(`Custom property ${name} reference chain cycles`,);
  })();
}

/**
 Expands a short or full hex color literal into its three channel values.

 @param color - hex color literal

 @returns channel values in the range 0 to 1

 @throws Error when the literal is neither three nor six hex digits

 @example
 ```ts
 channelsOf({ color: '#888' });
 ```
 */
function channelsOf({ color, }: { readonly color: string; },): number[] {
  const digits = color.startsWith('#',)
    ? color.slice(1,)
    : color;
  const expanded = digits.length === SHORT_HEX_LENGTH
    ? digits
      .split('',)
      .map((digit,) => `${digit}${digit}`)
      .join('',)
    : digits;
  if (expanded.length !== FULL_HEX_LENGTH)
    throw new Error(`Unsupported color literal ${color}`,);
  return [0, 1, 2,].map(
    (channelIndex,) => Number.parseInt(
      expanded.slice(channelIndex * 2, (channelIndex * 2) + 2,),
      HEX_RADIX,
    ) / CHANNEL_MAX,
  );
}

/**
 Converts one sRGB channel value into its linear-light value.

 @param channel - channel value in the range 0 to 1

 @returns linear-light channel value

 @example
 ```ts
 linearize({ channel: 0.5 });
 ```
 */
function linearize({ channel, }: { readonly channel: number; },): number {
  return channel <= LINEAR_SEGMENT_LIMIT
    ? channel / LINEAR_SEGMENT_DIVISOR
    : ((channel + GAMMA_OFFSET) / GAMMA_DIVISOR) ** GAMMA_EXPONENT;
}

/**
 Computes the WCAG relative luminance of a hex color literal.

 @param color - hex color literal

 @returns relative luminance in the range 0 to 1

 @example
 ```ts
 relativeLuminance({ color: '#eee' });
 ```
 */
function relativeLuminance({ color, }: { readonly color: string; },): number {
  const channels = channelsOf({ color, },);
  return (RED_LUMINANCE_WEIGHT * linearize({ channel: channels[0] ?? 0, },))
    + (GREEN_LUMINANCE_WEIGHT * linearize({ channel: channels[1] ?? 0, },))
    + (BLUE_LUMINANCE_WEIGHT * linearize({ channel: channels[2] ?? 0, },));
}

/**
 Computes the WCAG contrast ratio between two hex color literals.

 @param first - first color

 @param second - second color

 @returns contrast ratio between 1 and 21

 @example
 ```ts
 contrastRatio({ first: '#666', second: '#eee' });
 ```
 */
function contrastRatio(
  { first, second, }: { readonly first: string; readonly second: string; },
): number {
  const firstLuminance = relativeLuminance({ color: first, },);
  const secondLuminance = relativeLuminance({ color: second, },);
  const lighter = Math.max(firstLuminance, secondLuminance,);
  const darker = Math.min(firstLuminance, secondLuminance,);
  return (lighter + LUMINANCE_OFFSET) / (darker + LUMINANCE_OFFSET);
}

/**
 Custom-property names whose value references themselves through `var()`.

 @param css - stylesheet text to inspect

 @returns offending property names in source order

 @example
 ```ts
 selfReferencingProperties({ css: globalStyles });
 ```
 */
function selfReferencingProperties({ css, }: { readonly css: string; },): string[] {
  return declarationsOf({ css, },)
    .filter((declaration,) => {
      const compactValue = declaration.value
        .replaceAll(' ', '',)
        .replaceAll('\n', '',)
        .replaceAll('\t', '',)
        .replaceAll('\r', '',);
      return compactValue.includes(`${VAR_PREFIX}${declaration.name})`,);
    },)
    .map((declaration,) => declaration.name,);
}

await describe({
  name: '',
  children: [
    describe({
      name: 'generated global stylesheet',
      children: [
        it({
          name: 'rejects a custom property whose value references itself',
          fn: async () => {
            expect(selfReferencingProperties({ css: globalStyles, },),).toEqual([],);
          },
        },),
        it({
          name: 'resolves --medium to AA-contrast colors in both schemes',
          fn: async () => {
            const { light, dark, } = declarationSetsOf({ css: globalStyles, },);
            const lightTokens = tokenMap({ declarations: light, },);
            const darkTokens = new Map([
              ...lightTokens,
              ...tokenMap({ declarations: dark, },),
            ],);

            const lightMedium = resolveToken({
              tokens: lightTokens,
              name: MEDIUM_PROPERTY,
            },);
            const darkMedium = resolveToken({
              tokens: darkTokens,
              name: MEDIUM_PROPERTY,
            },);
            const lightBackground = resolveToken({
              tokens: lightTokens,
              name: BACKGROUND_PROPERTY,
            },);
            const darkBackground = resolveToken({
              tokens: darkTokens,
              name: BACKGROUND_PROPERTY,
            },);

            expect(lightMedium,).not.toBe(darkMedium,);
            expect(contrastRatio({
              first: lightMedium,
              second: lightBackground,
            },),).toBeGreaterThanOrEqual(WCAG_AA_NORMAL_TEXT,);
            expect(contrastRatio({
              first: darkMedium,
              second: darkBackground,
            },),).toBeGreaterThanOrEqual(WCAG_AA_NORMAL_TEXT,);
          },
        },),
      ],
    },),
  ],
},);
