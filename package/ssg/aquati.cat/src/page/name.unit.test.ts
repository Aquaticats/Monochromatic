/**
 Tests the root-level language chooser page.
 
 The chooser showed the post's raw slug as its heading and its tab title, and
 declared the document Catalan whatever the titles it listed were
 (`SURVEY.visible-defects-of-a-build-of-main-2026-12-02.md`, finding D2; the
 consolidated design's step 7). Its heading and its document language now follow
 the first translation it offers, and each listed title carries its own language,
 because the list mixes languages.
 
 @module
 */

import {
  describe,
  expect,
  it,
} from '@monochromatic-dev/test-harness-core/ts';

import {
  namePage,
  type Post,
} from '../../dist/final/node/index.mjs';

//region Fixtures

/**
 Fields a chooser page reads, shared by the fixtures below.
 */
const FIXTURE_DATES = {
  published: new Date('2025-02-02T00:00:00.000Z',),
  publishedOffsetMinutes: 0,
  updated: new Date('2025-03-03T00:00:00.000Z',),
  updatedOffsetMinutes: 0,
} as const;

/**
 Post whose slug exists in English and Catalan.
 */
const ENGLISH_POST: Post = {
  lang: 'en',
  name: 'about',
  data: {
    title: 'About Aquaticat',
    description: 'Who writes this site.',
    tags: [],
    ...FIXTURE_DATES,
  },
  body: '',
  filePath: 'src/content/en/about.mdx',
  contentHash: 'fixture-content-hash',
};

/**
 The Catalan translation of the same slug, listed second so the heading can only
 come from position rather than from luck.
 */
const CATALAN_POST: Post = {
  ...ENGLISH_POST,
  lang: 'ca',
  data: {
    ...ENGLISH_POST.data,
    title: 'Sobre Aquaticat',
  },
  filePath: 'src/content/ca/about.mdx',
};

//endregion Fixtures

await describe({
  name: namePage.name,
  children: [
    it({
      name: 'heads the page with the first translation its title rather than the slug',
      fn: async function headsWithTheTitle(): Promise<void> {
        /**
         Chooser page for the two fixtures.
         */
        const html = namePage({
          name: 'about',
          posts: [ENGLISH_POST, CATALAN_POST,],
          canonicalUrl: 'https://aquati.cat/about',
        },);

        expect(html,).toContain('<h1>About Aquaticat</h1>',);
        expect(html,).not.toContain('<h1>about</h1>',);
      },
    },),
    it({
      name: 'declares the document in the language of that first translation',
      fn: async function declaresTheDocumentLanguage(): Promise<void> {
        expect(
          namePage({
            name: 'about',
            posts: [ENGLISH_POST, CATALAN_POST,],
            canonicalUrl: 'https://aquati.cat/about',
          },),
        ).toContain('<html lang="en">',);
      },
    },),
    it({
      name: 'titles the tab after that translation too',
      fn: async function titlesTheTab(): Promise<void> {
        expect(
          namePage({
            name: 'about',
            posts: [ENGLISH_POST, CATALAN_POST,],
            canonicalUrl: 'https://aquati.cat/about',
          },),
        ).toContain(`<title>${ENGLISH_POST.data.title} | Aquaticat</title>`,);
      },
    },),
    it({
      name: 'gives each listed title its own language, since the list mixes them',
      fn: async function marksEachListedTitle(): Promise<void> {
        /**
         Chooser page for the two fixtures.
         */
        const html = namePage({
          name: 'about',
          posts: [ENGLISH_POST, CATALAN_POST,],
          canonicalUrl: 'https://aquati.cat/about',
        },);

        expect(html,).toContain('<a href="/en/about" lang="en">About Aquaticat</a>',);
        expect(html,).toContain('<a href="/ca/about" lang="ca">Sobre Aquaticat</a>',);
      },
    },),
    it({
      name: 'keeps the post address as the page address, not the slug as a title',
      fn: async function keepsTheAddress(): Promise<void> {
        expect(
          namePage({
            name: 'about',
            posts: [ENGLISH_POST,],
            canonicalUrl: 'https://aquati.cat/about',
          },),
        ).toContain('rel="canonical" href="https://aquati.cat/about"',);
      },
    },),
  ],
},);
