/**
 Site header bar with navigation.
 
 Renders the brand logo, site name, and nav shell as a
 `<site-header>` custom element. The nav holds four controls, each one touch
 target square: the link to the page of other people's sites (the owner,
 2026-12-06, chose a header icon for it), the `<lang-switcher>`, the
 `<theme-toggle>` and the `<site-search>`.
 */
import {
  cssCalc,
  cssRem,
  cssVar,
  hCss as $,
  hHtml as h,
} from '@monochromatic-dev/hyperscript-core/ts';

import {
  i18n,
  type Locale,
} from '../i18n/index.ts';
import { INTERESTING_SITES_PAGE_NAME, } from '../lib/interesting-sites-page-name.ts';
import { icon, } from '../lib/icon/icon.ts';
import {
  BORDER_WIDTH_REM,
  FONT_WEIGHT_EMPHASIS,
  GAP,
  GAP_SMALL,
  TOUCH_TARGET,
} from '../style/constants.ts';
import { html as langSwitcherHtml, } from './lang-switcher.ts';
import { html as siteSearchHtml, } from './site-search.ts';
import { html as themeToggleHtml, } from './theme-toggle.ts';

//region Constants

/**
 Chain-link glyph from Material Symbols Outlined for the link to the page of other
 people's sites; the literal name stays in the `icon('...')` call so the font
 subsetter's source scan keeps the glyph.
 */
const INTERESTING_SITES_ICON = icon('link',);

/**
 Side of the square brand logo, in rem.
 */
const BRAND_LOGO_REM = 2;

//endregion Constants

//region CSS

/**
 Header bar layout, brand link, and nav styles.
 
 @returns CSS string for the `<site-header>` element
 
 @example
 ```ts
 const styles = css();
 ```
 */
export function css(): string {
  return [
    $({
      rule: 'site-header header',
      decls: {
        display: 'flex',
        'align-items': 'center',
        'justify-content': 'space-between',
        'padding-block': cssRem(GAP,),
        'padding-inline': cssRem(GAP,),
        'border-block-end-style': 'solid',
        'border-block-end-width': cssCalc(BORDER_WIDTH_REM,),
        'border-block-end-color': cssVar('color-border',),
        // When the brand and four full-size controls do not fit on one line (a 320 px
        // screen leaves 288 px for the 314 px they need), the nav wraps to a second line
        // rather than any control shrinking under a touch target (the owner,
        // 2026-12-06: "Wrap icons to a second row"). The brand and the nav never touch.
        'flex-wrap': 'wrap',
        'column-gap': cssRem(GAP_SMALL,),
        'row-gap': 0,
      },
    },),
    $({
      rule: 'site-header .brand',
      decls: {
        display: 'flex',
        'align-items': 'center',
        gap: cssRem(GAP_SMALL,),
        'text-decoration-line': 'none',
        color: 'inherit',
        'font-weight': FONT_WEIGHT_EMPHASIS,
      },
      children: [
        $({
          rule: '& img',
          decls: {
            'inline-size': cssRem(BRAND_LOGO_REM,),
            'block-size': cssRem(BRAND_LOGO_REM,),
          },
        },),
      ],
    },),
    $({
      rule: 'site-header nav',
      decls: {
        display: 'flex',
        'align-items': 'center',
        // Each control is a touch-target cell with its glyph centred, so the cells
        // space the glyphs, and no gap widens the line the nav needs.
        gap: 0,
        // Keeps the nav at the end of its line when it wraps onto a line of its own.
        'margin-inline-start': 'auto',
      },
    },),
    $({
      rule: 'site-header .interesting-sites-link',
      decls: {
        display: 'inline-flex',
        'align-items': 'center',
        'justify-content': 'center',
        'min-inline-size': cssRem(TOUCH_TARGET,),
        'min-block-size': cssRem(TOUCH_TARGET,),
        color: 'inherit',
        // An icon control like its neighbours, which draw no link underline.
        'text-decoration-line': 'none',
      },
      children: [
        $({
          rule: '&:focus-visible',
          decls: {
            'outline-color': cssVar('color-focus-ring',),
            'outline-style': 'solid',
            'outline-width': cssCalc(BORDER_WIDTH_REM,),
            'outline-offset': cssCalc(BORDER_WIDTH_REM,),
          },
        },),
      ],
    },),
  ]
    .join('\n',);
}

//endregion CSS

//region HTML

/**
 Renders the site header as a `<site-header>` custom element.
 
 @param lang - current language code for localized text and links
 
 @param currentName - current post slug; forwarded to the lang switcher
 so its items can link to the same post in the target locale
 
 @param availableInLangs - locales in which the current post exists;
 forwarded to the lang switcher to compute per-locale fallbacks
 
 @returns HTML string for the header
 
 @example
 ```ts
 const markup = html({ lang: 'en', currentName: 'hello', availableInLangs: ['en', 'ca'] });
 ```
 */
export function html(
  {
    lang,
    currentName,
    availableInLangs,
  }: {
    readonly lang: Locale;
    readonly currentName?: string;
    readonly availableInLangs?: readonly Locale[];
  },
): string {
  return h({
    tag: 'site-header',
    attrs: { 'data-is': '', },
    children: [
      h({
        tag: 'header',
        children: [
          h({
            tag: 'a',
            attrs: { href: `/${lang}`, },
            class: 'brand',
            children: [
              h({
                tag: 'img',
                attrs: {
                  src: '/favicon.svg',
                  alt: i18n.label(
                    lang,
                    'brandImageAlt',
                  ),
                },
              },),
              h({
                tag: 'span',
                text: i18n.label(
                  lang,
                  'siteName',
                ),
              },),
            ],
          },),
          h({
            tag: 'nav',
            children: [
              h({
                tag: 'a',
                class: 'interesting-sites-link',
                attrs: {
                  href: `/${lang}/${INTERESTING_SITES_PAGE_NAME}`,
                  'aria-label': i18n.label(
                    lang,
                    'interestingSitesTitle',
                  ),
                  title: i18n.label(
                    lang,
                    'interestingSitesTitle',
                  ),
                },
                children: [h({
                  tag: 'span',
                  class: 'material-symbols-outlined',
                  attrs: { 'aria-hidden': 'true', },
                  text: INTERESTING_SITES_ICON,
                },),],
              },),
              langSwitcherHtml({
                currentLang: lang,
                ...(currentName !== undefined ? { currentName, } : {}),
                ...(availableInLangs !== undefined ? { availableInLangs, } : {}),
              },),
              themeToggleHtml(lang,),
              siteSearchHtml(lang,),
            ],
          },),
        ],
      },),
    ],
  },);
}

//endregion HTML
