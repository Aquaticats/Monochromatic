/**
 Temporary probe of growth for the aquati.cat site build steps.
 */
import {
  mkdir,
  mkdtemp,
} from 'node:fs/promises';
import { join, } from 'node:path';

/**
 Thread CPU milliseconds.
 */
function cpuMs(): number {
  const usage = process.threadCpuUsage();
  return (usage.user + usage.system) / 1_000;
}

/**
 Milliseconds on the wall clock.
 */
function nowMs(): number {
  return performance.now();
}

/**
 Runs one synchronous case at two sizes and prints timings.
 */
async function probeSync(
  label: string,
  sizes: readonly [number, number],
  grow: (size: number) => unknown,
  run: (input: unknown) => void,
) {
  const results: number[] = [];
  for (const size of sizes) {
    const input = grow(size,);
    // warm
    run(input,);
    let best = Number.POSITIVE_INFINITY;
    for (let round = 0; round < 3; round += 1) {
      const start = cpuMs();
      run(input,);
      const elapsed = cpuMs() - start;
      if (elapsed < best) best = elapsed;
    }
    results.push(best,);
    console.log(`${label} size=${String(size,)} ms=${best.toFixed(1,)}`,);
  }
  console.log(`${label} ratio=${(results[1]! / results[0]!).toFixed(2,)}`,);
}

/**
 Runs one asynchronous case at two sizes and prints timings.
 */
async function probeAsync(
  label: string,
  sizes: readonly [number, number],
  grow: (size: number) => unknown,
  run: (input: unknown) => Promise<unknown>,
) {
  const results: number[] = [];
  for (const size of sizes) {
    const input = grow(size,);
    await run(input,);
    let best = Number.POSITIVE_INFINITY;
    for (let round = 0; round < 3; round += 1) {
      const start = cpuMs();
      await run(input,);
      const elapsed = cpuMs() - start;
      if (elapsed < best) best = elapsed;
    }
    results.push(best,);
    console.log(`${label} size=${String(size,)} ms=${best.toFixed(1,)}`,);
  }
  console.log(`${label} ratio=${(results[1]! / results[0]!).toFixed(2,)}`,);
}

/**
 A post fixture with a name and tags.
 */
function makePost(index: number, tags: readonly string[]) {
  const date = new Date('2025-01-01T00:00:00.000Z',);
  return {
    lang: 'en' as const,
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
 Builds a hast tree with one code block.
 */
function codeTree(language: string, code: string) {
  return {
    type: 'root' as const,
    children: [{
      type: 'element' as const,
      tagName: 'pre',
      properties: {},
      children: [{
        type: 'element' as const,
        tagName: 'code',
        properties: { className: [`language-${language}`,], },
        children: [{
          type: 'text' as const,
          value: code,
        },],
      },],
    },],
  };
}

const { groupByTag, } = await import('./src/lib/content-group.ts');
const { renderMdx, } = await import('./src/lib/markdown.ts');
const rehypeHighlightModule = await import('./src/lib/rehype-highlight.ts');
const rehypeHighlight = rehypeHighlightModule.default;
const { generateLanguageRss, } = await import('./src/lib/rss.ts');
const { wordsOutsideCodeBlocks, textChangedWords, } = await import('./src/lib/git-dates-words.ts');
const { parseFrontmatter, } = await import('./src/lib/frontmatter.ts');

await mkdir(join(process.cwd(), '.cache',), { recursive: true, },);
const outputRoot = await mkdtemp(join(process.cwd(), '.cache', 'probe-pages-',),);
process.env.SITE_BUILD_FOLDER = outputRoot;
const { generatePages, } = await import('./src/build/pages.ts');

// 1. Number of articles: generatePages
await probeAsync(
  'generatePages',
  [200, 400,],
  function grow(size,) {
    const posts = Array.from(
      { length: size, },
      function postAt(_value, index) {
        return makePost(index, ['design',],);
      },
    );
    const renderedContent = new Map(posts.map(function entry(post,) {
      return [`${post.lang}/${post.name}`, '<p>Body</p>',];
    },),);
    const byLang = new Map([['en', posts,],]);
    return { posts, renderedContent, byLang, };
  },
  async function run(input,) {
    const { posts, renderedContent, byLang, } = input as {
      readonly posts: readonly ReturnType<typeof makePost>[];
      readonly renderedContent: Map<string, string>;
      readonly byLang: Map<string, readonly ReturnType<typeof makePost>[]>;
    };
    await generatePages({
      posts,
      renderedContent,
      siteUrl: 'https://example.com',
      byLang,
      validLangs: ['en',],
      l: {
        info() {},
        warn() {},
        error() {},
      } as never,
    },);
  },
);

// 1b. Number of articles with a distinct tag each: groupByTag
await probeSync(
  'groupByTag-unique',
  [1_000, 2_000,],
  function growUniqueTags(size,) {
    return Array.from(
      { length: size, },
      function postAt(_value, index) {
        return makePost(index, [`tag-${String(index,)}`,],);
      },
    );
  },
  function runUniqueTags(input,) {
    groupByTag(input as ReturnType<typeof makePost>[],);
  },
);

// 1c. Number of articles with a shared tag: groupByTag
await probeSync(
  'groupByTag-shared',
  [1_000, 2_000,],
  function growSharedTags(size,) {
    return Array.from(
      { length: size, },
      function postAt(_value, index) {
        return makePost(index, ['shared',],);
      },
    );
  },
  function runSharedTags(input,) {
    groupByTag(input as ReturnType<typeof makePost>[],);
  },
);

// 2. Length of one article: renderMdx
await probeAsync(
  'renderMdx',
  [20_000, 40_000,],
  function growBody(size,) {
    const paragraph = 'This is a paragraph with some words in an article. ';
    const unit = `${paragraph}\n\n`;
    return unit.repeat(Math.ceil(size / unit.length,),).slice(0, size,);
  },
  async function runBody(input,) {
    return await renderMdx({ body: input as string, lang: 'en', },);
  },
);

// 2b. Length of one article: wordsOutsideCodeBlocks
await probeSync(
  'wordsOutsideCodeBlocks',
  [200_000, 400_000,],
  function growWords(size,) {
    const unit = 'This is a line with some words in an article.\n';
    return unit.repeat(Math.ceil(size / unit.length,),).slice(0, size,);
  },
  function runWords(input,) {
    wordsOutsideCodeBlocks(input as string,);
  },
);

// 2c. Length of one article with one long token: wordsOutsideCodeBlocks
await probeSync(
  'wordsOutsideCodeBlocks-one-token',
  [100_000, 200_000,],
  function growToken(size,) {
    return 'a'.repeat(size,);
  },
  function runToken(input,) {
    wordsOutsideCodeBlocks(input as string,);
  },
);

// 2d. Length of one article: textChangedWords
await probeSync(
  'textChangedWords',
  [200_000, 400_000,],
  function growChanged(size,) {
    const unit = 'This is a line with some words in an article.\n';
    const text = unit.repeat(Math.ceil(size / unit.length,),).slice(0, size,);
    return { before: text, after: `${text}extra`, };
  },
  function runChanged(input,) {
    const { before, after, } = input as { readonly before: string; readonly after: string; };
    textChangedWords({ before, after, },);
  },
);

// 3. Length of one code block: rehypeHighlight
await probeSync(
  'rehypeHighlight-js',
  [20_000, 40_000,],
  function growCode(size,) {
    const unit = 'const value = { alpha: 1, beta: "two" }; // a comment\n';
    const code = unit.repeat(Math.ceil(size / unit.length,),).slice(0, size,);
    return codeTree('js', code,);
  },
  function runCode(input,) {
    rehypeHighlight()(input as never,);
  },
);

// 3b. Length of one code block in prose: wordsOutsideCodeBlocks
await probeSync(
  'wordsOutsideCodeBlocks-code',
  [200_000, 400_000,],
  function growProseCode(size,) {
    const unit = 'const value = 1;\n';
    const code = unit.repeat(Math.ceil(size / unit.length,),).slice(0, size,);
    return `Before\n\n\`\`\`js\n${code}\`\`\`\n\nAfter\n`;
  },
  function runProseCode(input,) {
    wordsOutsideCodeBlocks(input as string,);
  },
);

// 4. Entries of the feeds: generateLanguageRss
await probeSync(
  'generateLanguageRss',
  [500, 1_000,],
  function growFeed(size,) {
    const posts = Array.from(
      { length: size, },
      function postAt(_value, index) {
        return makePost(index, ['design',],);
      },
    );
    return posts;
  },
  function runFeed(input,) {
    generateLanguageRss({
      lang: 'en',
      posts: input as ReturnType<typeof makePost>[],
      siteUrl: 'https://example.com',
    },);
  },
);

// 5. Frontmatter parse on long raw input
await probeSync(
  'parseFrontmatter-long-body',
  [200_000, 400_000,],
  function growRaw(size,) {
    const unit = 'This is a line with some words in an article.\n';
    const body = unit.repeat(Math.ceil(size / unit.length,),).slice(0, size,);
    return `---\ntitle: T\ndescription: D\ntags:\n  - one\n---\n${body}`;
  },
  function runRaw(input,) {
    parseFrontmatter(input as string,);
  },
);

console.log('probe complete',);
