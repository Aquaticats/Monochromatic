/**
 Tests for the per-type accent a callout names its kind with.
 
 A callout carried its kind in an icon and a word, and every kind looked alike
 because the `data-type` attribute the markup emits had no rule behind it
 (issue 1540; `SURVEY.visible-defects-of-a-build-of-main-2026-12-02.md`,
 finding D10). The accent is a third channel, taken from a theme token so it
 follows the dark-mode toggle like every other colour on the site.
 
 @module
 */

import {
  describe,
  expect,
  it,
} from '@monochromatic-dev/test-harness-core/ts';

import {
  type AlertType,
  calloutAlertCss,
  darkModeTokenStyles,
  tokenStyles,
} from '../../dist/final/node/index.mjs';

//region Fixtures

/**
 The alert kinds a callout can be authored as.
 */
const ALERT_TYPES: readonly AlertType[] = [
  'caution',
  'important',
  'note',
  'tip',
  'warning',
];

/**
 Marker prefixing every emitted `--callout-accent` declaration.
 */
const ACCENT_TOKEN = '--callout-accent';

/**
 Colour-literal markers a stylesheet could spell instead of referencing a token.
 */
const COLOUR_LITERALS = [
  '#',
  'hsl(',
  'rgb(',
] as const;

//endregion Fixtures

//region Helpers

/**
 Every value a generated CSS block declares for one custom property.
 
 A block declares the same property more than once when a media query or the
 theme toggle overrides it, so the list, not the first hit, is what a theme
 comparison needs.
 
 @param styles - CSS text that may declare the property
 
 @param property - custom property name, including its leading `--`
 
 @returns declared values in source order, empty when the block omits the property
 
 @example
 ```ts
 declaredValuesIn(':root{--color-ok:green;}', '--color-ok');
 // ['green']
 ```
 */
function declaredValuesIn(
  styles: string,
  property: string,
): string[] {
  /**
   Delimiter ending every declaration of the property.
   */
  const marker = `${property}:`;

  return styles
    .split(marker,)
    .slice(1,)
    .map(function valueBeforeEnd(part,) {
      /**
       Offsets of the delimiters that can end a declaration; `-1` means absent.
       */
      const ends = [
        part.indexOf(';',),
        part.indexOf('}',),
      ]
        .filter(function isPresent(index,) {
          return index !== (-1);
        },);
      /**
       Offset where this declaration's value stops, or the whole remainder when neither delimiter follows.
       */
      const stop = ends.length > 0 ? Math.min(...ends,) : part.length;
      return part.slice(
        0,
        stop,
      )
        .trim();
    },);
}

//endregion Helpers

await describe({
  name: 'callout accent',
  children: [
    ...ALERT_TYPES.map(function accentRuleCases(type,) {
      return it({
        name: `gives a ${type} callout an accent from a theme token`,
        fn: async function accentsFromToken(): Promise<void> {
          /**
           Accent values the callout stylesheet declares, one per alert kind.
           */
          const accents = declaredValuesIn(
            calloutAlertCss(),
            ACCENT_TOKEN,
          );

          expect(calloutAlertCss(),).toContain(`blockquote[data-type='${type}']`,);
          expect(accents,).toHaveLength(ALERT_TYPES.length,);
          for (const accent of accents)
            expect(accent,).toContain('var(--',);
        },
      },);
    },),
    it({
      name: 'gives every alert kind a token of its own',
      fn: async function givesEveryKindItsOwnToken(): Promise<void> {
        /**
         Accent values the callout stylesheet declares, one per alert kind.
         */
        const accents = declaredValuesIn(
          calloutAlertCss(),
          ACCENT_TOKEN,
        );

        expect(new Set(accents,).size,).toBe(ALERT_TYPES.length,);
      },
    },),
    it({
      name: 'marks the indicator itself with the accent',
      fn: async function marksTheIndicator(): Promise<void> {
        expect(calloutAlertCss(),).toContain('alert-indicator',);
        expect(calloutAlertCss(),).toContain('color:var(--callout-accent)',);
      },
    },),
    it({
      name: 'spells no raw accent colour',
      fn: async function spellsNoRawColour(): Promise<void> {
        for (const literal of COLOUR_LITERALS)
          expect(calloutAlertCss(),).not.toContain(literal,);
      },
    },),
    it({
      name: 'declares each accent token once per theme',
      fn: async function declaresOneAccentPerTheme(): Promise<void> {
        /**
         Token names the callout stylesheet reads its accents from.
         */
        const tokens = declaredValuesIn(
          calloutAlertCss(),
          ACCENT_TOKEN,
        )
          .map(function tokenName(accent,) {
            return accent.slice(
              'var('.length,
              (-1),
            );
          },);

        for (const token of tokens) {
          expect(declaredValuesIn(
            tokenStyles(),
            token,
          ),).toHaveLength(1,);
          expect(declaredValuesIn(
            darkModeTokenStyles(),
            token,
          ),).toHaveLength(1,);
        }
      },
    },),
    it({
      name: 'gives the light and dark theme different accents',
      fn: async function differsPerTheme(): Promise<void> {
        /**
         Token names the callout stylesheet reads its accents from.
         */
        const tokens = declaredValuesIn(
          calloutAlertCss(),
          ACCENT_TOKEN,
        )
          .map(function tokenName(accent,) {
            return accent.slice(
              'var('.length,
              (-1),
            );
          },);

        for (const token of tokens) {
          /**
           Value the light theme declares for the accent.
           */
          const [light,] = declaredValuesIn(
            tokenStyles(),
            token,
          );
          /**
           Value the dark theme declares for the accent.
           */
          const [dark,] = declaredValuesIn(
            darkModeTokenStyles(),
            token,
          );

          expect(light,).not.toBe('',);
          expect(dark,).not.toBe('',);
          expect(light,).not.toBe(dark,);
        }
      },
    },),
  ],
},);
