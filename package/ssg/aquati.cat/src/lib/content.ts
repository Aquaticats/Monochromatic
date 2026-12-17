/**
 Content loading and organization for MDX blog posts.
 
 Globs MDX files from `src/content/{lang}/`, parses YAML frontmatter with
 an inline parser backed by the `yaml` package, validates with Valibot, and
 provides grouping utilities.
 Filesystem paths give `lang` and `name` directly; no string splitting needed.
 
 Uses a custom frontmatter parser instead of `gray-matter` because `gray-matter`
 pulls in a large dependency tree and runs a block fenced as `---js` through
 `eval` (its `lib/engines.js`), and YAML-only frontmatter needs neither.
 */
import { readFile, } from 'node:fs/promises';
import {
  basename,
  dirname,
} from 'node:path';

import readdir from 'tiny-readdir-glob';

import {
  isLocale,
  type Locale,
} from '../i18n/index.ts';

import { sha256, } from './cache-hash.ts';
import {
  parseFrontmatterForFile,
  validateFrontmatter,
} from './content-frontmatter.ts';
import type {
  LoadedPost,
  Post,
} from './content-types.ts';
import { readAuthoredDates, } from './frontmatter-dates.ts';

/**
 Valibot schema for the author-written portion of MDX post frontmatter.
 
 @internal
 */
export { postFileFrontmatterSchema, } from './content-frontmatter.ts';

/**
 Valibot schema for the fully-resolved post frontmatter used downstream.
 
 @internal
 */
export { postFrontmatterSchema, } from './content-frontmatter.ts';

/**
 Frontmatter and loaded-post types.
 
 @internal
 */
export type {
  LoadedPost,
  Post,
  PostFrontmatter,
} from './content-types.ts';

//region Loading

/**
 Loads all MDX posts from the content directory.
 
 Globs `src/content` for `.mdx` files, extracts `lang` from the parent
 directory name and `name` from the filename (minus extension).
 Does not resolve `published`/`updated`: those are derived from git
 separately by `./git-dates.ts` and attached via `attachDates`.
 
 @param contentDir - path to content directory containing `{lang}/*.mdx`
 
 @returns array of loaded posts awaiting date resolution
 
 @throws on frontmatter validation failure, naming the offending MDX file
 
 @example
 ```ts
 const loaded = await loadContent('src/content');
 ```
 */
export async function loadContent(contentDir: string,): Promise<LoadedPost[]> {
  /**
   Glob expansion result; `.files` holds the matched paths used downstream.
   */
  const result = await readdir(`${contentDir}/**/*.mdx`,);
  /**
   MDX file paths feeding the per-file parse fan-out.
   */
  const filePaths = result.files;

  return Promise.all(
    filePaths.map(async function parsePost(filePath,) {
      /**
       Raw file text used for both hashing and frontmatter parsing.
       */
      const raw = await readFile(
        filePath,
        'utf8',
      );
      /**
       Content-addressed hash used as the cache invalidation key.
       */
      const contentHash = sha256(raw,);
      /**
       Destructured parse result; renamed fields disambiguate from outer post data.
       */
      const {
        data: rawData,
        content: body,
      } = parseFrontmatterForFile({
        raw,
        filePath,
      },);
      /**
       Schema-validated frontmatter fields authored in the MDX file.
       */
      const fileData = validateFrontmatter({
        rawData,
        filePath,
      },);
      /**
       Optional date fields retained for warnings when they contradict git history.
       */
      const authoredDates = readAuthoredDates({
        rawData,
        filePath,
      },);
      /**
       Locale segment of the file path before narrowing to the {@link Locale} type.
       */
      const rawLang = basename(dirname(filePath,),);
      if (!isLocale(rawLang,)) {
        throw new Error(
          `Unknown locale "${rawLang}" for ${filePath}. Expected one of the configured locales.`,
        );
      }
      /**
       Narrowed locale used as the post `lang`.
       */
      const lang: Locale = rawLang;
      /**
       Slug name derived from the filename minus the `.mdx` extension.
       */
      const name = basename(
        filePath,
        '.mdx',
      );

      return {
        lang,
        name,
        fileData,
        authoredDates,
        body,
        filePath,
        contentHash,
      };
    },),
  );
}

/**
 Derived dates for one post, keyed by absolute file path in `attachDates`.
 */
export type ResolvedDates = {
  readonly published: Date;
  /**
   Minutes east of UTC the publication commit was authored in, so its calendar
   day does not depend on the machine that builds.
   */
  readonly publishedOffsetMinutes: number;
  readonly updated: Date;
  /**
   Minutes east of UTC the update commit was authored in.
   */
  readonly updatedOffsetMinutes: number;
};

/**
 Combines loaded posts with resolved git dates and returns sorted `Post[]`.
 
 The caller (typically `build.ts`) is responsible for producing the
 `datesByFilePath` map; either from cache (when HEAD is unchanged)
 or by calling {@link getPostDates} for files missing from the cache.
 
 Posts are returned sorted by `updated` descending, matching the previous
 behavior of the combined loader.
 
 @param loadedPosts - posts produced by `loadContent`
 
 @param datesByFilePath - map from absolute file path to resolved dates
 
 @returns fully-resolved posts, sorted by `updated` descending
 
 @throws when a loaded post has no entry in `datesByFilePath`
 
 @example
 ```ts
 const posts = attachDates({ loadedPosts, datesByFilePath });
 ```
 */
export function attachDates(
  {
    loadedPosts,
    datesByFilePath,
  }: {
    readonly loadedPosts: readonly LoadedPost[];
    readonly datesByFilePath: ReadonlyMap<string, ResolvedDates>;
  },
): Post[] {
  /**
   Hydrated posts assembled before the stable multi-key sort.
   */
  const posts: Post[] = loadedPosts.map(function toPost(lp,) {
    /**
     Resolved dates for this post; missing entries indicate a caller bug.
     */
    const dates = datesByFilePath.get(lp.filePath,);
    if (dates === undefined) {
      throw new Error(
        `Missing resolved dates for ${lp.filePath}. Caller must populate datesByFilePath for every loaded post.`,
      );
    }
    return {
      lang: lp.lang,
      name: lp.name,
      data: {
        title: lp.fileData
          .title,
        description: lp.fileData
          .description,
        tags: lp.fileData
          .tags,
        published: dates.published,
        publishedOffsetMinutes: dates.publishedOffsetMinutes,
        updated: dates.updated,
        updatedOffsetMinutes: dates.updatedOffsetMinutes,
      },
      body: lp.body,
      filePath: lp.filePath,
      contentHash: lp.contentHash,
    };
  },);

  /* Two posts often share an `updated` timestamp because a single commit
   * (e.g., a monorepo-wide formatting sweep) touched multiple files with
   * the same author date. Fall back to `published` desc, then to `name`
   * in code-unit order, so the order stays stable and meaningful across
   * builds and hosts. */
  return posts.toSorted(function byUpdatedThenPublishedThenName(
    a,
    b,
  ) {
    /**
     Primary sort key in milliseconds; descending.
     */
    const updatedDelta = b.data
      .updated
      .getTime()
      - a
        .data
        .updated
        .getTime();
    if (updatedDelta !== 0)
      return updatedDelta;
    /**
     Tie-break used when many posts share the same updated timestamp.
     */
    const publishedDelta = b.data
      .published
      .getTime()
      - a
        .data
        .published
        .getTime();
    if (publishedDelta !== 0)
      return publishedDelta;
    return a.name < b.name
      ? -1
      : a.name > b.name
        ? 1
        : 0;
  },);
}

//endregion Loading
