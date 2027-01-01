/**
 What pages the site build writes, built from posts and their rendered HTML.

 Kept apart from writing them so a test can time page preparation over many made-up articles without touching disk.

 @module
 */

import type { Locale, } from '../i18n/index.ts';

import {
  groupByName,
  groupByTag,
} from '../lib/content-group.ts';
import type { Post, } from '../lib/content.ts';
import { INTERESTING_SITES_PAGE_NAME, } from '../lib/interesting-sites-page-name.ts';
import { indexPage, } from '../page/index.ts';
import {
  interestingSitesPage,
  refusePostNamedLikeTheSitesPage,
} from '../page/interesting-sites.ts';
import { langPage, } from '../page/lang.ts';
import { namePage, } from '../page/name.ts';
import { notFoundPage, } from '../page/not-found.ts';
import { postPage, } from '../page/post.ts';
import { tagPage, } from '../page/tag.ts';

//region Shapes

/**
 One page the build writes: where it lands under dist and the HTML it holds.
 */
export type PageWrite = {
  /**
   Path relative to the dist folder.
   */
  readonly relativePath: string;
  /**
   Complete HTML document written at that path.
   */
  readonly content: string;
};

//endregion Shapes

/**
 Builds every HTML page from posts and rendered content without writing them.

 @param posts - all loaded posts

 @param renderedContent - map of `lang/name` to rendered HTML

 @param siteUrl - base URL for canonical link construction

 @param byLang - posts grouped by locale (pre-computed by build orchestrator)

 @param validLangs - locale codes present in the content

 @returns every page the build writes, in the order it writes them

 @example
 ```ts
 const writes = pageWritesOf({ posts, renderedContent, siteUrl: 'https://example.com', byLang, validLangs });
 ```
 */
export function pageWritesOf(
  {
    posts,
    renderedContent,
    siteUrl,
    byLang,
    validLangs,
  }: {
    readonly posts: readonly Post[];
    readonly renderedContent: ReadonlyMap<string, string>;
    readonly siteUrl: string;
    readonly byLang: ReadonlyMap<Locale, readonly Post[]>;
    readonly validLangs: readonly Locale[];
  },
): readonly PageWrite[] {
  /**
   Posts grouped by slug name so the name page can iterate translation siblings.
   */
  const byName = groupByName(posts,);
  /**
   Distinct post slugs serving as the index for cross-locale write fan-out.
   */
  const names = Object.keys(byName,);
  // The sites page shares the posts' folder, so a post of its name would be written over it.
  refusePostNamedLikeTheSitesPage(names,);

  /**
   Locale each post slug has a translation in.
   */
  const availableLangsByName: Record<string, readonly Locale[]> = Object
    .fromEntries(
    Object.entries(byName,)
      .map(function pickAvailable([name, namePosts,],) {
        return [
          name,
          namePosts.map(function langOf(p,) {
            return p.lang;
          },),
        ] as const;
      },),
    );

  /**
   Titles each post slug carries in each language, so a page for a post with no
   translation can link the languages it does exist in by title.
   */
  const translationsByName = Object.fromEntries(
    Object.entries(byName,)
      .map(function pickTranslations([name, namePosts,],) {
        return [
          name,
          namePosts.map(function translationOf(p,) {
            return {
              lang: p.lang,
              title: p.data
                .title,
            };
          },),
        ] as const;
      },),
  );

  return [
    {
      relativePath: 'index.html',
      content: indexPage({
        langs: validLangs,
        canonicalUrl: `${siteUrl}/`,
      },),
    },
    // The server answers every missing address with this one file and no locale
    // of its own, so it is written once beside the root index and never per language.
    {
      relativePath: '404.html',
      content: notFoundPage({ canonicalUrl: `${siteUrl}/404.html`, },),
    },
    ...validLangs.flatMap(function langWrites(lang,) {
      /**
       Posts narrowed to this locale; absent locales yield an empty list instead of an error.
       */
      const langPosts = byLang.get(lang,)
        ?? [];
      /**
       Posts of this locale keyed by slug, so each page finds its post once instead of scanning the locale's list.
       */
      const postsByName = new Map(langPosts.map(function entry(post,) {
        return [
          post.name,
          post,
        ] as const;
      },),);
      /**
       Per-locale tag bucketing computed once per language pass.
       */
      const langTags = groupByTag(langPosts,);
      return [
        {
          relativePath: `${lang}/index.html`,
          content: langPage({
            lang,
            posts: langPosts,
            canonicalUrl: `${siteUrl}/${lang}/`,
          },),
        },
        {
          relativePath: `${lang}/${INTERESTING_SITES_PAGE_NAME}.html`,
          content: interestingSitesPage({
            lang,
            canonicalUrl: `${siteUrl}/${lang}/${INTERESTING_SITES_PAGE_NAME}`,
          },),
        },
        ...names.map(function postWrite(name,) {
          /**
           Locale-specific post for this slug or undefined when no translation exists.
           */
          const post = postsByName.get(name,);
          /**
           Pre-rendered MDX body keyed by `lang/name`; absent for missing translations.
           */
          const html = renderedContent.get(`${lang}/${name}`,);
          return {
            relativePath: `${lang}/${name}.html`,
            content: postPage({
              ...(post !== undefined ? { post, } : {}),
              lang,
              name,
              ...(html !== undefined ? { renderedHtml: html, } : {}),
              canonicalUrl: `${siteUrl}/${lang}/${name}`,
              availableInLangs: availableLangsByName[name]
                ?? [],
              translations: translationsByName[name]
                ?? [],
            },),
          };
        },),
        ...Object.entries(langTags,)
          .map(function tagWrite([tag, tagPosts,],) {
            return {
              relativePath: `${lang}/tag/${tag}.html`,
              content: tagPage({
                tag,
                lang,
                posts: tagPosts,
                canonicalUrl: `${siteUrl}/${lang}/tag/${tag}`,
              },),
            };
          },),
      ];
    },),
    ...names.map(function nameWrite(name,) {
      /**
       Cross-language translations for this slug feeding the language picker on the name page.
       */
      const namePosts = byName[name]
        ?? [];
      return {
        relativePath: `${name}.html`,
        content: namePage({
          name,
          posts: namePosts,
          canonicalUrl: `${siteUrl}/${name}`,
        },),
      };
    },),
  ];
}
