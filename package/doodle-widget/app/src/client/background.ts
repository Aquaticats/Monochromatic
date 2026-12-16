/**
 Background management for the doodle widget.
 
 Sets user-uploaded SVG backgrounds into the overlay element.
 The overlay uses `mix-blend-mode: multiply` so white fills
 become transparent (user strokes show through) while dark
 outlines remain opaque on top.
 */

/**
 SVG element local names whose contents or behavior can run code in the page.
 Compared lowercased because SVG markup from an upload is untrusted text.
 */
const BLOCKED_ELEMENT_NAMES: ReadonlySet<string> = new Set([
  'animate',
  'animatemotion',
  'animatetransform',
  'discard',
  'embed',
  'foreignobject',
  'handler',
  'iframe',
  'listener',
  'object',
  'script',
  'set',
],);

/**
 Scheme name spelled separately so the lint rule against script URLs does not
 read the blocked-prefix table as a script URL.
 */
const JAVASCRIPT_SCHEME = 'javascript';

/**
 URL schemes an SVG link or resource reference may not use.
 */
const BLOCKED_URL_PREFIXES: readonly string[] = [
  `${JAVASCRIPT_SCHEME}:`,
  'vbscript:',
  'data:text/html',
];

/**
 Lowest character that survives the URL scheme normalization; ASCII whitespace
 and control characters sort at or below this space.
 */
const LOWEST_SURVIVING_CHARACTER = ' ';

/**
 Whether an attribute value names a URL scheme that can run script or load an
 HTML document.

 @param value - raw attribute value from the parsed SVG

 @returns true when the normalized value uses a blocked scheme
 */
function isBlockedUrl(value: string,): boolean {
  /**
   Lowercased value with whitespace and control characters stripped so a
   scheme split by either still matches a blocked prefix.
   */
  const normalized = Array.from(value,)
    .filter(function isSignificant(character,) {
      return character > LOWEST_SURVIVING_CHARACTER;
    },)
    .join('')
    .toLowerCase();
  return BLOCKED_URL_PREFIXES.some(function matchesPrefix(prefix,) {
    return normalized.startsWith(prefix,);
  },);
}

/**
 Sanitizes uploaded SVG markup before it is inserted into the page.

 Parses the text as an SVG document with the browser's inert XML parser, drops
 code-bearing elements and event attributes, removes script-capable URL
 references, and serializes only the cleaned SVG root back to markup.

 @param svgMarkup - raw SVG markup read from an uploaded file

 @returns sanitized SVG markup, or an empty string when the text is not an SVG document
 */
function sanitizeSvgMarkup(svgMarkup: string,): string {
  /**
   Parsed SVG document whose root and descendants are cleaned in place.
   */
  const parsed = new DOMParser()
    .parseFromString(
    svgMarkup,
    'image/svg+xml',
    );
  /**
   Root element of the parsed document.
   */
  const root = parsed.documentElement;
  /**
   Lowercased root local name, compared with the expected SVG root name.
   */
  const rootLocalName = root.localName
    .toLowerCase();
  if (rootLocalName !== 'svg')
    return '';
  /**
   Root and every descendant element collected before removals re-shape the tree.
   */
  const elements = [
    root,
    ...root.querySelectorAll<SVGElement>('*',),
  ];
  for (const element of elements) {
    /**
     Lowercased local element name used for the blocked-element test.
     */
    const localName = element.localName
      .toLowerCase();
    if (BLOCKED_ELEMENT_NAMES.has(localName,)) {
      element.remove();
      continue;
    }
    /**
     Attributes copied before removals mutate the live attribute collection.
     */
    const attributes = Array.from(element.attributes,);
    for (const attribute of attributes) {
      /**
       Lowercased attribute name used for the event-handler prefix test.
       */
      const attributeName = attribute.name
        .toLowerCase();
      if (attributeName.startsWith('on',)) {
        element.removeAttribute(attribute.name,);
        continue;
      }
      /**
       Lowercased local attribute name, catching namespaced href spellings.
       */
      const attributeLocalName = attribute.localName
        .toLowerCase();
      if ((attributeLocalName === 'href')
        && isBlockedUrl(attribute.value,))
        element.removeAttribute(attribute.name,);
    }
  }
  return new XMLSerializer()
    .serializeToString(root,);
}

/**
 Sets an SVG background in the overlay element.
 
 The overlay's `mix-blend-mode: multiply` CSS handles
 transparency: white SVG fills become transparent (revealing
 user strokes beneath) while black outlines stay opaque.
 
 @param svgMarkup - raw SVG markup to display
 
 @param overlay - SVG overlay element
 
 @example
 ```ts
 setSvgBackground({ svgMarkup: '<svg>...</svg>', overlay: document.getElementById('overlay') });
 ```
 */
export function setSvgBackground({
  svgMarkup,
  overlay,
}: {
  readonly svgMarkup: string;
  readonly overlay: HTMLElement;
},): void {
  overlay.innerHTML = sanitizeSvgMarkup(svgMarkup,);
}
