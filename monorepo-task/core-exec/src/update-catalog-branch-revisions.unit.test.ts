/**
 Tests the daily-update step that moves followed repositories' catalog revisions, against a local Git repository as server.

 @module
 */

import {
  describe,
  expect,
  it,
} from '@monochromatic-dev/test-harness-core/ts';
import {
  fixtureGitEnvironment,
  standingGitProgram,
} from '@monochromatic-dev/test-harness-core/ts/git-fixture-environment-for-tests.ts';
import { usingTempDirectory, } from '@monochromatic-dev/test-harness-core/ts/scratch-root.ts';
import { execFileSync, } from 'node:child_process';
import { mkdir, readFile, writeFile, } from 'node:fs/promises';
import { join, } from 'node:path';
import { pathToFileURL, } from 'node:url';

import {
  FOLLOWED_REPOSITORIES,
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
    standingGitProgram,
    ['-c', 'user.email=test@example.invalid', '-c', 'user.name=Test', ...args,],
    {
      cwd,
      encoding: 'utf8',
      env: fixtureGitEnvironment(),
    },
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
 Writes a catalog naming three crates from one repository plus two other Git entries that stay untouched.

 @param url - repository URL

 @param rev - revision in every entry

 @returns catalog text
 */
function catalogWith({
  url,
  rev,
}: {
  readonly url: string;
  readonly rev: string;
}): string {
  const entry = `{ git = "${url}", rev = "${rev}" }`;
  return [
    '[catalog]',
    `uniffi = ${entry}`,
    `uniffi-bindgen-kotlin-jni = ${entry}`,
    `uniffi-bindgen-kotlin-jni-runtime = ${entry}`,
    `helix = { git = "https://github.com/helix-editor/helix", rev = "${rev}" }`,
    `wezterm = { git = "https://github.com/wezterm/wezterm", rev = "${rev}" }`,
    '',
  ].join('\n',);
}

await describe({
  name: updateCatalogBranchRevisions.name,
  children: [
    it({
      name: 'moves every entry of one repository to the newest commit with one remote ask and leaves other Git entries alone',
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
        await writeFile(catalogPath, catalogWith({ url, rev: first, },),);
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
          followed: [
            {
              git: url,
              branch: 'main',
            },
          ],
          log: (message,) => {
            told.push(message,);
          },
          lsRemote: async request => {
            asked.push(`${request.git} ${request.branch}`,);
            return await newestCommitOf(request,);
          },
        },);
        const text = await readFile(catalogPath, 'utf8',);
        expect(changed,).toBe(true,);
        expect(asked,).toEqual([`${url} main`,],);
        // oxlint-disable-next-line no-restricted-syntax/no-regex -- one fixed 40-hex commit hash counted in a catalog line, linear and bounded.
        expect(text.match(new RegExp(second, 'gu',),)?.length,).toBe(3,);
        expect(text,).toContain(`helix = { git = "https://github.com/helix-editor/helix", rev = "${first}" }`,);
        expect(text,).toContain(`wezterm = { git = "https://github.com/wezterm/wezterm", rev = "${first}" }`,);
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
        const text = catalogWith({ url, rev: first, },);
        await writeFile(catalogPath, text,);
        const told: string[] = [];
        const changed = await updateCatalogBranchRevisions({
          repository,
          followed: [
            {
              git: url,
              branch: 'main',
            },
          ],
          log: (message,) => {
            told.push(message,);
          },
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
        const text = catalogWith({ url, rev: first, },);
        await writeFile(catalogPath, text,);
        const told: string[] = [];
        const changed = await updateCatalogBranchRevisions({
          repository,
          followed: [
            {
              git: url,
              branch: 'missing',
            },
          ],
          log: (message,) => {
            told.push(message,);
          },
        },);
        expect(changed,).toBe(false,);
        expect(await readFile(catalogPath, 'utf8',),).toBe(text,);
        expect(told,).toHaveLength(1,);
        expect(told[0],).toContain('no answer',);
        expect(told[0],).toContain('rev stays',);
      },
    },),
    it({
      name: 'refuses a followed repository that no catalog line names',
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
        const missing = 'https://example.invalid/not-in-catalog';
        await writeFile(join(repository, RUST_CATALOG_PATH,), catalogWith({ url, rev: first, },),);
        /**
         The caught failure, if any.
         */
        let failure: unknown;
        try {
          await updateCatalogBranchRevisions({
            repository,
            followed: [
              {
                git: missing,
                branch: 'main',
              },
            ],
            log: () => undefined,
          },);
        } catch (error) {
          failure = error;
        }
        expect(Error.isError(failure,),).toBe(true,);
        expect((failure as Error).message,).toContain(missing,);
        expect((failure as Error).message,).toContain('no catalogue entry names followed repository',);
      },
    },),
    it({
      name: 'follows mozilla/uniffi-rs and Aquaticat/Symphonia main and Aquaticat/slint music-player by default',
      fn: async () => {
        expect(FOLLOWED_REPOSITORIES,).toEqual([
          {
            git: 'https://github.com/mozilla/uniffi-rs',
            branch: 'main',
          },
          {
            git: 'https://github.com/Aquaticat/Symphonia',
            branch: 'main',
          },
          {
            git: 'https://github.com/Aquaticat/slint',
            branch: 'music-player',
          },
        ],);
      },
    },),
  ],
},);
