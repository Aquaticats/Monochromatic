#!/usr/bin/env node
/**
Builds the desktop player as a Flatpak from the commit checked out here,
into a repository folder and into a single file beside it (design decision D153).

Usage, from the package folder or anywhere in the checkout:

```sh
node package/music-player/desktop-app/bin/build-flatpak-from-the-commit.ts [--notices <file>] [--keep-build-dirs]
```

`--keep-build-dirs` keeps the folder `flatpak-builder` built the player in, below `target/flatpak/state/build/`,
with its sources and vendored crates, for the release job's tests inside the runtime.

`FLATPAK_GPG_PRIVATE_KEY` holds the armored private key that signs the repository commit inside the single file,
so an installation from that file checks its signature against the committed public key.
`FLATPAK_REPOSITORY_URL` overrides the Worker origin the single file carries for updates.

Needs `git`, `cargo`, `tar`, `flatpak`, `flatpak-builder` and a network for the runtime and the crates.
The commit archive carries all local dependencies, including the AAC and MP3 decoders.
Host cargo only asks the Slint, glutin and accesskit forks for their workspace-resolved manifests; compiling happens in the
Flatpak's own Rust. The builder fetches and verifies the crates.io archives and the locked Git revisions before
Cargo compiles offline inside the SDK.
Nothing goes into the person's own Flatpak installation: the runtime and SDK are installed below
`target/flatpak/installation`, unless `FLATPAK_USER_DIR` names another one.
Uncommitted changes are not built.
*/
import { execFileSync, } from 'node:child_process';
import {
  copyFileSync,
  existsSync,
  mkdirSync,
  readFileSync,
  rmSync,
  statSync,
  writeFileSync,
} from 'node:fs';
import { join, posix, resolve, } from 'node:path';
import { parseArgs, } from 'node:util';

import { metainfoReleaseVersion, } from './release-version-fields.ts';
import {
  DEFAULT_FLATPAK_REPOSITORY_URL,
  FLATPAK_RUNTIME_REPOSITORY_URL,
} from '../../../monorepo-task/core-exec/src/music-player-flatpak-repository-files.ts';

/**
The application ID, which is also the bundle identifier of the macOS build (`src/identity.rs`).
*/
const APPLICATION_ID = 'dev.monochromatic.musicplayer';

/**
Branch of the application in the repository folder.
*/
const BRANCH = 'stable';

/**
Filename of the committed armored public key, beside the manifest, that the single file trusts.
*/
const RELEASE_SIGNING_PUBLIC_KEY = 'music-player-release-signing-key.pub.asc';

/**
Fingerprint column of a GnuPG colon-separated listing.
*/
const FINGERPRINT_COLUMN = 9;

/**
The one registry `Cargo.lock` may name, as Cargo writes it there.
*/
const CRATES_IO = 'registry+https://github.com/rust-lang/crates.io-index';

/**
The Slint fork whose `music-player` branch provides the crates the desktop player builds (D218).
*/
const SLINT_GIT_URL = 'https://github.com/Aquaticat/slint';

/**
The glutin fork Slint's OpenGL backend names in its own workspace.
*/
const GLUTIN_GIT_URL = 'https://github.com/slint-ui/glutin';

/**
The accesskit fork whose winit 0.31 adapter the Slint fork uses (D218).
*/
const ACCESSKIT_GIT_URL = 'https://github.com/Aquaticat/accesskit';

/**
Folder of the player in the repository, from which the folders of its path dependencies are read.
*/
const PLAYER_FOLDER = 'package/music-player/desktop-app';

/**
Folder of the TypeScript that writes the license notices, which no manifest names: `bin/third-party-notices.ts` runs it
and the player's own tests read it, also inside the Flatpak runtime.
*/
const NOTICES_FOLDER = 'package/third-party-notices/core/src';

/**
One crate of `Cargo.lock` that comes from crates.io.
*/
type LockedCrate = Readonly<{
  name: string;
  version: string;
  checksum: string;
}>;

/**
One crate of `Cargo.lock` that comes from a Git repository, with the manifest Cargo writes for a vendor folder and its
folder inside the repository checkout.
*/
type LockedGitCrate = Readonly<{
  name: string;
  version: string;
  manifest: string;
  relativePath: string;
}>;

/**
The crates one locked Git revision provides.
*/
type LockedGitSource = Readonly<{
  url: string;
  rev: string;
  query: string;
  crates: readonly LockedGitCrate[];
}>;

/**
Every crate of `Cargo.lock` this build vendors, split by how it fetches them.
*/
type LockedCrates = Readonly<{
  registry: readonly LockedCrate[];
  git: readonly LockedGitSource[];
}>;

/**
The locked crates before the Git crates are asked for their resolved manifests.
*/
type ParsedCrates = Readonly<{
  registry: readonly LockedCrate[];
  git: readonly Readonly<{
    url: string;
    rev: string;
    query: string;
    crates: readonly Readonly<{ name: string; version: string; }>[];
  }>[];
}>;

/**
A dependency the offline Flatpak build cannot fetch and verify.
*/
class FlatpakSourceError extends Error {
  override name = 'FlatpakSourceError';
}

/**
Reads one quoted value of a `Cargo.lock` package block.

@param block - text of one `[[package]]` block

@param key - name of the line to read

@returns value without its quotes, or an empty string when the block has no such line
*/
function lockValue({ block, key, }: Readonly<{ block: string; key: string; }>,): string {
  const start = block.indexOf(`\n${key} = "`,);
  if (start === -1)
    return '';
  const from = start + `\n${key} = "`.length;
  return block.slice(from, block.indexOf('"', from,),);
}

/**
Narrows a parsed JSON value to a string-keyed record.

@param value - parsed JSON value

@returns whether the value is a non-null object
*/
function isRecord(value: unknown,): value is Readonly<Record<string, unknown>> {
  return (typeof value === 'object') && (value !== null);
}

/**
Reads a string field from a parsed JSON record.

@param record - JSON record

@param key - field to read

@returns the string, or undefined when the field is absent or another type
*/
function stringFieldOf({ record, key, }: Readonly<{ record: Readonly<Record<string, unknown>>; key: string; }>,): string | undefined {
  const value = record[key];
  return typeof value === 'string' ? value : undefined;
}

/**
Finds the folders the player and its tests need: its own and, one after another, those its manifests name by path,
so a crate added to the repository needs no line here, and the shared notice writer.

@param root - checkout

@param commit - commit whose manifests are read

@returns repository-relative folders
*/
function sourceFolders({ root, commit, }: Readonly<{ root: string; commit: string; }>,): readonly string[] {
  const folders = new Set([PLAYER_FOLDER,],);
  // A set visits what is added to it while it is walked, so this ends when no manifest names a new folder.
  for (const folder of folders) {
    const manifest = execFileSync('git', ['-C', root, 'show', `${commit}:${folder}/Cargo.toml`,], { encoding: 'utf8', },);
    for (const match of manifest.matchAll(/\bpath = "(?<path>[^"]+)"/gu,)) {
      const path = match.groups?.['path'] ?? '';
      // A path to a source file is a target of this crate, not another crate.
      if (!path.endsWith('.rs',))
        folders.add(posix.normalize(posix.join(folder, path,),),);
    }
  }
  return [...folders, NOTICES_FOLDER, 'package/font/roboto-flex',];
}

/**
Lists the crates the lock takes from crates.io and the Slint, glutin and accesskit Git repositories; crates of this repository have
no source line and are left out.

@param lockText - committed `Cargo.lock` used inside the runtime

@returns crates to fetch, split by source

@throws FlatpakSourceError when a package uses an unsupported source or lacks its checksum
*/
function lockedCrates(lockText: string,): ParsedCrates {
  const registry: LockedCrate[] = [];
  const git = new Map<string, { url: string; rev: string; query: string; crates: { name: string; version: string; }[]; }>();
  for (const block of lockText.split('[[package]]',).slice(1,)) {
    const source = lockValue({ block, key: 'source', },);
    if (source === '')
      continue;
    const name = lockValue({ block, key: 'name', },);
    const version = lockValue({ block, key: 'version', },);
    if (source === CRATES_IO) {
      const checksum = lockValue({ block, key: 'checksum', },);
      if (checksum === '') {
        throw new FlatpakSourceError(
          `Cargo.lock has no crates.io checksum for ${name} ${version}. Regenerate the lockfile before building the Flatpak.`,
        );
      }
      registry.push({ name, version, checksum, },);
      continue;
    }
    const gitSource = /^git\+(?<url>[^?#]+)\?(?<query>[^#]+)#(?<fragment>[0-9a-f]{40})$/u.exec(source,)
      ?.groups;
    const url = gitSource?.['url'] ?? '';
    const query = gitSource?.['query'] ?? '';
    const rev = gitSource?.['fragment'] ?? '';
    if ((url !== SLINT_GIT_URL) && (url !== GLUTIN_GIT_URL) && (url !== ACCESSKIT_GIT_URL)) {
      throw new FlatpakSourceError(
        `Cargo.lock takes ${name} ${version} from ${source}; only crates.io crates with a checksum and the Slint, glutin and accesskit Git repositories (${SLINT_GIT_URL}, ${GLUTIN_GIT_URL}, ${ACCESSKIT_GIT_URL}) can be vendored`,
      );
    }
    const revQuery = /^rev=(?<rev>[0-9a-f]{40})$/u.exec(query,)
      ?.groups?.['rev'];
    const branchQuery = /^branch=(?<branch>[A-Za-z0-9._/-]+)$/u.exec(query,)
      ?.groups?.['branch'];
    if ((url === '') || (rev === '') || ((revQuery === undefined) && (branchQuery === undefined)) || ((revQuery !== undefined) && (revQuery !== rev))) {
      throw new FlatpakSourceError(
        `Cargo.lock takes ${name} ${version} from ${source}, which names no single fixed revision; give the fork entry a 40-hex rev or branch and commit fragment that match`,
      );
    }
    const key = `${url}?${query}#${rev}`;
    const sourceCrates = git.get(key,)
      ?? {
        url,
        rev,
        query,
        crates: [],
      };
    sourceCrates.crates.push({ name, version, },);
    git.set(key, sourceCrates,);
  }
  return { registry, git: [...git.values(),], };
}

/**
Finds one crate's folder inside its Cargo Git checkout, from the manifest path cargo metadata reports.

@param manifestPath - absolute manifest path inside `.cargo/git/checkouts`

@param crate - crate name and version for the error message

@returns repository-relative folder of the crate
*/
function crateFolderInCheckout({ manifestPath, crate, }: Readonly<{ manifestPath: string; crate: string; }>,): string {
  const parts = manifestPath.split('/');
  const checkoutsIndex = parts.indexOf('checkouts',);
  if (checkoutsIndex === (-1))
    throw new FlatpakSourceError(`cargo metadata put ${crate} at ${manifestPath}, outside Cargo's Git checkouts`,);
  // After checkouts/ come the repository folder, the short revision folder and the crate's own folders.
  const folderParts = parts.slice(checkoutsIndex + 3, -1);
  const folder = folderParts.join('/',);
  if ((folder === '') || (!/^[A-Za-z0-9._/-]+$/u.test(folder,))
    || folderParts.some(function unsafe(part: string,): boolean {
      return (part === '') || (part === '.') || (part === '..');
    },)) {
    throw new FlatpakSourceError(`cargo metadata put ${crate} at ${manifestPath}, which is not a plain folder inside its checkout`,);
  }
  return folder;
}

/**
Asks Cargo which manifests the forks' workspaces give their crates: inherited fields are already written out in a vendor
folder, and copying the workspace's own manifests would leave Cargo without a workspace root.

@param parsed - crates of the lock, before the Git crates have manifests

@param work - scratch folder below `target/flatpak`

@returns crates of the lock, with each Git crate's resolved manifest and checkout folder

@throws FlatpakSourceError when Cargo does not report a crate the lock named
*/
function resolvedGitCrates({ parsed, work, }: Readonly<{ parsed: ParsedCrates; work: string; }>,): LockedCrates {
  const git = parsed.git.map(function resolveSource(source, index,): LockedGitSource {
    const project = join(work, `git-manifests-${String(index,)}`,);
    rmSync(project, { recursive: true, force: true, },);
    mkdirSync(join(project, 'src',), { recursive: true, },);
    const queryKey = source.query.startsWith('rev=',) ? 'rev' : 'branch';
    const queryValue = source.query.slice(`${queryKey}=`.length,);
    const dependencies = source.crates.map(function entry({ name, }: Readonly<{ name: string; }>,): string {
      return `"${name}" = { git = "${source.url}", ${queryKey} = "${queryValue}", default-features = false }`;
    },).join('\n',);
    writeFileSync(
      join(project, 'Cargo.toml',),
      [
        '[package]',
        'name = "flatpak-git-manifests"',
        'version = "0.0.0"',
        'edition = "2021"',
        '',
        // The scratch project sits under the desktop app's target folder, inside its Cargo workspace; an empty
        // [workspace] table makes this project its own root so Cargo does not refuse it as an unlisted member.
        '[workspace]',
        '',
        '[dependencies]',
        dependencies,
        '',
      ].join('\n',),
    );
    writeFileSync(join(project, 'src', 'main.rs',), 'fn main() {}\n',);
    const env = { ...process.env, };
    delete env['CARGO_NET_OFFLINE'];
    execFileSync('cargo', ['vendor', '--manifest-path', join(project, 'Cargo.toml',), '--versioned-dirs', join(project, 'vendor',),], { encoding: 'utf8', env, });
    const metadataText = execFileSync(
      'cargo',
      ['metadata', '--format-version', '1', '--offline', '--manifest-path', join(project, 'Cargo.toml',),],
      { encoding: 'utf8', env, },
    );
    const metadata: unknown = JSON.parse(metadataText,);
    const packages = isRecord(metadata,) && Array.isArray(metadata['packages']) ? metadata['packages'] : [];
    const crates = source.crates.map(function vendorManifest({ name, version, },): LockedGitCrate {
      const sourceText = `git+${source.url}?${source.query}#${source.rev}`;
      const crate = `${name} ${version}`;
      let manifestPath = '';
      for (const entry of packages) {
        if (!isRecord(entry,))
          continue;
        if ((stringFieldOf({ record: entry, key: 'name', },) !== name)
          || (stringFieldOf({ record: entry, key: 'version', },) !== version)
          || (stringFieldOf({ record: entry, key: 'source', },) !== sourceText))
          continue;
        manifestPath = stringFieldOf({ record: entry, key: 'manifest_path', },) ?? '';
        break;
      }
      if (manifestPath === '')
        throw new FlatpakSourceError(`cargo metadata did not report ${crate} from ${sourceText}`,);
      const manifest = readFileSync(join(project, 'vendor', `${name}-${version}`, 'Cargo.toml',), 'utf8',);
      return {
        name,
        version,
        manifest,
        relativePath: crateFolderInCheckout({ manifestPath, crate, },),
      };
    },);
    rmSync(project, { recursive: true, force: true, },);
    return { url: source.url, rev: source.rev, query: source.query, crates, };
  },);
  return { registry: parsed.registry, git, };
}

/**
Turns the locked crates into the sources `flatpak-builder` downloads, verifies and unpacks,
with the Cargo configuration that makes Cargo read them in place of crates.io and the Git forks.

@param locked - crates of the lock, split by source

@returns entries for the manifest's `sources`
*/
function cargoSources(locked: LockedCrates,): readonly object[] {
  const registrySources = locked.registry.flatMap(function toSources({ name, version, checksum, },): object[] {
    const dest = `cargo/vendor/${name}-${version}`;
    return [
      {
        type: 'archive',
        'archive-type': 'tar-gzip',
        url: `https://static.crates.io/crates/${name}/${name}-${version}.crate`,
        sha256: checksum,
        dest,
      },
      {
        type: 'inline',
        contents: JSON.stringify({ package: checksum, files: {}, },),
        dest,
        'dest-filename': '.cargo-checksum.json',
      },
    ];
  },);
  const gitSources = locked.git.flatMap(function toGitSources(source, index,): object[] {
    const fetched = `cargo/git-sources/${String(index,)}`;
    for (const crate of source.crates) {
      if (!/^[a-z0-9-]+$/u.test(crate.name,) || !/^[A-Za-z0-9.+-]+$/u.test(crate.version,)) {
        throw new FlatpakSourceError(
          `Cargo.lock names the Git crate ${crate.name} ${crate.version}, which is not a directory name`,
        );
      }
    }
    return [
      {
        type: 'git',
        url: source.url,
        commit: source.rev,
        dest: fetched,
      },
      {
        type: 'shell',
        commands: [
          'mkdir --parents cargo/vendor',
          ...source.crates.map(function copyCrate({ name, version, relativePath, },): string {
            const sourceFolder = relativePath === '' ? '.' : relativePath;
            return `cp --recursive --dereference "${fetched}/${sourceFolder}" "cargo/vendor/${name}-${version}"`;
          },),
          ...source.crates.map(function writeChecksum({ name, version, },): string {
            return `printf '{"files":{},"package":null}\\n' > "cargo/vendor/${name}-${version}/.cargo-checksum.json"`;
          },),
        ],
      },
      ...source.crates.map(function resolvedManifest({ name, version, manifest, },): object {
        return {
          type: 'inline',
          contents: manifest,
          dest: `cargo/vendor/${name}-${version}`,
          'dest-filename': 'Cargo.toml',
        };
      },),
    ];
  },);
  const config = [
    '[source.crates-io]',
    'replace-with = "vendored-sources"',
    ...locked.git.flatMap(function gitReplacement(source,): string[] {
      const queryKey = source.query.startsWith('rev=',) ? 'rev' : 'branch';
      const queryValue = source.query.slice(`${queryKey}=`.length,);
      return [
        `[source."git+${source.url}?${source.query}"]`,
        `git = "${source.url}"`,
        `${queryKey} = "${queryValue}"`,
        'replace-with = "vendored-sources"',
      ];
    },),
    '[source.vendored-sources]',
    'directory = "/run/build/music-player/cargo/vendor"',
    '',
  ];
  return [
    ...registrySources,
    ...gitSources,
    {
      type: 'inline',
      contents: config.join('\n',),
      dest: 'cargo',
      'dest-filename': 'config.toml',
    },
  ];
}

/**
Turns the lock file's crates into the manifest's sources, resolving the Git crates' manifests with Cargo.

@param lockText - committed `Cargo.lock` used inside the runtime

@param work - scratch folder below `target/flatpak`

@returns entries for the manifest's `sources`

@throws FlatpakSourceError when a package uses an unsupported source, lacks its checksum or has no resolved manifest
*/
export function cargoSourcesFromLock({ lockText, work, }: Readonly<{ lockText: string; work: string; }>,): readonly object[] {
  return cargoSources(resolvedGitCrates({ parsed: lockedCrates(lockText,), work, },),);
}

/**
Writes the version of `Cargo.toml` and the date of the commit into the MetaInfo file of the staged sources,
so neither is typed by hand.

@param root - checkout

@param commit - commit that is built

@param source - folder the sources of the commit were unpacked into

@throws Error when `Cargo.toml` states no version, or the file has no place for one
*/
function stampRelease({ root, commit, source, }: Readonly<{ root: string; commit: string; source: string; }>,): void {
  const manifest = readFileSync(join(source, PLAYER_FOLDER, 'Cargo.toml',), 'utf8',);
  const version = /^version = "(?<version>[^"]+)"/mu.exec(manifest,)?.groups?.['version'];
  if (version === undefined)
    throw new Error(`${PLAYER_FOLDER}/Cargo.toml states no version for the release entry of the MetaInfo file`,);
  const date = execFileSync('git', ['-C', root, 'show', '--no-patch', '--format=%cs', commit,], { encoding: 'utf8', },)
    .trim();
  const metainfo = join(source, PLAYER_FOLDER, 'flatpak', `${APPLICATION_ID}.metainfo.xml`,);
  const text = readFileSync(metainfo, 'utf8',);
  if (!text.includes('@VERSION@',) || !text.includes('@DATE@',))
    throw new Error(`${metainfo} has no @VERSION@ and @DATE@ to fill in`,);
  writeFileSync(metainfo, text.replace('@VERSION@', metainfoReleaseVersion(version,),).replace('@DATE@', date,),);
}

/**
Runs a program with its output on this program's own output.

@param program - program found on `PATH`

@param args - its arguments

@param env - variables added for it
*/
function run(
  { program, args, env = {}, }: Readonly<{
    program: string;
    args: readonly string[];
    env?: Readonly<Record<string, string>>;
  }>,
): void {
  execFileSync(program, args, { stdio: 'inherit', env: { ...process.env, ...env, }, },);
}

/**
Imports the armored private keys that sign the bundle's commit and lists their primary fingerprints.

@param armoredKeys - armored private key blocks from `FLATPAK_GPG_PRIVATE_KEY`

@param gnupgHome - throwaway GnuPG home to create and import into

@returns primary secret key fingerprints to sign with
*/
function importSigningKeys({
  armoredKeys,
  gnupgHome,
}: Readonly<{
  armoredKeys: string;
  gnupgHome: string;
}>,): readonly string[] {
  mkdirSync(gnupgHome, { recursive: true, mode: 0o700, },);
  try {
    execFileSync('gpg', ['--homedir', gnupgHome, '--batch', '--import',], {
      encoding: 'utf8',
      input: `${armoredKeys.trim()}\n`,
    },);
  }
  catch (error) {
    throw new Error(`The FLATPAK_GPG_PRIVATE_KEY secret could not be imported by gpg (${String(error,)}). Restore the full armored private key from the encrypted backup.`,);
  }
  const listing = execFileSync('gpg', ['--homedir', gnupgHome, '--batch', '--with-colons', '--list-secret-keys',], { encoding: 'utf8', },);
  const lines = listing.split('\n',);
  const fingerprints = lines.flatMap(function fingerprintOf(line: string, index: number,): readonly string[] {
    if (!line.startsWith('fpr:',)) return [];
    const previous = lines[index - 1] ?? '';
    if ((!previous.startsWith('sec:')) && (!previous.startsWith('sec#:'))) return [];
    const fingerprint = line.split(':',)[FINGERPRINT_COLUMN] ?? '';
    return fingerprint === '' ? [] : [fingerprint];
  },);
  if (fingerprints.length === 0)
    throw new Error('The FLATPAK_GPG_PRIVATE_KEY secret holds no secret signing key. Import the armored private key, not only the public key.',);
  return fingerprints;
}

/**
Builds the repository folder and the single file.
*/
function main(): void {
  const { values, } = parseArgs({ options: { notices: { type: 'string', }, 'keep-build-dirs': { type: 'boolean', }, }, },);
  const packageFolder = resolve(import.meta.dirname, '..',);
  const root = execFileSync('git', ['-C', packageFolder, 'rev-parse', '--show-toplevel',], { encoding: 'utf8', },)
    .trim();
  const commit = execFileSync('git', ['-C', root, 'rev-parse', 'HEAD',], { encoding: 'utf8', },).trim();
  const work = join(packageFolder, 'target', 'flatpak',);
  const source = join(work, 'source',);
  const output = join(packageFolder, 'dist', 'flatpak',);
  const repository = join(output, 'repo',);
  const singleFile = join(output, `${APPLICATION_ID}.flatpak`,);
  const manifest = join(packageFolder, 'flatpak', `${APPLICATION_ID}.yml`,);
  const publicKey = join(packageFolder, 'flatpak', RELEASE_SIGNING_PUBLIC_KEY,);
  const gnupgHome = join(work, 'gnupg',);
  const armoredKeys = (process.env['FLATPAK_GPG_PRIVATE_KEY'] ?? '').trim();
  // Keep the private key out of every child this script starts, including flatpak-builder and its cargo build scripts.
  delete process.env['FLATPAK_GPG_PRIVATE_KEY'];
  let signingFingerprints: readonly string[] = [];
  const repositoryOrigin = (process.env['FLATPAK_REPOSITORY_URL'] ?? DEFAULT_FLATPAK_REPOSITORY_URL)
    .replace(/\/+$/u, '',);

  // The sources as committed, and nothing else of the checkout.
  rmSync(source, { recursive: true, force: true, },);
  mkdirSync(source, { recursive: true, },);
  mkdirSync(output, { recursive: true, },);
  const archive = join(work, 'source.tar',);
  run({ program: 'git', args: ['-C', root, 'archive', '--format=tar', `--output=${archive}`, commit, '--', ...sourceFolders({ root, commit, },),], },);
  run({ program: 'tar', args: ['--extract', `--file=${archive}`, `--directory=${source}`,], },);
  if (values.notices !== undefined)
    copyFileSync(resolve(values.notices,), join(source, 'third-party-licenses.txt',),);

  stampRelease({ root, commit, source, },);

  const lockText = readFileSync(join(source, PLAYER_FOLDER, 'Cargo.lock',), 'utf8',);
  writeFileSync(join(work, 'cargo-sources.json',), JSON.stringify(cargoSourcesFromLock({ lockText, work, },),),);

  const env = { FLATPAK_USER_DIR: process.env['FLATPAK_USER_DIR'] ?? join(work, 'installation',), };
  if (armoredKeys === '')
    process.stderr.write('FLATPAK_GPG_PRIVATE_KEY is unset: this build makes a single file without updates and without an embedded signing key.\n',);
  run({ program: 'flatpak', args: ['remote-add', '--user', '--if-not-exists', 'flathub', FLATPAK_RUNTIME_REPOSITORY_URL,], env, },);
  try {
    run({
      program: 'flatpak-builder',
      args: [
        '--user',
        '--install-deps-from=flathub',
        '--force-clean',
        // Its FUSE mount of the cache is refused ("failed to access mountpoint") on Fedora 43 with SELinux enforcing,
        // and the build ends there; without it flatpak-builder copies instead.
        '--disable-rofiles-fuse',
        ...(values['keep-build-dirs'] === true ? ['--keep-build-dirs',] : []),
        `--default-branch=${BRANCH}`,
        `--state-dir=${join(work, 'state',)}`,
        `--repo=${repository}`,
        `--subject=commit ${commit}`,
        join(work, 'build',),
        manifest,
      ],
      env,
    },);
    // Import only after the player and its crates have compiled, so the private key is never in a folder beside their build.
    if (armoredKeys !== '')
      signingFingerprints = importSigningKeys({ armoredKeys, gnupgHome, },);
    if (signingFingerprints.length > 0) {
      run({
        program: 'flatpak',
        args: [
          'build-sign',
          ...signingFingerprints.map(function signWith(fingerprint: string,): string {
            return `--gpg-sign=${fingerprint}`;
          },),
          `--gpg-homedir=${gnupgHome}`,
          repository,
        ],
        env,
      },);
    }
    run({
      program: 'flatpak',
      args: [
        'build-bundle',
        ...(signingFingerprints.length === 0 ? [] : [`--repo-url=${repositoryOrigin}/repo/`, `--gpg-keys=${publicKey}`,]),
        `--runtime-repo=${FLATPAK_RUNTIME_REPOSITORY_URL}`,
        repository,
        singleFile,
        APPLICATION_ID,
        BRANCH,
      ],
      env,
    },);
  }
  finally {
    if (existsSync(gnupgHome,)) {
      try {
        execFileSync('gpgconf', ['--homedir', gnupgHome, '--kill', 'gpg-agent',], { stdio: 'ignore', },);
      }
      catch (error) {
        process.stderr.write(`gpgconf could not stop the throwaway gpg-agent (${String(error,)}).\n`,);
      }
    }
    rmSync(gnupgHome, { recursive: true, force: true, },);
  }
  process.stdout.write(
    `Built commit ${commit}\nrepository: ${repository}\nsingle file: ${singleFile} (${String(statSync(singleFile,).size,)} bytes)\n`,
  );
}

if (import.meta.main)
  main();
