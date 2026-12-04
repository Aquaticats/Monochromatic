/**
 Tests the grouping of posts by language and by slug.

 Posts reach the groupers sorted by their update dates, newest first. Two builds of main on 2026-12-04, one before and
 one after an edit to the Catalan and English magicbread posts, wrote the root language chooser with its languages in
 a new order and the root `/mdx` chooser in a new language, because each grouper kept the order the posts arrived
 in. The languages a build lists, and the translations a slug lists, follow the site's own language order instead,
 so an edit to one post moves nothing on another page.

 @module
 */

import {
  describe,
  expect,
  it,
} from '@monochromatic-dev/test-harness-core/ts';

import {
  groupByLang,
  groupByName,
  locales,
  type Locale,
  type Post,
} from '../../dist/final/node/index.mjs';

//region Fixtures

/**
 Fields every fixture post shares; the groupers read none of them.
 */
const FIXTURE_DATA = {
  description: 'A fixture post.',
  tags: [],
  published: new Date('2025-02-02T00:00:00.000Z',),
  publishedOffsetMinutes: 0,
  updated: new Date('2025-03-03T00:00:00.000Z',),
  updatedOffsetMinutes: 0,
} as const;

/**
 Builds one fixture post.

 @param lang - Language whose order the groupers decide.

 @param name - Slug the name grouper keys on.

 @returns Post carrying only what the groupers and the type need.
 */
function fixturePost({
  lang,
  name,
}: {
  readonly lang: Locale;
  readonly name: string;
},): Post {
  return {
    lang,
    name,
    data: {
      title: `${name} in ${lang}`,
      ...FIXTURE_DATA,
    },
    body: '',
    filePath: `src/content/${lang}/${name}.mdx`,
    contentHash: 'fixture-content-hash',
  };
}

/**
 One translation of the slug `about` in every language the site has, in the reverse of the site's order, which is
 how they arrive when the last language was edited most recently.
 */
const ABOUT_IN_REVERSE_SITE_ORDER: readonly Post[] = locales.toReversed()
  .map(function aboutIn(lang,) {
    return fixturePost({
      lang,
      name: 'about',
    },);
  },);

/**
 The same translations in the site's own order.
 */
const ABOUT_IN_SITE_ORDER: readonly Post[] = ABOUT_IN_REVERSE_SITE_ORDER.toReversed();

//endregion Fixtures

await describe({
  name: groupByLang.name,
  children: [
    it({
      name: "lists the languages in the site's order whatever order the posts arrive in",
      fn: async function listsLanguagesInSiteOrder(): Promise<void> {
        expect([...groupByLang(ABOUT_IN_REVERSE_SITE_ORDER,).keys(),],).toEqual([...locales,],);
        expect([...groupByLang(ABOUT_IN_SITE_ORDER,).keys(),],).toEqual([...locales,],);
      },
    },),
    it({
      name: 'leaves out a language no post is written in',
      fn: async function leavesOutAnAbsentLanguage(): Promise<void> {
        /**
         The language the fixture leaves out: the one the reversed list puts first.
         */
        const [absent,] = locales.toReversed();
        /**
         Every translation but that one.
         */
        const posts = ABOUT_IN_REVERSE_SITE_ORDER.filter(function isPresent(post,) {
          return post.lang !== absent;
        },);

        expect([...groupByLang(posts,).keys(),],).toEqual(locales.filter(function isNotAbsent(lang,) {
          return lang !== absent;
        },),);
      },
    },),
    it({
      name: "keeps one language's posts in the order they arrive, which is the update order",
      fn: async function keepsTheUpdateOrderInsideALanguage(): Promise<void> {
        /**
         The language both posts are written in.
         */
        const [lang,] = locales;
        /**
         Two posts of one language, the more recently updated first.
         */
        const posts = [
          fixturePost({
            lang,
            name: 'newer',
          },),
          fixturePost({
            lang,
            name: 'older',
          },),
        ];

        expect(groupByLang(posts,).get(lang,),).toEqual(posts,);
      },
    },),
  ],
},);

await describe({
  name: groupByName.name,
  children: [
    it({
      name: "lists a slug's translations in the site's language order whatever order they arrive in",
      fn: async function listsTranslationsInSiteOrder(): Promise<void> {
        expect(groupByName(ABOUT_IN_REVERSE_SITE_ORDER,).about,).toEqual(ABOUT_IN_SITE_ORDER,);
        expect(groupByName(ABOUT_IN_SITE_ORDER,).about,).toEqual(ABOUT_IN_SITE_ORDER,);
      },
    },),
  ],
},);
