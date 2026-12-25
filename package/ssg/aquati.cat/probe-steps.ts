/**
 Temporary probe of the site build's steps and of growth at larger sizes.
 */
import {
  cpSync,
  existsSync,
} from 'node:fs';
import {
  spawnSync,
} from 'node:child_process';
import {
  mkdir,
  mkdtemp,
  writeFile,
} from 'node:fs/promises';
import {
  basename,
  join,
} from 'node:path';

/**
 Package folder of the site build.
 */
const packageDir = join(process.cwd(), 'package/ssg/aquati.cat',);

/**
 Thread CPU milliseconds.
 */
function cpuMs(): number {
  const usage = process.threadCpuUsage();
  return (usage.user + usage.system) / 1_000;
}

/**
 Runs one synchronous case at two sizes and prints timings.
 */
function probeSync(
  label: string,
  sizes: readonly [number, number],
  grow: (size: number) => unknown,
  run: (input: unknown) => void,
): void {
  const results: number[] = [];
  for (const size of sizes) {
    const input = grow(size,);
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
): Promise<void> {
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

/**
 Times one command with bash's `time` keyword.
 */
function timeStep(label: string, command: string, args: readonly string[], env: NodeJS.ProcessEnv, cwd: string): void {
  const started = performance.now();
  const result = spawnSync(
    'bash',
    [
      '-c',
      'TIMEFORMAT="%R %U %S"; time "$@"',
      '_',
      command,
      ...args,
    ],
    {
      cwd,
      env,
      encoding: 'utf8',
      maxBuffer: 64 * 1024 * 1024,
    },
  );
  const wall = performance.now() - started;
  const errLines = result.stderr.trim().split('\n',);
  const timeLine = errLines.at(-1,) ?? '';
  console.log(`STEP ${label} status=${String(result.status,)} wall_ms=${wall.toFixed(0,)} bash_time="${timeLine}"`,);
  const outLines = result.stdout.trim().split('\n',).filter(Boolean,);
  if (outLines.length > 0)
    console.log(`STEP ${label} stdout_tail="${outLines.at(-1,)}"`,);
  const errOut = errLines.filter(function notTimeLine(line,) {
    return line !== timeLine;
  },);
  if (errOut.length > 0)
    console.log(`STEP ${label} stderr_tail="${errOut.at(-1,)}"`,);
  if (result.status !== 0)
    console.log(`STEP ${label} full_stderr="${errLines.join(' | ',)}"`,);
}

//region Step timings

/**
 Extra tools folder pagefind installs into.
 */
const toolsPrefix = '/root/mvm-probe-tools';
const pagefindCandidate = join(toolsPrefix, 'bin', 'pagefind',);
if (!existsSync(pagefindCandidate,)) {
  const installed = spawnSync(
    'npm',
    [
      'install',
      '--global',
      '--prefix',
      toolsPrefix,
      '--no-audit',
      '--no-fund',
      'pagefind@1.6.0',
    ],
    { encoding: 'utf8', },
  );
  console.log(`pagefind install status=${String(installed.status,)}`,);
  if (installed.status !== 0)
    console.log(`pagefind install stderr="${installed.stderr}"`,);
}
/**
 Fixture site folder holding the real article sources without LFS pointer images.
 */
const fixtureRoot = await mkdtemp('/root/probe-site-build-',);
await mkdir(join(fixtureRoot, 'src', 'content',), { recursive: true, },);
await mkdir(join(fixtureRoot, 'src', 'lib',), { recursive: true, },);
await mkdir(join(fixtureRoot, 'public',), { recursive: true, },);
await writeFile(join(fixtureRoot, 'src', 'lib', 'pipeline-placeholder.ts',), 'export {};\n', 'utf8',);
for (const target of ['favicon.ico', 'apple-touch-icon.png', 'icon-192.png', 'icon-512.png', 'icon-mask.png', 'manifest.webmanifest',]) {
  await writeFile(join(fixtureRoot, 'public', target,), '', 'utf8',);
}
cpSync(
  join(packageDir, 'src', 'content',),
  join(fixtureRoot, 'src', 'content',),
  {
    recursive: true,
    filter: function keepDirectoriesAndMdx(source,) {
      return source.endsWith('.mdx',) || !basename(source,).includes('.',);
    },
  },
);
const bundleEnv: NodeJS.ProcessEnv = {
  ...process.env,
  PATH: `${pagefindCandidate.slice(0, -'pagefind'.length,)}:/root/mvm-run-commit/repository/node_modules/.bin:${process.env.PATH ?? ''}`,
  MONOCHROMATIC_LOG_FILE: 'off',
};
const gitEnv: NodeJS.ProcessEnv = {
  ...process.env,
  GIT_CONFIG_GLOBAL: '/dev/null',
  GIT_CONFIG_NOSYSTEM: '1',
};
for (const gitArgs of [
  ['init', '--quiet', '--initial-branch=main', fixtureRoot,],
  ['-C', fixtureRoot, 'add', 'src', 'public',],
  ['-C', fixtureRoot, '-c', 'user.name=fixture', '-c', 'user.email=fixture@example.invalid', 'commit', '--quiet', '--message=probe fixture',],
] as const) {
  const done = spawnSync('/usr/bin/git', gitArgs, { encoding: 'utf8', env: gitEnv, },);
  if (done.status !== 0)
    console.log(`git fixture failed status=${String(done.status,)} stderr=${done.stderr}`,);
}
const siteEnv: NodeJS.ProcessEnv = {
  ...bundleEnv,
  PATH: `${pagefindCandidate.slice(0, -'pagefind'.length,)}:/usr/local/bin:/opt/mvm-dev-tools/bin:/usr/bin:/bin`,
  SITE_BUILD_FOLDER: 'dist',
};
timeStep('rolldown-client', 'rolldown', ['--configLoader', 'native', '--config', 'rolldown.client.config.ts',], bundleEnv, packageDir,);
timeStep('rolldown-node', 'rolldown', ['--configLoader', 'native', '--config', 'rolldown.node.config.ts',], bundleEnv, packageDir,);
timeStep('build-site', process.execPath, [join(packageDir, 'src', 'build.ts',),], siteEnv, fixtureRoot,);
timeStep('postprocess', process.execPath, [join(packageDir, 'src', 'build', 'postprocess.ts',),], siteEnv, fixtureRoot,);
timeStep('compress', process.execPath, [join(packageDir, 'src', 'build', 'compress.ts',),], siteEnv, fixtureRoot,);

//endregion Step timings

//region Growth at larger sizes

const { groupByTag, } = await import('./src/lib/content-group.ts');
const { renderMdx, } = await import('./src/lib/markdown.ts');
const rehypeHighlightModule = await import('./src/lib/rehype-highlight.ts');
const rehypeHighlight = rehypeHighlightModule.default;
const { generateLanguageRss, } = await import('./src/lib/rss.ts');
const { wordsOutsideCodeBlocks, textChangedWords, } = await import('./src/lib/git-dates-words.ts');

// 1. Number of articles: page writes
const { pageWritesOf, } = await import('./src/build/page-writes.ts');
for (const [base, doubled,] of [[200, 400,], [1_000, 2_000,],] as const) {
  probeSync(
    `pageWritesOf-${String(base)}`,
    [base, doubled,],
    function growPages(size,) {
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
    function runPages(input,) {
      const { posts, renderedContent, byLang, } = input as {
        readonly posts: readonly ReturnType<typeof makePost>[];
        readonly renderedContent: Map<string, string>;
        readonly byLang: Map<string, readonly ReturnType<typeof makePost>[]>;
      };
      pageWritesOf({
        posts,
        renderedContent,
        siteUrl: 'https://example.com',
        byLang,
        validLangs: ['en',],
      },);
    },
  );
}

// 1b. Number of articles with a distinct tag each: groupByTag
probeSync(
  'groupByTag-unique',
  [4_000, 8_000,],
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
probeSync(
  'groupByTag-shared',
  [8_000, 16_000,],
  function growSharedTags(size,) {
    return Array.from(
      { length: size, },
      function postAt(_value, index) {
        return makePost(index, ['design',],);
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
  [40_000, 80_000,],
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
probeSync(
  'wordsOutsideCodeBlocks',
  [400_000, 800_000,],
  function growWords(size,) {
    const unit = 'This is a line with some words in an article.\n';
    return unit.repeat(Math.ceil(size / unit.length,),).slice(0, size,);
  },
  function runWords(input,) {
    wordsOutsideCodeBlocks(input as string,);
  },
);

// 2c. Length of one article with one long token: wordsOutsideCodeBlocks
for (const [base, doubled,] of [[200_000, 400_000,], [500_000, 1_000_000,],] as const) {
  probeSync(
    `wordsOutsideCodeBlocks-one-token-${String(base)}`,
    [base, doubled,],
    function growToken(size,) {
      return 'a'.repeat(size,);
    },
    function runToken(input,) {
      wordsOutsideCodeBlocks(input as string,);
    },
  );
}

// 2d. Length of one article: textChangedWords
probeSync(
  'textChangedWords',
  [400_000, 800_000,],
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
probeSync(
  'rehypeHighlight-js',
  [40_000, 80_000,],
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
probeSync(
  'wordsOutsideCodeBlocks-code',
  [400_000, 800_000,],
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
probeSync(
  'generateLanguageRss',
  [2_000, 4_000,],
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

//endregion Growth at larger sizes

console.log('probe complete',);
