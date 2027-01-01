/**
 Build helpers, components, client search, locales, and image conversion exported for tests.
 
 @module
 */

/**
 Compression helpers: worker distribution, the worker-count heuristic, tally
 arithmetic, and per-bucket compression.

 @internal
 */
export {
  addTallies,
  compressBucket,
  distribute,
  EMPTY_TALLY,
  resolveWorkerCount,
  type Tally,
} from './build/compress-lib.ts';

/**
 Page writes and the page writer, for timing page generation over made-up posts.

 @internal
 */
export {
  pageWritesOf,
  type PageWrite,
} from './build/page-writes.ts';

/**
 Page generation from posts and rendered HTML, for its suite.

 @internal
 */
export { generatePages, } from './build/pages.ts';

/**
 Web app manifest the favicon generator writes.

 @internal
 */
export {
  WEB_MANIFEST_BACKGROUND_COLOR,
  type WebManifest,
  webManifest,
} from './build/favicon.ts';

/**
 Fingerprinted-filename primitives.

 @internal
 */
export {
  insertHash,
  isFingerprintedName,
  isZstdFingerprintedName,
  sha256Buffer,
} from './build/fingerprint-naming.ts';

/**
 Options every font subset call uses, keeping STAT out of the subset.

 @internal
 */
export { fontSubsetOptions, } from './build/font-subset-options.ts';

/**
 Leaf-asset exclusion predicates.

 @internal
 */
export {
  containsHiddenDirectory,
  isLeafExcluded,
  pathInTheSite,
} from './build/postprocess-excludes.ts';

/**
 The refusal of Git LFS pointer files among the static files a build copies.

 @internal
 */
export {
  GIT_LFS_POINTER_FIRST_LINES,
  GIT_LFS_POINTER_SIZE_LIMIT_BYTES,
  GIT_LFS_PULL_FOR_THE_SITE,
  GitLfsPointerInBuildInputError,
  isGitLfsPointerFile,
  refuseGitLfsPointerFiles,
} from './build/refuse-git-lfs-pointer-files.ts';

/**
 Linear scanners that read icon call sites out of project source text.

 @internal
 */
export {
  collectIconCallNames,
  stripBlockComments,
  stripLineComments,
} from './build/project-source-scanning.ts';

/**
 Component styles and markup the suites assert on.

 @internal
 */
export {
  css as calloutAlertCss,
  type AlertType,
} from './component/callout-alert.ts';

/**
 Alert callout component, for its localized indicator label.

 @internal
 */
export {
  CalloutAlert,
  type CalloutAlertProps,
} from './component/callout-alert.ts';

/**
 MDX component map, for asserting which labels a locale reaches.

 @internal
 */
export {
  createMdxComponents,
  type MdxComponents,
} from './component/index.ts';

/**
 Language switcher styles.

 @internal
 */
export { css as langSwitcherStyles, } from './component/lang-switcher.ts';

/**
 Post card markup, or the list item that holds it.

 @internal
 */
export {
  css as postCardCss,
  html as postCardHtml,
} from './component/post-card.ts';

/**
 Post grid markup.

 @internal
 */
export { html as postListHtml, } from './component/post-list.ts';

/**
 Multi-correct quiz question component and its styles.

 @internal
 */
export {
  css as questionCheckboxStyles,
  QuestionCheckbox,
  type QuestionOption as QuestionCheckboxOption,
} from './component/question-checkbox.ts';

/**
 Single-correct quiz question component and its styles.

 @internal
 */
export {
  css as questionRadioStyles,
  QuestionRadio,
  type QuestionOption as QuestionRadioOption,
} from './component/question-radio.ts';

/**
 Footer newsticker markup and styles.

 @internal
 */
export {
  css as siteFooterStyles,
  html as siteFooterHtml,
} from './component/site-footer.ts';

/**
 Theme toggle styles, for its touch target.

 @internal
 */
export { css as themeToggleStyles, } from './component/theme-toggle.ts';

/**
 Header markup and styles.

 @internal
 */
export {
  css as siteHeaderStyles,
  html as siteHeaderHtml,
} from './component/site-header.ts';

/**
 Search widget styles and markup, for the font token, the phone-width dock and
 the lines the client shows in place of results.

 @internal
 */
export {
  css as siteSearchStyles,
  html as siteSearchHtml,
} from './component/site-search.ts';

/**
 Search execution for the widget, for its failure and stale-response controls.

 @internal
 */
export {
  createSearchExecutor,
  type DebouncedPagefindResponse,
  type LoadedPagefindApi,
  type PagefindResult,
  type PagefindResultData,
  type PagefindSearchApi,
  type PagefindSearchResponse,
  type SearchExecutor,
  type SearchExecutorDependencies,
} from './client/search-execution.ts';

/**
 Clean-URL rewrite the search dropdown applies to Pagefind result links.

 @internal
 */
export { cleanResultUrl, } from './client/search-result-url.ts';

/**
 Locale registry and the label vocabulary the pages render.

 @internal
 */
export {
  i18n,
  isLocale,
  locales,
  type Locale,
} from './i18n/index.ts';

/**
 Locale autonyms shown in the language picker and switcher.

 @internal
 */
export { LANG_NAMES, } from './i18n/lang-names.ts';

/**
 Tag display names per locale, and the lookup that fails loudly on a gap.

 @internal
 */
export {
  MissingTagNameError,
  TAG_NAMES,
  tagName,
} from './i18n/tag-names.ts';

/**
 AVIF raster conversion, for asserting animation survives conversion.

 @internal
 */
export { convertToAvif, } from './image/convert.ts';
