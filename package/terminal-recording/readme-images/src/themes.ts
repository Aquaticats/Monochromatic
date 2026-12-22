/**
 Light and dark themes for README terminal pictures.
 
 The backgrounds and terminal foregrounds are the player page's tokens in
 `package/terminal-recording/player-page/src/page.css`, and the sixteen ANSI
 colors are asg's Solarized palettes in `asg-2.1.0/src/theme.rs`, so a
 picture and the player show the same colors. Each theme is checked for WCAG
 AA contrast between its foreground and background before rendering.
 
 @module
 */

import {
  ReadmeImagesError,
} from './errors.ts';

/**
 Names of the two README color schemes.
 */
export const THEME_NAMES = [
  'light',
  'dark',
] as const;

/**
 One README color scheme name.
 */
export type ThemeName = typeof THEME_NAMES[number];

/**
 Minimum WCAG contrast ratio for body text, 4.5 to 1 (WCAG 2.2 AA).
 */
export const MINIMUM_CONTRAST_RATIO = 4.5;

/**
 Number of sRGB channels in one color.
 */
const RGB_CHANNEL_COUNT = 3;

/**
 Maximum value of one 8-bit channel.
 */
const CHANNEL_MAXIMUM = 255;

/**
 Number of hexadecimal digits in one 8-bit channel.
 */
const HEX_DIGITS_PER_CHANNEL = 2;

/**
 Length of the leading `#` in a hex color.
 */
const HEX_PREFIX_LENGTH = 1;

/**
 Number of palette colors following foreground and background in asg's
 theme argument.
 */
const PALETTE_COLOR_COUNT = 16;

/**
 Number of comma-separated colors in asg's theme argument: background,
 foreground and the palette.
 */
export const THEME_ARGUMENT_COLOR_COUNT: number = 2 + PALETTE_COLOR_COUNT;

/**
 Luminance weight of the linear red channel.
 */
const RED_LUMINANCE_WEIGHT = 0.2126;

/**
 Luminance weight of the linear green channel.
 */
const GREEN_LUMINANCE_WEIGHT = 0.7152;

/**
 Luminance weight of the linear blue channel.
 */
const BLUE_LUMINANCE_WEIGHT = 0.0722;

/**
 Linear segment threshold from IEC 61966-2-1 sRGB encoding.
 */
const SRGB_LINEAR_THRESHOLD = 0.04045;

/**
 Linear segment divisor from IEC 61966-2-1 sRGB encoding.
 */
const SRGB_LINEAR_DIVISOR = 12.92;

/**
 Gamma segment offset from IEC 61966-2-1 sRGB encoding.
 */
const SRGB_GAMMA_OFFSET = 0.055;

/**
 Gamma segment divisor from IEC 61966-2-1 sRGB encoding.
 */
const SRGB_GAMMA_DIVISOR = 1.055;

/**
 Gamma segment exponent from IEC 61966-2-1 sRGB encoding.
 */
const SRGB_GAMMA_EXPONENT = 2.4;

/**
 Offset applied to both relative luminances in the WCAG contrast formula.
 */
const CONTRAST_OFFSET = 0.05;

/**
 Solarized base03 color.
 */
const SOLARIZED_BASE03 = '#002b36';

/**
 Solarized base02 color.
 */
const SOLARIZED_BASE02 = '#073642';

/**
 Solarized base01 color.
 */
const SOLARIZED_BASE01 = '#586e75';

/**
 Solarized base1 color.
 */
const SOLARIZED_BASE1 = '#93a1a1';

/**
 Solarized base2 color.
 */
const SOLARIZED_BASE2 = '#eee8d5';

/**
 Solarized base3 color.
 */
const SOLARIZED_BASE3 = '#fdf6e3';

/**
 Solarized red accent color.
 */
const SOLARIZED_RED = '#dc322f';

/**
 Solarized green accent color.
 */
const SOLARIZED_GREEN = '#859900';

/**
 Solarized yellow accent color.
 */
const SOLARIZED_YELLOW = '#b58900';

/**
 Solarized blue accent color.
 */
const SOLARIZED_BLUE = '#268bd2';

/**
 Solarized violet color used for magenta.
 */
const SOLARIZED_VIOLET = '#6c71c4';

/**
 Solarized cyan accent color.
 */
const SOLARIZED_CYAN = '#2aa198';

/**
 Light theme background, the player page's `--color-terminal-bg`.
 */
const LIGHT_BACKGROUND = SOLARIZED_BASE3;

/**
 Light theme foreground, the player page's `--color-terminal-fg` override
 that raises Solarized Light's terminal text above WCAG AA.
 */
const LIGHT_FOREGROUND = SOLARIZED_BASE01;

/**
 Dark theme background, the player page's `--color-terminal-bg`.
 */
const DARK_BACKGROUND = SOLARIZED_BASE03;

/**
 Dark theme foreground, the player page's `--color-terminal-fg` override
 that raises Solarized Dark's terminal text above WCAG AA.
 */
const DARK_FOREGROUND = SOLARIZED_BASE1;

/**
 ANSI 0 to 15 colors of the light theme, in asg's `bg,fg,palette...` order.
 */
const LIGHT_PALETTE = [
  SOLARIZED_BASE2,
  SOLARIZED_RED,
  SOLARIZED_GREEN,
  SOLARIZED_YELLOW,
  SOLARIZED_BLUE,
  SOLARIZED_VIOLET,
  SOLARIZED_CYAN,
  SOLARIZED_BASE01,
  SOLARIZED_BASE1,
  SOLARIZED_RED,
  SOLARIZED_GREEN,
  SOLARIZED_YELLOW,
  SOLARIZED_BLUE,
  SOLARIZED_VIOLET,
  SOLARIZED_CYAN,
  SOLARIZED_BASE03,
] as const;

/**
 ANSI 0 to 15 colors of the dark theme, in asg's `bg,fg,palette...` order.
 */
const DARK_PALETTE = [
  SOLARIZED_BASE02,
  SOLARIZED_RED,
  SOLARIZED_GREEN,
  SOLARIZED_YELLOW,
  SOLARIZED_BLUE,
  SOLARIZED_VIOLET,
  SOLARIZED_CYAN,
  SOLARIZED_BASE1,
  SOLARIZED_BASE01,
  SOLARIZED_RED,
  SOLARIZED_GREEN,
  SOLARIZED_YELLOW,
  SOLARIZED_BLUE,
  SOLARIZED_VIOLET,
  SOLARIZED_CYAN,
  SOLARIZED_BASE3,
] as const;

/**
 One parsed theme.
 */
export type Theme = {
  /**
   Theme name.
   */
  readonly name: ThemeName;
  /**
   Background hex color.
   */
  readonly background: string;
  /**
   Foreground hex color.
   */
  readonly foreground: string;
  /**
   ANSI colors 0 through 15.
   */
  readonly palette: readonly string[];
  /**
   asg's 18-color comma-separated theme argument.
   */
  readonly argument: string;
};

/**
 Builds one theme from its parts.
 
 @param name - theme name
 
 @param background - background hex color
 
 @param foreground - foreground hex color
 
 @param palette - ANSI colors 0 through 15
 
 @returns the complete theme
 */
function buildTheme({
  name,
  background,
  foreground,
  palette,
}: {
  readonly name: ThemeName;
  readonly background: string;
  readonly foreground: string;
  readonly palette: readonly string[];
},): Theme {
  if (palette.length !== PALETTE_COLOR_COUNT) {
    throw new ReadmeImagesError({
      detail: `the ${name} theme needs ${String(PALETTE_COLOR_COUNT,)} palette colors, got ${String(palette.length,)}`,
    },);
  }
  return {
    name,
    background,
    foreground,
    palette,
    argument: [
      background,
      foreground,
      ...palette,
    ].join(',',),
  };
}

/**
 The light and dark themes, keyed by name.
 */
export const THEMES: Readonly<Record<ThemeName, Theme>> = {
  light: buildTheme({
    name: 'light',
    background: LIGHT_BACKGROUND,
    foreground: LIGHT_FOREGROUND,
    palette: LIGHT_PALETTE,
  },),
  dark: buildTheme({
    name: 'dark',
    background: DARK_BACKGROUND,
    foreground: DARK_FOREGROUND,
    palette: DARK_PALETTE,
  },),
};

/**
 Parses one `#rrggbb` color into its three 8-bit channels.
 
 @param color - hex color text
 
 @returns red, green and blue channels
 
 @throws ReadmeImagesError when the text is not a 6-digit hex color
 
 @example
 ```ts
 parseHexColor('#002b36'); // [0, 43, 54]
 ```
 */
export function parseHexColor(color: string,): readonly [
  number,
  number,
  number
] {
  if ((color.length !== (HEX_PREFIX_LENGTH + (RGB_CHANNEL_COUNT * HEX_DIGITS_PER_CHANNEL)))
    || (!color.startsWith('#',))) {
    throw new ReadmeImagesError({
      detail: `theme color "${color}" is not a #rrggbb hex color`,
    },);
  }
  /**
   Channels parsed from the three hex pairs after the `#`.
   */
  const channels: [
    number,
    number,
    number
  ] = [
    0,
    0,
    0,
  ];
  for (let index = 0; index < RGB_CHANNEL_COUNT; index += 1) {
    /**
     Offset of this channel's two hex digits.
     */
    const offset = HEX_PREFIX_LENGTH + (index * HEX_DIGITS_PER_CHANNEL);
    /**
     Hex text of this channel.
     */
    const digits = color.slice(
      offset,
      offset + HEX_DIGITS_PER_CHANNEL,
    );
    /**
     Parsed channel value.
     */
    const value = Number.parseInt(
      digits,
      16,
    );
    if ((!Number.isInteger(value,)) || (value < 0)
      || (value > CHANNEL_MAXIMUM)) {
      throw new ReadmeImagesError({
        detail: `theme color "${color}" has a non-hex channel`,
      },);
    }
    channels[index] = value;
  }
  return channels;
}

/**
 Converts one 8-bit sRGB channel to linear light.
 
 @param channel - 0 through 255
 
 @returns linear channel value from 0 through 1
 */
function linearChannel(channel: number,): number {
  /**
   Channel scaled to 0 through 1.
   */
  const scaled = channel / CHANNEL_MAXIMUM;
  if (scaled <= SRGB_LINEAR_THRESHOLD) {
    return scaled / SRGB_LINEAR_DIVISOR;
  }
  return ((scaled + SRGB_GAMMA_OFFSET) / SRGB_GAMMA_DIVISOR) ** SRGB_GAMMA_EXPONENT;
}

/**
 Computes relative luminance of one hex color.
 
 @param color - `#rrggbb` color
 
 @returns relative luminance from 0 through 1
 
 @example
 ```ts
 relativeLuminance('#ffffff'); // 1
 ```
 */
export function relativeLuminance(color: string,): number {
  /**
   Parsed red, green and blue channels.
   */
  const channels = parseHexColor(color,);
  return (RED_LUMINANCE_WEIGHT * linearChannel(channels[0],))
    + (GREEN_LUMINANCE_WEIGHT * linearChannel(channels[1],))
    + (BLUE_LUMINANCE_WEIGHT * linearChannel(channels[2],));
}

/**
 Computes WCAG contrast ratio between two hex colors.
 
 @param foreground - first color
 
 @param background - second color
 
 @returns contrast ratio from 1 through 21
 
 @example
 ```ts
 contrastRatio({ foreground: '#ffffff', background: '#000000' }); // 21
 ```
 */
export function contrastRatio({
  foreground,
  background,
}: {
  readonly foreground: string;
  readonly background: string;
},): number {
  /**
   Relative luminance of the first color.
   */
  const first = relativeLuminance(foreground,);
  /**
   Relative luminance of the second color.
   */
  const second = relativeLuminance(background,);
  /**
   Lighter of the two luminances.
   */
  const lighter = Math.max(
    first,
    second,
  );
  /**
   Darker of the two luminances.
   */
  const darker = Math.min(
    first,
    second,
  );
  return (lighter + CONTRAST_OFFSET) / (darker + CONTRAST_OFFSET);
}

/**
 Returns a theme after checking its foreground and background contrast.
 
 @param name - theme name
 
 @returns the checked theme
 
 @throws ReadmeImagesError when the contrast is below WCAG AA
 
 @example
 ```ts
 checkedTheme('light');
 ```
 */
export function checkedTheme(name: ThemeName,): Theme {
  /**
   Theme to check.
   */
  const theme = THEMES[name];
  /**
   WCAG contrast ratio of its foreground on its background.
   */
  const ratio = contrastRatio({
    foreground: theme.foreground,
    background: theme.background,
  },);
  if (ratio < MINIMUM_CONTRAST_RATIO) {
    throw new ReadmeImagesError({
      detail: `the ${name} theme contrast is ${ratio.toFixed(2)} to 1, below ${String(MINIMUM_CONTRAST_RATIO,)} to 1`,
    },);
  }
  return theme;
}
