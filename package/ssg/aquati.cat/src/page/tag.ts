/**
 Per-tag post listing page.
 
 Displays all posts in a given language that carry a specific tag,
 rendered as a post grid identical to the language landing page.
 */
import { hHtml as h, } from '@monochromatic-dev/hyperscript-core/ts';

import {
  i18n,
  type Locale,
} from '../i18n/index.ts';

import { tagName, } from '../i18n/tag-names.ts';
import { html as postListHtml, } from '../component/post-list.ts';
import type { Post, } from '../lib/content.ts';
import { pageLayout, } from '../template/layout.ts';

/**
 Generates a page listing all posts with a specific tag in one language.
 
 @param tag - tag string to filter by
 
 @param lang - language code
 
 @param posts - posts already filtered to this language and tag
 
 @param canonicalUrl - full canonical URL for this page
 
 @returns complete HTML document for the tag page
 
 @example
 ```ts
 const html = tagPage({
   tag: 'typescript',
   lang: 'en',
   posts: tsPosts,
   canonicalUrl: 'https://aquati.cat/en/tag/typescript',
 });
 ```
 */
export function tagPage(
  {
    tag,
    lang,
    posts,
    canonicalUrl,
  }: {
    readonly tag: string;
    readonly lang: Locale;
    readonly posts: readonly Post[];
    readonly canonicalUrl: string;
  },
): string {
  /**
   The tag's name in the page's own language, prefixed with `#`; the address keeps
   the slug, so only what a reader sees changes.
   */
  const title = `#${tagName({
    lang,
    tag,
  },)}`;

  /**
   Main element tree composed before the page layout wraps it with `<head>` and friends.
   */
  const content = h({
    tag: 'main',
    children: [
      h({
        tag: 'h1',
        text: title,
      },),
      h({
        tag: 'section',
        html: postListHtml(posts,),
      },),
    ],
  },);

  return pageLayout({
    title,
    lang,
    content,
    description: `${i18n.label(
      lang,
      'siteDescription',
    )}: ${tagName({
      lang,
      tag,
    },)}`,
    canonicalUrl,
  },);
}
