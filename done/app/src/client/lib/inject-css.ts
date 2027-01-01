/**
 Injects a CSS string into the document `\<head\>`.
 
 Client entry scripts compose styles as h-css TypeScript modules
 (for example `globalStyles` from `./styles.ts`) and pass the resulting string here.
 The styles are generated at runtime; no `.css` text import is used.
 This avoids a network request for the CSS; it's inlined in the JS bundle.
 
 @param css - CSS text to inject
 
 @example
 ```ts
 import { injectCSS, } from './lib/inject-css.ts';
 import { globalStyles, } from './styles.ts';
 injectCSS(globalStyles);
 ```
 */
export function injectCSS(css: string,): void {
  /**
   Stand-alone style node so the CSS text can be assigned before insertion.
   */
  const styleElement = document.createElement('style',);
  styleElement.textContent = css;
  document.head
    .append(styleElement,);
}
