/**
 Tests for `weighPage`: the CSS graph an inline `<style>` block reaches through
 `@import`, and the base directory a document's `<base href>` gives its
 relative references.
 
 @module
 */

import {
  mkdir,
  mkdtemp,
  rm,
  writeFile,
} from 'node:fs/promises';
import {
  dirname,
  join,
} from 'node:path';

import { scratchRoot, } from '@monochromatic-dev/test-harness-core/ts/scratch-root.ts';
import {
  describe,
  expect,
  it,
} from '@monochromatic-dev/test-harness-core/ts';

import { weighPage, } from '../dist/final/node/collect.mjs';

/**
 Creates a throwaway dist directory holding the given files and removes it when
 the returned scope disposes.
 
 @param files - repository-relative paths and their file bodies
 
 @returns disposable dist root
 */
async function makeDist(
  files: Readonly<Record<string, string>>,
): Promise<AsyncDisposable & { readonly root: string; }> {
  /**
   Fresh directory under the test scratch root.
   */
  const root = await mkdtemp(join(scratchRoot(), 'page-weight-collect-',),);
  await Promise.all(
    Object.entries(files,)
      .map(async function writeEntry([relativePath, body,]: readonly [string, string,]): Promise<void> {
        /**
         Absolute path of the file to write.
         */
        const absolutePath = join(root, relativePath,);
        await mkdir(dirname(absolutePath,), { recursive: true, },);
        await writeFile(absolutePath, body,);
      },),
  );
  return {
    root,
    [Symbol.asyncDispose]: async function removeRoot(): Promise<void> {
      await rm(root, { recursive: true, force: true, },);
    },
  };
}

/**
 Expected byte sum of the given file bodies.
 
 @param bodies - file bodies to add up
 
 @returns total UTF-8 byte length of every body
 */
function byteLengths(bodies: readonly string[]): number {
  return bodies.reduce(function addLength(sum: number, body: string,): number {
    return sum + Buffer.byteLength(body,);
  }, 0,);
}

await describe({
  name: '',
  concurrency: 1,
  children: [
    describe({
      name: weighPage.name,
      children: [
        it({
          name: 'follows an @import chain found in an inline style block',
          fn: async ctx => {
            ctx.sinon.stub(console, 'warn',);
            const files = {
              'index.html': '<style>@import "/styles/imported.css";</style>',
              'styles/imported.css': 'body { background: url("/images/bg.png"); }',
              'images/bg.png': 'BACKGROUND-IMAGE-BYTES-0123456789',
            };
            await using dist = await makeDist(files,);
            const weight = await weighPage({
              htmlPath: join(dist.root, 'index.html',),
              root: dist.root,
            },);
            expect(weight.resourceCount,).toBe(3,);
            expect(weight.missing,).toEqual([],);
            expect(weight.totalBytes,).toBe(byteLengths([
              files['index.html'],
              files['styles/imported.css'],
              files['images/bg.png'],
            ],),);
          },
        },),

        it({
          name: 'resolves relative references against a root-absolute base href',
          fn: async ctx => {
            ctx.sinon.stub(console, 'warn',);
            const files = {
              'pages/index.html': '<base href="/assets/"><img src="logo.png">',
              'pages/logo.png': 'WRONG-PLACE',
              'assets/logo.png': 'RIGHT-PLACE-WITH-A-LONGER-BODY',
            };
            await using dist = await makeDist(files,);
            const weight = await weighPage({
              htmlPath: join(dist.root, 'pages/index.html',),
              root: dist.root,
            },);
            expect(weight.resourceCount,).toBe(2,);
            expect(weight.missing,).toEqual([],);
            expect(weight.totalBytes,).toBe(byteLengths([
              files['pages/index.html'],
              files['assets/logo.png'],
            ],),);
          },
        },),

        it({
          name: 'resolves relative references against a relative base href',
          fn: async ctx => {
            ctx.sinon.stub(console, 'warn',);
            const files = {
              'pages/index.html': '<base href="../assets/"><img src="logo.png">',
              'pages/logo.png': 'WRONG-PLACE',
              'assets/logo.png': 'RIGHT-PLACE-WITH-A-LONGER-BODY',
            };
            await using dist = await makeDist(files,);
            const weight = await weighPage({
              htmlPath: join(dist.root, 'pages/index.html',),
              root: dist.root,
            },);
            expect(weight.totalBytes,).toBe(byteLengths([
              files['pages/index.html'],
              files['assets/logo.png'],
            ],),);
          },
        },),

        it({
          name: 'applies a base href to inline style references',
          fn: async ctx => {
            ctx.sinon.stub(console, 'warn',);
            const files = {
              'pages/index.html': '<base href="/assets/"><style>body { background: url("bg.png"); }</style>',
              'pages/bg.png': 'WRONG-PLACE',
              'assets/bg.png': 'RIGHT-PLACE-WITH-A-LONGER-BODY',
            };
            await using dist = await makeDist(files,);
            const weight = await weighPage({
              htmlPath: join(dist.root, 'pages/index.html',),
              root: dist.root,
            },);
            expect(weight.totalBytes,).toBe(byteLengths([
              files['pages/index.html'],
              files['assets/bg.png'],
            ],),);
          },
        },),

        it({
          name: 'drops relative references when the base href is an external origin',
          fn: async ctx => {
            ctx.sinon.stub(console, 'warn',);
            const files = {
              'index.html': '<base href="https://cdn.example.com/"><img src="logo.png"><link rel="stylesheet" href="/style.css">',
              'logo.png': 'LOCAL-LOGO',
              'style.css': 'body { background: url(/bg.png); }',
              'bg.png': 'LOCAL-BACKGROUND',
            };
            await using dist = await makeDist(files,);
            const weight = await weighPage({
              htmlPath: join(dist.root, 'index.html',),
              root: dist.root,
            },);
            expect(weight.resourceCount,).toBe(3,);
            expect(weight.missing,).toEqual([],);
            expect(weight.totalBytes,).toBe(byteLengths([
              files['index.html'],
              files['style.css'],
              files['bg.png'],
            ],),);
          },
        },),

        it({
          name: 'ignores a base href query string and fragment',
          fn: async ctx => {
            ctx.sinon.stub(console, 'warn',);
            const files = {
              'pages/index.html': '<base href="/assets/?v=1#top"><img src="logo.png">',
              'assets/logo.png': 'RIGHT-PLACE-WITH-A-LONGER-BODY',
            };
            await using dist = await makeDist(files,);
            const weight = await weighPage({
              htmlPath: join(dist.root, 'pages/index.html',),
              root: dist.root,
            },);
            expect(weight.missing,).toEqual([],);
            expect(weight.totalBytes,).toBe(byteLengths([
              files['pages/index.html'],
              files['assets/logo.png'],
            ],),);
          },
        },),

        it({
          name: 'treats a base href without a trailing slash as a file path',
          fn: async ctx => {
            ctx.sinon.stub(console, 'warn',);
            const files = {
              'pages/index.html': '<base href="/assets"><img src="logo.png">',
              'logo.png': 'ROOT-LEVEL-LOGO',
            };
            await using dist = await makeDist(files,);
            const weight = await weighPage({
              htmlPath: join(dist.root, 'pages/index.html',),
              root: dist.root,
            },);
            expect(weight.missing,).toEqual([],);
            expect(weight.totalBytes,).toBe(byteLengths([
              files['pages/index.html'],
              files['logo.png'],
            ],),);
          },
        },),

        it({
          name: 'treats a fragment-only base href as the page itself',
          fn: async ctx => {
            ctx.sinon.stub(console, 'warn',);
            const files = {
              'pages/index.html': '<base href="#top"><img src="logo.png">',
              'pages/logo.png': 'NEXT-TO-THE-PAGE',
            };
            await using dist = await makeDist(files,);
            const weight = await weighPage({
              htmlPath: join(dist.root, 'pages/index.html',),
              root: dist.root,
            },);
            expect(weight.missing,).toEqual([],);
            expect(weight.totalBytes,).toBe(byteLengths([
              files['pages/index.html'],
              files['pages/logo.png'],
            ],),);
          },
        },),

        it({
          name: 'leaves a root-absolute reference at the dist root under a base href',
          fn: async ctx => {
            ctx.sinon.stub(console, 'warn',);
            const files = {
              'pages/index.html': '<base href="/assets/"><img src="/root.png">',
              'root.png': 'ROOT-IMAGE',
            };
            await using dist = await makeDist(files,);
            const weight = await weighPage({
              htmlPath: join(dist.root, 'pages/index.html',),
              root: dist.root,
            },);
            expect(weight.totalBytes,).toBe(byteLengths([
              files['pages/index.html'],
              files['root.png'],
            ],),);
          },
        },),

        it({
          name: 'does not count a navigation link as a page asset',
          fn: async ctx => {
            ctx.sinon.stub(console, 'warn',);
            const files = {
              'index.html': '<link rel="canonical" href="/other.html"><img src="/logo.png">',
              'other.html': '<html><body>another page</body></html>',
              'logo.png': 'LOGO',
            };
            await using dist = await makeDist(files,);
            const weight = await weighPage({
              htmlPath: join(dist.root, 'index.html',),
              root: dist.root,
            },);
            expect(weight.resourceCount,).toBe(2,);
            expect(weight.missing,).toEqual([],);
            expect(weight.totalBytes,).toBe(byteLengths([
              files['index.html'],
              files['logo.png'],
            ],),);
          },
        },),

        it({
          name: 'counts a dot-dot-prefixed file directly under the root',
          fn: async ctx => {
            ctx.sinon.stub(console, 'warn',);
            const files = {
              'index.html': '<img src="/..logo.png">',
              '..logo.png': 'DOT-DOT-LOGO',
            };
            await using dist = await makeDist(files,);
            const weight = await weighPage({
              htmlPath: join(dist.root, 'index.html',),
              root: dist.root,
            },);
            expect(weight.resourceCount,).toBe(2,);
            expect(weight.missing,).toEqual([],);
            expect(weight.totalBytes,).toBe(byteLengths([
              files['index.html'],
              files['..logo.png'],
            ],),);
          },
        },),

        it({
          name: 'counts a video element own src attribute',
          fn: async ctx => {
            ctx.sinon.stub(console, 'warn',);
            const files = {
              'index.html': '<video src="/clip.mp4"></video>',
              'clip.mp4': 'CLIP-BYTES',
            };
            await using dist = await makeDist(files,);
            const weight = await weighPage({
              htmlPath: join(dist.root, 'index.html',),
              root: dist.root,
            },);
            expect(weight.totalBytes,).toBe(byteLengths([
              files['index.html'],
              files['clip.mp4'],
            ],),);
          },
        },),

        it({
          name: 'weighs the first playable source of a codec-fallback video',
          fn: async ctx => {
            ctx.sinon.stub(console, 'warn',);
            const files = {
              'index.html': '<video><source type="video/avi" src="/a.avi"><source type="video/webm" src="/b.webm"></video>',
              'a.avi': 'AVI-BYTES',
              'b.webm': 'WEBM-BYTES-WITH-A-LONGER-BODY',
            };
            await using dist = await makeDist(files,);
            const weight = await weighPage({
              htmlPath: join(dist.root, 'index.html',),
              root: dist.root,
            },);
            expect(weight.totalBytes,).toBe(byteLengths([
              files['index.html'],
              files['b.webm'],
            ],),);
          },
        },),
      ],
    },),
  ],
},);
