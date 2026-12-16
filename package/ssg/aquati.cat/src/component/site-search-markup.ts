/**
 Markup for the expanding search input and results dropdown component.
 
 Split from `site-search.ts` to keep each module under the line budget.
 */
import { hHtml as h, } from '@monochromatic-dev/hyperscript-core/ts';

import {
  i18n,
  type Locale,
} from '../i18n/index.ts';
import { icon, } from '../lib/icon/icon.ts';

//region HTML

/**
 Renders the expanding search input with results dropdown
 as a `<site-search>` custom element.
 
 The `<search>` landmark wraps an `<input type="search">` that collapses
 to icon size when unfocused, with a Material Symbols `search` icon
 overlaid via absolute positioning, and an empty `<ul>` for Pagefind
 results populated client-side.
 
 The two lines the client shows in place of results travel in the host's
 `data-no-results` and `data-failed` attributes, so the client script carries no
 locale table of its own.
 
 @param lang - locale code resolving the placeholder text
 
 @returns HTML string for the search widget
 
 @example
 ```ts
 const markup = html('en');
 ```
 */
export function html(lang: Locale,): string {
  return h({
    tag: 'site-search',
    attrs: {
      'data-is': '',
      'data-no-results': i18n.label(
        lang,
        'searchNoResults',
      ),
      'data-failed': i18n.label(
        lang,
        'searchFailed',
      ),
    },
    children: [
      h({
        tag: 'search',
        children: [
          h({
            tag: 'input',
            attrs: {
              type: 'search',
              id: 'search-input',
              placeholder: i18n.label(
                lang,
                'searchPlaceholder',
              ),
              autocomplete: 'off',
              role: 'combobox',
              'aria-label': i18n.label(
                lang,
                'searchPlaceholder',
              ),
              'aria-controls': 'search-results',
              'aria-expanded': 'false',
              'aria-autocomplete': 'list',
            },
            class: 'search-input',
          },),
          h({
            tag: 'span',
            class: 'material-symbols-outlined search-icon',
            attrs: { 'aria-hidden': 'true', },
            text: icon('search',),
          },),
          h({
            tag: 'ul',
            attrs: {
              id: 'search-results',
              role: 'listbox',
              'aria-label': i18n.label(
                lang,
                'searchPlaceholder',
              ),
            },
            class: 'search-results',
          },),
          h({
            tag: 'p',
            attrs: {
              id: 'search-status',
              role: 'status',
            },
            class: 'search-status',
          },),
        ],
      },),
    ],
  },);
}

//endregion HTML
