/**
 Post grouping and filtering utilities.
 
 Provides functions to organize posts by language, slug name, and tag.
 Used by the build pipeline to generate per-language and per-tag pages.
 */
// File justification: 104 lines; grouping functions share the same type
// and patterns; splitting by-lang/by-name from by-tag would break cohesion.
import {
  locales,
  type Locale,
} from '../i18n/index.ts';

import type { Post, } from './content.ts';

//region By language and name

/**
 Returns locale grouping key for one post.
 
 @param post - post to group
 
 @returns post locale
 */
function postLanguage(post: Post,): Locale {
  return post.lang;
}

/**
 Returns slug grouping key for one post.
 
 @param post - post to group
 
 @returns post slug
 */
function postName(post: Post,): string {
  return post.name;
}

/**
 Groups posts by one primitive key while preserving encounter order.
 
 @param posts - posts to group
 
 @param keyForPost - key selector
 
 @returns mutable buckets in encounter order
 */
function groupPostsBy<const Key,>({
  posts,
  keyForPost,
}: {
  readonly posts: readonly Post[];
  readonly keyForPost: (post: Post,) => Key;
}): Map<Key, Post[]> {
  /**
   Encounter-ordered groups under construction.
   */
  const groups = new Map<Key, Post[]>();
  for (const post of posts) {
    /**
     Existing bucket for current post key.
     */
    const key = keyForPost(post,);
    /**
     Existing group for current key.
     */
    const existing = groups.get(key,);
    if (existing === undefined) {
      groups.set(
        key,
        [post,],
      );
      continue;
    }
    existing.push(post,);
  }
  return groups;
}

/**
 Returns a locale's position in the site's own language order.
 
 @param locale - language to place
 
 @returns index in `locales`, which every page that lists languages follows
 */
function siteOrderOf(locale: Locale,): number {
  return locales.indexOf(locale,);
}

/**
 Groups posts by language code.
 
 The languages follow the site's own order (`locales`), not the order the posts arrive in: posts arrive newest
 first, so an arrival order would move the root language chooser whenever a post in another language was edited.
 Inside one language the posts keep their arrival order, which is the order a language's pages list them in.
 
 @param posts - all loaded posts
 
 @returns map from language codes to their posts, in the site's language order; absent locales have no key rather
   than an empty bucket
 
 @example
 ```ts
 const byLang = groupByLang(posts);
 // Map { 'en' => [...], 'fr' => [...] }
 ```
 */
export function groupByLang(posts: readonly Post[],): ReadonlyMap<Locale, Post[]> {
  /**
   Buckets in the order the posts arrived.
   */
  const byArrival = groupPostsBy({
    posts,
    keyForPost: postLanguage,
  },);
  return new Map(locales.flatMap(function bucketOf(locale,) {
    /**
     Posts of this language, absent when none is written in it.
     */
    const bucket = byArrival.get(locale,);
    if (bucket === undefined) return [];
    return [[
      locale,
      bucket,
    ] as const,];
  },),);
}

/**
 Groups posts by slug name across all languages.
 
 Each slug's translations follow the site's own language order, so the root chooser of a slug and every language
 switcher list them the same way whichever translation was edited last.
 
 @param posts - all loaded posts
 
 @returns record mapping post names to all language variants, in the site's language order
 
 @example
 ```ts
 const byName = groupByName(posts);
 // { 'hello-world': [enPost, frPost] }
 ```
 */
export function groupByName(posts: readonly Post[],): Record<string, Post[]> {
  return Object.fromEntries(groupPostsBy({
    posts: posts.toSorted(function bySiteLanguageOrder(
      one,
      other,
    ) {
      return siteOrderOf(one.lang,) - siteOrderOf(other.lang,);
    },),
    keyForPost: postName,
  },),);
}

//endregion By language and name

//region By tag

/**
 Extracts all unique tags across all posts.
 
 @param posts - all loaded posts
 
 @returns deduplicated array of tag strings
 
 @example
 ```ts
 const tags = allTags(posts);
 // ['typescript', 'css', 'web']
 ```
 */
function allTags(posts: readonly Post[],): string[] {
  return [...new Set(posts.flatMap(function getTags(post,) {
    return post.data
      .tags;
  },),),];
}

/**
 Groups posts by tag, where each tag maps to its matching posts.
 
 @param posts - all loaded posts
 
 @returns record mapping tags to posts containing that tag
 
 @example
 ```ts
 const byTag = groupByTag(posts);
 // { typescript: [...], css: [...] }
 ```
 */
export function groupByTag(posts: readonly Post[],): Record<string, Post[]> {
  /**
   Distinct tag universe computed once so the inner filter loop only iterates the set, not duplicates.
   */
  const tags = allTags(posts,);
  return Object.fromEntries(
    tags.map(function tagEntry(tag,) {
      return [
        tag,
        posts.filter(function hasTag(post,) {
          return post.data
            .tags
            .includes(tag,);
        },),
      ];
    },),
  );
}

//endregion By tag
