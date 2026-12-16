/**
 Server-side library surface of the SSG.

 The site build itself runs from source (`node src/build.ts`), and the browser
 bundle stays in `rolldown.client.config.ts`. This entry exists so unit tests
 load the render, content, and style code through the rolldown bundle under
 `dist/final/node` rather than through sibling source: a test that reaches
 source proves nothing about what the package builds, which is what the
 `test-import/require-eventual-artifact` rule enforces.

 Every export is internal. The package declares no `exports` map and nothing
 outside the package imports this entry, so the entry tracks the tests rather
 than a consumer contract.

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
  ghApiFirstCommitDate,
  githubSlugFromRemoteUrl,
  splitCommitAuthorDate,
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

/**
 `<head>` template the pages compose.

 @internal
 */
export {
  headFragment,
  type ArticleDates,
} from './template/head.ts';

/**
 The build manifest's shape, its three cache classes, and the content types a
 served file is answered with.

 @internal
 */
export {
  ERROR_RESPONSE_CACHE_CONTROL,
  IMMUTABLE_CACHE_CONTROL,
  REVALIDATE_CACHE_CONTROL,
  SITE_BUILD_SCHEMA_VERSION,
  SiteBuildManifestError,
  cacheControlForKind,
  contentTypeForFileName,
  isFingerprintedFileName,
  servedFileKind,
  writeSiteBuildManifest,
  type ServedFileKind,
  type SiteBuildFileEntry,
  type SiteBuildManifest,
} from './build/publish-manifest.ts';

/**
 Reading a build manifest back, and the shape checks every reader shares.

 @internal
 */
export {
  isSiteBuildManifest,
  parseSiteBuildManifest,
  readSiteBuildManifest,
} from './build/site-build-manifest-read.ts';

/**
 Which files under `dist/` a visitor is served, and the manifest's own file name.

 @internal
 */
export {
  SITE_BUILD_MANIFEST_FILE,
  isServedToVisitors,
  siteBuildServedPaths,
} from './build/site-build-walk.ts';

/**
 The language codes the content tree holds, which the manifest and the CloudFront
 function both record.

 @internal
 */
export { readContentLanguages, } from './build/content-languages.ts';

/**
 The publish tasks' command-line options.

 @internal
 */
export {
  UsageError,
  optionValues,
  parseOptions,
  requireOption,
  switchGiven,
  type OptionKind,
  type OptionSpec,
  type ParsedOptions,
} from '../publish/options.ts';

/**
 One line per assertion, and the failure that ends a check after all of them.

 @internal
 */
export {
  VerifyFailedError,
  assertVerifyLines,
  verifyLine,
  type VerifyLine,
} from '../publish/verify-lines.ts';

/**
 The content-tree assertions `publish:verify --only-content` makes.

 @internal
 */
export {
  contentTreeLines,
  missingSiblingTranslations,
  postFileNames,
  staleSiblingExemptions,
} from '../publish/verify-content.ts';

/**
 The routes a publish check asks about, and the manifest key each answers with.

 @internal
 */
export {
  NOT_FOUND_PROBE_PATH,
  SampleRouteError,
  fingerprintedAssetInHtml,
  routeToServedKey,
  sampleRoutes,
  withoutLeadingSlashes,
  type SampleRoute,
} from '../publish/verify-routes.ts';

/**
 One GET request answered as the bytes that crossed the wire.

 @internal
 */
export {
  HttpRequestError,
  REMOTE_REQUEST_TIMEOUT_MS,
  headersFromRawHeaders,
  httpGet,
  type HttpResponse,
} from '../publish/http-get.ts';

/**
 The network assertions `publish:verify` makes against every named base.

 @internal
 */
export {
  manifestLines,
  namedAsset,
  remoteLines,
} from '../publish/verify-remote.ts';

/**
 Reading a base's answers, and the classes and digests a response is held to.

 @internal
 */
export {
  IDENTITY_ENCODING,
  NOT_FOUND_KEY,
  NOT_FOUND_STATUS,
  OK_STATUS,
  ROOT_INDEX_KEY,
  ZSTD_ENCODING,
  getOutcome,
  readBaseManifest,
  routeUrl,
  withoutTrailingSlash,
  type BaseManifest,
  type GetOutcome,
} from '../publish/verify-read.ts';

/**
 The digest assertions a publish check makes.

 @internal
 */
export {
  entryFor,
  manifestDifference,
  routeLines,
} from '../publish/verify-digests.ts';

/**
 The cache-class assertions a publish check makes.

 @internal
 */
export {
  assetLine,
  compressedLine,
  notFoundLines,
  revalidatingLine,
} from '../publish/verify-classes.ts';

/**
 The `aws` command lines one mirror publish is made of, and what its prune
 removes.

 @internal
 */
export {
  ROLLBACK_PREFIX,
  archiveNameForBuild,
  deleteArguments,
  headArguments,
  listArguments,
  objectAddress,
  parseKeyListing,
  prunableKeys,
  releaseAssetNames,
  rollbackCopyArguments,
  uploadArguments,
} from '../publish/aws-arguments.ts';

/**
 One mirror publish, run against an injected `aws` runner.

 @internal
 */
export {
  AwsPublishError,
  awsPublishOptions,
  runAwsPublish,
  type AwsCommand,
  type AwsCommandRunner,
  type AwsPublishOptions,
} from '../publish/aws-publish.ts';

/**
 The distribution's viewer-request function, rendered from its template and the
 content's languages.

 @internal
 */
export {
  CLOUDFRONT_TEMPLATE_PLACEHOLDER,
  CloudFrontFunctionError,
  directoryIndexLiteral,
  renderCloudFrontFunction,
  renderFromContent,
} from '../publish/cloudfront-function.ts';

/**
 The commit a checkout holds, read through `git`.

 @internal
 */
export {
  HeadCommitError,
  readHeadCommit,
} from '../publish/git-commit.ts';

/**
 The sweep's runner of one `agent-browser` command, for the test that holds its answer to a process that ends early.

 @internal
 */
export { runBrowserCommand, } from '../sweep/browse-with-agent-browser.ts';

/**
 Date rendering: the bare `<time>` element and the unbreakable run around it.

 @internal
 */
export {
  prettyDate,
  prettyDateRun,
} from './template/pretty-date.ts';
