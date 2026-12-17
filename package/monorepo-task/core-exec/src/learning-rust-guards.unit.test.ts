/**
 Holds the Rust learning companion's curated links and HTML head metadata to its own notes.

 `RESOURCES.md` links into this monorepo must resolve to committed directories, and every page under the workspace
 declares `<meta name="color-scheme" content="light dark">` as `NOTES.md` requires so browser-default link colours
 follow the active theme.

 @module
 */

import {
  existsSync,
} from 'node:fs';
import {
  glob,
  readFile,
} from 'node:fs/promises';
import {
  dirname,
  join,
  resolve,
} from 'node:path';
import { fileURLToPath, } from 'node:url';

import {
  describe,
  expect,
  it,
} from '@monochromatic-dev/test-harness-core/ts';

//region Helpers

/**
 Absolute path of the worktree root; this file sits four folders below it.
 */
const repositoryRoot = fileURLToPath(new URL('../../../../', import.meta.url,),);

/**
 Learning workspace directory relative to the repository root.
 */
const learningDirectory = join(repositoryRoot, 'package/learning/rust',);

/**
 Unresolved relative Markdown links in one document.
 */
function deadLinks(markdown: string, baseDirectory: string,): readonly string[] {
  const dead: string[] = [];
  for (const match of markdown.matchAll(/\[[^\]]*\]\(([^)\s]+)(?:\s+"[^"]*")?\)/gu,)) {
    const target = match[1] as string;
    if (/^[a-z][a-z0-9+.-]*:/iu.test(target,) || target.startsWith('#',)) {
      continue;
    }
    const pathOnly = target.split('#',)[0] as string;
    if (!existsSync(resolve(baseDirectory, pathOnly,),)) {
      dead.push(target,);
    }
  }
  return dead;
}

//endregion Helpers

//region Checks

await describe({
  name: '',
  children: [
    describe({
      name: 'learning rust resources',
      children: [
        it({
          name: 'resolves every relative link in RESOURCES.md',
          fn: async function check(): Promise<void> {
            const path = join(learningDirectory, 'RESOURCES.md',);
            const markdown = await readFile(path, 'utf8',);
            const probe = deadLinks('[missing](../missing-file.md)', dirname(path,),);
            expect(probe,).toStrictEqual(['../missing-file.md',],);
            expect(deadLinks(markdown, dirname(path,),),).toStrictEqual([],);
          },
        },),
      ],
    },),
    describe({
      name: 'learning rust html pages',
      children: [
        it({
          name: 'declares the color-scheme meta in every page',
          fn: async function check(): Promise<void> {
            const pages: string[] = [];
            for await (const page of glob('**/*.html', { cwd: learningDirectory, },)) {
              pages.push(page,);
            }
            expect(pages.length,).toBeGreaterThan(0,);
            const missing: string[] = [];
            for (const page of pages.sort()) {
              const html = await readFile(join(learningDirectory, page,), 'utf8',);
              if (!html.includes('<meta name="color-scheme" content="light dark">',)) {
                missing.push(page,);
              }
            }
            expect(missing,).toStrictEqual([],);
          },
        },),
      ],
    },),
  ],
},);

//endregion Checks
