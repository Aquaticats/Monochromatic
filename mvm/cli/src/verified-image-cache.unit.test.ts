/**
 Checks cache decisions through the built download path.
 Every response comes from this test and every record lives in a disposable home.

 @module
 */

import { createHash, } from 'node:crypto';
import { mkdir, mkdtemp, readFile, rm, writeFile, } from 'node:fs/promises';
import { join, } from 'node:path';

import { describe, expect, it, } from '@monochromatic-dev/test-harness-core/ts';

import { assertMvmFoldersInsideHome, } from './fixture.mvm-folders-inside-home.ts';
import { scratchRoot, } from '@monochromatic-dev/test-harness-core/ts/scratch-root.ts';

//region A private cache shared by consecutive invocations

/** Import the application only once its cache belongs to this test. */
const home = await mkdtemp(join(scratchRoot(), 'mvm-verified-cache-',),);
process.env.HOME = home;
process.env.XDG_CACHE_HOME = join(home, 'cache',);

/** Only built code may exercise the publication and reuse paths. */
const mvm = await import('../dist/final/node/index.mjs');
assertMvmFoldersInsideHome({
  home,
  mvmFolders: mvm,
},);
const { downloadIfMissing, ensureWinFsp, } = mvm;

/** Keep receipts separate from the changing download names. */
const images = join(home, 'cache', 'mvm', 'images',);
await mkdir(images, { recursive: true, },);

/** Match the simulated publisher's digest and the cache's key for this input. */
function digest(text: string,): string {
  return createHash('sha256',).update(text,).digest('hex',);
}

/** Choose distinct paths per case and keep the same address across an update. */
function ubuntu(file: string,) {
  return {
    url: `https://images.invalid/current/${file}`,
    destPath: join(images, file,),
    tag: 'ubuntu',
    integrity: 'ubuntu-sha256sums',
    refresh: false,
  } as const;
}

/** The archive path changes with each bake and the build address stays fixed. */
function nightly(folder: string,) {
  return {
    url: 'https://builds.invalid/nightly.7z',
    destPath: join(home, folder, 'nightly.7z',),
    tag: 'nightly',
    integrity: 'reactos-nightly',
    refresh: false,
  } as const;
}

//endregion A private cache shared by consecutive invocations

await describe({
  name: 'verification of changing downloads',
  concurrency: 1,
  children: [
    it({
      name: 'matches the old Ubuntu image online and keeps both verified releases usable offline across a replacement',
      fn: async ctx => {
        const file = 'release.img';
        const request = ubuntu(file,);
        const initial = 'original bytes';
        const latest = 'publisher revision';
        await writeFile(request.destPath, initial,);
        const fetch = ctx.sinon.stub(globalThis, 'fetch',);
        fetch.onFirstCall().resolves(new Response(`${digest(initial,)} *${file}\n`,),);
        fetch.onSecondCall().resolves(new Response(`${digest(latest,)}  ${file}\n`,),);
        fetch.onThirdCall().resolves(new Response(latest,),);
        fetch.rejects(new Error('offline',),);
        await downloadIfMissing(request,);
        expect(fetch.calledOnceWithExactly('https://images.invalid/current/SHA256SUMS',),).toBe(true,);
        await downloadIfMissing({ ...request, refresh: true, },);
        expect(await readFile(request.destPath, 'utf8',),).toBe(latest,);
        expect(fetch.thirdCall.calledWithExactly(request.url,),).toBe(true,);
        await downloadIfMissing(request,);
        // Simulate the original cache entry surviving after the newer receipt reached disk.
        await writeFile(request.destPath, initial,);
        await downloadIfMissing(request,);
        expect(fetch.calledThrice,).toBe(true,);
        await writeFile(request.destPath, 'unchecked',);
        await expect(downloadIfMissing(request,),).rejects.toThrow('offline',);
        expect(await readFile(request.destPath, 'utf8',),).toBe('unchecked',);
      },
    },),
    it({
      name: 'refreshes malformed publisher evidence and checks the replacement body before publishing it',
      fn: async ctx => {
        const file = 'changed.img';
        const request = ubuntu(file,);
        const previous = 'previous image';
        const latest = 'newly published bytes';
        const sums = `${digest(latest,)} *${file}`;
        const folder = join(images, '.verification', request.integrity, digest(request.url,),);
        await mkdir(folder, { recursive: true, },);
        await writeFile(join(folder, digest(previous,),), 'incomplete',);
        await writeFile(request.destPath, previous,);
        const fetch = ctx.sinon.stub(globalThis, 'fetch',);
        fetch.withArgs('https://images.invalid/current/SHA256SUMS',).callsFake(async () => new Response(sums,),);
        const body = fetch.withArgs(request.url,);
        body.onFirstCall().resolves(new Response('different image',),);
        body.onSecondCall().resolves(new Response(latest,),);
        await expect(downloadIfMissing(request,),).rejects.toThrow('digest mismatch',);
        expect(await readFile(request.destPath, 'utf8',),).toBe(previous,);
        await downloadIfMissing(request,);
        expect(await readFile(request.destPath, 'utf8',),).toBe(latest,);
        expect(body.calledTwice,).toBe(true,);
      },
    },),
    it({
      name: 'refuses unrelated names, ambiguous entries and non-hexadecimal publisher data without requesting the image',
      fn: async ctx => {
        const file = 'wanted.img';
        const request = ubuntu(file,);
        const sha = digest('candidate',);
        const entry = `${sha} *${file}`;
        const fetch = ctx.sinon.stub(globalThis, 'fetch',);
        fetch.onFirstCall().resolves(new Response(`${sha} *other *${file}`,),);
        fetch.onSecondCall().resolves(new Response(`${entry}\n${entry}`,),);
        fetch.onThirdCall().resolves(new Response(`${'z'.repeat(sha.length,)}  ${file}`,),);
        await expect(downloadIfMissing(request,),).rejects.toThrow('Found 0',);
        await expect(downloadIfMissing(request,),).rejects.toThrow('Found 2',);
        await expect(downloadIfMissing(request,),).rejects.toThrow('invalid SHA-256',);
        expect(fetch.alwaysCalledWithExactly('https://images.invalid/current/SHA256SUMS',),).toBe(true,);
      },
    },),
    it({
      name: 'requires one WinFsp installer with its own name, HTTPS link and digest before caching it',
      fn: async ctx => {
        const name = 'winfsp-current.msi';
        const url = `https://github.com/winfsp/winfsp/releases/download/current/${name}`;
        const body = 'installer';
        const asset = { name, browser_download_url: url, digest: `sha256:${digest(body,)}`, };
        const fetch = ctx.sinon.stub(globalThis, 'fetch',);
        fetch.withArgs(url,).resolves(new Response(body,),);
        const api = fetch.withArgs('https://api.github.com/repos/winfsp/winfsp/releases/latest',);
        api.resolves(Response.json({ release: true, },),);
        await expect(ensureWinFsp(),).rejects.toThrow('No WinFsp asset list',);
        const invalid = [
          [{ ...asset, digest: null, },],
          [{ ...asset, browser_download_url: url.replace('https:', 'http:',), },],
          [{ ...asset, name: 'winfsp-different.msi', },],
          [asset, asset,],
        ];
        for (const [index, assets,] of invalid.entries())
          api.onCall(api.callCount + index,).resolves(Response.json({ assets, },),);
        await Promise.all(invalid.map(async function rejectAsset() {
          await expect(ensureWinFsp(),).rejects.toThrow('Expected one HTTPS WinFsp installer',);
        },),);
        expect(fetch.calledWith(url,),).toBe(false,);
        api.resolves(Response.json({ assets: [{ name: 'winfsp-tests.zip', }, asset,], },),);
        const path = await ensureWinFsp();
        expect(await readFile(path, 'utf8',),).toBe(body,);
        api.rejects(new Error('offline',),);
        expect(await ensureWinFsp(),).toBe(path,);
      },
    },),
    it({
      name: 'keeps the first ReactOS digest across bake folders and rejects a changed archive or damaged record',
      fn: async ctx => {
        const initial = nightly('initial',);
        const next = nightly('next',);
        const archive = 'nightly archive';
        const fetch = ctx.sinon.stub(globalThis, 'fetch',);
        fetch.onFirstCall().resolves(new Response(archive,),);
        fetch.onSecondCall().resolves(new Response('different bytes',),);
        fetch.onThirdCall().resolves(new Response(archive,),);
        await downloadIfMissing(initial,);
        const record = join(images, '.verification', initial.integrity, digest(initial.url,),);
        expect(await readFile(record, 'utf8',),).toBe(digest(archive,),);
        await expect(downloadIfMissing(next,),).rejects.toThrow('digest mismatch',);
        await expect(readFile(next.destPath,),).rejects.toThrow('ENOENT',);
        await downloadIfMissing(next,);
        expect(await readFile(next.destPath, 'utf8',),).toBe(archive,);
        await writeFile(record, 'damaged',);
        await expect(downloadIfMissing(initial,),).rejects.toThrow('invalid SHA-256',);
        expect(fetch.calledThrice,).toBe(true,);
      },
    },),
    it({
      name: 'concurrent first downloads of a nightly cannot publish two different archives for one build',
      fn: async ctx => {
        const left = { ...nightly('first-client',), url: 'https://builds.invalid/racing.7z', };
        const right = { ...left, destPath: nightly('second-client',).destPath, };
        const fetch = ctx.sinon.stub(globalThis, 'fetch',);
        fetch.onFirstCall().resolves(new Response('first response',),);
        fetch.onSecondCall().resolves(new Response('second response',),);
        const results = await Promise.allSettled([downloadIfMissing(left,), downloadIfMissing(right,),],);
        const successes = results.filter(result => result.status === 'fulfilled',);
        const failures = results.filter(result => result.status === 'rejected',);
        expect(successes,).toHaveLength(1,);
        expect(failures,).toHaveLength(1,);
        expect(String(failures[0]?.reason,),).toContain('digest mismatch',);
        const [winner,] = successes;
        if (winner === undefined)
          throw new Error('neither download was published',);
        const record = join(images, '.verification', left.integrity, digest(left.url,),);
        const winningBody = await readFile(winner.value, 'utf8',);
        expect(await readFile(record, 'utf8',),).toBe(digest(winningBody,),);
        const loser = winner.value === left.destPath ? right : left;
        await expect(readFile(loser.destPath,),).rejects.toThrow('ENOENT',);
      },
    },),
  ],
},);

await rm(home, { force: true, recursive: true, },);
