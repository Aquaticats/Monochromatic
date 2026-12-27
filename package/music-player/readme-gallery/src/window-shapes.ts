/**
 The five window shapes the gallery captures, each as the compositor's `--size` and the reason it is that size.

 @example
 ```ts
 import { SHAPES, } from './window-shapes.ts';

 SHAPES['two-pane'].widthCss; // 1012
 ```

 @packageDocumentation
 */

import { README_COLUMN_PX, } from './capture-plan.ts';

/**
 One window shape: the compositor's `--size` and the reason it is that size.
 */
export type Shape = {
  readonly heightCss: number;
  readonly why: string;
  readonly widthCss: number;
};

/**
 The names of the window shapes, in the order the list introduces them.
 */
export const SHAPE_NAMES = [
  'two-pane',
  'two-pane-tall',
  'narrow',
  'short',
  'ultrawide',
  'portrait',
  'smallest',
] as const;

/**
 The window shapes the gallery shows, each as the compositor's `--size` and the reason it is that size.
 */
export const SHAPES: Readonly<Record<ShapeName, Shape>> = {
  'two-pane': {
    widthCss: README_COLUMN_PX,
    heightCss: 800,
    why: 'the standard two-pane window of the first gallery, widened from 1000 to the README column so the '
      + 'compositor\'s ceiling scale 3 reaches the 3036 pixels the column needs',
  },
  'two-pane-tall': {
    widthCss: README_COLUMN_PX,
    heightCss: 916,
    why: 'the two-pane window 116 px taller, because the Volume row of D194 made the Settings list 116 px longer '
      + 'and the Permissions row the Settings pictures name otherwise leaves the window',
  },
  narrow: {
    widthCss: 443,
    heightCss: 900,
    why: 'the narrow window of the first gallery, 443 by 900; no scale can widen it to the column, so the README '
      + 'shows it at a third of its pixel width',
  },
  short: {
    widthCss: 370,
    heightCss: 427,
    why: 'the short window of D162 and the app\'s window tests; at this size the deck becomes a round button',
  },
  ultrawide: {
    widthCss: 3_440,
    heightCss: 1_440,
    why: 'the owner\'s ultrawide monitor, 3440 by 1440, which already holds more than three pixels per column pixel at '
      + 'scale 1',
  },
  portrait: {
    widthCss: 1_440,
    heightCss: 2_560,
    why: 'the owner\'s portrait monitor, 1440 by 2560, captured at the smallest scale that fills the column\'s pixels',
  },
  smallest: {
    widthCss: 360,
    heightCss: 800,
    why: 'the smallest window the app allows, whose `min-width` is 360 px in `desktop-app/ui/app_window.slint`; the '
      + 'app sets no smallest height, and 800 shows the deck and the first rows',
  },
};

/**
 One of the window shapes.
 */
export type ShapeName = typeof SHAPE_NAMES[number];
