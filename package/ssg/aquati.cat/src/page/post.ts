/**
 Full post page.
 
 Renders a complete blog post with its MDX-processed HTML content,
 or a fallback link to the language chooser if the post does not
 exist in the requested language.
 */
import { hHtml as h, } from '@monochromatic-dev/hyperscript-core/ts';

import {
  i18n,
  type Locale,
} from '../i18n/index.ts';

import type { Post, } from '../lib/content.ts';
import { pageLayout, } from '../template/layout.ts';
import { prettyDateRun, } from '../template/pretty-date.ts';

/**
 One language a post exists in, with the title that language gives it.

 The chooser links are labelled by these titles rather than by the slug, which is
 what a visitor used to read: the page offered `about` as its only link, in a
 sentence with no subject.
 */
export type PostTranslation = {
  /**
   Language the translation is written in.
   */
  readonly lang: Locale;
  /**
   The post's title in that language.
   */
  readonly title: string;
};

/**
 Renders a fallback page when a post does not exist in the requested language.

 @param lang - requested language code

 @param name - post slug; every offered link carries it under its own language

 @param canonicalUrl - full canonical URL for this page

 @param availableInLangs - locales in which this post slug exists;
 forwarded so the language switcher highlights translations that
 do exist even though the requested one does not

 @param translations - one entry per language the post exists in, whose titles
 label the links; absent or empty leaves the sentence standing alone

 @returns complete HTML document with the languages the post exists in
 */
function postNotFoundPage(
  {
    lang,
    name,
    canonicalUrl,
    availableInLangs,
    translations = [],
  }: {
    readonly lang: Locale;
    readonly name: string;
    readonly canonicalUrl: string;
    readonly availableInLangs: readonly Locale[];
    readonly translations?: readonly PostTranslation[];
  },
): string {
  /**
   Heading naming the missing-translation condition for the requested locale.
   */
  const title = i18n.label(
    lang,
    'postNotInLang',
  );

  /**
   Links, one per language the post exists in, each labelled by that language's
   own title and marked with the language it is written in, since the list mixes
   them.
   */
  const languageLinks = translations.map(function languageLink(translation,) {
    return h({
      tag: 'li',
      children: [h({
        tag: 'a',
        attrs: {
          href: `/${translation.lang}/${name}`,
          lang: translation.lang,
        },
        text: translation.title,
      },),],
    },);
  },);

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
        tag: 'p',
        text: i18n.label(
          lang,
          'postNotInLangBody',
        ),
      },),
      ...(languageLinks.length > 0
        ? [h({
          tag: 'ul',
          children: languageLinks,
        },)]
        : []),
    ],
  },);

  return pageLayout({
    title,
    lang,
    content,
    description: i18n.label(
      lang,
      'postNotInLang',
    ),
    canonicalUrl,
    currentName: name,
    availableInLangs,
  },);
}

/**
 Generates the full post page HTML.
 
 @param post - post data (or `undefined` if not available in this language)
 
 @param lang - requested language code
 
 @param name - post slug name (for fallback link)
 
 @param renderedHtml - pre-rendered MDX HTML content (from cache or processor)
 
 @param canonicalUrl - full canonical URL for this page
 
 @param availableInLangs - locales in which this post slug exists;
 forwarded to the layout so the language switcher can produce
 same-post links and fall back where translations are missing
 
 @returns complete HTML document for the post page
 
 @example
 ```ts
 const html = postPage({
   post,
   lang: 'en',
   name: 'hello',
   renderedHtml: '<p>Hi</p>',
   canonicalUrl: 'https://aquati.cat/en/hello',
   availableInLangs: ['en', 'ca'],
 });
 ```
 */
export function postPage(
  {
    post,
    lang,
    name,
    renderedHtml,
    canonicalUrl,
    availableInLangs,
    translations,
  }: {
    readonly post?: Post;
    readonly lang: Locale;
    readonly name: string;
    readonly renderedHtml?: string;
    readonly canonicalUrl: string;
    readonly availableInLangs: readonly Locale[];
    readonly translations?: readonly PostTranslation[];
  },
): string {
  if ((post === undefined) || (renderedHtml === undefined)) {
    return postNotFoundPage({
      lang,
      name,
      canonicalUrl,
      availableInLangs,
      ...(translations !== undefined ? { translations, } : {}),
    },);
  }

  /**
   Main element tree composed before the page layout wraps it with `<head>` and friends.
   */
  const content = h({
    tag: 'main',
    children: [
      h({
        tag: 'h1',
        text: post.data
          .title,
      },),
      h({
        tag: 'aside',
        class: 'date',
        children: [
          prettyDateRun({
            label: i18n.label(
              lang,
              'published',
            ),
            date: post.data
              .published,
            lang,
          },),
          ' ',
          prettyDateRun({
            label: i18n.label(
              lang,
              'updated',
            ),
            date: post.data
              .updated,
            lang,
          },),
        ],
      },),
      h({
        tag: 'article',
        html: renderedHtml,
      },),
    ],
  },);

  return pageLayout({
    title: post.data
      .title,
    lang,
    content,
    description: post.data
      .description,
    canonicalUrl,
    searchable: true,
    currentName: name,
    availableInLangs,
    articleDates: {
      published: post.data
        .published,
      updated: post.data
        .updated,
    },
  },);
}
