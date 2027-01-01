/**
 Reads HTML attribute values the way rehype-parse stores them and decides
 which elements a browser fetches: a `<link>`'s `rel` relationship and a
 `<source>`'s `media` and `type` conditions.
 
 @module
 */

import type { Element, } from 'hast';

import { nonNullishOrThrow, } from '@monochromatic-dev/or-throw-core/ts';

import type { DeepReadonly, } from './types.ts';

/**
 Sentinel for "this element exposes no candidate asset URL". Shared by the
 one cohesive flow that produces a fetchable URL or nothing: {@link attr}
 (missing/non-string/empty attribute), `firstSrcsetUrl` (empty srcset), and
 `ownAssetUrl` (tag carries no own asset). A `unique symbol`; callers narrow
 with `=== NO_ASSET_URL`.
 */
export const NO_ASSET_URL: unique symbol = Symbol('page-weight/no-asset-url',);

/**
 Reads a string attribute from a hast element.
 
 Returns {@link NO_ASSET_URL} for missing attributes, non-string values, or
 the empty string, simplifying caller logic that would otherwise have to
 narrow the return type and separately reject empty strings. The sentinel
 also names an unset or blank `media` or `type` condition, which is absent in
 the same way a missing URL attribute is.
 
 @param element - source element
 
 @param name - attribute name
 
 @returns trimmed string value, or {@link NO_ASSET_URL}
 
 @example
 ```ts
 attr({ element, name: 'src' }); // 'logo.png' or NO_ASSET_URL
 ```
 */
export function attr(
  {
    element,
    name,
  }: {
    readonly element: DeepReadonly<Element>;
    readonly name: string;
  },
): string | typeof NO_ASSET_URL {
  /**
   Attribute value as hast stores it; may be missing or non-string.
   */
  const raw = element.properties[name];
  if ((typeof raw) !== 'string')
    return NO_ASSET_URL;
  /**
   Whitespace-stripped value so empty-after-trim attributes report as `NO_ASSET_URL`.
   */
  const trimmed = raw.trim();
  return trimmed === '' ? NO_ASSET_URL : trimmed;
}

/**
 Whether `c` is one of the ASCII whitespace characters that bound a token:
 space, tab, newline, carriage return, form feed, vertical tab. Matches the
 exact set the prior recursive walkers tested (ASCII subset of regex `\s`),
 so a non-breaking space and other Unicode spaces are deliberately not
 treated as boundaries.
 
 @param c - single character under inspection
 
 @returns whether `c` is ASCII whitespace
 
 @example
 ```ts
 isWhitespace(' '); // true
 ```
 */
export function isWhitespace(c: string,): boolean {
  return (c === ' ')
    || (c === '\t')
    || (c === '\n')
    || (c === '\r')
    || (c === '\f')
    || (c === '\v');
}

/**
 Link relation tokens that make a browser fetch the linked resource while it
 renders the current page. Navigation relationships (`canonical`, `alternate`,
 `author`, `license`, `next`, `prev`, `search`, ...) name another document the
 browser does not load for this page; connection hints (`preconnect`,
 `dns-prefetch`) open no resource request.
 */
const FETCHING_LINK_RELS = new Set([
  'stylesheet',
  'icon',
  'shortcut',
  'apple-touch-icon',
  'apple-touch-icon-precomposed',
  'mask-icon',
  'manifest',
  'preload',
  'modulepreload',
],);

/**
 Media types mainstream browsers can render when a `<source>` names one in its
 `type` attribute. A source declaring any other type is skipped, matching the
 browser's own type check. A `codecs` parameter after the MIME essence does not
 change the verdict.
 */
const BROWSER_RENDERABLE_MEDIA_TYPES = new Set([
  'video/mp4',
  'video/webm',
  'video/ogg',
  'audio/mpeg',
  'audio/mp4',
  'audio/ogg',
  'audio/wav',
  'audio/webm',
  'audio/flac',
  'audio/aac',
  'image/avif',
  'image/webp',
  'image/jpeg',
  'image/png',
  'image/gif',
  'image/apng',
  'image/svg+xml',
  'image/bmp',
  'image/x-icon',
  'image/vnd.microsoft.icon',
],);

/**
 Reads the `rel` attribute of a `<link>` element as lowercase tokens.
 
 rehype-parse stores `rel` as an array of tokens per property-information's
 `rel` mapping; an absent attribute yields an empty list.
 
 @param element - link element
 
 @returns lowercase rel tokens, empty when absent
 */
function linkRelTokens(element: DeepReadonly<Element>,): string[] {
  /**
   `rel` tokens as hast stores them, if the element has the attribute.
   */
  const { rel, } = element.properties;
  if (rel === undefined)
    return [];
  /**
   Lowercased tokens collected from the parsed array.
   */
  const tokens: string[] = [];
  for (const token of rel)
    tokens.push(token.toLowerCase(),);
  return tokens;
}

/**
 Whether a `<link>` element's relation tokens make the browser fetch its
 `href` for the current page: at least one fetching relation and no
 `alternate` token, which defers an alternate stylesheet until the reader
 selects it.
 
 @param element - link element
 
 @returns whether the linked resource is fetched while rendering
 
 @example
 ```ts
 linkRelFetches(linkElement); // true for rel="stylesheet", false for rel="canonical"
 ```
 */
export function linkRelFetches(element: DeepReadonly<Element>,): boolean {
  /**
   Whether a fetching relation token was seen so far.
   */
  let fetches = false;
  for (const token of linkRelTokens(element,)) {
    if (token === 'alternate')
      return false;
    if (FETCHING_LINK_RELS.has(token,))
      fetches = true;
  }
  return fetches;
}

/**
 Whether a `<source>` element's `media` attribute applies in the tool's
 assumed default environment: a screen with no viewport or preference
 condition. A condition the tool cannot evaluate is not assumed to match, so
 the next unconditional source or the element's fallback is weighed instead.
 
 @param element - source element
 
 @returns whether the media condition applies
 
 @example
 ```ts
 sourceMediaMatches(sourceElement); // false for media="(prefers-color-scheme: dark)"
 ```
 */
export function sourceMediaMatches(element: DeepReadonly<Element>,): boolean {
  /**
   The `media` attribute value, or the absent sentinel when unset or blank.
   */
  const media = attr({
    element,
    name: 'media',
  },);
  if (media === NO_ASSET_URL)
    return true;
  /**
   Lowercased value compared against the two unconditional screen media types.
   */
  const normalized = media.toLowerCase();
  return (normalized === 'all') || (normalized === 'screen');
}

/**
 Whether a `<source>` element's `type` attribute names a media type a browser
 can render. Unset or blank is accepted; a `codecs` parameter after the MIME
 essence is ignored.
 
 @param element - source element
 
 @returns whether the source type is accepted
 
 @example
 ```ts
 sourceTypeRenderable(sourceElement); // false for type="video/avi"
 ```
 */
export function sourceTypeRenderable(element: DeepReadonly<Element>,): boolean {
  /**
   The `type` attribute value, or the absent sentinel when unset or blank.
   */
  const type = attr({
    element,
    name: 'type',
  },);
  if (type === NO_ASSET_URL)
    return true;
  /**
   MIME essence text before any `;` parameters.
   */
  const essenceSource = nonNullishOrThrow(type.split(';',)[0],);
  /**
   Lowercased MIME essence without its parameters.
   */
  const essence = essenceSource.trim()
    .toLowerCase();
  return BROWSER_RENDERABLE_MEDIA_TYPES.has(essence,);
}
