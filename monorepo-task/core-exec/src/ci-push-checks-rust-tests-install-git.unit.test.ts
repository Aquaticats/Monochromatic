/**
 Exercises the install of the current Git of the Rust tests prepare-runner step in a process of its own.

 `git`, `gpg`, `lsb_release`, `sudo` and `apt-get` are stand-ins, the fixture's `curl` serves the key, and a loopback HTTP
 server stands for the archive. The stand-in `apt-get` asks that server for the archive index, writes fake `.deb` files
 into the cache folder on a download, and makes the stand-in `git` answer with the newer release only after a package
 install succeeded.

 @module
 */

import {
  readFile,
  stat,
  writeFile,
} from 'node:fs/promises';
import {
  createServer,
  type Server,
} from 'node:http';
import { join, } from 'node:path';
import { pathToFileURL, } from 'node:url';

import {
  describe,
  expect,
  it,
} from '@monochromatic-dev/test-harness-core/ts';
import { usingTempDirectory, } from '@monochromatic-dev/test-harness-core/ts/scratch-root.ts';

import {
  prepareFixture,
  programsOf,
  recordedCalls,
  standInCalls,
  sudoCallsOf,
  WRONG_FINGERPRINT,
} from './ci-push-checks-rust-tests-install-firefox-fixture.ts';
import { FAKE_RECORD_DIRECTORY_VARIABLE, } from './github-actions-step-fixture-fake-tools.ts';
import type { StepRun, } from './github-actions-step-fixture.ts';
import {
  CRATE_TEST_RUNNER_NEEDS,
  crateLegNeedsOf,
  GIT_APT_REPOSITORY_URL,
  GIT_NEED_MARK,
  GIT_PACKAGES_CHECKSUMS_FILE_NAME,
  GIT_SIGNING_KEY_FINGERPRINT,
  GIT_SIGNING_KEY_URL,
  gitPackagesCacheKey,
  isOlderGit,
} from '../dist/final/node/ci-push-checks-rust-tests-testing.mjs';

/**
 The oldest release these cases ask for.
 */
const WANTED = '2.56.0';

/**
 A release older than that.
 */
const OLDER = 'git version 2.55.0';

/**
 A release new enough.
 */
const NEWER = 'git version 2.56.1';

/**
 A file that stands for the page of the hooks.
 */
const A_PAGE: string = import.meta.filename;

/**
 A path nothing stands at.
 */
const NO_PAGE: string = join(
  import.meta.dirname,
  'no-page-of-the-hooks-stands-here',
);

/**
 The name of the record that the stand-in apt-get successfully installed packages.
 */
const INSTALLED = 'git-was-installed';

/**
 The name of the record that the stand-in apt-get fetched a good archive index.
 */
const INDEX_FETCHED = 'update-ok';

/**
 A short pause before the next index attempt, so retried cases finish quickly.
 */
const SHORT_FIRST_WAIT_MILLISECONDS = 10;

/**
 A short total pause bound, so retried cases finish quickly.
 */
const SHORT_WAIT_BOUND_MILLISECONDS = 50;

/**
 Stand-in `git`: answers its release, the newer one after packages were installed.
 */
const FAKE_GIT_SOURCE = `
const fs = require('node:fs');
const path = require('node:path');
const installed = fs.existsSync(path.join(process.env.${FAKE_RECORD_DIRECTORY_VARIABLE}, '${INSTALLED}'));
process.stdout.write((installed ? process.env.FAKE_GIT_AFTER : process.env.FAKE_GIT_BEFORE) + '\\n');
`;

/**
 Stand-in `sudo`: records its arguments and runs the stand-in `apt-get` when it is asked to.
 */
const FAKE_SUDO_SOURCE = `
const fs = require('node:fs');
const path = require('node:path');
const { spawnSync } = require('node:child_process');
const args = process.argv.slice(2);
const folder = process.env.${FAKE_RECORD_DIRECTORY_VARIABLE};
fs.appendFileSync(path.join(folder, 'firefox-calls.jsonl'), JSON.stringify({ program: 'sudo', args }) + '\\n');
if ((args[0] === 'install') && (args.at(-1) ?? '').endsWith('git-core-ppa.sources')) {
  fs.copyFileSync(args.at(-2), path.join(folder, 'installed-git-source.sources'));
}
if (args[0] === 'apt-get') {
  const result = spawnSync('apt-get', args.slice(1), { stdio: 'inherit', env: process.env });
  process.exit(result.status ?? 1);
}
`;

/**
 Stand-in `apt-get`: asks the loopback archive for its index, creates fake packages in the cache folder on a download,
 and records a successful package install.
 */
const FAKE_APT_SOURCE = `
const fs = require('node:fs');
const path = require('node:path');
const http = require('node:http');
const args = process.argv.slice(2);
const folder = process.env.${FAKE_RECORD_DIRECTORY_VARIABLE};
const scenario = JSON.parse(process.env.FAKE_APT_SCENARIO || '{}');
fs.appendFileSync(path.join(folder, 'apt-calls.jsonl'), JSON.stringify(args) + '\\n');
function optionOf(prefix) {
  for (let index = 0; index < args.length - 1; index += 1) {
    if ((args[index] === '--option') && args[index + 1].startsWith(prefix)) return args[index + 1].slice(prefix.length);
  }
  return '';
}
function fetchInRelease(url) {
  return new Promise((resolve, reject) => {
    http.get(url, (response) => {
      response.resume();
      response.on('end', () => resolve({ status: response.statusCode, statusMessage: response.statusMessage || '' }));
    }).on('error', reject);
  });
}
async function main() {
  if (args.includes('update')) {
    const sourcePath = optionOf('Dir::Etc::sourcelist=');
    const recordedSource = path.join(folder, 'installed-git-source.sources');
    const source = fs.readFileSync(fs.existsSync(sourcePath) ? sourcePath : recordedSource, 'utf8');
    const uri = source.split('\\n').find((line) => line.startsWith('URIs: ')).slice('URIs: '.length).trim();
    const suite = source.split('\\n').find((line) => line.startsWith('Suites: ')).slice('Suites: '.length).trim();
    let answer;
    try {
      answer = await fetchInRelease(uri + '/dists/' + suite + '/InRelease');
    }
    catch (error) {
      answer = { status: 0, statusMessage: String(error) };
    }
    if (answer.status === 200) {
      fs.writeFileSync(path.join(folder, '${INDEX_FETCHED}'), '');
      console.log('Hit:1 ' + uri + ' ' + suite + ' InRelease');
      return 0;
    }
    const reason = String(answer.status) + ' ' + answer.statusMessage;
    console.log('Ign:1 ' + uri + ' ' + suite + ' InRelease');
    console.log('Err:1 ' + uri + ' ' + suite + ' InRelease');
    console.log('  ' + reason);
    console.log('W: Failed to fetch ' + uri + '/dists/' + suite + '/InRelease  ' + reason);
    return args.includes('--error-on=any') ? 100 : 0;
  }
  if (args.includes('install') && args.includes('--download-only')) {
    const cacheFolder = optionOf('Dir::Cache::archives=');
    if (!fs.existsSync(path.join(folder, '${INDEX_FETCHED}'))) {
      console.log('E: no package index was fetched');
      return 100;
    }
    fs.writeFileSync(path.join(folder, 'downloaded-in-this-run'), '');
    fs.mkdirSync(cacheFolder, { recursive: true });
    fs.mkdirSync(path.join(cacheFolder, 'partial'), { recursive: true });
    fs.writeFileSync(path.join(cacheFolder, 'lock'), '');
    const names = scenario.newerGit === false
      ? ['git_2.55.0_amd64.deb', 'git-doc_2.55.0_all.deb']
      : ['git_2.56.1_amd64.deb', 'git-doc_2.56.1_all.deb'];
    for (const name of names) fs.writeFileSync(path.join(cacheFolder, name), 'fake package ' + name);
    return 0;
  }
  if (args.includes('install')) {
    const debs = args.filter((argument) => argument.endsWith('.deb'));
    if (args.includes('--no-download') && scenario.missingDependency === true && !fs.existsSync(path.join(folder, 'downloaded-in-this-run'))) {
      console.log('E: Unable to satisfy dependencies');
      console.log('E:   git : Depends: libnewdep1 (>= 1.0) but it is not installable');
      return 100;
    }
    if (args.includes('--no-download') && debs.some((deb) => !fs.existsSync(deb))) {
      console.log('E: a cached package is missing');
      return 100;
    }
    if ((debs.length > 0) || fs.existsSync(path.join(folder, '${INDEX_FETCHED}'))) {
      fs.writeFileSync(path.join(folder, '${INSTALLED}'), '');
      console.log('Setting up git ...');
    }
    else {
      console.log('git is already the newest version');
    }
    return 0;
  }
  return 0;
}
main().then((status) => process.exit(status), (error) => { console.error(String(error)); process.exit(100); });
`;

/**
 The program that runs the install as the prepare-runner step does, with a page and cache of the case's choice.
 */
const DRIVER = `
import { runStep } from ${JSON.stringify(pathToFileURL(join(
  import.meta.dirname,
  'github-actions-step-support.ts',
),).href,)};
import { installGitIfNeeded } from ${JSON.stringify(pathToFileURL(join(
  import.meta.dirname,
  'ci-push-checks-rust-tests-install-git.ts',
),).href,)};
await runStep(async function install() {
  const updateRetry = process.env.UPDATE_RETRY_BOUND_MILLISECONDS === undefined ? undefined : {
    firstWaitMilliseconds: Number(process.env.UPDATE_RETRY_FIRST_WAIT_MILLISECONDS),
    maximumTotalWaitMilliseconds: Number(process.env.UPDATE_RETRY_BOUND_MILLISECONDS),
    growthFactor: Number(process.env.UPDATE_RETRY_GROWTH_FACTOR ?? '2'),
  };
  await installGitIfNeeded({
    wanted: process.env.WANTED,
    hooksPages: [process.env.PAGE],
    repositoryUrl: process.env.REPOSITORY_URL || undefined,
    cacheFolder: process.env.CACHE_FOLDER || undefined,
    updateRetry,
  });
});
`;

/**
 A loopback archive that fails its first requests with 503 and then answers 200.

 @param failures - How many requests answer 503 before the index answers

 @returns The archive address, its request paths and its disposal

 @example
 ```ts
 await using server = await aptServer({ failures: 2 });
 ```
 */
async function aptServer({ failures, }: { readonly failures: number; },): Promise<{
  readonly url: string;
  readonly requests: readonly string[];
  readonly [Symbol.asyncDispose]: () => Promise<void>;
}> {
  /**
   Request paths the server has answered.
   */
  const requests: string[] = [];
  /**
   The stand-in archive.
   */
  const server: Server = createServer(function answer(request, response,) {
    requests.push(request.url ?? '',);
    if (requests.length <= failures) {
      response.writeHead(
        503,
        'Service Unavailable',
      );
      response.end('');
      return;
    }
    response.writeHead(
      200,
      'OK',
    );
    response.end('fake release');
  },);
  await new Promise<void>(function listening(resolve,) {
    server.listen(
      0,
      '127.0.0.1',
      resolve,
    );
  },);
  /**
   What the server reports about where it listens.
   */
  const address = server.address();
  if ((address === null) || ((typeof address) === 'string'))
    throw new Error('the stand-in archive has no TCP port',);
  /**
   Its port.
   */
  const { port, } = address;
  return {
    url: `http://127.0.0.1:${String(port,)}/ubuntu`,
    requests,
    async [Symbol.asyncDispose]() {
      server.closeAllConnections();
      await new Promise<void>(function closed(resolve,) {
        server.close(function done() {
          resolve();
        },);
      },);
    },
  };
}

/**
 Runs the install once.

 @param options - Git before and after, hooks page, key fingerprint, stand-in archive, cache folder and scenario

 @returns What the step left, what `sudo` and `apt-get` were asked, the source file text and the cache folder

 @example
 ```ts
 await installed({ before: 'git version 2.55.0', repositoryUrl: server.url });
 ```
 */
async function installed({
  before,
  after = NEWER,
  page = NO_PAGE,
  fingerprint = GIT_SIGNING_KEY_FINGERPRINT,
  repositoryUrl = 'http://127.0.0.1:1/ubuntu',
  cacheFolder: givenCacheFolder,
  scenario = {},
}: {
  readonly before: string;
  readonly after?: string;
  readonly page?: string;
  readonly fingerprint?: string;
  readonly repositoryUrl?: string;
  readonly cacheFolder?: string;
  readonly scenario?: Readonly<Record<string, unknown>>;
},): Promise<{
  readonly run: StepRun;
  readonly sudo: readonly (readonly string[])[];
  readonly apt: readonly (readonly string[])[];
  readonly source: string;
  readonly cacheFolder: string;
}> {
  await using fixture = await prepareFixture();
  /**
   Where the packages cache lies.
   */
  const cacheFolder = givenCacheFolder ?? join(
    fixture.root,
    'git-apt-packages',
  );
  await Promise.all([
    fixture.writeProgram({
      name: 'git',
      source: FAKE_GIT_SOURCE,
    },),
    fixture.writeProgram({
      name: 'lsb_release',
      source: String.raw`process.stdout.write('resolute\n');`,
    },),
    fixture.writeProgram({
      name: 'sudo',
      source: FAKE_SUDO_SOURCE,
    },),
    fixture.writeProgram({
      name: 'apt-get',
      source: FAKE_APT_SOURCE,
    },),
  ],);
  await fixture.answerCurl([{
    urlIncludes: GIT_SIGNING_KEY_URL,
    status: 200,
    body: 'fake signing key',
  },],);
  /**
   What the step left.
   */
  const run = await fixture.run({
    command: [
      process.execPath,
      '--input-type=module-typescript',
      '--eval',
      DRIVER,
    ],
    env: {
      FAKE_GIT_BEFORE: before,
      FAKE_GIT_AFTER: after,
      FAKE_GPG_FINGERPRINT: fingerprint,
      FAKE_APT_SCENARIO: JSON.stringify(scenario,),
      PAGE: page,
      PATH: programsOf({ fixture, },),
      WANTED,
      REPOSITORY_URL: repositoryUrl,
      CACHE_FOLDER: cacheFolder,
      UPDATE_RETRY_FIRST_WAIT_MILLISECONDS: String(SHORT_FIRST_WAIT_MILLISECONDS,),
      UPDATE_RETRY_BOUND_MILLISECONDS: String(SHORT_WAIT_BOUND_MILLISECONDS,),
      UPDATE_RETRY_GROWTH_FACTOR: '2',
    },
  },);
  /**
   What `sudo` was asked, in order.
   */
  const sudo = sudoCallsOf(await standInCalls(fixture,),);
  /**
   What `apt-get` was asked, in order.
   */
  const apt = (await recordedCalls({
    fixture,
    name: 'apt-calls.jsonl',
  },)).map(function wordsOf(value: unknown,): readonly string[] {
    return Array.isArray(value) ? value.filter(function isWord(word: unknown,): word is string {
      return (typeof word) === 'string';
    },) : [];
  },);
  /**
   The file the archive's source was installed from.
   */
  const sourceFile = sudo.find(function installsSource(args: readonly string[],): boolean {
    return (args.at(-1,) ?? '').endsWith('git-core-ppa.sources',);
  },)
    ?.at(-2,);
  return {
    run,
    sudo,
    apt,
    source: sourceFile === undefined ? '' : await readFile(
      sourceFile,
      'utf8',
    ),
    cacheFolder,
  };
}

await describe({
  name: 'the install of the current Git of the Rust tests prepare-runner',
  children: [
    it({
      name: 'installs Git and its documentation from the archive when the runner\'s Git is older',
      fn: async () => {
        await using server = await aptServer({ failures: 0, },);
        const {
          run,
          sudo,
          apt,
          source,
        } = await installed({
          before: OLDER,
          page: A_PAGE,
          repositoryUrl: server.url,
        },);
        expect(run.stderr,).toBe('',);
        expect(run.status,).toBe(0,);
        expect(run.stdout,).toContain(`Installed ${NEWER}`,);
        expect(run.stdout,).toContain(`Git comes from ${server.url}`,);
        expect(source,).toContain(`URIs: ${server.url}\nSuites: resolute\n`,);
        expect(apt.at(-1,)
          ?.filter(function isDeb(argument: string,): boolean {
            return argument.endsWith('.deb',);
          },)
          .length,).toBeGreaterThanOrEqual(2,);
        /**
         The one update of the package lists.
         */
        const updates = apt.filter(function updatesLists(args: readonly string[],): boolean {
          return args.at(-1,) === 'update';
        },);
        expect(updates.length,).toBe(1,);
        // No other vendor's list is asked, and a failed index fetch is an error rather than a warning.
        expect(updates[0],).toContain('Dir::Etc::sourceparts=-',);
        expect(updates[0],).toContain('--error-on=any',);
        expect(sudo.some(function installsSourceFile(args: readonly string[],): boolean {
          return (args.at(-1,) ?? '').endsWith('git-core-ppa.sources',);
        },),).toBe(true,);
      },
    },),
    it({
      name: 'installs it too when Git is new enough and no page of its hooks is on the machine',
      fn: async () => {
        await using server = await aptServer({ failures: 0, },);
        const {
          run,
          sudo,
        } = await installed({
          before: NEWER,
          repositoryUrl: server.url,
        },);
        expect(run.status,).toBe(0,);
        expect(sudo.length,).toBeGreaterThan(0,);
      },
    },),
    it({
      name: 'changes nothing when Git is new enough and the page is there',
      fn: async () => {
        const {
          run,
          sudo,
          apt,
        } = await installed({
          before: NEWER,
          page: A_PAGE,
        },);
        expect(run.status,).toBe(0,);
        expect(run.stdout,).toContain(NEWER,);
        expect(sudo,).toStrictEqual([],);
        expect(apt,).toStrictEqual([],);
      },
    },),
    it({
      name: 'installs nothing when the downloaded key is another one',
      fn: async () => {
        const {
          run,
          sudo,
        } = await installed({
          before: OLDER,
          fingerprint: WRONG_FINGERPRINT,
        },);
        expect(run.status,).toBe(1,);
        expect(`${run.stdout}${run.stderr}`,).toContain(GIT_SIGNING_KEY_FINGERPRINT,);
        expect(sudo,).toStrictEqual([],);
      },
    },),
    it({
      name: 'asks the archive again after two 503 answers and then installs its packages',
      fn: async () => {
        await using server = await aptServer({ failures: 2, },);
        const {
          run,
          apt,
        } = await installed({
          before: OLDER,
          repositoryUrl: server.url,
        },);
        expect(run.status,).toBe(0,);
        expect(run.stdout,).toContain(`Installed ${NEWER}`,);
        expect(server.requests,).toHaveLength(3,);
        expect(apt.filter(function updatesLists(args: readonly string[],): boolean {
          return args.at(-1,) === 'update';
        },),).toHaveLength(3,);
      },
    },),
    it({
      name: 'ends red naming the archive and its 503 answer when every attempt fails',
      fn: async () => {
        await using server = await aptServer({ failures: 100, },);
        const {
          run,
          apt,
        } = await installed({
          before: OLDER,
          repositoryUrl: server.url,
        },);
        expect(run.status,).toBe(1,);
        expect(`${run.stdout}${run.stderr}`,).toContain(server.url,);
        expect(`${run.stdout}${run.stderr}`,).toContain('503 Service Unavailable',);
        expect(`${run.stdout}${run.stderr}`,).toContain('could not be fetched',);
        expect(apt.some(function installs(args: readonly string[],): boolean {
          return args.includes('install',);
        },),).toBe(false,);
      },
    },),
    it({
      name: 'ends red saying the answering archive has no newer Git when Git stays older after the install',
      fn: async () => {
        await using server = await aptServer({ failures: 0, },);
        const { run, } = await installed({
          before: OLDER,
          after: OLDER,
          repositoryUrl: server.url,
          scenario: { newerGit: false, },
        },);
        expect(run.status,).toBe(1,);
        expect(`${run.stdout}${run.stderr}`,).toContain(`[${OLDER}] after the install`,);
        expect(`${run.stdout}${run.stderr}`,).toContain('has no newer Git',);
        expect(`${run.stdout}${run.stderr}`,).not.toContain('could not be fetched',);
      },
    },),
    it({
      name: 'installs a full verified cache without any server',
      fn: async () => {
        await using directory = await usingTempDirectory({ prefix: 'git-apt-cache-', },);
        /**
         The shared cache folder both runs use.
         */
        const cacheFolder = join(
          directory.path,
          'git-apt-packages',
        );
        await using server = await aptServer({ failures: 0, },);
        const first = await installed({
          before: OLDER,
          repositoryUrl: server.url,
          cacheFolder,
        },);
        expect(first.run.status,).toBe(0,);
        expect(await readFile(join(
          cacheFolder,
          GIT_PACKAGES_CHECKSUMS_FILE_NAME,
        ), 'utf8',),).toContain('.deb',);
        await server[Symbol.asyncDispose]();
        /**
         Requests the archive had answered before it closed.
         */
        const requestsBefore = server.requests.length;
        const second = await installed({
          before: OLDER,
          repositoryUrl: server.url,
          cacheFolder,
        },);
        expect(second.run.status,).toBe(0,);
        expect(second.run.stdout,).toContain(`Git comes from the cache at ${cacheFolder}`,);
        expect(second.run.stdout,).toContain(`Installed ${NEWER}`,);
        expect(server.requests,).toHaveLength(requestsBefore,);
        expect(second.apt.some(function asksServer(args: readonly string[],): boolean {
          return args.at(-1,) === 'update';
        },),).toBe(false,);
        expect(second.sudo.some(function asksServer(args: readonly string[],): boolean {
          return args.at(-1,) === 'update';
        },),).toBe(false,);
        expect(second.sudo.some(function writesSource(args: readonly string[],): boolean {
          return (args.at(-1,) ?? '').endsWith('git-core-ppa.sources',);
        },),).toBe(false,);
      },
    },),
    it({
      name: 'refuses a cached package whose checksum changed and asks the server instead',
      fn: async () => {
        await using directory = await usingTempDirectory({ prefix: 'git-apt-corrupt-', },);
        /**
         The shared cache folder both runs use.
         */
        const cacheFolder = join(
          directory.path,
          'git-apt-packages',
        );
        await using server = await aptServer({ failures: 0, },);
        const first = await installed({
          before: OLDER,
          repositoryUrl: server.url,
          cacheFolder,
        },);
        expect(first.run.status,).toBe(0,);
        await using corrupted = await aptServer({ failures: 100, },);
        await writeFile(
          join(
            cacheFolder,
            'git_2.56.1_amd64.deb',
          ),
          'tampered package',
        );
        const second = await installed({
          before: OLDER,
          repositoryUrl: corrupted.url,
          cacheFolder,
        },);
        expect(second.run.status,).toBe(1,);
        expect(`${second.run.stdout}${second.run.stderr}`,).toContain('not the recorded',);
        expect(`${second.run.stdout}${second.run.stderr}`,).toContain(corrupted.url,);
        expect(second.apt.some(function installs(args: readonly string[],): boolean {
          return args.includes('install',);
        },),).toBe(false,);
      },
    },),
    it({
      name: 'falls back to the archive when the kept set no longer installs, and renews the entry',
      fn: async () => {
        await using directory = await usingTempDirectory({ prefix: 'git-apt-renew-', },);
        /**
         The shared cache folder both runs use.
         */
        const cacheFolder = join(
          directory.path,
          'git-apt-packages',
        );
        await using server = await aptServer({ failures: 0, },);
        const first = await installed({
          before: OLDER,
          repositoryUrl: server.url,
          cacheFolder,
        },);
        expect(first.run.status,).toBe(0,);
        await writeFile(join(cacheFolder, 'stale-from-old-image.deb',), 'stale',);
        /**
         Requests the archive had answered before the second run.
         */
        const requestsBefore = server.requests.length;
        const second = await installed({
          before: OLDER,
          repositoryUrl: server.url,
          cacheFolder,
          scenario: { missingDependency: true, },
        },);
        expect(second.run.status,).toBe(0,);
        expect(second.run.stdout,).toContain('did not install',);
        expect(second.run.stdout,).toContain('Depends: libnewdep1',);
        expect(second.run.stdout,).toContain(`come from ${server.url} instead`,);
        expect(server.requests.length,).toBeGreaterThan(requestsBefore,);
        expect(second.apt.some(function downloads(args: readonly string[],): boolean {
          return args.includes('--download-only');
        },),).toBe(true,);
        expect(second.apt.some(function installsOld(args: readonly string[],): boolean {
          return args.includes('--no-download') && args.includes('install');
        },),).toBe(true,);
        expect(await readFile(join(cacheFolder, GIT_PACKAGES_CHECKSUMS_FILE_NAME,), 'utf8',),).toContain('.deb',);
        expect(await stat(join(cacheFolder, 'partial',), { throwIfNoEntry: false, },),).toBeUndefined();
        expect(await stat(join(cacheFolder, 'lock',), { throwIfNoEntry: false, },),).toBeUndefined();
        expect(await stat(join(cacheFolder, 'stale-from-old-image.deb',), { throwIfNoEntry: false, },),).toBeUndefined();
      },
    },),
    it({
      name: 'ends red naming both the kept set and the server when neither gives Git',
      fn: async () => {
        await using directory = await usingTempDirectory({ prefix: 'git-apt-both-red-', },);
        /**
         The shared cache folder both runs use.
         */
        const cacheFolder = join(
          directory.path,
          'git-apt-packages',
        );
        await using server = await aptServer({ failures: 0, },);
        const first = await installed({
          before: OLDER,
          repositoryUrl: server.url,
          cacheFolder,
        },);
        expect(first.run.status,).toBe(0,);
        await using dead = await aptServer({ failures: 100, },);
        const second = await installed({
          before: OLDER,
          repositoryUrl: dead.url,
          cacheFolder,
          scenario: { missingDependency: true, },
        },);
        expect(second.run.status,).toBe(1,);
        expect(`${second.run.stdout}${second.run.stderr}`,).toContain('did not install',);
        expect(`${second.run.stdout}${second.run.stderr}`,).toContain('Depends: libnewdep1',);
        expect(`${second.run.stdout}${second.run.stderr}`,).toContain(dead.url,);
        expect(`${second.run.stdout}${second.run.stderr}`,).toContain('nor given by the server',);
      },
    },),
    it({
      name: 'compares releases by their numbers and not by their letters',
      fn: async () => {
        expect(isOlderGit({ release: 'git version 2.9.5', than: '2.56.0', },),).toBe(true,);
        expect(isOlderGit({ release: 'git version 2.56.0', than: '2.56.0', },),).toBe(false,);
        expect(isOlderGit({ release: 'git version 2.56', than: '2.56.0', },),).toBe(false,);
        expect(isOlderGit({ release: 'git version 3.0.0.rc1', than: '2.56.0', },),).toBe(false,);
        expect(isOlderGit({ release: '', than: '2.56.0', },),).toBe(true,);
      },
    },),
    it({
      name: 'names the cache key by the Git release and the Ubuntu release',
      fn: async () => {
        expect(gitPackagesCacheKey({
          git: WANTED,
          ubuntuRelease: 'resolute',
          imageDigest: 'a'.repeat(64),
        },),).toBe(`git-apt-packages-v1-${WANTED}-resolute-${'a'.repeat(64)}`,);
      },
    },),
    it({
      name: 'takes the newest release the crates of a leg ask for, and none when none asks',
      fn: async () => {
        const needs = [
          {
            folder: 'package/a/one',
            needs: [`${GIT_NEED_MARK}2.9.0`,],
            reason: 'stand-in',
          },
          {
            folder: 'package/a/two',
            needs: [`${GIT_NEED_MARK}2.56.0`,],
            reason: 'stand-in',
          },
        ];
        expect(crateLegNeedsOf({
          folders: [
            'package/a/two',
            'package/a/one',
          ],
          needs,
        },).git,).toBe('2.56.0',);
        expect(crateLegNeedsOf({
          folders: ['package/a/other',],
          needs,
        },).git,).toBe('',);
      },
    },),
    it({
      name: 'asks for the oldest Git the Git wrapper runs with',
      fn: async () => {
        /**
         The line of the wrapper that names it.
         */
        const line = (await readFile(
          join(
            import.meta.dirname,
            '../../../git-policy/cli/src/running_the_real_git_program/the_word_a_typed_line_names_and_running_git_for_it/git_version.rs',
          ),
          'utf8',
        ))
          .split('\n',)
          .find(function namesMinimum(text: string,): boolean {
            return text.startsWith('pub const MINIMUM_GIT_VERSION',);
          },)
          ?? '';
        /**
         Its numbers, as Rust spells them.
         */
        const numbers = line.slice(
          line.lastIndexOf('(',) + 1,
          line.lastIndexOf(')',),
        );
        /**
         The release, as a need spells it.
         */
        const minimum = numbers.split(', ',)
          .join('.',);
        expect(CRATE_TEST_RUNNER_NEEDS.find(function isWrapper(need,): boolean {
          return need.folder === 'package/git-policy/cli';
        },)
          ?.needs,).toContain(`${GIT_NEED_MARK}${minimum}`,);
      },
    },),
  ],
},);
