/**
 Built entry the unit tests import.

 The test harness loads the artifact this package builds rather than sibling
 source, so this module re-exports exactly the behavior the tests drive. The
 server entry stays out: importing `src/index.ts` starts an HTTP listener, and
 a test must not bind a port.

 `rolldown.node.config.ts` builds this file to `dist/final/node/testing.mjs`,
 copying `src/client.css` beside it because the asset module reads that file
 relative to its own URL.

 @module
 */

/**
 Feed fetching, parsing, and date sorting.

 @internal
 */
export { getSortedFeeds, } from './feed.ts';

/**
 Item normalization and the page renderer for one item.

 @internal
 */
export { itemToFeed, } from './html-item.ts';

/**
 Feed link normalization shared by the renderer, ignore filter, and client.

 @internal
 */
export {
  FALLBACK_FEED_LINK,
  normalizeFeedLink,
} from './link.ts';

/**
 Ignore-list record parsing and the rendered feed body.

 @internal
 */
export {
  parseIgnoredItems,
  parseIgnoredLinks,
} from './ignore.ts';

/**
 The rendered feed body with its ignore-list filter.

 @internal
 */
export { getIndexHtmlBody, } from './html.ts';

/**
 The ignore endpoint, whose request-body contract rejects a bad body before it
 reaches disk, and the index-page responder used by the document-title test.

 @internal
 */
export {
  ignore,
  serveIndex,
} from './handler.ts';

/**
 Item extraction, date coercion, and sorting.

 @internal
 */
export { getSortedItems, } from './item.ts';

/**
 OPML text fetching, discarding unreachable sources.

 @internal
 */
export { getOPMLTexts, } from './opml-text.ts';

/**
 OPML parsing and outline URL validation.

 @internal
 */
export { getOutlinesFromOpmls, } from './outline.ts';

/**
 Server port and fetch cache interval parsed from the environment, with the
 salt computation so tests can run the parsing under controlled environment
 values.

 @internal
 */
export {
  getFetchSalt,
  FETCH_INTERVAL_MS,
} from './interval.ts';

/**
 Validated server port parsed from `RSS_PORT`.

 @internal
 */
export { PORT, } from './port.ts';

/**
 Client script bundle read at module load, exported so tests can run the asset
 read from a working directory other than the package root.

 @internal
 */
export { js, } from './asset.ts';

/**
 OPML source URL schema and `.env` discovery markers, exported so tests can
 exercise the file-URL branch with and without a discoverable `.env`.

 @internal
 */
export {
  DOT_ENV_ABSENT,
  DOT_ENV_PATH,
  getOpmls,
} from './opmls.ts';
