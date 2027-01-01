/**
 Contrast and shape checks for the light and dark README themes.
 
 @module
 */

import {
  describe,
  expect,
  it,
} from '@monochromatic-dev/test-harness-core/ts';

import {
  checkedTheme,
  contrastRatio,
  MINIMUM_CONTRAST_RATIO,
  parseHexColor,
  relativeLuminance,
  THEME_ARGUMENT_COLOR_COUNT,
  THEME_NAMES,
  THEMES,
} from './themes.ts';

/**
 Contrast ratio WCAG 2.2 asks for at its strictest level, AAA.
 */
const ENHANCED_CONTRAST_RATIO = 7;

await describe({
  name: '',
  children: [
    ...THEME_NAMES.map(function themeContrastCase(name,) {
      return it({
        name: `the ${name} theme foreground and background meet WCAG AA`,
        fn: async () => {
          /**
           Checked theme under test.
           */
          const theme = checkedTheme(name,);
          /**
           Computed contrast ratio of its text on its background.
           */
          const ratio = contrastRatio({
            foreground: theme.foreground,
            background: theme.background,
          },);
          expect(ratio,).toBeGreaterThanOrEqual(MINIMUM_CONTRAST_RATIO,);
          expect(theme.argument.split(',',),).toHaveLength(THEME_ARGUMENT_COLOR_COUNT,);
          expect(theme.palette,).toHaveLength(THEME_ARGUMENT_COLOR_COUNT - 2,);
        },
      },);
    },),
    it({
      name: 'the dark background is pure black',
      fn: async () => {
        expect(relativeLuminance(THEMES.dark.background,),).toBe(0,);
      },
    },),
    it({
      name: 'every color a program prints text in can be read well on its background',
      fn: async () => {
        for (const name of THEME_NAMES) {
          const theme = THEMES[name];
          for (const [index, color,] of theme.palette.entries()) {
            // ANSI black is printed on colored backgrounds, not on the page.
            if (index === 0)
              continue;
            expect(contrastRatio({
              foreground: color,
              background: theme.background,
            },),).toBeGreaterThanOrEqual(ENHANCED_CONTRAST_RATIO,);
          }
        }
      },
    },),
    it({
      name: 'every theme color parses as a hex color',
      fn: async () => {
        for (const name of THEME_NAMES) {
          const theme = THEMES[name];
          for (const color of [theme.background, theme.foreground, ...theme.palette,]) {
            expect(parseHexColor(color,),).toHaveLength(3,);
            expect(relativeLuminance(color,),).toBeGreaterThanOrEqual(0,);
          }
        }
      },
    },),
    it({
      name: 'refuses a color that is not six hex digits',
      fn: async () => {
        let caught: unknown;
        try {
          parseHexColor('#12345',);
        }
        catch (error) {
          caught = error;
        }
        expect(caught,).toBeInstanceOf(Error,);
        expect((caught as Error).message,).toContain('#12345',);
      },
    },),
  ],
},);
