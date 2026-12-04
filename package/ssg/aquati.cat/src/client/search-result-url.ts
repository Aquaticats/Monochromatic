/**
 Clean-URL rewriting for Pagefind result links.
 
 Pagefind indexes the built HTML files, so every result URL names its file:
 `/en/portfolio-website.html`, `/en/index.html`, `/index.html`. Every link the
 site renders itself is a clean URL (`/en/portfolio-website`, `/en`), and the
 server answers both (the `try_files {path} {path}.html {path}/index.html`
 fallback in `Caddyfile`), so leaving the file name on a search result is the only
 place a visitor sees the extension.

 This module holds the rewrite alone, with no DOM access, so the built artifact's
 unit test can reach it while `src/client/search.ts` uses it in the browser.
 */

/**
 Removes the `.html` file name from a Pagefind result URL.
 
 A URL naming a directory's `index.html` keeps its directory, because the site's
 own links to a language landing page are directory URLs (`/en`). Any query or
 fragment the result carries is kept, since Pagefind appends a fragment when it
 reports a match below the top-level result.
 
 @param url - result URL as Pagefind reports it, written by `pagefind --site dist`
 
 @returns the URL with the file name removed, or unchanged when it names no HTML file
 
 @example
 ```ts
 cleanResultUrl('/en/portfolio-website.html'); // '/en/portfolio-website'
 cleanResultUrl('/en/index.html');             // '/en/'
 cleanResultUrl('/index.html');                // '/'
 cleanResultUrl('/en/about');                  // '/en/about'
 ```
 */
export function cleanResultUrl(url: string,): string {
  /**
   Index where the URL's query string starts, or `-1` when it carries none.
   */
  const queryStart = url.indexOf('?',);
  /**
   Index where the URL's fragment starts, or `-1` when it carries none.
   */
  const fragmentStart = url.indexOf('#',);
  /**
   Index where the part the rewrite keeps verbatim starts: the earlier of the
   query and the fragment, or `-1` when the URL carries neither.
   */
  const suffixStart = queryStart === (-1)
    ? fragmentStart
    : fragmentStart === (-1) ? queryStart : Math.min(
      queryStart,
      fragmentStart,
    );

  if (suffixStart === (-1))
    return cleanResultPath(url,);

  return cleanResultPath(url.slice(
    0,
    suffixStart,
  ),) + url.slice(suffixStart,);
}

//region Internals

/**
 HTML file name Pagefind puts at the end of a result URL.
 */
const HTML_EXTENSION = '.html';

/**
 Directory index file name Pagefind puts at the end of a directory's result URL.
 */
const INDEX_FILE = `index${HTML_EXTENSION}`;

/**
 Strips the HTML file name from a URL's path part.
 
 @param path - URL path with no query or fragment
 
 @returns the path a clean URL keeps
 
 @example
 ```ts
 cleanResultPath('/en/index.html'); // '/en/'
 ```
 */
function cleanResultPath(path: string,): string {
  if (path.endsWith(`/${INDEX_FILE}`,))
    return path.slice(
      0,
      -INDEX_FILE.length,
    );

  if (path.endsWith(HTML_EXTENSION,))
    return path.slice(
      0,
      -HTML_EXTENSION.length,
    );

  return path;
}

//endregion Internals
