/**
 Feed link normalization shared by the rendered navigation anchor, the ignore
 filter, and the browser's ignore request.
 */

/**
 Fallback href used when a feed item has no safe HTTP(S) navigation target.
 Non-empty and distinct from every absolute HTTP(S) URL.
 */
export const FALLBACK_FEED_LINK = '#';

/**
 Normalizes a feed link to an absolute HTTP or HTTPS URL.
 Missing, empty, relative, malformed, and non-HTTP(S) links fall back to
 {@link FALLBACK_FEED_LINK} so no caller renders or stores them as a
 navigation target.
 
 @param link - raw feed link or rendered anchor href
 
 @returns canonical HTTP(S) URL, or {@link FALLBACK_FEED_LINK} when the link is not acceptable
 
 @example
 ```ts
 normalizeFeedLink('javascript:alert(1)'); // '#'
 normalizeFeedLink('https://example.com/article'); // 'https://example.com/article'
 ```
 */
export function normalizeFeedLink(link: string,): string {
  if ((link === '') || (!URL.canParse(link,)))
    return FALLBACK_FEED_LINK;
  /**
   Parsed URL whose protocol and canonical serialization decide the result.
   */
  const parsed = new URL(link,);
  if ((parsed.protocol !== 'http:') && (parsed.protocol !== 'https:'))
    return FALLBACK_FEED_LINK;
  return parsed.href;
}
