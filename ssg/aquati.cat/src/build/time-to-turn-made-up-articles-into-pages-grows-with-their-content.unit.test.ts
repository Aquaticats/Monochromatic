/**
 Time to turn made-up articles into the site's pages, load made-up article files, render one long article, highlight
 one long code block, and write feeds grows with the content the author chooses, not with its square.

 Every timing runs one shape at two sizes in turns on this thread's processor time and checks the ratio of the two,
 never an absolute time. Work in proportion to the input measures near 2 and work in proportion to its square near 4.
 Made-up article files live in a disposable fixture folder under the package's cache, never among the real content.

 @module
 */

import {
  mkdir,
  writeFile,
} from 'node:fs/promises';
import {
  join,
  relative,
  resolve,
} from 'node:path';

import {
  describe,
  expect,
  it,
} from '@monochromatic-dev/test-harness-core/ts';
import {
  expectLinearTimeGrowth,
  expectLinearTimeGrowthAsync,
  type TwoSizeMeasurement,
} from '@monochromatic-dev/test-harness-core-expect/ts';
import { usingTempDirectory, } from '@monochromatic-dev/test-harness-core/ts/scratch-root.ts';

import {
  generateLanguageRss,
  groupByTag,
  loadContent,
  pageWritesOf,
  rehypeHighlight,
  renderMdx,
  type Post,
} from '../../dist/final/node/index.mjs';

//region Bound

/**
 Time ratio per doubling that separates linear work from quadratic work. Linear work measures near 2 and quadratic
 work near 4. Measured on 2026-12-25 on a rented Google Cloud c3-highcpu-4 (4 vCPUs, 8 GiB, Node 26.15.1): page
 writes 1.94 at 200 to 400 articles and 2.01 at 1,000 to 2,000, tag grouping 2.00, article rendering 1.90, code
 highlighting 1.44, feed generation 1.77.
 */
const MAX_GROWTH_PER_DOUBLING = 3;

//endregion Bound

//region Fixtures

/**
 Package root, two levels above this test file's `src/build` folder.
 */
const PACKAGE_ROOT = resolve(import.meta.dirname, '../..',);

/**
 Ignored folder the loader fixtures are created under; `loadContent` globs relative to the package folder.
 */
const FIXTURE_ROOT = join(PACKAGE_ROOT, '.cache', 'test-fixtures',);

/**
 Frontmatter every made-up article file carries.
 */
const ARTICLE_FRONTMATTER = '---\ntitle: Made-up article\ndescription: A made-up article for a timing fixture.\ntags:\n  - design\n---\n';

/**
 Body of a short made-up article.
 */
const SHORT_ARTICLE_BODY = '# Made-up article\n\nA short body.\n';

/**
 Text one paragraph of a long made-up article repeats.
 */
const PARAGRAPH_UNIT = 'This is a paragraph with some words in an article.\n\n';

/**
 Text one line of a long made-up code block repeats.
 */
const CODE_UNIT = 'const value = { alpha: 1, beta: "two" }; // a comment\n';

/**
 Tag every timed feed entry carries.
 */
const FEED_TAG = 'design';

/**
 Builds one post fixture with the given index and tags.

 @param index - zero-based article index

 @param tags - tags the post carries

 @returns post fixture with fixed dates
 */
function makePost(index: number, tags: readonly string[],): Post {
  /**
   Fixed date shared by every fixture post.
   */
  const date = new Date('2025-01-01T00:00:00.000Z',);
  return {
    lang: 'en',
    name: `post-${String(index,)}`,
    data: {
      title: `Post ${String(index,)}`,
      description: `Description ${String(index,)}`,
      tags: [...tags,],
      published: date,
      publishedOffsetMinutes: 0,
      updated: date,
      updatedOffsetMinutes: 0,
    },
    body: '',
    filePath: `src/content/en/post-${String(index,)}.mdx`,
    contentHash: `hash-${String(index,)}`,
  };
}

/**
 Builds a made-up article body of a requested length.

 @param length - target length in characters

 @returns body text of at least that length
 */
function articleBodyOfLength(length: number,): string {
  return PARAGRAPH_UNIT.repeat(Math.ceil(length / PARAGRAPH_UNIT.length,),).slice(
    0,
    length,
  );
}

/**
 Builds a code block hast tree holding text of a requested length.

 @param code - code block text

 @returns hast root with one `<pre><code class="language-js">` block
 */
function codeBlockTree(code: string,): Parameters<ReturnType<typeof rehypeHighlight>>[0] {
  return {
    type: 'root',
    children: [{
      type: 'element',
      tagName: 'pre',
      properties: {},
      children: [{
        type: 'element',
        tagName: 'code',
        properties: { className: ['language-js',], },
        children: [{
          type: 'text',
          value: code,
        },],
      },],
    },],
  };
}

/**
 Prints what one shape measured, so a passing run shows how far the ratio stands from the bound.

 @param shape - what the shape is

 @param measurement - timings of its two sizes
 */
function printMeasurement({
  shape,
  measurement: {
    base,
    doubled,
    ratio,
  },
}: {
  readonly shape: string;
  readonly measurement: TwoSizeMeasurement;
},): void {
  console.log(
    `${shape}: size ${String(base.size,)} best ${base.bestMs.toFixed(1,)} ms (worst ${
      base.worstMs.toFixed(1,)
    }), size ${String(doubled.size,)} best ${doubled.bestMs.toFixed(1,)} ms (worst ${
      doubled.worstMs.toFixed(1,)
    }), ratio ${ratio.toFixed(2,)}`,
  );
}

//endregion Fixtures

//region Base sizes

/**
 Articles the smaller timed page set holds.
 */
const PAGE_ARTICLES_BASE = 100;

/**
 Articles the smaller timed tag grouping holds, each with its own tag.
 */
const TAG_ARTICLES_BASE = 10_000;

/**
 Articles the smaller timed loader fixture holds.
 */
const LOAD_ARTICLES_BASE = 200;

/**
 Characters the smaller timed article body holds.
 */
const ARTICLE_LENGTH_BASE = 20_000;

/**
 Characters the smaller timed code block holds.
 */
const CODE_LENGTH_BASE = 20_000;

/**
 Entries the smaller timed feed holds.
 */
const FEED_ENTRIES_BASE = 1_000;

//endregion Base sizes

await describe({
  name: '',
  concurrency: 1,
  children: [
    it({
      name: 'builds pages for many made-up articles in time that grows with their count',
      fn: async () => {
        /**
         Article sets already made, by count.
         */
        const sets = new Map<number, {
          readonly posts: readonly Post[];
          readonly renderedContent: ReadonlyMap<string, string>;
          readonly byLang: ReadonlyMap<'en', readonly Post[]>;
        }>();
        const measurement = expectLinearTimeGrowth({
          grow: (count,) => {
            /**
             Article set of this count, made on the first round that asks.
             */
            const made = sets.get(count,)
              ?? (function makeSet() {
                /**
                 Made-up articles of this size.
                 */
                const posts = Array.from(
                  { length: count, },
                  function postAt(_value, index) {
                    return makePost(index, ['design',],);
                  },
                );
                /**
                 Rendered bodies keyed by locale and slug.
                 */
                const renderedContent = new Map(posts.map(function entry(post,) {
                  return [`${post.lang}/${post.name}`, '<p>Body</p>',];
                },),);
                /**
                 Articles grouped by their one locale.
                 */
                const byLang = new Map([['en', posts,] as const,]);
                return { posts, renderedContent, byLang, };
              })();
            sets.set(count, made,);
            return made;
          },
          run: ({ posts, renderedContent, byLang, },) => {
            /**
             Pages the build prepares for these articles.
             */
            const writes = pageWritesOf({
              posts,
              renderedContent,
              siteUrl: 'https://aquati.cat',
              byLang,
              validLangs: ['en',],
            },);
            expect(writes.length,).toBeGreaterThan(posts.length,);
          },
          size: PAGE_ARTICLES_BASE,
          maxRatio: MAX_GROWTH_PER_DOUBLING,
        },);
        printMeasurement({
          shape: 'page writes',
          measurement,
        },);
      },
    },),
    it({
      name: 'groups many articles by tag in time that grows with their count',
      fn: async () => {
        /**
         Article sets already made, by count, each article carrying its own tag.
         */
        const sets = new Map<number, readonly Post[]>();
        const measurement = expectLinearTimeGrowth({
          grow: (count,) => {
            /**
             Articles of this count, made on the first round that asks.
             */
            const made = sets.get(count,)
              ?? Array.from(
                { length: count, },
                function postAt(_value, index) {
                  return makePost(index, [`tag-${String(index,)}`,],);
                },
              );
            sets.set(count, made,);
            return made;
          },
          run: (posts,) => {
            /**
             Tag buckets the build prepares for these articles.
             */
            const byTag = groupByTag(posts,);
            expect(Object.keys(byTag,).length,).toBe(posts.length,);
          },
          size: TAG_ARTICLES_BASE,
          maxRatio: MAX_GROWTH_PER_DOUBLING,
        },);
        printMeasurement({
          shape: 'tag grouping',
          measurement,
        },);
      },
    },),
    it({
      name: 'loads a folder of made-up articles in time that grows with their count',
      fn: async () => {
        await mkdir(FIXTURE_ROOT, { recursive: true, },);
        await using folder = await usingTempDirectory({
          parent: FIXTURE_ROOT,
          prefix: 'speed-of-made-up-articles-',
        },);
        /**
         Fixture folders already made, by article count.
         */
        const folders = new Map<number, string>();
        /**
         Makes the fixture folder for one article count on first ask.

         @param count - articles the folder holds

         @returns relative content folder path and its article count
         */
        async function fixtureFor(count: number,): Promise<{
          readonly count: number;
          readonly contentDir: string;
        }> {
          /**
           Content folder already made for this count, or absent.
           */
          const existing = folders.get(count,);
          if (existing !== undefined)
            return { count, contentDir: existing, };
          /**
           Content folder holding this many made-up articles.
           */
          const contentDir = join(folder.path, `articles-${String(count,)}`,);
          await mkdir(join(contentDir, 'en',), { recursive: true, },);
          await Promise.all(Array.from(
            { length: count, },
            async function writeArticle(_value, index) {
              await writeFile(
                join(contentDir, 'en', `post-${String(index,)}.mdx`,),
                `${ARTICLE_FRONTMATTER}${SHORT_ARTICLE_BODY}`,
                'utf8',
              );
            },
          ),);
          /**
           Content folder path relative to the package folder, as the loader's glob reads it.
           */
          const relativeDir = relative(PACKAGE_ROOT, contentDir,);
          folders.set(count, relativeDir,);
          return { count, contentDir: relativeDir, };
        }
        const measurement = await expectLinearTimeGrowthAsync({
          grow: fixtureFor,
          run: async ({ count, contentDir, },) => {
            /**
             Articles the loader read from the disposable fixture.
             */
            const posts = await loadContent(contentDir,);
            expect(posts,).toHaveLength(count,);
          },
          size: LOAD_ARTICLES_BASE,
          maxRatio: MAX_GROWTH_PER_DOUBLING,
        },);
        printMeasurement({
          shape: 'article loading',
          measurement,
        },);
      },
      timeout: 300_000,
    },),
    it({
      name: 'renders one long made-up article in time that grows with its length',
      fn: async () => {
        /**
         Article bodies already made, by length.
         */
        const bodies = new Map<number, string>();
        const measurement = await expectLinearTimeGrowthAsync({
          grow: (length,) => {
            /**
             Body of this length, made on the first round that asks.
             */
            const body = bodies.get(length,)
              ?? articleBodyOfLength(length,);
            bodies.set(length, body,);
            return body;
          },
          run: async (body,) => {
            /**
             Rendered HTML of the made-up article.
             */
            const html = await renderMdx({
              body,
              lang: 'en',
            },);
            expect(html.length,).toBeGreaterThan(body.length,);
          },
          size: ARTICLE_LENGTH_BASE,
          maxRatio: MAX_GROWTH_PER_DOUBLING,
        },);
        printMeasurement({
          shape: 'article rendering',
          measurement,
        },);
      },
      timeout: 300_000,
    },),
    it({
      name: 'highlights one long code block in time that grows with its length',
      fn: async () => {
        /**
         Code trees already made, by code length.
         */
        const trees = new Map<number, ReturnType<typeof codeBlockTree>>();
        const measurement = expectLinearTimeGrowth({
          grow: (length,) => {
            /**
             Code tree of this length, made on the first round that asks.
             */
            const tree = trees.get(length,)
              ?? (function makeTree() {
                /**
                 Code repeated to at least this length.
                 */
                const code = CODE_UNIT.repeat(Math.ceil(length / CODE_UNIT.length,),).slice(
                  0,
                  length,
                );
                return codeBlockTree(code,);
              })();
            trees.set(length, tree,);
            return tree;
          },
          run: (tree,) => {
            rehypeHighlight()(tree,);
            /**
             Code element the transformer annotated.
             */
            const [pre,] = tree.children;
            const [codeElement,] = pre?.type === 'element'
              ? pre.children
              : [];
            expect(
              codeElement?.type === 'element'
                ? Object.keys(codeElement.properties,)
                : [],
            ).toContain('data-hl-keyword',);
          },
          size: CODE_LENGTH_BASE,
          maxRatio: MAX_GROWTH_PER_DOUBLING,
        },);
        printMeasurement({
          shape: 'code highlighting',
          measurement,
        },);
      },
    },),
    it({
      name: 'writes feeds of many entries in time that grows with their count',
      fn: async () => {
        /**
         Post sets already made, by entry count.
         */
        const sets = new Map<number, readonly Post[]>();
        const measurement = expectLinearTimeGrowth({
          grow: (count,) => {
            /**
             Feed entries of this count, made on the first round that asks.
             */
            const made = sets.get(count,)
              ?? Array.from(
                { length: count, },
                function postAt(_value, index) {
                  return makePost(index, [FEED_TAG,],);
                },
              );
            sets.set(count, made,);
            return made;
          },
          run: (posts,) => {
            /**
             RSS XML generated for these entries.
             */
            const xml = generateLanguageRss({
              lang: 'en',
              posts,
              siteUrl: 'https://aquati.cat',
            },);
            expect(xml.split('<item>',).length - 1,).toBe(posts.length,);
          },
          size: FEED_ENTRIES_BASE,
          maxRatio: MAX_GROWTH_PER_DOUBLING,
        },);
        printMeasurement({
          shape: 'feed entries',
          measurement,
        },);
      },
    },),
  ],
},);
