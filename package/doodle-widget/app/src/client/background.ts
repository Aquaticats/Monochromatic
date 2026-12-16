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
 URL schemes an SVG link or resource reference may not use.
 */
const BLOCKED_URL_PREFIXES: readonly string[] = [
  'javascript:',
  'vbscript:',
  'data:text/html',
];

/**
 Characters browsers ignore inside a URL scheme, stripped before comparison.
 */
const URL_IGNORED_CHARACTERS = /[\u0000-\u0020]/g;

/**
 Whether an attribute value names a URL scheme that can run script or load an
 HTML document.

 @param value - raw attribute value from the parsed SVG

 @returns true when the normalized value uses a blocked scheme
 */
function isBlockedUrl(value: string,): boolean {
  const normalized = value
    .replace(
      URL_IGNORED_CHARACTERS,
      '',
    )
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
  const parsed = new DOMParser()
    .parseFromString(
      svgMarkup,
      'image/svg+xml',
    );
  const root = parsed.documentElement;
  if (root.localName.toLowerCase() !== 'svg')
    return '';
  const elements = [
    root,
    ...root.querySelectorAll('*',),
  ];
  for (const element of elements) {
    if (BLOCKED_ELEMENT_NAMES.has(element.localName.toLowerCase(),)) {
      element.remove();
      continue;
    }
    for (const attribute of [...element.attributes,]) {
      const attributeName = attribute.name.toLowerCase();
      if (attributeName.startsWith('on',)) {
        element.removeAttribute(attribute.name,);
        continue;
      }
      if ((attribute.localName.toLowerCase() === 'href')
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
