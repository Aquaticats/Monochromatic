/**
 Tests for full post page date rendering and metadata.
 
 @module
 */

import {
  describe,
  expect,
  it,
} from '@monochromatic-dev/test-harness-core/ts';

import {
  postPage,
  type Post,
} from '../../dist/final/node/index.mjs';

/**
 Git-derived publication date used by the post fixture.
 */
const PUBLISHED_DATE = new Date('2026-04-16T10:01:43.000Z',);

/**
 Git-derived modification date used by the post fixture.
 */
const UPDATED_DATE = new Date('2026-05-14T08:31:54.000Z',);

/**
 Minimal post fixture covering full post rendering.
 */
const FIXTURE_POST: Post = {
  lang: 'en',
  name: 'about',
  data: {
    title: 'About Aquaticat',
    description: 'UI/UX designer and developer bridging design and engineering.',
    tags: ['portfolio',],
    published: PUBLISHED_DATE,
    publishedOffsetMinutes: 0,
    updated: UPDATED_DATE,
    updatedOffsetMinutes: 0,
  },
  body: '# About',
  filePath: 'src/content/en/about.mdx',
  contentHash: 'fixture-content-hash',
};

await describe({
  name: postPage.name,
  children: [
    //region Missing-translation fallback

    it({
      name: 'offers the languages the post exists in as a whole sentence and one title each',
      fn: async function offersTheLanguagesThePostExistsIn(): Promise<void> {
        /**
         Fallback page the build writes for a post with no Chinese translation.
         */
        const html = postPage({
          lang: 'zh',
          name: 'about',
          canonicalUrl: 'https://aquati.cat/zh/about',
          availableInLangs: ['en', 'ca',],
          translations: [
            { lang: 'en', title: 'About Aquaticat', },
            { lang: 'ca', title: 'Sobre Aquaticat', },
          ],
        },);

        expect(html,).toContain('这篇文章有以下语言的版本，请选择一种阅读：',);
        expect(html,).toContain('<a href="/en/about" lang="en">About Aquaticat</a>',);
        expect(html,).toContain('<a href="/ca/about" lang="ca">Sobre Aquaticat</a>',);
      },
    },),
    it({
      name: 'links no raw slug as a language title',
      fn: async function linksNoRawSlug(): Promise<void> {
        /**
         Fallback page for the same post.
         */
        const html = postPage({
          lang: 'zh',
          name: 'about',
          canonicalUrl: 'https://aquati.cat/zh/about',
          availableInLangs: ['en', 'ca',],
          translations: [{ lang: 'en', title: 'About Aquaticat', },],
        },);

        expect(html,).not.toContain('>about</a>',);
      },
    },),
    it({
      name: 'keeps the missing-translation heading',
      fn: async function keepsTheHeading(): Promise<void> {
        expect(
          postPage({
            lang: 'zh',
            name: 'about',
            canonicalUrl: 'https://aquati.cat/zh/about',
            availableInLangs: ['en',],
            translations: [{ lang: 'en', title: 'About Aquaticat', },],
          },),
        ).toContain('<h1>无该语言的页面</h1>',);
      },
    },),

    //endregion Missing-translation fallback

    it({
      name: 'renders git-derived dates on full post pages',
      fn: async function rendersGitDerivedDates(): Promise<void> {
        /**
         Complete post page rendered from the fixture post.
         */
        const html = postPage({
          post: FIXTURE_POST,
          lang: 'en',
          name: 'about',
          renderedHtml: '<p>Rendered post body.</p>',
          canonicalUrl: 'https://aquati.cat/en/about',
          availableInLangs: ['en',],
        },);

        expect(html,).toContain('Published: <time datetime="2026-04-16T10:01:43.000Z"',);
        expect(html,).toContain('Updated: <time datetime="2026-05-14T08:31:54.000Z"',);
      },
    },),
    it({
      name: 'emits Open Graph article dates from git-derived dates',
      fn: async function emitsOpenGraphArticleDates(): Promise<void> {
        /**
         Complete post page rendered from the fixture post.
         */
        const html = postPage({
          post: FIXTURE_POST,
          lang: 'en',
          name: 'about',
          renderedHtml: '<p>Rendered post body.</p>',
          canonicalUrl: 'https://aquati.cat/en/about',
          availableInLangs: ['en',],
        },);

        expect(html,).toContain('property="og:type" content="article"',);
        expect(html,).toContain(
          'property="article:published_time" content="2026-04-16T10:01:43.000Z"',
        );
        expect(html,).toContain(
          'property="article:modified_time" content="2026-05-14T08:31:54.000Z"',
        );
      },
    },),
  ],
},);
