/**
 Tests that a remembered theme is applied before the page paints.
 
 The toggle inverted the scheme on the page it was pressed on and forgot it on
 every navigation or reload; localStorage held nothing
 (`SURVEY.visible-defects-of-a-build-of-main-2026-12-02.md`, finding D7; owner
 decision of the 2026-12-02 sixth round: the toggle remembers its setting in
 localStorage, applied before the page paints).
 
 A stylesheet alone cannot do that: the scheme is a media query until something
 sets a state, and a module script runs after the document is parsed, which is
 after the first paint. So the head carries a synchronous inline script that reads
 the key during parsing, and the tokens respond to the attribute it sets.
 
 @module
 */

import {
  describe,
  expect,
  it,
} from '@monochromatic-dev/test-harness-core/ts';

import {
  generateSiteCss,
  headFragment,
  THEME_ATTRIBUTE,
  THEME_INVERT_VALUE,
  THEME_STORAGE_KEY,
} from '../../dist/final/node/index.mjs';

//region Fixtures

/**
 Head metadata shared by the fixtures.
 */
const FIXTURE_HEAD = {
  title: 'Home',
  lang: 'en',
  description: 'Welcome to the site',
  canonicalUrl: 'https://aquati.cat/en/',
} as const;

/**
 Marker opening the stylesheet link, whose place in the head the script must
 precede.
 */
const STYLESHEET_MARKER = 'rel="stylesheet"';

//endregion Fixtures

//region Helpers

/**
 The text of each inline script in a rendered head.
 
 @param head - rendered `<head>` markup
 
 @returns script bodies, in document order
 
 @example
 ```ts
 inlineScripts('<script>a()</script>'); // ['a()']
 ```
 */
function inlineScripts(head: string,): string[] {
  return head
    .split('<script>',)
    .slice(1,)
    .map(function bodyOf(chunk,) {
      return chunk.slice(0, chunk.indexOf('</script>',),);
    },);
}

/**
 Opening tag of each external script in a rendered head.
 
 @param head - rendered `<head>` markup
 
 @returns opening tags, in document order
 
 @example
 ```ts
 externalScripts('<script type="module" src="/x.js"></script>'); // ['<script type="module" src="/x.js">']
 ```
 */
function externalScripts(head: string,): string[] {
  return head
    .split('<script ',)
    .slice(1,)
    .map(function openingTag(chunk,) {
      return chunk.slice(0, chunk.indexOf('>',),);
    },);
}

//endregion Helpers

await describe({
  name: 'remembered theme',
  children: [
    it({
      name: 'reads the stored theme during parsing, from a script that waits for nothing',
      fn: async function readsTheStoredTheme(): Promise<void> {
        /**
         Rendered head element for the fixture page.
         */
        const head = headFragment(FIXTURE_HEAD,);
        /**
         The inline script it carries.
         */
        const inline = inlineScripts(head,);

        expect(inline.length,).toBe(1,);
        expect(inline[0],).toContain(THEME_STORAGE_KEY,);
        expect(inline[0],).toContain(THEME_INVERT_VALUE,);
        expect(inline[0],).toContain(`setAttribute("${THEME_ATTRIBUTE}"`,);
        expect(externalScripts(head,).every(function isDeferred(tag,) {
          return tag.includes('type="module"',);
        },),).toBe(true,);
      },
    },),
    it({
      name: 'runs before the stylesheet, so no frame is painted in the wrong scheme',
      fn: async function runsBeforeTheStylesheet(): Promise<void> {
        /**
         Rendered head element for the fixture page.
         */
        const head = headFragment(FIXTURE_HEAD,);

        expect(head.indexOf('<script>',),).toBeLessThan(
          head.indexOf(STYLESHEET_MARKER,),
        );
      },
    },),
    it({
      name: 'inverts the tokens from the attribute the script sets, in both schemes',
      fn: async function invertsFromTheAttribute(): Promise<void> {
        /**
         The site stylesheet.
         */
        const styles = generateSiteCss();

        /**
         The attribute rule, which must appear once for a light system and once
         inside the dark-scheme media block.
         */
        const attributeRule = `:root[${THEME_ATTRIBUTE}="${THEME_INVERT_VALUE}"]{`;

        expect(styles.split(attributeRule,).length - 1,).toBe(2,);
        expect(styles,).toContain(`}
${attributeRule}`,);
        expect(styles,).toContain(`}${attributeRule}`,);
      },
    },),
    it({
      name: 'keeps the checkbox working on its own, for a page with no script run yet',
      fn: async function keepsTheCheckbox(): Promise<void> {
        expect(
          generateSiteCss(),
        ).toContain(':root:has(#theme-toggle:checked){',);
      },
    },),
  ],
},);
