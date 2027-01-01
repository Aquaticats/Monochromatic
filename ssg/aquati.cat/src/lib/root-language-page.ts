/**
 What a root language page and the browser script that heads it share.

 A root language page (`src/page/name.ts`) lists every translation of one post.
 Built, it heads itself with the English translation when one exists;
 `src/client/root-language.ts` then reads the browser's language list and heads
 it with the first translation that list names, as the owner answered on
 2026-12-05 ("Swap the heading in the browser"). Nothing redirects, so every
 translation stays one click away for readers and search engines.

 @module
 */

/**
 Attribute that marks the `<main>` of a root language page, so the browser
 script acts on those pages and on no other.
 */
export const ROOT_LANGUAGE_PAGE_ATTRIBUTE = 'data-root-language-page';

/**
 Lists the page's languages in the order the reader's browser asks for them.

 Each browser language is tried in the browser's order, as a whole tag
 (`zh-cn`) and by its primary subtag (`zh`), against the page's language codes,
 ignoring letter case; a code the browser names twice is listed once.

 @param browserLanguages - browser's list, most preferred first (`navigator.languages`)

 @param offeredLanguages - language codes of the translations the page lists

 @returns offered codes the browser names, most preferred first; the first heads
   the page, and an empty list leaves the heading the page was built with

 @example
 ```ts
 offeredLanguagesInBrowserOrder({
   browserLanguages: ['ca-ES', 'en'],
   offeredLanguages: ['ca', 'en', 'zh'],
 }); // ['ca', 'en']
 ```
 */
export function offeredLanguagesInBrowserOrder(
  {
    browserLanguages,
    offeredLanguages,
  }: {
    readonly browserLanguages: readonly string[];
    readonly offeredLanguages: readonly string[];
  },
): readonly string[] {
  /**
   Offered codes each browser language names, in the browser's order, repeats kept.
   */
  const named = browserLanguages.flatMap(function offeredFor(browserLanguage,) {
    /**
     Whole browser tag, compared without letter case.
     */
    const wholeTag = browserLanguage.toLowerCase();
    /**
     Primary subtag of that tag, the part before the first hyphen.
     */
    const [primarySubtag,] = wholeTag.split('-',);
    return offeredLanguages.filter(function answers(offered,) {
      /**
       Offered code, compared without letter case.
       */
      const code = offered.toLowerCase();
      return (code === wholeTag) || (code === primarySubtag);
    },);
  },);
  return [...new Set(named,),];
}
