/**
 Publish manifests, publish checks, sweep helpers, and date rendering exported for tests.
 
 @module
 */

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
 Child environment fill-ins read from the encrypted store for publish tasks.

 @internal
 */
export {
  environmentWithStoredValues,
} from '../publish/task-environment.ts';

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
 The sweep's report renderer, for the test that holds the commands it names.

 @internal
 */
export {
  renderReport,
  type SweepSummary,
} from '../sweep/summarize-the-sweep.ts';

/**
 Date rendering: the bare `<time>` element and the unbreakable run around it.

 @internal
 */
export {
  prettyDate,
  prettyDateRun,
} from './template/pretty-date.ts';
