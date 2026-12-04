/**
 Design token CSS custom properties.
 
 Defines the colour and type tokens as a `:root` block with dark mode overrides
 and inverse-mode overrides for the theme toggle.
 Every color value in the site references these tokens via `var(--token-name)`,
 except the two brand hexes exported here, which template code interpolates
 directly because a `theme-color` meta tag cannot read a custom property.
 
 `--color-ok` and `--color-err` name the quiz's verdict colours. They are
 declared per theme rather than mixed from one hue: mixing a green toward this
 palette's lavender foreground swings it about 50 degrees into teal, measured in
 Chromium, so each theme names its own hue.
 
 `--color-callout-note`, `--color-callout-important` and `--color-callout-warning`
 carry the callout accents those alert kinds lack a verdict token for; the tip
 and caution callouts take `--color-ok` and `--color-err`, so one hue means the
 same thing across the site.
 */
import {
  THEME_ATTRIBUTE,
  THEME_INVERT_VALUE,
} from '../lib/theme-storage.ts';
import {
  cssCalc,
  cssCommaList,
  type CssDeclarations,
  cssOklchFrom,
  cssVar,
  hCss as $,
} from '@monochromatic-dev/hyperscript-core/ts';

import { FONT_STACK_BODY, } from './constants.ts';

/**
 Brand hex for the light theme: the `--primary-light` custom property, the light
 `theme-color` meta, and the base every light colour token derives from.
 */
export const PRIMARY_LIGHT = '#bf97e3';

/**
 Brand hex for the dark theme: the `--primary-dark` custom property, the dark
 `theme-color` meta, and the base every dark colour token derives from.
 */
export const PRIMARY_DARK = '#4e318f';

/**
 Light mode token values (excluding theme-invariant primary colors).
 
 @returns declarations object reusable across `:root` and inverse overrides
 
 @example
 ```ts
 const decls = lightTokenDecls();
 // { '--color-fg': ..., '--color-bg': ..., ... }
 ```
 */
function lightTokenDecls(): CssDeclarations {
  return {
    '--color-fg': cssOklchFrom({
      from: cssVar('primary-dark',),
      l: cssCalc('l * 0.5',),
      c: cssCalc('c * 0.5',),
    },),
    '--color-bg': cssOklchFrom({
      from: cssVar('primary-light',),
      l: cssCalc('1 - ((1 - l) * 0.01)',),
      c: cssCalc('c * 0.5',),
    },),
    '--color-link': cssVar('primary-dark',),
    '--color-link-visited': '#551a8b',
    '--color-code-bg': '#f5f5f5',
    '--color-border': '#e0e0e0',
    '--color-muted': '#666',
    '--color-subtle': '#888',
    '--color-focus-ring': '#0066cc',
    /* Black at low alpha; a shadow has to darken the lavender surface below it. */
    '--color-shadow': 'rgb(0 0 0 / 10%)',
    /* Verdict hues dark enough to read on the lavender surface. */
    '--color-ok': '#15803d',
    '--color-err': '#b91c1c',
    /* Callout accents, one hue per alert kind, dark enough for the lavender surface. */
    '--color-callout-note': '#1d4ed8',
    '--color-callout-important': '#6d28d9',
    '--color-callout-warning': '#92400e',
    '--hl-keyword': '#a626a4',
    '--hl-string': '#50a14f',
    '--hl-comment': '#a0a1a7',
    '--hl-number': '#986801',
    '--hl-type': '#c18401',
    '--hl-function': '#4078f2',
    '--hl-property': '#e45649',
    '--hl-heading': '#4078f2',
    '--hl-link': '#0066cc',
    '--hl-emphasis': '#c18401',
  };
}

/**
 Dark mode token values.
 
 @returns declarations object reusable across dark media query and inverse overrides
 
 @example
 ```ts
 const decls = darkTokenDecls();
 // { '--color-fg': ..., '--color-bg': ..., ... }
 ```
 */
function darkTokenDecls(): CssDeclarations {
  return {
    '--color-fg': cssOklchFrom({
      from: cssVar('primary-light',),
      l: cssCalc('1 - ((1 - l) * 0.5)',),
      c: cssCalc('c * 0.2',),
    },),
    '--color-bg': cssOklchFrom({
      from: cssVar('primary-dark',),
      l: cssCalc('l * 0.2',),
      c: cssCalc('c * 0.5',),
    },),
    '--color-link': cssVar('primary-light',),
    '--color-link-visited': '#c084fc',
    '--color-code-bg': cssOklchFrom({
      from: cssVar('color-bg',),
      c: cssCalc('c * 0.1',),
    },),
    '--color-border': '#333',
    '--color-muted': '#999',
    '--color-subtle': '#aaa',
    '--color-focus-ring': '#6db3f2',
    /* Darker than light mode, because the surface a shadow falls on is already near black. */
    '--color-shadow': 'rgb(0 0 0 / 45%)',
    /* Lighter verdict hues, because the surface they sit on is near black. */
    '--color-ok': '#4ade80',
    '--color-err': '#f87171',
    /* Lighter callout accents, because the surface they sit on is near black. */
    '--color-callout-note': '#93c5fd',
    '--color-callout-important': '#c084fc',
    '--color-callout-warning': '#fbbf24',
    '--hl-keyword': '#c678dd',
    '--hl-string': '#98c379',
    '--hl-comment': '#5c6370',
    '--hl-number': '#d19a66',
    '--hl-type': '#e5c07b',
    '--hl-function': '#61afef',
    '--hl-property': '#e06c75',
    '--hl-heading': '#61afef',
    '--hl-link': '#6db3f2',
    '--hl-emphasis': '#e5c07b',
  };
}

/**
 Generates the `:root` block with all color custom properties.
 
 @returns CSS string with custom property declarations
 
 @example
 ```ts
 const css = tokenStyles();
 // ':root { --primary-light: #bf97e3; ... }'
 ```
 */
export function tokenStyles(): string {
  return $({
    rule: ':root',
    decls: {
      '--primary-light': PRIMARY_LIGHT,
      '--primary-dark': PRIMARY_DARK,
      '--font-body': cssCommaList(FONT_STACK_BODY,),
      ...lightTokenDecls(),
    },
  },);
}

/**
 Generates the dark mode override block via `prefers-color-scheme`.
 
 Swaps light color values for dark-appropriate alternatives.
 
 @returns CSS `@media` block string with dark color overrides
 
 @example
 ```ts
 const css = darkModeTokenStyles();
 // '\@media (prefers-color-scheme: dark) { :root { ... } }'
 ```
 */
export function darkModeTokenStyles(): string {
  return $({
    at: 'media',
    params: '(prefers-color-scheme: dark)',
    children: [
      $({
        rule: ':root',
        decls: darkTokenDecls(),
      },),
    ],
  },);
}

/**
 Generates inverse-mode token overrides driven by the theme toggle checkbox.
 
 When `#theme-toggle` is checked, `:has()` flips the active token set:
 system-light users get dark tokens, system-dark users get light tokens.
 
 @returns CSS string with inverse override rules
 
 @example
 ```ts
 const css = inverseTokenStyles();
 ```
 */
export function inverseTokenStyles(): string {
  return [
    $({
      rule: ':root:has(#theme-toggle:checked)',
      decls: darkTokenDecls(),
    },),
    $({
      rule: `:root[${THEME_ATTRIBUTE}="${THEME_INVERT_VALUE}"]`,
      decls: darkTokenDecls(),
    },),
    $({
      at: 'media',
      params: '(prefers-color-scheme: dark)',
      children: [
        $({
          rule: ':root:has(#theme-toggle:checked)',
          decls: lightTokenDecls(),
        },),
        $({
          rule: `:root[${THEME_ATTRIBUTE}="${THEME_INVERT_VALUE}"]`,
          decls: lightTokenDecls(),
        },),
      ],
    },),
  ]
    .join('\n',);
}
