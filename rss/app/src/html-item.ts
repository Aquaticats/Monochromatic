/**
 Renders a single RSS feed item as an HTML list-item element.
 */

import { hHtml as h, } from '@monochromatic-dev/hyperscript-core/ts';
import { css, } from './asset.ts';
import { getItemIdentity, } from './item-identity.ts';
import type { ItemWDate, } from './item-type.ts';
import {
  FALLBACK_FEED_LINK,
  normalizeFeedLink,
} from './link.ts';

/**
 Renders a single feed item as an HTML list item.
 
 @param options - Feed item with its position in the rendered list
 
 @returns HTML string for the feed item
 
 @example
 ```ts
 const html = itemToFeed({ itemWDate: item, index: 0 });
 ```
 */
export function itemToFeed(
  options: {
    readonly itemWDate: ItemWDate;
    readonly index: number;
  },
): string {
  /**
   Destructured top-level inputs so the body reads without `options.` prefix.
   */
  const {
    itemWDate,
    index,
  } = options;
  /**
   Destructured nested fields so the JSX-like tree reads directly.
   */
  const {
    item,
    pubDateDate,
    feed,
  } = itemWDate;
  /**
   True when the feed item carries no link at all, so its title renders as plain text.
   */
  const isLinkless = (item.link === undefined) || (item.link === '');
  /**
   Validated navigation target, or the fallback when the item carries no link.
   */
  const renderedLink = item.link === undefined
    ? FALLBACK_FEED_LINK
    : normalizeFeedLink(item.link,);
  /**
   Title text shared by the navigation anchor and the plain-text linkless heading.
   */
  const titleText = item.title
    ?? 'Untitled';
  /**
   Accessible name for the description iframe, naming the item and its feed with
   safe fallbacks when either title is absent.
   */
  const descriptionTitle = `Description of ${
    (item.title === undefined) || (item.title === '')
      ? 'an untitled item'
      : item.title
  } from ${
    (feed.title === undefined) || (feed.title === '')
      ? 'an unknown feed'
      : feed.title
  }`;
  /**
   Heading carrying a navigation anchor for linked items and plain text for linkless items.
   */
  const titleHeading = isLinkless
    ? h({
      tag: 'h2',
      class: 'feed__title',
      text: titleText,
    },)
    : h({
      tag: 'h2',
      class: 'feed__title',
      children: [
        h({
          tag: 'a',
          class: 'feed__link',
          attrs: { href: renderedLink, },
          text: titleText,
        },),
      ],
    },);
  /**
   Optional iframe markup omitted when description is absent so empty content stays unrendered.
   */
  const descriptionIframe = (item.description
    !== undefined) && (item.description
      !== '')
    ? h({
      tag: 'iframe',
      class: 'feed__description',
      attrs: {
        src: `data:text/html;charset=utf-8,${
          encodeURIComponent(
            `<style>${css}</style>${item.description}`,
          )
        }`,
        sandbox: '',
        title: descriptionTitle,
      },
    },)
    : '';

  return h({
    tag: 'li',
    class: 'feed',
    attrs: { value: String(index,), },
    children: [
      h({
        tag: 'div',
        class: 'feed__metadata',
        attrs: {
          'data-display': 'contents',
          ...((renderedLink === FALLBACK_FEED_LINK)
            ? { 'data-item-identity': getItemIdentity(itemWDate,), }
            : {}),
        },
        children: [
          titleHeading,
          h({
            tag: 'time',
            class: 'feed__date',
            attrs: { datetime: pubDateDate.toISOString(), },
            text: pubDateDate.toLocaleString(),
          },),
          h({
            tag: 'p',
            class: 'feed__source',
            children: [
              h({
                tag: 'span',
                class: 'feed__itemTitle',
                text: feed.title
                  ?? 'Unknown',
              },),
              ...(((feed.description
                !== undefined) && (feed.description
                  !== ''))
                // The space keeps the description from running into the title.
                ? [
                  ' ',
                  h({
                    tag: 'span',
                    class: 'feed__itemDescription',
                    text: feed.description,
                  },),
                ]
                : []),
            ],
          },),
        ],
      },),
      descriptionIframe,
    ]
      .filter(function isTruthy(value,) {
        return value !== '';
      },),
  },);
}
