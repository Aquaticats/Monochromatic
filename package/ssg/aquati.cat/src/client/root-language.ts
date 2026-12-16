/**
 Heads a root language page with the translation the reader's browser asks for.

 A root language page lists every translation of one post and is built headed by
 the English translation when one exists (`src/page/name.ts`). On such a page this
 script reads `navigator.languages`, picks the first translation that list names
 (`offeredLanguagesInBrowserOrder`), moves it to the top of the list, and takes its
 title for the heading and the tab title and its code for the document language,
 as the owner answered on 2026-12-05 ("Swap the heading in the browser").
 Nothing redirects. Without JavaScript the built English heading stays.

 Like `shuffle-children.ts`, it runs at module load from the bundle the head
 loads with `type="module"`.

 @example
 ```ts
 import './root-language.ts';
 ```
 */

import { nonNullishOrThrow, } from '@monochromatic-dev/or-throw-core/ts';

import {
  offeredLanguagesInBrowserOrder,
  ROOT_LANGUAGE_PAGE_ATTRIBUTE,
} from '../lib/root-language-page.ts';

/**
 Heads the page with the translation the browser asks for first.
 No-op on every page but a root language page, and when the browser names none of
 the page's languages or names the one already heading it.
 */
function followBrowserLanguage(): void {
  /**
   Main element of a root language page, or null on every other page.
   */
  const page = document.querySelector<HTMLElement>(`[${ROOT_LANGUAGE_PAGE_ATTRIBUTE}]`,);
  if (page === null)
    return;
  /**
   Link to each translation, each carrying its language code.
   */
  const links = [...page.querySelectorAll<HTMLAnchorElement>('li > a[lang]',),];
  /**
   Code of the translation the browser asks for first, if it names one.
   */
  const [chosen,] = offeredLanguagesInBrowserOrder({
    browserLanguages: navigator.languages,
    offeredLanguages: links.map(function codeOf(link,) {
      return link.lang;
    },),
  },);
  if (chosen === undefined)
    return;
  /**
   Language the page was built in.
   */
  const builtLanguage = document
    .documentElement
    .lang;
  if (chosen === builtLanguage)
    return;
  /**
   Link of the chosen translation.
   */
  const link = nonNullishOrThrow(links.find(function isChosen(candidate,) {
    return candidate.lang === chosen;
  },),);
  /**
   Heading the page was built with.
   */
  const heading = nonNullishOrThrow(page.querySelector<HTMLHeadingElement>('h1',),);
  /**
   Title the page was built with, which the tab title begins with.
   */
  const builtTitle = heading.textContent ?? '';
  /**
   Title of the chosen translation.
   */
  const chosenTitle = link.textContent ?? '';
  /**
   Tab title the page was built with, which begins with the built heading.
   */
  const builtTabTitle = document.title;
  document.title = builtTabTitle.replace(
    builtTitle,
    chosenTitle,
  );
  heading.textContent = chosenTitle;
  document
    .documentElement
    .lang = chosen;
  /**
   List item of the chosen translation, moved to the top of its list.
   */
  const item = nonNullishOrThrow(link.closest<HTMLLIElement>('li',),);
  item
    .parentElement
    ?.prepend(item,);
}

followBrowserLanguage();
