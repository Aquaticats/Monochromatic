import type { ReadonlyDeep, } from 'type-fest';
import {
  type Opml,
  parseOpml,
} from 'feedsmith';
import * as v from 'valibot';
import { caughtValueText, } from '@monochromatic-dev/caught-value-core/ts';
import { tagged, } from '@monochromatic-dev/logger-core/ts';

import { getOPMLTexts, } from './opml-text.ts';

/**
 Logger root for rss after removing the package log shim.
 
 @example
 ```ts
 const rl = tagged({ tag: someFunction.name, l: parentLogger, },);
 ```
 */
const parentLogger = tagged({ tag: 'rss', },);

/**
 Tagged logger for the outline module.
 */
const l = tagged({
  tag: 'outline',
  l: parentLogger,
},);

/**
 OPML outline with a required, validated `xmlUrl` property.
 Represents a feed subscription entry ready for fetching.
 
 @see {@link Opml} for the base outline type
 */
export type InnerOutlineWUrl = Opml.Outline<string> & { xmlUrl: string; };

//region OPML parsing and outline extraction: Converts raw XML into validated feed outline structures

/**
 Extracts validated inner outlines with xmlUrl from raw OPML source URLs.
 Orchestrates the full pipeline: fetch texts via {@link getOPMLTexts}, parse
 XML through {@link parseSafe}, extract outlines, validate URLs.
 
 @param opmls - Validated OPML source URLs
 
 @returns Array of outlines with validated HTTP(S) xmlUrl properties
 
 @mutates opmls - `getOPMLTexts(opmls)` delegates to `mapIterableAsync`, which may invoke caller-owned iterator capabilities and passes reachable source values to `fetchOpml`.
 
 @example
 ```ts
 const outlines = await getOutlinesFromOpmls(getOpmls());
 ```
 */
export async function getOutlinesFromOpmls(
  opmls: string[],
): Promise<InnerOutlineWUrl[]> {
  /**
   Inner logger tagged with this function name for traceable log lines.
   */
  const innerL = tagged({
    tag: getOutlinesFromOpmls.name,
    l,
  },);
  /**
   Raw OPML XML texts pulled before parsing so partial failures do not stall the pipeline.
   */
  const texts = await getOPMLTexts(opmls,);
  /**
   Parsed OPML documents, with unparseable inputs discarded by parseSafe.
   */
  const parsed = parseSafe(texts,);
  /**
   Top-level outline groups extracted from each OPML body.
   */
  const outerOutlines = parsed.flatMap(function extractBody(opml,) {
    return opml.body
      ?.outlines
      ?? [];
  },);
  /**
   Feed and leaf outlines gathered at every nesting depth so validation sees flat entries.
   */
  const candidates = collectOutlineCandidates(outerOutlines,);
  /**
   Outlines whose xmlUrl passes HTTP-domain validation, returned as the function output.
   */
  const result = candidates.filter(
    function hasValidXmlUrl(
      outline,
    ): outline is InnerOutlineWUrl {
      /**
       Destructured xmlUrl so the empty/undefined gate reads on a named binding.
       */
      const { xmlUrl, } = outline;
      if ((xmlUrl === undefined) || (xmlUrl === '')) {
        innerL.warn(`outline ${outline.text
          ?? 'unnamed'} has no xmlUrl`,);
        return false;
      }
      try {
        v.parse(
          v.pipe(
            v.string(),
            v.url(),
            v.check(
              function isHttpDomainUrl(s,) {
                /**
                 Parsed URL so the protocol and hostname can be checked independently.
                 */
                const u = new URL(s,);
                return ((u.protocol
                  === 'http:') || (u.protocol
                    === 'https:'))
                  && v
                    .DOMAIN_REGEX
                    .test(u.hostname,);
              },
              'Invalid HTTP(S) URL with valid domain',
            ),
          ),
          xmlUrl,
        );
        return true;
      }
      catch (error) {
        innerL.warn(`${xmlUrl} failed validation: ${caughtValueText(error,)}`,);
        return false;
      }
    },
  );
  innerL.debug(`${String(result.length,)} valid outlines`,);
  return result;
}

/**
 Collects every outline a feed may sit at any depth, in document order.

 Outlines carrying an `xmlUrl` are feed candidates wherever they sit. A leaf
 outline with no `xmlUrl` stays a candidate so the validation pass warns about
 it, while a category outline with children and no `xmlUrl` is only a container.
 
 @param outlines - Top-level outlines from one OPML body
 
 @returns Flat outline candidates in document order
 */
function collectOutlineCandidates(
  outlines: readonly ReadonlyDeep<Opml.Outline<string>>[],
): ReadonlyDeep<Opml.Outline<string>>[] {
  /**
   Feed candidates gathered in document order as the tree is walked depth-first.
   */
  const candidates: ReadonlyDeep<Opml.Outline<string>>[] = [];
  /**
   Work stack seeded in reverse so popping visits outlines in document order.
   */
  const stack = outlines.toReversed();
  while (stack.length > 0) {
    /**
     Next outline popped from the work stack.
     */
    const outline = stack.pop();
    if (outline === undefined)
      throw new Error('outline work stack emptied unexpectedly',);
    /**
     Child outlines under this outline, empty when it is a leaf.
     */
    const children = outline.outlines
      ?? [];
    /**
     Whether the outline itself names a feed URL.
     */
    const hasXmlUrl = (outline.xmlUrl !== undefined) && (outline.xmlUrl !== '');
    if (hasXmlUrl || (children.length === 0))
      candidates.push(outline,);
    for (const child of children.toReversed())
      stack.push(child,);
  }
  return candidates;
}

/**
 Safely parses an array of OPML XML strings, discarding unparseable entries.
 
 @param texts - Raw OPML XML strings
 
 @returns Successfully parsed OPML documents
 */
function parseSafe(texts: readonly string[],): ReadonlyDeep<Opml.Document<string>>[] {
  /**
   Inner logger tagged with this function name for traceable log lines.
   */
  const innerL = tagged({
    tag: parseSafe.name,
    l,
  },);
  return texts.flatMap(function tryParse(text,) {
    try {
      return [parseOpml(text,),];
    }
    catch (error) {
      innerL.warn(`OPML parse failed: ${caughtValueText(error,)}`,);
      return [];
    }
  },);
}

//endregion OPML parsing and outline extraction
