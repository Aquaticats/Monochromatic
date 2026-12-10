/**
 Client-side search powered by Pagefind.
 
 Lazy-loads the Pagefind JS API on first focus of the search input,
 performs debounced searches as the user types, and renders results
 into a dropdown list below the input.
 
 Degrades gracefully: if the Pagefind index is missing (e.g. during
 local development without running `build:search`), or a result's own fragment
 cannot be fetched, the dropdown shows the localized failure line the page
 rendered into `<site-search data-failed>` instead of staying silent (issue 3483).

 @example
 ```html
 <script type="module" src="/client/search.js"></script>
 ```
 */

import { escapeHtml, } from '@monochromatic-dev/hyperscript-core/ts';

import { cleanResultUrl, } from './search-result-url.ts';

//region Types

/**
 Pagefind search result metadata returned by {@link PagefindResult.data}.
 
 Only the fields used by the search UI are declared here.
 */
type PagefindResultData = {
  readonly url: string;
  readonly excerpt: string;
  readonly meta: {
    readonly title?: string;
  };
};

/**
 Single result entry from {@link PagefindApi.search}.
 
 Each result lazily loads its full data via the `data()` method.
 */
type PagefindResult = {
  readonly id: string;
  readonly data: () => Promise<PagefindResultData>;
};

/**
 Response from `pagefind.search()`.
 */
type PagefindSearchResponse = {
  readonly results: readonly PagefindResult[];
};

/* oxlint-disable no-restricted-syntax/no-nullish-union -- mirrors the external Pagefind JS API: `debouncedSearch` resolves to `null` when superseded by a newer query, per Pagefind's documented contract; this `PagefindApi` type is the boundary surface for that runtime-loaded, untyped module. */
/**
 Pagefind JS API surface used by this module.
 
 Loaded dynamically from `/pagefind/pagefind.js` at runtime.
 */
type PagefindApi = {
  readonly init: () => void;
  readonly search: (query: string,) => Promise<PagefindSearchResponse>;
  readonly debouncedSearch: (
    query: string,
    options: Readonly<Record<string, unknown>>,
    debounceMs: number,
  ) => Promise<PagefindSearchResponse | null>;
};
/* oxlint-enable no-restricted-syntax/no-nullish-union */

//endregion Types

//region Configuration

/**
 Maximum number of search results to display.
 */
const MAX_RESULTS = 8;

/**
 Debounce delay in milliseconds before executing a search.
 */
const DEBOUNCE_MS = 200;

//endregion Configuration

//region DOM references

/**
 Search text input element.
 */
const input = document.querySelector<HTMLInputElement>('#search-input',);

/**
 Results dropdown list element.
 */
const resultsList = document.querySelector<HTMLUListElement>('#search-results',);

/**
 Line the client writes below the field when a query matches no page, or when the
 index or a result fragment cannot be read.
 */
const statusLine = document.querySelector<HTMLParagraphElement>('#search-status',);

/**
 Search widget host, which carries the localized lines in its data attributes.
 */
const searchHost = input?.closest<HTMLElement>('site-search',) ?? null;

/**
 Line shown when a query matched no page.
 
 Read from the host's `data-no-results`, which `src/component/site-search.ts`
 writes from the locale table, so this module carries no translations of its own.
 */
const NO_RESULTS_LINE = searchHost
  ?.dataset
  .noResults
  ?? '';

/**
 Line shown when the search index or a result's fragment could not be read.
 */
const FAILED_LINE = searchHost
  ?.dataset
  .failed
  ?? '';

//endregion DOM references

//region Pagefind lifecycle

/* oxlint-disable no-restricted-syntax/no-nullish-union -- boundary to the runtime-loaded, untyped Pagefind module: the loader resolves to a `PagefindApi` or `null` on load failure (graceful degradation), and the single-flight memo cell is `null` until first load. The nullish states model that external lazy-load contract. */
/**
 Lazily loads the Pagefind JS API from the generated bundle.
 
 Called on first focus of the search input. Subsequent calls return
 the cached promise (single-flight). If loading fails (e.g. index not
 built yet), logs a warning and the cached promise resolves to `null`,
 so subsequent calls short-circuit without retrying the failed import.
 
 @returns Pagefind API instance or `null` on failure
 */
const loadPagefind: () => Promise<PagefindApi | null> = (function initLoader() {
  /**
   Single-flight cached promise; the IIFE wrapping is required by no-module-root-let.
   */
  let cached: Promise<PagefindApi | null> | null = null;
  return function loadPagefindCached(): Promise<PagefindApi | null> {
    cached ??= (async function importPagefind(): Promise<PagefindApi | null> {
      try {
        // Dynamic import from the build-generated Pagefind bundle.
        // This path is created by `pagefind --site dist` and cannot be
        // resolved at bundle time; it must be a runtime import.
        /* oxlint-disable no-unsafe-type-assertion -- Pagefind JS API shape is untyped */
        /**
         Resolved Pagefind API module imported lazily on first interaction.
         */
        const api = await import(
          /* webpackIgnore: true */
          // @ts-expect-error; Pagefind bundle is generated at build time by `pagefind --site dist`; no type declarations exist
          '/pagefind/pagefind.js'
        ) as PagefindApi;
        /* oxlint-enable no-unsafe-type-assertion */
        api.init();
        return api;
      }
      catch (error) {
        console.warn(
          'Pagefind search index not available:',
          error,
        );
        return null;
      }
    })();
    return cached;
  };
})();
/* oxlint-enable no-restricted-syntax/no-nullish-union */

//endregion Pagefind lifecycle

//region Keyboard navigation state

/**
 Mutable holder for the index of the currently highlighted result; `-1` means none. Wrapped in a const object to satisfy no-module-root-let while keeping read+write spread across handlers.
 */
const navState: { activeIndex: number; } = { activeIndex: -1, };

/**
 Updates the visual and ARIA active descendant state.
 
 Removes `data-active` from the previously active option, applies it
 to the new one, and sets `aria-activedescendant` on the input so
 screen readers announce the focused option.
 
 @param index - index of the option to activate, or -1 to clear
 */
function setActiveOption(index: number,): void {
  if ((resultsList === null) || (input === null))
    return;

  /**
   Snapshot of option elements used for index-based active-descendant updates.
   */
  const options = resultsList.querySelectorAll<HTMLElement>('[role="option"]',);

  /**
   Previously active option whose data attribute is cleared before the new one is set.
   */
  const previous = options[navState.activeIndex];
  if (previous !== undefined)
    delete previous.dataset
      .active;

  navState.activeIndex = index;

  /**
   Newly active option marked with `data-active` and scrolled into view.
   */
  const option = options[navState.activeIndex];
  if (option !== undefined) {
    option.dataset
      .active = '';
    option.scrollIntoView({ block: 'nearest', },);
    input.setAttribute(
      'aria-activedescendant',
      option.id,
    );
  }
  else {
    input.removeAttribute('aria-activedescendant',);
  }
}

//endregion Keyboard navigation state

//region Result rendering

/**
 Sets the combobox's expanded state and drops any active descendant when closing.
 
 @param expanded - whether the dropdown is showing
 */
function setExpanded(expanded: boolean,): void {
  if (input === null)
    return;

  input.setAttribute(
    'aria-expanded',
    String(expanded,),
  );

  if (!expanded)
    input.removeAttribute('aria-activedescendant',);
}

/**
 Empties the status line, which hides it through `:empty`.
 */
function clearStatus(): void {
  if (statusLine === null)
    return;

  statusLine.textContent = '';
}

/**
 Writes the localized line the dropdown shows in place of results.
 
 Used when a query matches no page and when the index or a result's fragment
 cannot be read, so a visitor is never left with a dropdown that says nothing
 (issue 3483). The element carries `role="status"`, so assistive technology
 announces the line when it appears.
 
 @param line - text the page rendered for this case in the visitor's locale
 */
function showStatus(line: string,): void {
  if (statusLine === null)
    return;

  navState.activeIndex = -1;
  if (resultsList !== null)
    resultsList.innerHTML = '';

  statusLine.textContent = line;
  setExpanded(true,);
}

/**
 Hides the results dropdown and clears its content and its status line.
 */
function hideResults(): void {
  if (resultsList === null)
    return;

  navState.activeIndex = -1;
  resultsList.innerHTML = '';
  clearStatus();
  setExpanded(false,);
}

/**
 Renders loaded search results into the dropdown list.
 
 Replaces all existing list items and shows the dropdown.
 Each option gets a unique `id` for `aria-activedescendant` referencing.
 Title and URL are escaped; excerpt is trusted HTML from Pagefind
 (contains `<mark>` tags for match highlighting). Result URLs lose the `.html`
 file name Pagefind indexes them under, so a dropdown link reads like every other
 link on the site.
 
 @param results - loaded Pagefind result data entries
 */
function renderResults(results: readonly PagefindResultData[],): void {
  if (resultsList === null)
    return;

  navState.activeIndex = -1;
  clearStatus();

  resultsList.innerHTML = results
    .map(function resultToListItem(
      result,
      index,
    ) {
      /**
       Escaped result title; falls back to the URL when the page has no `<title>`.
       */
      const title = escapeHtml(result.meta
        .title
        ?? result
          .url,);
      /**
       Escaped clean href, used both on the link element and on the option's `data-url`.
       */
      const url = escapeHtml(cleanResultUrl(result.url,),);
      return [
        `<li id="search-option-${index}" role="option" data-url="${url}">`,
        `<a href="${url}" tabindex="-1">`,
        `<div class="search-title">${title}</div>`,
        `<div class="search-excerpt">${result.excerpt}</div>`,
        '</a>',
        '</li>',
      ]
        .join('',);
    },)
    .join('',);

  setExpanded(true,);
}

//endregion Result rendering

//region Search execution

/**
 Fetches every result's metadata in parallel and renders the dropdown.
 
 A fragment of the index that cannot be read leaves the visitor the failure line
 instead of an empty dropdown (issue 3483: the fetch rejected uncaught).
 
 @param results - the capped result entries whose metadata to load
 */
async function loadAndRender(results: readonly PagefindResult[],): Promise<void> {
  try {
    /**
     Per-result metadata, fetched in parallel before anything is drawn.
     */
    const loaded = await Promise.all(
      results.map(function loadResultData(result,) {
        return result.data();
      },),
    );
    renderResults(loaded,);
  }
  catch (error) {
    console.warn(
      'Pagefind result could not be read:',
      error,
    );
    showStatus(FAILED_LINE,);
  }
}

/**
 Performs a search and renders results into the dropdown.
 
 Uses {@link PagefindApi.debouncedSearch} to coalesce rapid keystrokes.
 When the query is empty, hides the results dropdown. When nothing matches, or
 the index or a result's fragment cannot be read, writes the localized line the
 page rendered into the widget instead of leaving the dropdown silent.
 
 @param query - search query string from the input
 */
async function executeSearch(query: string,): Promise<void> {
  if ((resultsList === null) || (statusLine === null))
    return;

  if (query.trim()
    .length
    === 0) {
    hideResults();
    return;
  }

  /**
   Pagefind API handle reused across queries once first loaded.
   */
  const api = await loadPagefind();
  if (api === null) {
    showStatus(FAILED_LINE,);
    return;
  }

  /**
   Debounced response that may be `null` when a newer query supersedes this one.
   */
  const response = await api.debouncedSearch(
    query,
    {},
    DEBOUNCE_MS,
  );

  // `null` means this search was superseded by a newer query
  if (response === null)
    return;

  if (response.results
    .length
    === 0) {
    showStatus(NO_RESULTS_LINE,);
    return;
  }

  /**
   Capped slice of best matches; over-large result sets get truncated to {@link MAX_RESULTS}.
   */
  const topResults = response.results
    .slice(
    0,
    MAX_RESULTS,
    );

  await loadAndRender(topResults,);
}

//endregion Search execution

//region Event binding

if ((input !== null) && (resultsList !== null)) {
  input.addEventListener(
    'focus',
    function onSearchFocus() {
      void loadPagefind();
    },
    { once: true, },
  );

  input.addEventListener(
    'input',
    function onSearchInput(event,) {
      /* oxlint-disable no-unsafe-type-assertion -- EventTarget is the input element */
      /**
       Narrowed event target for the input event; the listener is bound to the input only.
       */
      const target = event.target as HTMLInputElement;
      /* oxlint-enable no-unsafe-type-assertion */
      void executeSearch(target.value,);
    },
  );

  // Close results when clicking outside the search widget
  document.addEventListener(
    'click',
    function onDocumentClick(event,) {
      /* oxlint-disable no-unsafe-type-assertion -- EventTarget is always a Node in click handlers */
      /**
       Click target narrowed to Node so containment can be checked against the search root.
       */
      const target = event.target as Node;
      /* oxlint-enable no-unsafe-type-assertion */
      /**
       Enclosing search widget element; clicks outside this container dismiss results.
       */
      const searchContainer = input.closest<HTMLElement>('site-search',);
      if ((searchContainer !== null) && (!searchContainer.contains(target,)))
        hideResults();
    },
  );

  input.addEventListener(
    'keydown',
    function onSearchKeydown(event,) {
      /**
       Snapshot of option elements used for arrow-key navigation.
       */
      const options = resultsList.querySelectorAll<HTMLElement>('[role="option"]',);
      /**
       Cached length used by every navigation branch.
       */
      const count = options.length;

      if (event.key
        === 'Escape') {
        hideResults();
        input.blur();
        return;
      }

      if (count === 0)
        return;

      if (event.key
        === 'ArrowDown') {
        event.preventDefault();
        setActiveOption(
          navState.activeIndex
            < (count - 1) ? navState.activeIndex
              + 1 : 0,
        );
        return;
      }

      if (event.key
        === 'ArrowUp') {
        event.preventDefault();
        setActiveOption(navState.activeIndex
          > 0 ? navState.activeIndex
            - 1 : count - 1,);
        return;
      }

      if ((event.key
        === 'Enter')
        && (navState.activeIndex
          >= 0)
        && (navState.activeIndex
          < count))
        {
        event.preventDefault();
        /**
         Currently active option whose URL is navigated to on Enter.
         */
        const option = options[navState.activeIndex];
        if (option !== undefined) {
          /**
           Destructured `data-url` attribute storing the result href.
           */
          const { url, } = option.dataset;
          if (url !== undefined)
            globalThis.location
              .href = url;
        }
      }
    },
  );
}

//endregion Event binding
