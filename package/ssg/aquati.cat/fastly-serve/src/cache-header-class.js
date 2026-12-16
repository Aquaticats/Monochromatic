/*
 * The cache classes this mirror promises, in the build's own rule.
 *
 * The publisher this app runs cannot send these: measured under Fastly's local Compute server on this site's own
 * dist/, it sends no Cache-Control at all on HTML, feeds, the search index and the manifest, and it sends
 * `max-age=31536000` without `public` or `immutable` on a static item
 * (package/ssg/aquati.cat/VETTING.fastly-static-publisher-2026-12-03.md, "What the configuration can and cannot
 * express"). So this app sets the class of every file it serves, and that one paragraph
 * (package/ssg/aquati.cat/DESIGN.site-update-of-2026-12.md, "The cache headers the README promises") is the rule:
 *
 * - a name matching `\.[0-9a-f]{10}\.` is immutable;
 * - every other file is `no-cache`;
 * - an error response is `no-store`, which is the publisher's own value and is left alone here.
 */

/** Header value for a file whose name carries a content fingerprint. */
export const IMMUTABLE_CACHE_CONTROL = 'public, max-age=31536000, immutable';

/** Header value for every other file: the browser revalidates, and a revalidation costs one 304. */
export const REVALIDATE_CACHE_CONTROL = 'no-cache';

/** A fingerprinted name: ten lowercase hex digits between two dots, and no more digits on either side. */
export const FINGERPRINT_PATTERN = /\.[0-9a-f]{10}\./;

/**
 * The Cache-Control value for a request path.
 *
 * A request path names the file it is served from: the publisher's `autoExt` appends `.html` to a path that has no
 * extension in its last segment, and a fingerprinted name always has one, so the two never meet.
 *
 * @param {string} pathname - The request path, starting with a slash.
 * @returns {string} The class's header value.
 * @example
 * cacheControlForPath('/styles.ff45fb5dc8.css');
 * // => 'public, max-age=31536000, immutable'
 * @example
 * cacheControlForPath('/en/about');
 * // => 'no-cache'
 */
export function cacheControlForPath(pathname) {
  return FINGERPRINT_PATTERN.test(pathname) ? IMMUTABLE_CACHE_CONTROL : REVALIDATE_CACHE_CONTROL;
}

/**
 * A served response wearing its cache class.
 *
 * A 304 carries the class of the 200 it replaces, because RFC 9110's section 15.4.5 lists Cache-Control among the
 * headers a 304 must carry when the 200 would, and the publisher drops every override on a 304. An error keeps the
 * publisher's own `no-store`: a missing fingerprinted asset must never be pinnable for a year, which is the mistake the
 * repository's old Caddy file made.
 *
 * @param {Response | null} response - What the publisher served, or null for "no file matched".
 * @param {string} cacheControl - The class the request path names.
 * @returns {Response | null} The same response with that class, or the response untouched when it is an error or
 *   nothing.
 * @example
 * withCacheControl(new Response('ok'), IMMUTABLE_CACHE_CONTROL)?.headers.get('cache-control');
 * // => 'public, max-age=31536000, immutable'
 */
export function withCacheControl(response, cacheControl) {
  if (response === null) {
    return null;
  }
  const isError = response.status >= 400;
  if (isError) {
    return response;
  }
  const headers = new Headers(response.headers);
  headers.set('cache-control', cacheControl);
  return new Response(response.body, {
    status: response.status,
    statusText: response.statusText,
    headers,
  });
}
