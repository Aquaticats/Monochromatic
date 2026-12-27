/**
 Tests the daily-update step that moves Rust catalog Git branch revisions, against a local Git repository as server.

 @module
 */

import {
  describe,
  expect,
  it,
} from '@monochromatic-dev/test-harness-core/ts';
import { usingTempDirectory, } from '@monochromatic-dev/test-harness-core/ts/scratch-root.ts';
import { execFileSync, } from 'node:child_process';
import { mkdir, readFile, writeFile, } from 'node:fs/promises';
import { join, } from 'node:path';
import { pathToFileURL, } from 'node:url';

import {
  newestCommitOf,
  RUST_CATALOG_PATH,
  updateCatalogBranchRevisions,
} from '../dist/final/node/testing.mjs';

/**
 Runs Git in a folder, with a fixed author so a test commit needs no global Git configuration.

 @param args - Git arguments

 @param cwd - working folder

 @returns standard output, trimmed
 */
function git({
  args,
  cwd,
}: {
  readonly args: readonly string[];
  readonly cwd: string;
}): string {
  return execFileSync(
    'git',
    ['-c', 'user.email=test@example.invalid', '-c', 'user.name=Test', ...args,],
    { cwd, encoding: 'utf8', },
  ).trim();
}

/**
 Makes a local upstream repository with one commit on `main`.

 @param upstream - empty folder for the upstream repository

 @returns the first commit hash
 */
async function firstCommitIn(upstream: string,): Promise<string> {
  git({ args: ['init', '--initial-branch=main',], cwd: upstream, },);
  await writeFile(join(upstream, 'value.txt',), 'first',);
  git({ args: ['add', '--', 'value.txt',], cwd: upstream, },);
  git({ args: ['commit', '--quiet', '--message', 'first', '--', 'value.txt',], cwd: upstream, },);
  return git({ args: ['rev-parse', 'HEAD',], cwd: upstream, },);
}

/**
 Commits a new file value in the local upstream repository.

 @param upstream - upstream working folder

 @param value - file text

 @returns the new commit hash
 */
async function commitIn({
  upstream,
  value,
}: {
  readonly upstream: string;
  readonly value: string;
}): Promise<string> {
  await writeFile(join(upstream, 'value.txt',), value,);
  git({ args: ['add', '--', 'value.txt',], cwd: upstream, },);
  git({ args: ['commit', '--quiet', '--message', `value ${value}`, '--', 'value.txt',], cwd: upstream, },);
  return git({ args: ['rev-parse', 'HEAD',], cwd: upstream, },);
}

/**
 Writes a catalog naming three crates from one repository and branch.

 @param url - repository URL

 @param rev - revision in every entry

 @param branch - branch in every entry

 @returns catalog text
 */
function catalogWith({
  url,
  rev,
  branch,
}: {
  readonly url: string;
  readonly rev: string;
  readonly branch: string;
}): string {
  const entry = `{ git = "${url}", rev = "${rev}", branch = "${branch}" }`;
  return `[catalog]\nuniffi = ${entry}\nuniffi-bindgen-kotlin-jni = ${entry}\nuniffi-bindgen-kotlin-jni-runtime = ${entry}\n`;
}

await describe({
  name: updateCatalogBranchRevisions.name,
  children: [
    it({
      name: 'moves every entry of one repository and branch to the newest commit with one remote ask',
      fn: async () => {
        await using directory = await usingTempDirectory({ prefix: 'branch-revisions-', },);
        const upstream = join(directory.path, 'upstream',);
        const repository = join(directory.path, 'repository',);
        await Promise.all([
          mkdir(upstream, { recursive: true, },),
          mkdir(repository, { recursive: true, },),
        ],);
        const first = await firstCommitIn(upstream,);
        const url = pathToFileURL(upstream,).href;
        const catalogPath = join(repository, RUST_CATALOG_PATH,);
        await writeFile(catalogPath, catalogWith({ url, rev: first, branch: 'main', },),);
        const second = await commitIn({ upstream, value: 'second', },);
        /**
         Every remote ask this run made.
         */
        const asked: string[] = [];
        /**
         What the step logged.
         */
        const told: string[] = [];
        const changed = await updateCatalogBranchRevisions({
          repository,
          log: message => told.push(message,),
          lsRemote: async request => {
            asked.push(`${request.git} ${request.branch}`,);
            return await newestCommitOf(request,);
          },
        },);
        const text = await readFile(catalogPath, 'utf8',);
        expect(changed,).toBe(true,);
        expect(asked,).toEqual([`${url} main`,],);
        expect(text,).toContain(`rev = "${second}"`,);
        // oxlint-disable-next-line no-restricted-syntax/no-regex -- one fixed 40-hex commit hash counted in a catalog line, linear and bounded.
        expect(text.match(new RegExp(second, 'gu',),)?.length,).toBe(3,);
        expect(text,).toContain('branch = "main"',);
        expect(told,).toHaveLength(3,);
      },
    },),
    it({
      name: 'leaves a catalog alone when every entry already names the newest commit',
      fn: async () => {
        await using directory = await usingTempDirectory({ prefix: 'branch-revisions-', },);
        const upstream = join(directory.path, 'upstream',);
        const repository = join(directory.path, 'repository',);
        await Promise.all([
          mkdir(upstream, { recursive: true, },),
          mkdir(repository, { recursive: true, },),
        ],);
        const url = pathToFileURL(upstream,).href;
        const first = await firstCommitIn(upstream,);
        const catalogPath = join(repository, RUST_CATALOG_PATH,);
        const text = catalogWith({ url, rev: first, branch: 'main', },);
        await writeFile(catalogPath, text,);
        const told: string[] = [];
        const changed = await updateCatalogBranchRevisions({
          repository,
          log: message => told.push(message,),
        },);
        expect(changed,).toBe(false,);
        expect(await readFile(catalogPath, 'utf8',),).toBe(text,);
        expect(told,).toEqual([],);
      },
    },),
    it({
      name: 'keeps the entry and logs one line when the server gives no answer',
      fn: async () => {
        await using directory = await usingTempDirectory({ prefix: 'branch-revisions-', },);
        const upstream = join(directory.path, 'upstream',);
        const repository = join(directory.path, 'repository',);
        await Promise.all([
          mkdir(upstream, { recursive: true, },),
          mkdir(repository, { recursive: true, },),
        ],);
        const first = await firstCommitIn(upstream,);
        const url = pathToFileURL(upstream,).href;
        const catalogPath = join(repository, RUST_CATALOG_PATH,);
        const text = catalogWith({ url, rev: first, branch: 'missing', },);
        await writeFile(catalogPath, text,);
        const told: string[] = [];
        const changed = await updateCatalogBranchRevisions({
          repository,
          log: message => told.push(message,),
        },);
        expect(changed,).toBe(false,);
        expect(await readFile(catalogPath, 'utf8',),).toBe(text,);
        expect(told,).toHaveLength(1,);
        expect(told[0],).toContain('no answer',);
        expect(told[0],).toContain('rev stays',);
      },
    },),
  ],
},);
