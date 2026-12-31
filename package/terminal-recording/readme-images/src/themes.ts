/**
 Light and dark themes for README terminal pictures.
 
 The colors are the Modus themes', and the player page's
 `package/terminal-recording/player-page/src/page.css` holds the same ones, so
 a picture and the player show the same colors. Each theme is checked for WCAG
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
 Colors of Modus Operandi, the light theme of
 https://github.com/protesilaos/modus-themes, from
 `modus-themes-operandi-palette` in its `modus-themes.el`. The bright colors
 are the ones that file gives a terminal.
 */
const MODUS_OPERANDI = {
  background: '#ffffff',
  dimBackground: '#f2f2f2',
  foreground: '#000000',
  dimForeground: '#595959',
  red: '#a60000',
  green: '#006800',
  yellow: '#6f5500',
  blue: '#0031a9',
  magenta: '#721045',
  cyan: '#005e8b',
  brightRed: '#972500',
  brightGreen: '#00663f',
  brightYellow: '#884900',
  brightBlue: '#3548cf',
  brightMagenta: '#531ab6',
  brightCyan: '#005f5f',
} as const;

/**
 Colors of Modus Vivendi, the dark theme of the same project, from
 `modus-themes-vivendi-palette`. Its background is pure black, which an OLED
 screen shows by turning its pixels off, and its colors are made for it.
 */
const MODUS_VIVENDI = {
  background: '#000000',
  foreground: '#ffffff',
  dimForeground: '#989898',
  red: '#ff5f59',
  green: '#44bc44',
  yellow: '#d0bc00',
  blue: '#2fafff',
  magenta: '#feacd0',
  cyan: '#00d3d0',
  brightRed: '#ff6b55',
  brightGreen: '#00c06f',
  brightYellow: '#fec43f',
  brightBlue: '#79a8ff',
  brightMagenta: '#b6a0ff',
  brightCyan: '#6ae4b9',
} as const;

/**
 ANSI 0 to 15 colors of the light theme, in asg's `bg,fg,palette...` order.

 Black and white trade places with the page: a program that prints white text
 means the color of ordinary text, and the pale gray Modus gives a terminal
 there cannot be read on white.
 */
const LIGHT_PALETTE = [
  MODUS_OPERANDI.dimBackground,
  MODUS_OPERANDI.red,
  MODUS_OPERANDI.green,
  MODUS_OPERANDI.yellow,
  MODUS_OPERANDI.blue,
  MODUS_OPERANDI.magenta,
  MODUS_OPERANDI.cyan,
  MODUS_OPERANDI.dimForeground,
  MODUS_OPERANDI.dimForeground,
  MODUS_OPERANDI.brightRed,
  MODUS_OPERANDI.brightGreen,
  MODUS_OPERANDI.brightYellow,
  MODUS_OPERANDI.brightBlue,
  MODUS_OPERANDI.brightMagenta,
  MODUS_OPERANDI.brightCyan,
  MODUS_OPERANDI.foreground,
] as const;

/**
 ANSI white of the dark theme, `fg-term-white` in `modus-themes.el`.
 */
const DARK_WHITE = '#a6a6a6';

/**
 ANSI 0 to 15 colors of the dark theme, in asg's `bg,fg,palette...` order.

 Bright black is the dim text color, because programs print their comments
 and hints in it and the gray Modus gives a terminal there is too dark to read.
 */
const DARK_PALETTE = [
  MODUS_VIVENDI.background,
  MODUS_VIVENDI.red,
  MODUS_VIVENDI.green,
  MODUS_VIVENDI.yellow,
  MODUS_VIVENDI.blue,
  MODUS_VIVENDI.magenta,
  MODUS_VIVENDI.cyan,
  DARK_WHITE,
  MODUS_VIVENDI.dimForeground,
  MODUS_VIVENDI.brightRed,
  MODUS_VIVENDI.brightGreen,
  MODUS_VIVENDI.brightYellow,
  MODUS_VIVENDI.brightBlue,
  MODUS_VIVENDI.brightMagenta,
  MODUS_VIVENDI.brightCyan,
  MODUS_VIVENDI.foreground,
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
    background: MODUS_OPERANDI.background,
    foreground: MODUS_OPERANDI.foreground,
    palette: LIGHT_PALETTE,
  },),
  dark: buildTheme({
    name: 'dark',
    background: MODUS_VIVENDI.background,
    foreground: MODUS_VIVENDI.foreground,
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
 parseHexColor('#2fafff'); // [47, 175, 255]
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
