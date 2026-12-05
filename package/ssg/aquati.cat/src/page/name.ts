/**
 Post language chooser page.
 
 When a post exists in multiple languages, this page lists all
 available language versions so the reader can pick one.
 */
import { hHtml as h, } from '@monochromatic-dev/hyperscript-core/ts';

import {
  isLocale,
  type Locale,
} from '../i18n/index.ts';

import type { Post, } from '../lib/content.ts';
import { ROOT_LANGUAGE_PAGE_ATTRIBUTE, } from '../lib/root-language-page.ts';
import { pageLayout, } from '../template/layout.ts';

/**
 Generates the language chooser page for a specific post slug.
 
 @param name - post slug name
 
 @param posts - all language variants of this post
 
 @param canonicalUrl - full canonical URL for this page
 
 @returns complete HTML document listing available translations
 
 @example
 ```ts
 const html = namePage({
   name: 'hello-world',
   posts,
   canonicalUrl: 'https://aquati.cat/hello-world',
 });
 ```
 */
export function namePage(
  {
    name,
    posts,
    canonicalUrl,
  }: {
    readonly name: string;
    readonly posts: readonly Post[];
    readonly canonicalUrl: string;
  },
): string {
  /**
   Translation that heads the page: the English one when it exists, as the owner
   answered on 2026-12-05 ("English when there is one"), because the site's
   language order is alphabetical by code and would put Catalan first; otherwise
   the first translation in that order.
   */
  const headPost = posts.find(function isEnglish(post,) {
    return post.lang === 'en';
  },) ?? posts[0];
  /**
   Resolved page locale used for head meta plus the lang switcher.
   */
  const lang: Locale = (headPost !== undefined) && isLocale(headPost.lang,)
    ? headPost.lang
    : 'en';

  /**
   Heading and tab title: the post's title in the heading translation, never the
   raw slug, which a visitor read as a heading with no meaning.
   */
  const title = headPost !== undefined
    ? headPost.data
      .title
    : name;

  /**
   Main element tree composed before the page layout wraps it with `<head>` and friends.
   */
  const content = h({
    tag: 'main',
    attrs: { [ROOT_LANGUAGE_PAGE_ATTRIBUTE]: '', },
    children: [
      h({
        tag: 'h1',
        text: title,
      },),
      h({
        tag: 'ul',
        children: posts.map(function langVariant(post,) {
          return h({
            tag: 'li',
            children: [
              h({
                tag: 'a',
                attrs: {
                  href: `/${post.lang}/${post.name}`,
                  lang: post.lang,
                },
                text: post.data
                  .title,
              },),
            ],
          },);
        },),
      },),
    ],
  },);

  /**
   Use the heading translation's description when available, otherwise the slug name.
   */
  const description = headPost !== undefined
    ? headPost.data
      .description
    : name;

  /**
   Locale in which this slug actually has a translation.
   */
  const availableInLangs: readonly Locale[] = posts.map(function pickLang(p,) {
    return p.lang;
  },);

  return pageLayout({
    title,
    lang,
    content,
    description,
    canonicalUrl,
    currentName: name,
    availableInLangs,
  },);
}
