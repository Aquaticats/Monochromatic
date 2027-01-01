/**
 Search execution for the client search widget.

 Runs a debounced search, loads every result's metadata, and hands the loaded
 results to the renderer. Kept free of DOM access so the built artifact's unit
 tests can exercise its failure and ordering behaviour.

 @module
 */

//region Types

/**
 Pagefind search result metadata returned by {@link PagefindResult.data}.
 
 Only the fields used by the search UI are declared.
 */
export type PagefindResultData = {
  readonly url: string;
  readonly excerpt: string;
  readonly meta: {
    readonly title?: string;
  };
};

/**
 Single result entry from {@link PagefindSearchApi.debouncedSearch}.
 
 Each result lazily loads its full data via the `data()` method.
 */
export type PagefindResult = {
  readonly id: string;
  readonly data: () => Promise<PagefindResultData>;
};

/**
 Response from a Pagefind search.
 */
export type PagefindSearchResponse = {
  readonly results: readonly PagefindResult[];
};

/* oxlint-disable no-restricted-syntax/no-nullish-union -- mirrors the external Pagefind JS API: `debouncedSearch` resolves to `null` when superseded by a newer query, per Pagefind's documented contract; this type is the boundary surface for that runtime-loaded, untyped module. */
/**
 The part of the Pagefind JS API the search executor calls.
 */
export type PagefindSearchApi = {
  readonly debouncedSearch: (
    query: string,
    options: Readonly<Record<string, unknown>>,
    debounceMs: number,
  ) => Promise<DebouncedPagefindResponse>;
};

/**
 A page's response, or `null` when Pagefind superseded it with a newer query.
 */
export type DebouncedPagefindResponse = PagefindSearchResponse | null;

/**
 Loaded Pagefind API, or `null` when the index could not be loaded.
 */
export type LoadedPagefindApi = PagefindSearchApi | null;
/* oxlint-enable no-restricted-syntax/no-nullish-union */

/**
 Callbacks and limits one search execution is built from.
 */
export type SearchExecutorDependencies = {
  /**
   Maximum number of results to load and render.
   */
  readonly maxResults: number;
  /**
   Debounce delay in milliseconds passed to Pagefind.
   */
  readonly debounceMs: number;
  /**
   Localized line shown when a query matches no page.
   */
  readonly noResultsLine: string;
  /**
   Localized line shown when the index or a result cannot be read.
   */
  readonly failedLine: string;
  /**
   Loads the Pagefind API, resolving to `null` when the index is unavailable.
   */
  readonly loadApi: () => Promise<LoadedPagefindApi>;
  /**
   Fetches the metadata of each capped result entry.
   */
  readonly loadResultData: (
    results: readonly PagefindResult[],
  ) => Promise<readonly PagefindResultData[]>;
  /**
   Draws the loaded result data into the dropdown.
   */
  readonly renderResults: (results: readonly PagefindResultData[]) => void;
  /**
   Shows a localized status line in place of results.
   */
  readonly showStatus: (line: string) => void;
  /**
   Hides and clears the dropdown for an empty query.
   */
  readonly hideResults: () => void;
  /**
   Logs a search failure without throwing to the caller.
   */
  readonly warn: (
    message: string,
    error: unknown,
  ) => void;
};

/**
 Runs one query per call against the Pagefind API.
 */
export type SearchExecutor = (query: string) => Promise<void>;

//endregion Types

//region Execution

/**
 Sentinel returned when the debounced Pagefind search rejects, distinct from a
 legitimate `null` superseded response.
 */
const SEARCH_FAILED: unique symbol = Symbol('pagefind search failed',);

/**
 Requests one debounced search, turning a rejection into a warning and the
 failed sentinel so the executor never rejects its caller.
 
 @param api - loaded Pagefind API
 
 @param query - query text from the input
 
 @param debounceMs - debounce delay passed to Pagefind
 
 @param warn - logger receiving the failure
 
 @returns the response, `null` when superseded, or {@link SEARCH_FAILED}
 */
async function requestSearch(
  {
    api,
    query,
    debounceMs,
    warn,
  }: {
    readonly api: PagefindSearchApi;
    readonly query: string;
    readonly debounceMs: number;
    readonly warn: (
      message: string,
      error: unknown,
    ) => void;
  },
): Promise<DebouncedPagefindResponse | typeof SEARCH_FAILED> {
  try {
    return await api.debouncedSearch(
      query,
      {},
      debounceMs,
    );
  }
  catch (error) {
    warn(
      'Pagefind search could not be read:',
      error,
    );
    return SEARCH_FAILED;
  }
}

/**
 Builds the search executor bound to one widget's API loader and renderer.
 
 @param dependencies - limits, localized lines, and UI callbacks
 
 @returns function that performs one query and renders its outcome
 
 @example
 ```ts
 const execute = createSearchExecutor({ maxResults: 8, debounceMs: 200, ... });
 await execute('design');
 ```
 */
export function createSearchExecutor(
  dependencies: SearchExecutorDependencies,
): SearchExecutor {
  /**
   Counter incremented by every query, so a response that resolves after a newer
   query started can tell it is stale and leave the newer query's view alone.
   */
  const generation = { current: 0, };

  return async function executeSearch(query: string,): Promise<void> {
    generation.current += 1;
    /**
     Generation this call owns; a newer call makes it stale.
     */
    const { current, } = generation;

    if (query.trim()
      .length
      === 0) {
      dependencies.hideResults();
      return;
    }

    /**
     Pagefind API handle reused across queries once first loaded.
     */
    const api = await dependencies.loadApi();
    if (current !== generation.current)
      return;
    if (api === null) {
      dependencies.showStatus(dependencies.failedLine,);
      return;
    }

    /**
     Debounced response, `null` when superseded, or the failed sentinel.
     */
    const response = await requestSearch({
      api,
      query,
      debounceMs: dependencies.debounceMs,
      warn: dependencies.warn,
    });

    if (current !== generation.current)
      return;

    if (response === SEARCH_FAILED) {
      dependencies.showStatus(dependencies.failedLine,);
      return;
    }

    // `null` means this search was superseded by a newer query
    if (response === null)
      return;

    if (response.results
      .length
      === 0) {
      dependencies.showStatus(dependencies.noResultsLine,);
      return;
    }

    /**
     Capped slice of best matches; over-large result sets get truncated.
     */
    const topResults = response.results
      .slice(
      0,
      dependencies.maxResults,
      );

    try {
      /**
       Per-result metadata, fetched in parallel before anything is drawn.
       */
      const loaded = await dependencies.loadResultData(topResults,);
      if (current !== generation.current)
        return;
      dependencies.renderResults(loaded,);
    }
    catch (error) {
      dependencies.warn(
        'Pagefind result could not be read:',
        error,
      );
      if (current === generation.current)
        dependencies.showStatus(dependencies.failedLine,);
    }
  };
}

//endregion Execution
