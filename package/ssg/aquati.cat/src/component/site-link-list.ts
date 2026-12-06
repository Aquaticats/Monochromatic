/**
 List of other people's sites, one entry per site.

 Renders a `<site-link-list>` custom element wrapping a semantic `<ul>`. Each entry
 is the site's own name, linked to the site, then one line on what the site is, then
 the host the link leads to, so a reader sees where a link goes before following it.

 The list lays out in the post grid's columns, so the page that holds it lines up
 with the language landing page beside it.
 */
import {
  cssCompounded,
  cssRem,
  cssVar,
  hCss as $,
  hHtml as h,
} from '@monochromatic-dev/hyperscript-core/ts';

import {
  FONT_SIZE_H2,
  FONT_SIZE_SMALL,
  GAP,
  POST_GRID_MIN,
  TOUCH_TARGET,
} from '../style/constants.ts';

//region Types

/**
 One site the list links to.
 */
export type LinkedSite = {
  /**
   Address the entry links to, as the site itself serves it.
   */
  readonly url: string;
  /**
   The site's own name, as its main heading writes it.
   */
  readonly name: string;
  /**
   Language tag of {@link LinkedSite.name}, from the site's own `<html lang>`, so a
   screen reader pronounces the name in its own language whatever the page's is.
   */
  readonly nameLang: string;
  /**
   One line on what the site is, in the language of the page that lists it.
   */
  readonly description: string;
};

//endregion Types

//region CSS

/**
 Grid, name and host styles for the `<site-link-list>` element.

 The name's link is at least one touch target tall, because it is the entry's only
 interactive element and a heading's line box alone is shorter than that.

 @returns CSS string for the site list

 @example
 ```ts
 const styles = css();
 ```
 */
export function css(): string {
  return [
    $({
      rule: 'site-link-list ul',
      decls: {
        display: 'grid',
        'grid-template-columns': cssCompounded([
          `repeat(auto-fit, minmax(${cssRem(POST_GRID_MIN,)}, 1fr))`,
        ],),
        gap: cssRem(GAP,),
        'list-style-type': 'none',
        'padding-inline-start': 0,
      },
    },),
    $({
      rule: 'site-link-list h2',
      decls: {
        'margin-block': 0,
        'font-size': cssRem(FONT_SIZE_H2,),
      },
      children: [
        $({
          rule: '& a',
          decls: {
            display: 'inline-flex',
            'align-items': 'center',
            'min-block-size': cssRem(TOUCH_TARGET,),
          },
        },),
      ],
    },),
    $({
      rule: 'site-link-list .description',
      decls: { 'margin-block': 0, },
    },),
    $({
      rule: 'site-link-list .host',
      decls: {
        'margin-block': 0,
        'font-size': cssRem(FONT_SIZE_SMALL,),
        color: cssVar('color-muted',),
      },
    },),
  ]
    .join('\n',);
}

//endregion CSS

//region HTML

/**
 Renders one site as a list item: its name as a linked heading, its line, then its host.

 @param site - site to render

 @returns HTML string for the list item
 */
function siteItem(site: LinkedSite,): string {
  return h({
    tag: 'li',
    children: [
      h({
        tag: 'h2',
        children: [h({
          tag: 'a',
          attrs: {
            href: site.url,
            lang: site.nameLang,
          },
          text: site.name,
        },),],
      },),
      h({
        tag: 'p',
        class: 'description',
        text: site.description,
      },),
      h({
        tag: 'p',
        class: 'host',
        text: new URL(site.url,).host,
      },),
    ],
  },);
}

/**
 Renders the sites inside a `<site-link-list>` custom element, in the order given.

 @param sites - sites to list

 @returns HTML string for the site list

 @example
 ```ts
 const markup = html([{ url: 'https://example.com/', name: 'Example', nameLang: 'en', description: 'An example.' }]);
 ```
 */
export function html(sites: readonly LinkedSite[],): string {
  return h({
    tag: 'site-link-list',
    attrs: { 'data-is': '', },
    children: [
      h({
        tag: 'ul',
        children: sites.map(siteItem,),
      },),
    ],
  },);
}

//endregion HTML
