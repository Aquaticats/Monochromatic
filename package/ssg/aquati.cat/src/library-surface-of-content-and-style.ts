/**
 Content, caching, pages, and style exports for tests.
 
 @module
 */

/**
 Content loading, frontmatter parsing, and post grouping.

 @internal
 */
export {
  attachDates,
  loadContent,
  type LoadedPost,
  type Post,
  type PostFrontmatter,
  type ResolvedDates,
} from './lib/content.ts';

/**
 Frontmatter date divergence diagnostics.

 @internal
 */
export { warnOnAuthoredDateDivergence, } from './lib/date-divergence.ts';

/**
 Reads the UTC offset an ISO-8601 timestamp was written in.

 @internal
 */
export { authorOffsetMinutes, } from './lib/git-dates.ts';

/**
 Git-derived post dates: the content-changing commit query, the skip-list
 filter over its result, and the per-post resolution.
 
 @internal
 */
export {
  ABSENT,
  type CommitAuthorDate,
  dropSkippedCommits,
  getPostDates,
  getPostDatesForFiles,
  ghApiCommitHistory,
  ghApiFileTextAtCommit,
  ghApiFirstCommitDate,
  githubSlugFromRemoteUrl,
  splitCommitAuthorDate,
  textChangedWords,
  wordsOutsideCodeBlocks,
  type GhApiCommit,
  type GitFileChange,
} from './lib/git-dates.ts';

/**
 Full hashes of the mechanical commits a post's `updated` date ignores.

 @internal
 */
export {
  UPDATED_DATE_SKIP_HASHES,
  UPDATED_DATE_SKIP_HASH_SET,
} from './lib/updated-date-skips.ts';

/**
 YAML frontmatter fence scanner.

 @internal
 */
export {
  parseFrontmatter,
  type ParsedFrontmatter,
} from './lib/frontmatter.ts';

/**
 Markup wrapper the JSX runtime returns, and the errors it throws for children
 it cannot render.

 @internal
 */
export {
  type SafeHtml,
  UnsupportedJsxChildError,
  VoidElementChildrenError,
} from './lib/jsx-to-html.ts';

/**
 Build cache lookup and entry construction.

 @internal
 */
export {
  CACHE_MISS,
  computePipelineFingerprint,
  createCacheEntry,
  getCachedEntry,
  sha256,
  type BuildManifest,
  type CacheEntry,
} from './lib/cache.ts';

/**
 MDX rendering, for asserting the localized chrome a post body produces.

 @internal
 */
export { renderMdx, } from './lib/markdown.ts';

/**
 Cache-invalidation glob naming the pipeline sources.

 @internal
 */
export { PIPELINE_GLOB, } from './lib/pipeline-glob.ts';

/**
 Per-language RSS feed generation.

 @internal
 */
export { generateLanguageRss, } from './lib/rss.ts';

/**
 Rehype plugin that pre-computes Lezer highlight ranges.

 @internal
 */
export { default as rehypeHighlight, } from './lib/rehype-highlight.ts';

/**
 Logger subset the diagnostics accept.

 @internal
 */
export type { Logger, } from './lib/types.ts';

/**
 Root index page: the language picker.
 
 @internal
 */
export { indexPage, } from './page/index.ts';

/**
 The site's own not-found page, served for every missing address.
 
 @internal
 */
export { notFoundPage, } from './page/not-found.ts';

/**
 The page of other people's sites, the list it renders, and the refusal of a post
 named like it.

 @internal
 */
export {
  INTERESTING_SITES,
  interestingSitesPage,
  type InterestingSite,
  PostNamedLikeTheSitesPageError,
  refusePostNamedLikeTheSitesPage,
} from './page/interesting-sites.ts';

/**
 Last part of the address of the page of other people's sites.

 @internal
 */
export { INTERESTING_SITES_PAGE_NAME, } from './lib/interesting-sites-page-name.ts';

/**
 The site list's markup and styles.

 @internal
 */
export {
  css as siteLinkListCss,
  html as siteLinkListHtml,
  type LinkedSite,
} from './component/site-link-list.ts';

/**
 Post language chooser page.

 @internal
 */
export { namePage, } from './page/name.ts';
export {
  groupByLang,
  groupByName,
  groupByTag,
} from './lib/content-group.ts';

/**
 Full post page and its missing-translation fallback.

 @internal
 */
export {
  postPage,
  type PostTranslation,
} from './page/post.ts';

/**
 Per-tag post listing page.

 @internal
 */
export { tagPage, } from './page/tag.ts';

/**
 Shared CSS-side constants.

 @internal
 */
export { FONT_WEIGHT_EMPHASIS, } from './style/constants.ts';

/**
 Global base styles, for the body rule that names the body font token.

 @internal
 */
export { resetStyles, } from './style/global.ts';

/**
 Colour tokens and the brand hexes the head metadata interpolates.

 @internal
 */
export {
  PRIMARY_DARK,
  PRIMARY_LIGHT,
  darkModeTokenStyles,
  tokenStyles,
} from './style/tokens.ts';

/**
 The remembered theme's storage key, attribute, value, and the head script that
 applies them before the first paint.

 @internal
 */
export {
  prepaintThemeScript,
  THEME_ATTRIBUTE,
  THEME_INVERT_VALUE,
  THEME_STORAGE_KEY,
} from './lib/theme-storage.ts';

/**
 The marker of a root language page and the choice of the translation the browser
 heads it with.

 @internal
 */
export {
  offeredLanguagesInBrowserOrder,
  ROOT_LANGUAGE_PAGE_ATTRIBUTE,
} from './lib/root-language-page.ts';

/**
 The whole site stylesheet, as the build writes it.

 @internal
 */
export { generateSiteCss, } from './style/base.ts';
