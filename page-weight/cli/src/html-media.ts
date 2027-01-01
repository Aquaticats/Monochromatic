/**
 Media-parent asset extraction shared by the HTML reference walker.
 */
import type { Element, } from 'hast';

import {
  attr,
  isWhitespace,
  NO_ASSET_URL,
  sourceMediaMatches,
  sourceTypeRenderable,
} from './html-attribute-conditions.ts';
import {
  isElement,
  isText,
} from './html-node-guards.ts';
import type { DeepReadonly, } from './types.ts';

/**
 Sentinel returned by {@link inlineStyleText} when a `<style>` block has no
 non-blank text content. A `unique symbol`; callers narrow with
 `=== BLANK_STYLE`.
 */
export const BLANK_STYLE: unique symbol = Symbol('page-weight style block has no text',);

/**
 Returns the first candidate URL from a `srcset` attribute value.
 
 Browsers evaluate the full candidate set before picking one, but the
 exact pick depends on viewport and DPR; the first candidate is a
 reasonable proxy for the "canonical" reference.
 
 The pick is read out with {@link firstNonWhitespaceToken}.
 
 @param srcset - raw srcset value, e.g. `"a.jpg 1x, b.jpg 2x"`
 
 @returns first URL, or {@link NO_ASSET_URL} if the value is empty
 */
function firstSrcsetUrl(srcset: string,): string | typeof NO_ASSET_URL {
  /**
   First candidate descriptor in the srcset list; used as the canonical pick.
   */
  const first = srcset.split(',',)[0]
    ?.trim();
  if ((first === undefined) || (first === ''))
    return NO_ASSET_URL;
  // `first` is trimmed and non-empty, so it carries at least one non-whitespace
  // character; the leading-token scan therefore always yields a non-empty URL.
  return firstNonWhitespaceToken(first,);
}

/**
 Returns the leading non-whitespace token of `line`. Single linear pass:
 skips leading whitespace, then runs to the next whitespace. Empty input or a
 whitespace-only line returns an empty token. Exported so its edge-case
 behavior can be covered by unit tests directly.
 
 @param line - input line
 
 @returns first non-whitespace token (possibly empty)
 
 @example
 ```ts
 firstNonWhitespaceToken('  a.jpg 2x'); // 'a.jpg'
 firstNonWhitespaceToken('   ');        // ''
 ```
 */
export function firstNonWhitespaceToken(line: string,): string {
  // Single linear pass over `line`: skip the leading-whitespace run, then
  // collect characters until the next whitespace. Each character is visited at
  // most once (O(n) time, O(1) stack, no recursion). Fragments are pushed and
  // joined once, mirroring the codebase's other linear string scanners.
  return (function scan(): string {
    /**
     Token characters collected after the leading-whitespace run ends; joined once at the end.
     */
    const chars: string[] = [];
    /**
     Whether the leading-whitespace run has ended and token capture has begun.
     */
    let started = false;
    for (const c of line) {
      if (isWhitespace(c,)) {
        if (started)
          break;
        continue;
      }
      started = true;
      chars.push(c,);
    }
    return chars.join('',);
  })();
}

/**
 Track kinds a browser enables when the `<track>` element carries the boolean
 `default` attribute; metadata tracks stay disabled and unfetched.
 */
const DEFAULT_ENABLED_TRACK_KINDS = new Set([
  'subtitles',
  'captions',
  'descriptions',
],);

/**
 Returns an inline `<style>` element's text content, or {@link BLANK_STYLE}
 when the block is blank so the caller's accumulator stays clean.
 
 @param element - `<style>` element
 
 @returns concatenated stylesheet text, or {@link BLANK_STYLE} when blank
 
 @example
 ```ts
 inlineStyleText(styleElement); // 'body { color: red }'
 ```
 */
export function inlineStyleText(element: DeepReadonly<Element>,): string | typeof BLANK_STYLE {
  /**
   Text-node fragments collected from the `<style>` children.
   */
  const parts: string[] = [];
  for (const child of element.children) {
    if (isText(child,))
      parts.push(child.value,);
  }
  /**
   Concatenated `<style>` content; only emitted when non-blank.
   */
  const text = parts.join('',);
  return text.trim() === '' ? BLANK_STYLE : text;
}

/**
 Returns an `<img>` element's candidate URL: its `srcset` first candidate when
 set, otherwise its `src`.
 
 @param element - img element
 
 @returns URL to fetch, or {@link NO_ASSET_URL} when the element has neither
 
 @example
 ```ts
 imgUrl(imgElement); // 'photo.png'
 ```
 */
export function imgUrl(element: DeepReadonly<Element>,): string | typeof NO_ASSET_URL {
  /**
   `<img>` `srcset`, preferred over `src` when set. `srcSet` is hast's
   property name for the `srcset` attribute.
   */
  const srcset = attr({
    element,
    name: 'srcSet',
  },);
  if (srcset !== NO_ASSET_URL)
    return firstSrcsetUrl(srcset,);
  return attr({
    element,
    name: 'src',
  },);
}

/**
 Returns the URL a `<track>` child contributes in the default environment.
 
 A browser fetches a track's file only when the track is enabled:
 the boolean `default` attribute on subtitles (the absent kind), captions or
 descriptions. A track without `default`, and a metadata track, is not
 fetched while the page renders.
 
 @param element - track element
 
 @returns candidate URL, or {@link NO_ASSET_URL} when the track is not default-enabled
 */
function defaultTrackUrl(element: DeepReadonly<Element>,): string | typeof NO_ASSET_URL {
  /**
   Boolean `default` attribute value from hast properties.
   */
  const { default: defaultAttribute, } = element.properties;
  if (defaultAttribute !== true)
    return NO_ASSET_URL;
  /**
   `kind` attribute value, or the absent sentinel when unset or blank.
   */
  const kindAttribute = attr({
    element,
    name: 'kind',
  },);
  /**
   Lowercased track kind; an absent kind is subtitles by HTML default.
   */
  const kind = kindAttribute === NO_ASSET_URL
    ? 'subtitles'
    : kindAttribute.toLowerCase();
  if (!DEFAULT_ENABLED_TRACK_KINDS.has(kind,))
    return NO_ASSET_URL;
  return attr({
    element,
    name: 'src',
  },);
}

/**
 Returns the URL a media-parent element selects for its own media content.
 
 A `<video>` or `<audio>` element's own `src` takes precedence over its
 `<source>` children. Otherwise the first `<source>` child whose `media`
 condition applies in the default environment and whose `type` names a
 browser-renderable media type is picked, preferring its `srcset` first
 candidate over its `src`. When no `<source>` qualifies, a `<picture>` falls
 back to its `<img>` child and a media element without one has no candidate.
 
 @param element - the `<picture>` / `<video>` / `<audio>` element
 
 @returns URL the media element most likely fetches, or {@link NO_ASSET_URL}
 */
function mediaPrimaryUrl(element: DeepReadonly<Element>,): string | typeof NO_ASSET_URL {
  if ((element.tagName
    === 'video') || (element.tagName
      === 'audio')) {
    /**
     The element's own `src`, which the browser loads instead of its `<source>` children.
     */
    const ownSrc = attr({
      element,
      name: 'src',
    },);
    if (ownSrc !== NO_ASSET_URL)
      return ownSrc;
  }
  for (const child of element.children) {
    /**
     Whether this child is a `<source>` element candidate.
     */
    const isSourceChild = isElement(child,) && (child.tagName === 'source');
    if (!isSourceChild)
      continue;
    if (!sourceMediaMatches(child,))
      continue;
    if (!sourceTypeRenderable(child,))
      continue;
    /**
     `srcset` on the current `<source>` child, if any; preferred over `src`.
     */
    const srcset = attr({
      element: child,
      name: 'srcSet',
    },);
    if (srcset !== NO_ASSET_URL) {
      /**
       Canonical first candidate of the `<source>` `srcset`.
       */
      const url = firstSrcsetUrl(srcset,);
      if (url !== NO_ASSET_URL)
        return url;
    }
    /**
     Plain `src` fallback for the current `<source>` child when no `srcset` is set.
     */
    const src = attr({
      element: child,
      name: 'src',
    },);
    if (src !== NO_ASSET_URL)
      return src;
  }
  if (element.tagName
    === 'picture') {
    for (const child of element.children) {
      if (isElement(child,)
        && (child.tagName
          === 'img')) {
        /**
         Fallback `<img>` URL used when no `<source>` child matched.
         */
        const src = imgUrl(child,);
        if (src !== NO_ASSET_URL)
          return src;
      }
    }
  }
  return NO_ASSET_URL;
}

/**
 Collects the URLs a media-parent element (`<picture>`, `<video>`, `<audio>`)
 would cause a browser to fetch.
 
 The media content URL comes from {@link mediaPrimaryUrl}. A `<video>` also
 fetches its `poster` image, and a `<video>` or `<audio>` fetches each
 `<track>` that is enabled by default.
 
 @param element - the `<picture>` / `<video>` / `<audio>` element
 
 @returns URLs the media element most likely fetches plus any `<style>`
   contents seen among its children
 
 @example
 ```ts
 collectMedia(videoElement); // { urls: ['clip.mp4', 'poster.jpg'], styles: [] }
 ```
 */
export function collectMedia(
  element: DeepReadonly<Element>,
): {
  readonly urls: readonly string[];
  readonly styles: readonly string[];
} {
  /**
   Inline `<style>` bodies found among the media children, in source order.
   */
  const styles: string[] = [];
  /**
   Asset URLs the media element causes a browser to fetch, in collection order.
   */
  const urls: string[] = [];
  for (const child of element.children) {
    if (isElement(child,) && (child.tagName
      === 'style')) {
      /**
       Text of the current `<style>` child, when non-blank.
       */
      const text = inlineStyleText(child,);
      if (text !== BLANK_STYLE)
        styles.push(text,);
    }
  }
  /**
   URL of the media content itself, when the element selects one.
   */
  const primary = mediaPrimaryUrl(element,);
  if (primary !== NO_ASSET_URL)
    urls.push(primary,);
  if (element.tagName
    === 'video') {
    /**
     Poster image the browser fetches before or beside the video.
     */
    const poster = attr({
      element,
      name: 'poster',
    },);
    if (poster !== NO_ASSET_URL)
      urls.push(poster,);
  }
  if ((element.tagName
    === 'video') || (element.tagName
      === 'audio')) {
    for (const child of element.children) {
      if (isElement(child,) && (child.tagName
        === 'track')) {
        /**
         Track file URL when the track is enabled by default.
         */
        const trackUrl = defaultTrackUrl(child,);
        if (trackUrl !== NO_ASSET_URL)
          urls.push(trackUrl,);
      }
    }
  }
  return {
    urls,
    styles,
  };
}
