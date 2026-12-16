/**
 Stable dismissal identity for a rendered feed item.

 An item whose link is missing or unsafe has no navigation URL, so the browser
 and server share the identity the renderer puts on the item's metadata instead
 of resolving `#` against the reader address.
 */

import type { ItemWDate, } from './item-type.ts';

/**
 Builds the stable dismissal identity for one feed item from the fields shown
 in its metadata card.
 
 @param itemWDate - Feed item whose rendered fields name the identity
 
 @returns Stable identity string shared by the rendered attribute and server filter
 
 @example
 ```ts
 const identity = getItemIdentity(itemWDate);
 ```
 */
export function getItemIdentity(itemWDate: ItemWDate,): string {
  /**
   Destructured fields so the identity lists exactly the displayed metadata values.
   */
  const {
    item,
    pubDateDate,
    feed,
  } = itemWDate;
  return JSON.stringify({
    title: item.title ?? null,
    publishedAt: pubDateDate.toISOString(),
    feedTitle: feed.title ?? null,
    feedDescription: feed.description ?? null,
  },);
}
