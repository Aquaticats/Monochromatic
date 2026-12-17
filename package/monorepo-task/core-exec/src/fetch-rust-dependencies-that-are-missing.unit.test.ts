/**
 Tests the judgment before `fetch:rust-dependencies`: each Cargo marker the judgment reads has a case where it is
 missing or wrong and the lock file is fetched, and a complete fixture where it is skipped.

 Every fixture is a disposable Cargo home under the harness scratch root; no test reaches the network, a git database or
 the machine's shared Cargo home.

 @module
 */

import {
  describe,
  expect,
  it,
} from '@monochromatic-dev/test-harness-core/ts';
import { scratchRoot, } from '@monochromatic-dev/test-harness-core/ts/scratch-root.ts';
import {
  mkdir,
  mkdtempDisposable,
  writeFile,
} from 'node:fs/promises';
import { dirname, join, } from 'node:path';

import {
  fetchDecision,
  readCargoHome,
  SUMMARY_CACHE_VERSION,
  summaryPathOf,
} from '../dist/final/node/fetch-rust-dependencies-that-are-missing.mjs';

//region Fixtures

/**
 The crates.io cache folder name this fixture's registry uses.
 */
const REGISTRY_NAME = 'index.crates.io-1949cf8c6b5b557f';

/**
 The crate the registry fixtures lock.
 */
const CRATE_NAME = 'marker-fixture-crate';

/**
 The locked crate version.
 */
const CRATE_VERSION = '1.0.0';

/**
 The complete lock file naming one crates.io crate.
 */
const REGISTRY_LOCK = `version = 4

[[package]]
name = "${CRATE_NAME}"
version = "${CRATE_VERSION}"
source = "registry+https://github.com/rust-lang/crates.io-index"
`;

/**
 The git revision the git fixtures lock.
 */
const GIT_REVISION = 'a'.repeat(40,);

/**
 The git repository URL the git fixtures record.
 */
const GIT_URL = 'https://github.com/example/repo';

/**
 The git lock file naming one crate from that repository.
 */
const GIT_LOCK = `version = 4

[[package]]
name = "git-fixture-crate"
version = "1.0.0"
source = "git+${GIT_URL}?rev=${GIT_REVISION}#${GIT_REVISION}"
`;

/**
 What one registry fixture leaves out or corrupts.
 */
type RegistryOptions = {
  readonly config?: 'present' | 'missing' | 'empty';
  readonly summary?: 'present' | 'missing' | 'wrong-version';
  readonly tarball?: 'present' | 'missing' | 'empty';
  readonly sourceFolder?: 'present' | 'missing';
  readonly marker?: 'present' | 'missing' | 'wrong';
};

/**
 Writes a registry fixture home and returns its path.

 @param directory - the fixture root
 @param options - which marker to leave missing or wrong

 @returns the Cargo home path
 */
async function writeRegistryHome(
  directory: string,
  options: RegistryOptions = {},
): Promise<string> {
  const cargoHome = join(directory, 'cargo-home',);
  const cacheFolder = join(cargoHome, 'registry', 'cache', REGISTRY_NAME,);
  const indexFolder = join(cargoHome, 'registry', 'index', REGISTRY_NAME,);
  const sourceFolder = join(cargoHome, 'registry', 'src', REGISTRY_NAME, `${CRATE_NAME}-${CRATE_VERSION}`,);
  await mkdir(cacheFolder, { recursive: true, },);
  await mkdir(indexFolder, { recursive: true, },);
  await mkdir(join(indexFolder, '.cache',), { recursive: true, },);
  const source = options.sourceFolder ?? 'present';
  await mkdir(
    source === 'present' ? sourceFolder : join(cargoHome, 'registry', 'src', REGISTRY_NAME,),
    { recursive: true, },
  );
  const config = options.config ?? 'present';
  if (config === 'present')
    await writeFile(join(indexFolder, 'config.json',), '{"dl":"https://example.invalid"}',);
  else if (config === 'empty')
    await writeFile(join(indexFolder, 'config.json',), '',);
  const summary = options.summary ?? 'present';
  const summaryFile = join(indexFolder, '.cache', summaryPathOf(CRATE_NAME,),);
  if (summary === 'present') {
    await mkdir(dirname(summaryFile,), { recursive: true, },);
    await writeFile(summaryFile, Buffer.from([SUMMARY_CACHE_VERSION, 0,],),);
  }
  else if (summary === 'wrong-version') {
    await mkdir(dirname(summaryFile,), { recursive: true, },);
    await writeFile(summaryFile, Buffer.from([0,],),);
  }
  const tarball = options.tarball ?? 'present';
  if (tarball === 'present')
    await writeFile(join(cacheFolder, `${CRATE_NAME}-${CRATE_VERSION}.crate`,), 'crate bytes',);
  else if (tarball === 'empty')
    await writeFile(join(cacheFolder, `${CRATE_NAME}-${CRATE_VERSION}.crate`,), '',);
  if (source === 'present') {
    const marker = options.marker ?? 'present';
    if (marker === 'present')
      await writeFile(join(sourceFolder, '.cargo-ok',), '{"v":1}',);
    else if (marker === 'wrong')
      await writeFile(join(sourceFolder, '.cargo-ok',), '{"v":2}',);
  }
  return cargoHome;
}

/**
 What one git fixture leaves out or corrupts.
 */
type GitOptions = {
  readonly database?: 'present' | 'missing';
  readonly fetchHead?: 'present' | 'missing' | 'wrong-url';
  readonly checkout?: 'present' | 'missing';
  readonly checkoutMarker?: 'present' | 'missing';
  readonly holdsRevision?: boolean;
};

/**
 Writes a git fixture home and returns its path.

 @param directory - the fixture root
 @param options - which git marker to leave missing or wrong

 @returns the Cargo home path
 */
async function writeGitHome(
  directory: string,
  options: GitOptions = {},
): Promise<string> {
  const cargoHome = join(directory, 'cargo-home',);
  const databaseFolder = join(cargoHome, 'git', 'db', 'repo-123abc',);
  const checkoutFolder = join(cargoHome, 'git', 'checkouts', 'repo-123abc', GIT_REVISION.slice(0, 7,),);
  await mkdir(join(cargoHome, 'git', 'db',), { recursive: true, },);
  await mkdir(join(cargoHome, 'git', 'checkouts',), { recursive: true, },);
  if ((options.database ?? 'present') === 'present') {
    await mkdir(databaseFolder, { recursive: true, },);
    const fetchHead = options.fetchHead ?? 'present';
    if (fetchHead === 'present')
      await writeFile(join(databaseFolder, 'FETCH_HEAD',), `${GIT_REVISION}\t\t${GIT_URL}\n`,);
    else if (fetchHead === 'wrong-url')
      await writeFile(join(databaseFolder, 'FETCH_HEAD',), `${GIT_REVISION}\t\t${GIT_URL}/other\n`,);
  }
  if ((options.checkout ?? 'present') === 'present') {
    await mkdir(checkoutFolder, { recursive: true, },);
    if ((options.checkoutMarker ?? 'present') === 'present')
      await writeFile(join(checkoutFolder, '.cargo-ok',), '',);
  }
  return cargoHome;
}

/**
 Reads a fixture home and answers its lock decision with a stub git revision question.

 @param cargoHome - the fixture Cargo home
 @param lockText - the lock file text
 @param holdsRevision - the stub answer to the git database question

 @returns the decision
 */
async function decide(
  cargoHome: string,
  lockText: string,
  holdsRevision = async () => true,
) {
  const home = await readCargoHome(cargoHome,);
  return await fetchDecision({ cargoHome, home, lockText, holdsRevision, },);
}

//endregion Fixtures

await describe({
  name: '',
  children: [
    describe({
      name: fetchDecision.name,
      children: [
        it({
          name: 'leaves a lock file alone when every registry marker is present',
          fn: async () => {
            await using directory = await mkdtempDisposable(join(scratchRoot(), 'fetch-rust-dependencies-markers-',),);
            const cargoHome = await writeRegistryHome(directory.path,);
            const decision = await decide(cargoHome, REGISTRY_LOCK,);
            expect(decision.fetch,).toBe(false,);
          },
        },),
        ...([
          ['missing registry config.json', { config: 'missing', }, 'no config.json',],
          ['empty registry config.json', { config: 'empty', }, 'no config.json',],
          ['missing cached summary', { summary: 'missing', }, 'no cached summary',],
          ['cached summary with an unknown version', { summary: 'wrong-version', }, 'cache version',],
          ['missing crate tarball', { tarball: 'missing', }, 'no marker-fixture-crate-1.0.0.crate',],
          ['empty crate tarball', { tarball: 'empty', }, 'an empty marker-fixture-crate-1.0.0.crate',],
          ['unpacked crate without its marker', { marker: 'missing', }, 'unpacking or half unpacked',],
          ['unpacked crate with a wrong marker', { marker: 'wrong', }, 'unpack marker this reader does not know',],
        ] as const).map(([name, options, reason,],) => it({
          name: `fetches when ${name}`,
          fn: async () => {
            await using directory = await mkdtempDisposable(join(scratchRoot(), 'fetch-rust-dependencies-markers-',),);
            const cargoHome = await writeRegistryHome(directory.path, options,);
            const decision = await decide(cargoHome, REGISTRY_LOCK,);
            expect(decision.fetch,).toBe(true,);
            expect(decision.reason,).toContain(reason,);
          },
        },),),
        it({
          name: 'does not require an unpacked source folder when the tarball is present',
          fn: async () => {
            await using directory = await mkdtempDisposable(join(scratchRoot(), 'fetch-rust-dependencies-markers-',),);
            const cargoHome = await writeRegistryHome(directory.path, { sourceFolder: 'missing', },);
            const decision = await decide(cargoHome, REGISTRY_LOCK,);
            expect(decision.fetch,).toBe(false,);
          },
        },),
        it({
          name: 'leaves a lock file with no registry or git crate alone',
          fn: async () => {
            await using directory = await mkdtempDisposable(join(scratchRoot(), 'fetch-rust-dependencies-markers-',),);
            const decision = await decide(join(directory.path, 'cargo-home',), 'version = 4\n',);
            expect(decision.fetch,).toBe(false,);
          },
        },),
        it({
          name: 'fetches when the lock file is not understood',
          fn: async () => {
            await using directory = await mkdtempDisposable(join(scratchRoot(), 'fetch-rust-dependencies-markers-',),);
            const decision = await decide(join(directory.path, 'cargo-home',), '[[package]]\nname = "broken"\n',);
            expect(decision.fetch,).toBe(true,);
            expect(decision.reason,).toContain('not understood',);
          },
        },),
        it({
          name: 'fetches a foreign registry and an unknown source',
          fn: async () => {
            await using directory = await mkdtempDisposable(join(scratchRoot(), 'fetch-rust-dependencies-markers-',),);
            const foreign = await decide(join(directory.path, 'cargo-home',), REGISTRY_LOCK.replace('crates.io-index', 'other.invalid',),);
            expect(foreign.fetch,).toBe(true,);
            const unknown = await decide(join(directory.path, 'cargo-home',), REGISTRY_LOCK.replace('registry+https://github.com/rust-lang/crates.io-index', 'path+file:///x',),);
            expect(unknown.fetch,).toBe(true,);
          },
        },),
        it({
          name: 'leaves a git lock file alone when its database, URL, checkout and revision are present',
          fn: async () => {
            await using directory = await mkdtempDisposable(join(scratchRoot(), 'fetch-rust-dependencies-markers-',),);
            const cargoHome = await writeGitHome(directory.path,);
            const decision = await decide(cargoHome, GIT_LOCK,);
            expect(decision.fetch,).toBe(false,);
          },
        },),
        ...([
          ['missing database', { database: 'missing', }, 'no git database',],
          ['missing FETCH_HEAD', { fetchHead: 'missing', }, 'no git database',],
          ['FETCH_HEAD with another URL', { fetchHead: 'wrong-url', }, 'no git database',],
          ['missing checkout', { checkout: 'missing', }, 'no ready checkout',],
          ['missing checkout marker', { checkoutMarker: 'missing', }, 'no ready checkout',],
          ['database without the revision', { holdsRevision: false, }, 'does not hold',],
        ] as readonly (readonly [string, GitOptions, string])[]).map(([name, options, reason,],) => it({
          name: `fetches a git crate when ${name}`,
          fn: async () => {
            await using directory = await mkdtempDisposable(join(scratchRoot(), 'fetch-rust-dependencies-markers-',),);
            const cargoHome = await writeGitHome(directory.path, options,);
            const holds = async () => options.holdsRevision ?? true;
            const decision = await decide(cargoHome, GIT_LOCK, holds,);
            expect(decision.fetch,).toBe(true,);
            expect(decision.reason,).toContain(reason,);
          },
        },),),
      ],
    },),
  ],
},);
