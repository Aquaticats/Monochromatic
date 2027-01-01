/**
 HTML asset reference extraction.
 
 Parses an HTML document with rehype-parse and walks the resulting hast tree
 to collect every local asset URL the page would cause a browser to fetch.
 */
import type {
  Element,
  Node,
  Parent,
  Root,
} from 'hast';
import { nonNullishOrThrow, } from '@monochromatic-dev/or-throw-core/ts';
import rehypeParse from 'rehype-parse';
import { unified, } from 'unified';

import {
  attr,
  linkRelFetches,
  NO_ASSET_URL,
} from './html-attribute-conditions.ts';
import {
  BLANK_STYLE,
  collectMedia,
  imgUrl,
  inlineStyleText,
} from './html-media.ts';
import {
  isElement,
} from './html-node-guards.ts';
import type { DeepReadonly, } from './types.ts';
import { startsWithUriScheme, } from './url-detect.ts';

export { firstNonWhitespaceToken, } from './html-media.ts';

/**
 Sentinel returned by {@link localUrlOrAbsent} when a candidate URL is not a
 local reference: absent, external scheme, protocol-relative, data URI, or
 fragment-only. A `unique symbol`; callers narrow with `=== NON_LOCAL_REF`.
 */
const NON_LOCAL_REF: unique symbol = Symbol('page-weight reference is not local',);

/**
 Sentinel for "the document declares no `<base href>` yet". A `unique symbol`;
 the walker stores the first base value when it meets a `<base>` element with a
 string `href`.
 */
const NO_DOCUMENT_BASE: unique symbol = Symbol('page-weight document has no base href',);

/**
 Reusable unified parser configured for full HTML documents.
 */
const parser = unified()
  .use(rehypeParse,);

/**
 Parses an HTML source string into a hast root node.
 
 @param source - raw HTML text
 
 @returns hast root node
 */
function parseHtml(source: string,): Root {
  return parser.parse(source,) as Root;
}

/**
 Type-guards a generic hast node as a `Parent` (carries a `children` array).
 
 Replaces a `Partial<Parent>` view: `Partial` reopens every property as
 optional, which `no-optional-escape` bans, whereas a guard narrows precisely
 to the nodes that have children to descend into.
 
 @param node - hast node to test
 
 @returns whether the node has children to descend into
 */
function isParent(node: DeepReadonly<Node>,): node is DeepReadonly<Parent> {
  return ('children' in node)
    && Array.isArray(node.children,);
}

/**
 Returns the local reference carried by a candidate URL, or
 {@link NON_LOCAL_REF} when the candidate is missing, external, a data URI,
 or fragment-only.
 
 The candidate is an optional `string`: producers that found no URL convert
 their {@link NO_ASSET_URL} sentinel to `undefined` at this seam rather than
 threading a foreign sentinel into this function's narrowing. External
 schemes are detected via {@link startsWithUriScheme}.
 
 @param raw - candidate URL, or `undefined` when the source element had none
 
 @returns trimmed local reference, or {@link NON_LOCAL_REF}
 */
function localUrlOrAbsent(raw?: string,): string | typeof NON_LOCAL_REF {
  if (raw === undefined)
    return NON_LOCAL_REF;
  /**
   Whitespace-stripped form so empty and fragment-only references are filtered out.
   */
  const trimmed = raw.trim();
  if ((trimmed === '') || trimmed
    .startsWith('#',))
    return NON_LOCAL_REF;
  if (trimmed.startsWith('//',)
    || startsWithUriScheme(trimmed,))
    return NON_LOCAL_REF;
  return trimmed;
}

/**
 Tag names whose child `<source>` / `<img>` elements are picked by the browser
 rather than all loaded. Handled specially to avoid over-counting.
 */
const MEDIA_PARENTS = new Set([
  'picture',
  'video',
  'audio',
],);

/**
 Collects a single element's own asset URL (not recursing into children).
 
 Returned URL maps directly to a browser fetch. Children are walked
 separately by the main walker; media parents are handled by
 {@link collectMedia} instead because their children compete for one fetch.
 
 @param element - element to inspect
 
 @returns URL to fetch, or {@link NO_ASSET_URL} when the element has no own
   asset
 */
function ownAssetUrl(element: DeepReadonly<Element>,): string | typeof NO_ASSET_URL {
  if (element.tagName
    === 'link') {
    if (!linkRelFetches(element,))
      return NO_ASSET_URL;
    return attr({
      element,
      name: 'href',
    },);
  }
  if (
    (element.tagName
      === 'script')
      || (element.tagName
        === 'iframe')
      || (element.tagName
        === 'embed')
  ) {
    return attr({
      element,
      name: 'src',
    },);
  }
  if (element.tagName
    === 'object') {
    return attr({
      element,
      name: 'data',
    },);
  }
  if (element.tagName
    === 'img')
    return imgUrl(element,);
  if (element.tagName
    === 'use') {
    /**
     `<use>` `href`, preferred over the legacy `xlink:href`, which hast stores
     as the camelCase property `xLinkHref`.
     */
    const href = attr({
      element,
      name: 'href',
    },);
    if (href !== NO_ASSET_URL)
      return href;
    return attr({
      element,
      name: 'xLinkHref',
    },);
  }
  return NO_ASSET_URL;
}

/**
 Walk result: the local asset URLs referenced by a single HTML document
 plus inline stylesheet text blocks (which need their own `url()` scan).
 */
export type HtmlReferences = {
  /**
   Relative/absolute asset URLs as written in the source HTML.
   */
  readonly urls: readonly string[];
  /**
   Raw CSS text from `<style>` blocks, pending `url()` extraction.
   */
  readonly inlineStyles: readonly string[];
  /**
   Value of the document's first `<base href>` element, absent when the
   document declares none.
   */
  readonly baseHref?: string;
};

/**
 Extracts every local asset reference from a parsed hast tree.
 
 Exported separately from {@link extractHtmlRefs} so a tree built without the
 parser can be walked directly, including nesting depths no parser would
 produce on the current stack.
 
 @param tree - parsed hast root
 
 @returns asset URLs + inline stylesheet text for further scanning
 
 @example
 ```ts
 const { urls, inlineStyles } = extractHtmlRefsFromTree(tree);
 ```
 */
export function extractHtmlRefsFromTree(tree: DeepReadonly<Root>,): HtmlReferences {
  return (function walkTree(): HtmlReferences {
    /**
     Dedup set built up during the walk; converted to an array on return.
     */
    const urls = new Set<string>();
    /**
     `<style>` bodies pulled out for a separate `url()` scan by the caller.
     */
    const inlineStyles: string[] = [];
    /**
     Value of the first `<base href>` met in tree order, or
     {@link NO_DOCUMENT_BASE} until one appears.
     */
    let baseHref: string | typeof NO_DOCUMENT_BASE = NO_DOCUMENT_BASE;
    /**
     Work stack of nodes still to visit; children are pushed in reverse so a
     stack pop visits them in source order. One frame per node, never one per
     nesting level.
     */
    const stack: DeepReadonly<Node>[] = [tree,];
    while (stack.length > 0) {
      /**
       Next hast node to inspect.
       */
      const node = nonNullishOrThrow(stack.pop(),);
      if (isElement(node,)) {
        if ((node.tagName
          === 'base') && (baseHref === NO_DOCUMENT_BASE)) {
          /**
           Raw `href` property value of this `<base>` element.
           */
          const { href: rawHref, } = node.properties;
          if ((typeof rawHref) === 'string')
            baseHref = rawHref.trim();
        }
        if (node.tagName
          === 'style') {
          /**
           Text of this `<style>` block, when non-blank.
           */
          const text = inlineStyleText(node,);
          if (text !== BLANK_STYLE)
            inlineStyles.push(text,);
          continue;
        }
        if (MEDIA_PARENTS.has(node.tagName,)) {
          /**
           Media picks plus any inline styles found among its children.
           */
          const media = collectMedia(node,);
          for (const candidate of media.urls) {
            /**
             Local reference of the current media pick, or `NON_LOCAL_REF` when external.
             */
            const local = localUrlOrAbsent(candidate,);
            if (local !== NON_LOCAL_REF)
              urls.add(local,);
          }
          for (const style of media.styles)
            inlineStyles.push(style,);
          continue;
        }
        /**
         This element's own candidate asset URL, or `NO_ASSET_URL` when it has none.
         */
        const own = ownAssetUrl(node,);
        /**
         Local reference of this element's own asset, or `NON_LOCAL_REF`.
         `NO_ASSET_URL` is converted to `undefined` at this seam so the
         producer's sentinel never reaches {@link localUrlOrAbsent}'s narrowing.
         */
        const local = localUrlOrAbsent(own === NO_ASSET_URL ? undefined : own,);
        if (local !== NON_LOCAL_REF)
          urls.add(local,);
      }
      if (isParent(node,)) {
        /**
         Children of the current parent, pushed in reverse so pops follow source order.
         */
        const { children, } = node;
        /**
         Index of the last child in that reverse push loop.
         */
        const lastChildIndex = children.length - 1;
        for (let index = lastChildIndex; index >= 0; index -= 1)
          stack.push(nonNullishOrThrow(children[index],),);
      }
    }

    return baseHref === NO_DOCUMENT_BASE
      ? {
        urls: [...urls,],
        inlineStyles,
      }
      : {
        urls: [...urls,],
        inlineStyles,
        baseHref,
      };
  })();
}

/**
 Extracts every local asset reference from an HTML document.
 
 @param source - raw HTML text
 
 @returns asset URLs + inline stylesheet text for further scanning
 
 @example
 ```ts
 const { urls, inlineStyles } = extractHtmlRefs(html);
 ```
 */
export function extractHtmlRefs(source: string,): HtmlReferences {
  return extractHtmlRefsFromTree(parseHtml(source,),);
}
