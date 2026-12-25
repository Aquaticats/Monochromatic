/**
 Static site build script.
 
 Orchestrates the site generation stage of the SSG pipeline:
 1. Load and validate MDX content
 2. Process changed files through the unified pipeline (with caching)
 3. Generate all HTML pages via h-html templates
 4. Generate CSS via h-css
 5. Generate RSS feeds per language
 6. Copy static assets from public/
 
 Run via `pants --no-pantsd export-codegen //package/ssg/aquati.cat:build.site` or `node src/build.ts`.
 Post-processing (pagefind and fingerprinting) and zstd compression run in the
 separate `build:postprocess` and `build:compress` tasks.
 */
import { relative, } from 'node:path';

import {
  logger,
  tagged,
} from '@monochromatic-dev/logger-core/ts';

import { generateAssets, } from './build/assets.ts';
import { ensureFavicons, } from './build/favicon.ts';
import { generatePages, } from './build/pages.ts';
import {
  buildManifest,
  CACHE_MISS,
  type CacheEntry,
  computePipelineFingerprint,
  createCacheEntry,
  getCachedEntry,
  NO_CACHE,
  readCache,
  writeCache,
} from './lib/cache.ts';
import { groupByLang, } from './lib/content-group.ts';
import {
  attachDates,
  loadContent,
  type ResolvedDates,
} from './lib/content.ts';
import { warnOnAuthoredDateDivergence, } from './lib/date-divergence.ts';
import {
  getPostDatesForFiles,
  resolveGitDatesContext,
} from './lib/git-dates.ts';
import { renderMdx, } from './lib/markdown.ts';
import { PIPELINE_GLOB, } from './lib/pipeline-glob.ts';

// File justification: linear pipeline script; splitting the
// orchestration across multiple files would scatter the build sequence.
 // module boundary marker

/**
 Tagged logger for the build pipeline.
 */
const l = tagged({
  tag: 'build',
  l: logger,
},);

/**
 Site base URL for RSS feed links.
 */
const SITE_URL = 'https://aquati.cat';

/**
 Content source directory.
 */
const CONTENT_DIR = 'src/content';

//region Build orchestration: loads content, processes MDX, generates pages and assets

// Planted processor cost: 600 ms before the build does any work, to show the start bound fails red.
const plantedCostEnd = performance.now() + 600;
while (performance.now() < plantedCostEnd) {
  // Wait for processor time to pass the planted end.
}

l.info('starting',);

/**
 Loaded posts, cached-manifest result, pipeline hash, and git-dates context fetched concurrently.
 */
const [loadedPosts, cacheResult, pipelineHash, gitCtx,] = await Promise.all([
  loadContent(CONTENT_DIR,),
  readCache({ l, },),
  computePipelineFingerprint(PIPELINE_GLOB,),
  resolveGitDatesContext(),
],);

l.info(`loaded ${loadedPosts.length} posts`,);

/**
 Manifest when one was read, or `undefined` (inferred local, never a written nullish union) when absent.
 */
const cache = cacheResult === NO_CACHE ? undefined : cacheResult;

/**
 Whether the processing pipeline source has changed since last build.
 */
const pipelineChanged = cache?.pipelineHash
  !== pipelineHash;
if (pipelineChanged)
  l.info('pipeline changed, invalidating all cache entries',);

/**
 Cache to use for lookups; `undefined` forces full reprocessing on pipeline change.
 */
const effectiveCache = pipelineChanged ? undefined : cache;

/**
 Whether cached git-derived dates can be reused without re-probing.
 Safe when HEAD is unchanged since the cache was written and the pipeline
 has not changed (pipeline change already invalidates all cache entries).
 */
const gitDatesReusable = (!pipelineChanged) && (cache?.headSha
  === gitCtx
    .headSha);

/**
 Map from absolute file path to resolved publication/update dates.
 */
const datesByFilePath = new Map<string, ResolvedDates>();

/**
 Posts whose dates were not available from the cache and need a git lookup.
 */
const postsNeedingDates: typeof loadedPosts = [];

for (const post of loadedPosts) {
  /**
   Repo-relative path used as the manifest key for this post.
   */
  const cacheKey = relative(
    '.',
    post.filePath,
  );
  if (gitDatesReusable) {
    /**
     Prior manifest entry reused only when both pipeline and git head are unchanged.
     */
    const cached = effectiveCache === undefined
      ? CACHE_MISS
      : getCachedEntry({
        manifest: effectiveCache,
        filePath: cacheKey,
        contentHash: post.contentHash,
        lang: post.lang,
      },);
    if (cached !== CACHE_MISS) {
      /**
       Cached dates reused when the git HEAD still matches the manifest.
       */
      const dates = {
        published: cached.frontmatter
          .published,
        publishedOffsetMinutes: cached.frontmatter
          .publishedOffsetMinutes,
        updated: cached.frontmatter
          .updated,
        updatedOffsetMinutes: cached.frontmatter
          .updatedOffsetMinutes,
      };
      warnOnAuthoredDateDivergence({
        authoredDates: post.authoredDates,
        resolvedDates: dates,
        filePath: post.filePath,
        l,
      },);
      datesByFilePath.set(
        post.filePath,
        dates,
      );
      continue;
    }
  }
  postsNeedingDates.push(post,);
}

if (postsNeedingDates.length > 0) {
  /**
   Freshly resolved publication and update timestamps, with one shared blob
   batch across every post that missed the cache.
   */
  const resolvedDates = await getPostDatesForFiles({
    filePaths: postsNeedingDates.map(function filePathOf(post,) {
      return post.filePath;
    },),
    isShallow: gitCtx.isShallow,
    githubSlug: gitCtx.githubSlug,
    l,
  },);
  for (const post of postsNeedingDates) {
    /**
     Dates resolved for this post; missing entries would mean the resolver
     skipped a requested path.
     */
    const dates = resolvedDates.get(post.filePath,);
    if (dates === undefined) {
      throw new Error(
        `No git dates resolved for ${post.filePath}`,
      );
    }
    warnOnAuthoredDateDivergence({
      authoredDates: post.authoredDates,
      resolvedDates: dates,
      filePath: post.filePath,
      l,
    },);
    datesByFilePath.set(
      post.filePath,
      dates,
    );
  }
}

/**
 Fully-resolved posts with `published`/`updated` attached, sorted by updated desc.
 */
const posts = attachDates({
  loadedPosts,
  datesByFilePath,
},);

/**
 Results from processing each post: rendered HTML and cache entry.
 
 `entry` keeps {@link CacheEntry}'s own declaration, whose `frontmatter` dates
 are `Date` because the git-date reuse path hands them to `ResolvedDates`;
 a deep-readonly wrapper would turn them into `ReadonlyDate`.
 */
const processResults = await Promise.all(posts.map(async function processPost(
  post,
): Promise<{
  readonly contentKey: string;
  readonly cacheKey: string;
  readonly entry: CacheEntry;
  readonly fromCache: boolean;
}> {
  /**
   Repo-relative path used as the manifest key for this post.
   */
  const cacheKey = relative(
    '.',
    post.filePath,
  );
  /**
   Prior manifest entry reused when the post content hash is unchanged.
   */
  const cached = effectiveCache === undefined
    ? CACHE_MISS
    : getCachedEntry({
      manifest: effectiveCache,
      filePath: cacheKey,
      contentHash: post.contentHash,
      lang: post.lang,
    },);

  if (cached !== CACHE_MISS) {
    /* Reuse rendered HTML; overlay freshly-resolved dates onto cached frontmatter
     * so downstream consumers see dates consistent with the current HEAD even
     * when `gitDatesReusable` was false. */
    /**
     Cached manifest entry with overlaid current-HEAD dates.
     */
    const entry = {
      contentHash: cached.contentHash,
      html: cached.html,
      frontmatter: {
        ...cached.frontmatter,
        published: post.data
          .published,
        publishedOffsetMinutes: post.data
          .publishedOffsetMinutes,
        updated: post.data
          .updated,
        updatedOffsetMinutes: post.data
          .updatedOffsetMinutes,
      },
      lang: cached.lang,
    };
    return {
      contentKey: `${post.lang}/${post.name}`,
      cacheKey,
      entry,
      fromCache: true,
    };
  }

  /**
   Freshly rendered post body when no cache hit applies.
   */
  const html = await renderMdx({
    body: post.body,
    lang: post.lang,
  },);
  /**
   New manifest entry persisted for future builds.
   */
  const entry = createCacheEntry({
    contentHash: post.contentHash,
    html,
    frontmatter: post.data,
    lang: post.lang,
  },);
  return {
    contentKey: `${post.lang}/${post.name}`,
    cacheKey,
    entry,
    fromCache: false,
  };
},),);

/**
 Map of `lang/name` content keys to rendered HTML strings.
 */
const renderedContent = new Map(
  processResults.map(function toContentEntry({
    contentKey,
    entry,
  },) {
    return [
      contentKey,
      entry.html,
    ] as const;
  },),
);

/**
 Cache entries keyed by relative file path for manifest persistence.
 */
const cacheEntries = Object.fromEntries(
  processResults.map(function toCacheEntry({
    cacheKey,
    entry,
  },) {
    return [
      cacheKey,
      entry,
    ];
  },),
);

/**
 Number of posts served from cache without reprocessing.
 */
const cacheHits = processResults
  .filter(function wasFromCache({ fromCache, },) {
    return fromCache;
  },)
  .length;

l.info(`processed ${posts.length
  - cacheHits} files, ${cacheHits} from cache`,);

/**
 Posts grouped by locale, computed once for both page and asset generation.
 */
const byLang = groupByLang(posts,);

/**
 Valid locale codes present in the loaded content; map keys are already `Locale`.
 */
const validLangs = [...byLang.keys(),];

await ensureFavicons({ l, },);
await Promise.all([
  generatePages({
    posts,
    renderedContent,
    siteUrl: SITE_URL,
    byLang,
    validLangs,
    l,
  },),
  generateAssets({
    siteUrl: SITE_URL,
    contentDir: CONTENT_DIR,
    byLang,
    validLangs,
    l,
  },),
],);
await writeCache(buildManifest({
  pipelineHash,
  headSha: gitCtx.headSha,
  entries: cacheEntries,
},),);
l.info('done',);

//endregion Build orchestration
