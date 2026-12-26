/**
 Search page handler.
 
 Unlike inbox/settings/in-progress, this page renders its own HTML inline
 instead of calling `renderPage()`, because it replaces the `<top-nav>` with
 a `<search-bar>` component at the top of the shell.
 
 Client entry: `dist/client/search.js` (src/client/search.ts)
 */
import { hHtml as h, } from '@monochromatic-dev/hyperscript-core/ts';
import {
  listAllTags,
  searchTasks,
} from '../../lib/db/tasks-queries.ts';
import { joinBasePath, } from '../../lib/base-path.ts';
import { basePathMeta, } from './base-path-meta.ts';
import { serializePageData, } from './layout.ts';

/**
 Reader overrides for the search page queries, injected by tests.
 */
type SearchReaders = {
  /**
   Runs the task search; defaults to {@link searchTasks}.
   */
  readonly search?: typeof searchTasks;
  /**
   Reads all known tags; defaults to {@link listAllTags}.
   */
  readonly listTags?: typeof listAllTags;
};

/**
 Renders the search page with FTS results from {@link searchTasks} when a
 query is present, plus quick-pick tags from {@link listAllTags}, serialized
 for the client via {@link serializePageData}.
 
 @param url - Request URL (the `q` search param contains the query)
 
 @param basePath - Normalized browser-visible mount prefix for this request

 @param readers - Overrides for the search and tag readers
 
 @returns HTML response for the search page
 
 @example
 ```ts
 const response = await searchPage({ url: new URL('http://localhost/search?q=groceries'), basePath: '', });
 ```
 */
export async function searchPage({
  url,
  basePath,
  readers = {},
}: {
  readonly url: URL;
  readonly basePath: string;
  readonly readers?: SearchReaders;
},): Promise<Response> {
  /**
   Search reader, overridden by tests.
   */
  const search = readers.search ?? searchTasks;
  /**
   Tag reader, overridden by tests.
   */
  const listTags = readers.listTags ?? listAllTags;
  /**
   URL search-param query text; empty string when omitted.
   */
  const query = url.searchParams
    .get('q',)
    ?? '';
  /**
   FTS results and, only on the empty-query screen that shows them, all tags, started together because neither read
   needs the other; a query's results use no quick-pick tags.
   */
  const [results, availableTags,] = await Promise.all([
    search(query,),
    query.length === 0 ? listTags() : Promise.resolve<string[]>([],),
  ]);

  /**
   Bundled payload serialised into the embedded `#page-data` script.
   */
  const pageData = {
    query,
    results,
    availableTags,
  };

  /**
   Full HTML document string; returned wrapped in a Response below.
   */
  const html = `<!DOCTYPE html>
${
    h({
      tag: 'html',
      attrs: { lang: 'en', },
      children: [
        h({
          tag: 'head',
          children: [
            h({
              tag: 'meta',
              attrs: { charset: 'utf8', },
            },),
            h({
              tag: 'meta',
              attrs: {
                name: 'viewport',
                content: 'width=device-width, initial-scale=1',
              },
            },),
            h({
              tag: 'title',
              text: 'Search - Done',
            },),
            basePathMeta(basePath,),
          ],
        },),
        h({
          tag: 'body',
          children: [
            h({
              tag: 'side-drawer',
              attrs: { id: 'drawer', },
            },),
            h({
              tag: 'div',
              class: 'page-wrapper',
              children: [
                h({
                  tag: 'search-bar',
                  attrs: { value: query, },
                },),
                h({
                  tag: 'main',
                  attrs: { id: 'app', },
                },),
              ],
            },),
            h({
              tag: 'script',
              attrs: {
                type: 'application/json',
                id: 'page-data',
              },
              html: serializePageData(pageData,),
            },),
            h({
              tag: 'script',
              attrs: {
                type: 'module',
                src: joinBasePath({
                  basePath,
                  path: 'dist/client/search.js',
                },),
              },
            },),
          ],
        },),
      ],
    },)
  }`;

  return new Response(
    html,
    {
      headers: { 'Content-Type': 'text/html; charset=utf-8', },
    },
  );
}
