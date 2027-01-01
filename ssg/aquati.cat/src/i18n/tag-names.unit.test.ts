/**
 Tests that every tag a post carries is named in every locale.
 
 Catalan and Chinese pages showed English tag slugs on their cards and their tag
 pages (`SURVEY.visible-defects-of-a-build-of-main-2026-12-02.md`, finding D8; owner
 decision of the 2026-12-02 sixth round). The slugs are written in content, not in
 code, so this suite walks the content directory and fails when a tag has no name,
 which is the gap a type cannot see.
 
 @module
 */

import {
  describe,
  expect,
  it,
} from '@monochromatic-dev/test-harness-core/ts';

import {
  loadContent,
  locales,
  type Post,
  postCardHtml,
  MissingTagNameError,
  type Locale,
  TAG_NAMES,
  tagName,
  tagPage,
} from '../../dist/final/node/index.mjs';

//region Fixtures

/**
 Content directory the site builds from, read relative to the package root the
 test task runs in.
 */
const CONTENT_DIR = 'src/content';

/**
 Names that legitimately read exactly as the English slug, because the word is
 spelled the same in that language.
 */
const NAMES_EQUAL_TO_THE_SLUG = {
  ca: ['color', 'html', 'meta'],
  zh: [],
} as const satisfies Record<Exclude<Locale, 'en'>, readonly string[]>;

/**
 Locales that translate their tag names, so the English slug is a defect there.
 */
const TRANSLATING_LOCALES = ['ca', 'zh'] as const;

//endregion Fixtures

/**
 Runs a lookup that is expected to refuse and returns what it threw.

 @param lookup - call expected to throw

 @returns the thrown value, or `undefined` when the call returned

 @example
 ```ts
 thrownBy(function boom() { throw new Error('x'); }); // Error
 ```
 */
function thrownBy(lookup: () => void,): unknown {
  try {
    lookup();
  }
  catch (error) {
    return error;
  }

  return undefined;
}

/**
 Catalan card carrying one tag, for the label a reader sees on it.
 */
const CA_CARD_POST: Post = {
  lang: 'ca',
  name: 'un-article',
  data: {
    title: 'Un article',
    description: 'La descripció que mostra la targeta.',
    tags: ['design',],
    published: new Date('2025-02-02T00:00:00.000Z',),
    publishedOffsetMinutes: 0,
    updated: new Date('2025-03-03T00:00:00.000Z',),
    updatedOffsetMinutes: 0,
  },
  body: '',
  filePath: 'src/content/ca/un-article.mdx',
  contentHash: 'fixture-content-hash',
};

/**
 Every tag slug the content directory carries, read through the same loader the
 build uses.
 */
const CONTENT_TAGS = [...new Set((await loadContent(CONTENT_DIR,))
  .flatMap(function tagsOf(loaded,) {
    return loaded.fileData
      .tags;
  },),),]
  .toSorted();

await describe({
  name: 'tag names',
  children: [
    it({
      name: 'reads a tag vocabulary from the content directory',
      fn: async function readsTheVocabulary(): Promise<void> {
        expect(CONTENT_TAGS.length,).toBeGreaterThan(0,);
      },
    },),
    ...locales.map(function localeCoverage(lang,) {
      return it({
        name: `names every tag a post carries in ${lang}`,
        fn: async function namesEveryTag(): Promise<void> {
          for (const tag of CONTENT_TAGS) {
            expect(
              tagName({
                lang,
                tag,
              },).length,
            ).toBeGreaterThan(0,);
          }
        },
      },);
    },),
    ...TRANSLATING_LOCALES.map(function localeLeak(lang,) {
      return it({
        name: `leaves no tag reading as its English slug in ${lang}`,
        fn: async function leavesNoSlug(): Promise<void> {
          /**
           Tags whose locale name is identical to the English name.
           */
          const identical = CONTENT_TAGS.filter(function sameAsEnglish(tag,) {
            return tagName({
              lang,
              tag,
            },) === tagName({
              lang: 'en',
              tag,
            },);
          },);

          expect(identical,).toEqual(NAMES_EQUAL_TO_THE_SLUG[lang],);
        },
      },);
    },),
    it({
      name: 'names an English tag exactly as its slug',
      fn: async function englishNamesAreSlugs(): Promise<void> {
        for (const tag of CONTENT_TAGS) {
          expect(
            tagName({
              lang: 'en',
              tag,
            },),
          ).toBe(tag,);
        }
      },
    },),
    it({
      name: 'refuses a tag it has no name for, rather than publishing the slug',
      fn: async function refusesAnUnknownTag(): Promise<void> {
        /**
         The refusal the lookup threw, captured so its type can be asserted.
         */
        const caught = thrownBy(function namesAnUnknownTag() {
          tagName({
            lang: 'ca',
            tag: 'a-tag-no-page-carries',
          },);
        },);

        expect(caught,).toBeInstanceOf(MissingTagNameError,);
        expect((caught as MissingTagNameError).tag,).toBe('a-tag-no-page-carries',);
        expect((caught as MissingTagNameError).lang,).toBe('ca',);
      },
    },),
    it({
      name: 'holds one column for every locale the site builds',
      fn: async function holdsEveryLocale(): Promise<void> {
        expect(Object.keys(TAG_NAMES,)
          .toSorted(),).toEqual([...locales,]
            .toSorted(),);
      },
    },),
    it({
      name: "labels a Catalan card's tag with the Catalan name, at the slug's address",
      fn: async function labelsACatalanCard(): Promise<void> {
        /**
         The Catalan card's markup.
         */
        const markup = postCardHtml(CA_CARD_POST,);

        expect(markup,).toContain('<a href="/ca/tag/design">disseny</a>',);
      },
    },),
    it({
      name: 'heads a Catalan tag page with the Catalan name and keeps the slug in its address',
      fn: async function headsACatalanTagPage(): Promise<void> {
        /**
         Catalan tag page rendered with no posts, since the heading is what it
         asserts.
         */
        const page = tagPage({
          tag: 'design',
          lang: 'ca',
          posts: [],
          canonicalUrl: 'https://aquati.cat/ca/tag/design',
        },);

        expect(page,).toContain('<h1>#disseny</h1>',);
        expect(page,).toContain('rel="canonical" href="https://aquati.cat/ca/tag/design"',);
      },
    },),
  ],
},);
