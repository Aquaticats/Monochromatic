/**
 Unit tests for the dev-tools recipe: its digest names the pins, packages and
 script without running one; the script carries the digest in its marker and
 the archive folders its downloads unpack into; machine identity and host keys
 stay out of the recipe and in `machineTracesRemovalScript`.

 @module
 */

import { spawnSync, } from 'node:child_process';
import { createHash, } from 'node:crypto';
import {
  mkdir,
  mkdtemp,
  readFile,
  writeFile,
} from 'node:fs/promises';
import {
  join,
  relative,
  resolve,
} from 'node:path';
import {
  describe,
  expect,
} from '@monochromatic-dev/test-harness-core/ts';
import { findRootCached, PNPM_WORKSPACE, } from '@monochromatic-dev/fs-path-core/ts';
import { scratchRoot, } from '@monochromatic-dev/test-harness-core/ts/scratch-root.ts';
import {
  fixtureGitEnvironment,
  standingGitProgram,
} from '@monochromatic-dev/test-harness-core/ts/git-fixture-environment-for-tests.ts';

import {
  CARGO_SHADOW_SOURCE_FOLDERS,
  DEV_TOOLS_CACHYOS_PACKAGES,
  DEV_TOOLS_DOWNLOAD_PATH,
  DEV_TOOLS_PACKAGES,
  ORCA_ARCHIVE_SHA256,
  ORCA_ARCHIVE_URL,
  ORCA_INSTALL_PREFIX,
  ORCA_MAJOR,
  ORCA_RELEASE,
  devToolsPinsOf,
  devToolsRecipeOf,
} from '../dist/final/node/index.mjs';
import { it, } from './fixture.test-limits.ts';

/**
 Workspace root holding the lock the recipe is generated from.
 */
const REPO_ROOT = await findRootCached({ marker: PNPM_WORKSPACE, },);

/**
 Writes a temporary lock root holding the fixed fixture lock.

 @returns folder holding the fixture `chromapm.lock.json`

 @example
 ```ts
 const root = await rootWithFixedLock();
 ```
 */
async function rootWithFixedLock(): Promise<string> {
  /**
   Folder holding the fixed fixture lock.
   */
  const root = await mkdtemp(join(scratchRoot(), 'mvm-recipe-fixed-lock-',),);
  /**
   Fixed lock whose release fields the recipe copies. Its fake digests only
   fill fields the toolchain lock reader requires; they name no archive.
   */
  const lock = {
    tools: {
      'android-sdk': {
        artifacts: {
          'linux-x64': {
            sha256: '66'.repeat(32,),
            url: 'https://example.invalid/android.zip',
          },
        },
        version: '35.0.0',
      },
      'cargo:cargo-nextest': {
        artifacts: {
          'linux-arm64': {
            sha256: '88'.repeat(32,),
            url: 'https://example.invalid/cargo-nextest-arm64.tar.gz',
          },
          'linux-x64': {
            sha256: '89'.repeat(32,),
            url: 'https://example.invalid/cargo-nextest-x64.tar.gz',
          },
        },
        version: '0.9.100',
      },
      'age': {
        artifacts: {
          'linux-x64': {
            sha256: '7a'.repeat(32,),
            url: 'https://example.invalid/age.tar.gz',
          },
        },
        version: '1.4.0',
      },
      'cargo-binstall': {
        artifacts: {
          'linux-x64': {
            sha256: '7b'.repeat(32,),
            url: 'https://example.invalid/cargo-binstall.tgz',
          },
        },
        version: '1.31.0',
      },
      'cargo:monochromatic-cargo-shadow': {
        artifacts: {
          'linux-x64': {
            sha256: '77'.repeat(32,),
            url: 'https://example.invalid/cargo-shadow.tar.gz',
          },
        },
        version: '0.1.5-alpha.66',
      },
      'cargo:monochromatic-file-enforcer-cli': {
        artifacts: {
          'linux-x64': {
            sha256: '7c'.repeat(32,),
            url: 'https://example.invalid/file-enforcer.tar.gz',
          },
        },
        version: '0.1.4-alpha.14',
      },
      'cargo:monochromatic-git-policy-cli': {
        artifacts: {
          'linux-x64': {
            sha256: '45'.repeat(32,),
            url: 'https://example.invalid/git-policy-cli.tar.gz',
          },
        },
        version: '0.6.1-alpha.100',
      },
      'cargo:monochromatic-lint': {
        artifacts: {
          'linux-x64': {
            sha256: '44'.repeat(32,),
            url: 'https://example.invalid/lint.tar.gz',
          },
        },
        version: '1.4.5',
      },
      'cargo:slint-viewer': {
        artifacts: {},
        version: '1.19.1',
      },
      'cargo:dylint-link': {
        artifacts: {},
        version: '6.8.0',
      },
      'cargo:cargo-ndk': {
        artifacts: {},
        version: '4.1.2',
      },
      'ripgrep': {
        artifacts: {
          'linux-x64': {
            sha256: '7d'.repeat(32,),
            url: 'https://example.invalid/ripgrep.tar.gz',
          },
        },
        version: '16.0.0',
      },
      'sops': {
        artifacts: {
          'linux-x64': {
            sha256: '7e'.repeat(32,),
            url: 'https://example.invalid/sops-amd64',
          },
        },
        version: '3.13.3',
      },
      java: {
        artifacts: {
          'linux-x64': {
            sha256: '55'.repeat(32,),
            url: 'https://example.invalid/java.tar.gz',
          },
        },
        version: '21.0.1',
      },
      node: {
        artifacts: {
          'linux-x64': {
            sha256: '11'.repeat(32,),
            url: 'https://example.invalid/node.tar.gz',
          },
        },
        version: '22.1.0',
      },
      pants: {
        artifacts: {
          'linux-x64': {
            sha256: '33'.repeat(32,),
            url: 'https://example.invalid/pants',
          },
        },
        version: '2.30.0',
      },
      pnpm: {
        artifacts: {
          'linux-x64': {
            sha256: '22'.repeat(32,),
            url: 'https://example.invalid/pnpm.tar.gz',
          },
        },
        version: '10.2.3',
      },
      pwsh: {
        artifacts: {
          'linux-x64': {
            sha256: '99'.repeat(32,),
            url: 'https://example.invalid/powershell.tar.gz',
          },
        },
        version: '7.7.1',
      },
      rust: {
        options: { rustComponents: ['clippy', 'rustfmt',], },
        version: 'nightly-2026-12-22',
      },
    },
  };
  await writeFile(
    join(root, 'chromapm.lock.json',),
    JSON.stringify(lock,),
  );
  return root;
}

/**
 Writes a temporary lock root whose Node release differs from the repository's.

 @param version - Node release to put in the copied lock

 @returns folder holding the copied `chromapm.lock.json`

 @example
 ```ts
 const root = await rootWithNodeVersion('99.0.0');
 ```
 */
async function rootWithNodeVersion(version: string,): Promise<string> {
  /**
   Folder holding the modified lock.
   */
  const root = await mkdtemp(join(scratchRoot(), 'mvm-recipe-lock-',),);
  /**
   Repository lock parsed as JSON so one release changes.
   */
  const lock = JSON.parse(await readFile(join(REPO_ROOT, 'chromapm.lock.json',), 'utf8',),) as {
    tools: {
      node: {
        version: string;
        artifacts: Record<string, { url: string; sha256: string }>;
      };
    };
  };
  lock.tools.node.version = version;
  lock.tools.node.artifacts['linux-x64'] = {
    sha256: createHash('sha256',)
      .update(version,)
      .digest('hex',),
    url: `https://nodejs.org/dist/v${version}/node-v${version}-linux-x64.tar.gz`,
  };
  await writeFile(
    join(root, 'chromapm.lock.json',),
    JSON.stringify(lock,),
  );
  return root;
}

await describe({
  name: devToolsRecipeOf.name,
  children: [
    it({
      name: 'returns one lowercase hex digest and a POSIX script that marks its result with it',
      fn: async () => {
        /**
         Recipe built from the repository's lock and recorded releases.
         */
        const recipe = await devToolsRecipeOf({ root: REPO_ROOT, },);
        // oxlint-disable-next-line no-restricted-syntax/no-regex -- a fixed-length lowercase hex digest, anchored over one short string with no nested quantifier.
        expect(recipe.digest,).toMatch(/^[0-9a-f]{32}$/u,);
        expect(recipe.script.startsWith('#!/bin/sh\nset -eu\n',),).toBe(true,);
        expect(recipe.script,).toContain(`dev_tools_digest='${recipe.digest}'`,);
        expect(recipe.script,).toContain(`'digest=${recipe.digest}'`,);
        expect(recipe.script,).toContain('exit 0',);
        expect(recipe.script,).toContain('echo "mvm dev tools: installing Ubuntu packages$missing_packages"',);
      },
    },),
    it({
      name: 'is deterministic for one lock and changes its digest and script when a pin changes',
      fn: async () => {
        /**
         First recipe from the repository's lock.
         */
        const first = await devToolsRecipeOf({ root: REPO_ROOT, },);
        /**
         Second recipe from the same lock.
         */
        const again = await devToolsRecipeOf({ root: REPO_ROOT, },);
        expect(again.digest,).toBe(first.digest,);
        expect(again.script,).toBe(first.script,);
        /**
         Lock root with another Node release.
         */
        const changedRoot = await rootWithNodeVersion('99.0.0',);
        /**
         Recipe built from the changed lock.
         */
        const changed = await devToolsRecipeOf({ root: changedRoot, },);
        expect(changed.digest,).not.toBe(first.digest,);
        expect(changed.script,).toContain('node 99.0.0',);
        expect(changed.script,).not.toBe(first.script,);
      },
    },),
    it({
      name: 'names every folder of cargo-shadow and every crate its Cargo.toml reaches through path dependencies',
      fn: async () => {
        /**
         Crate folders reached from cargo-shadow's own manifest.
         */
        const folders: string[] = ['package/cargo-shadow/cli',];
        for (const folder of folders) {
          /**
           Manifest text of one crate.
           */
          // oxlint-disable-next-line no-await-in-loop -- one crate's manifest is read at a time.
          const manifest = await readFile(join(REPO_ROOT, folder, 'Cargo.toml',), 'utf8',);
          for (const part of manifest.split('path = "',).slice(1,)) {
            /**
             Path value the manifest names, up to its closing quote.
             */
            const value = part.slice(0, part.indexOf('"',),);
            if (!value.startsWith('../',))
              continue;
            /**
             Folder that path dependency names.
             */
            const dependency = relative(REPO_ROOT, resolve(REPO_ROOT, folder, value,),);
            if (!folders.includes(dependency,))
              folders.push(dependency,);
          }
        }
        /**
         Whether one listed folder holds or is the crate folder.
         */
        function covers(folder: string, crate: string,): boolean {
          return (crate === folder) || crate.startsWith(`${folder}/`,);
        }
        expect(
          CARGO_SHADOW_SOURCE_FOLDERS.filter((listed) => !folders.some((crate) => covers(listed, crate,)),),
        ).toEqual([],);
        expect(
          folders.filter((crate) => !CARGO_SHADOW_SOURCE_FOLDERS.some((listed) => covers(listed, crate,)),),
        ).toEqual([],);
      },
    },),
    it({
      name: 'gives one script and digest from a full checkout, a shallow one and a folder without Git',
      fn: async () => {
        /**
         Folder holding the throwaway repositories.
         */
        const home = await mkdtemp(join(scratchRoot(), 'mvm-recipe-folders-',),);
        /**
         Folder holding the fixture lock text copied into each folder.
         */
        const lockRoot = await rootWithFixedLock();
        /**
         Lock text each folder carries.
         */
        const lockText = await readFile(join(lockRoot, 'chromapm.lock.json',), 'utf8',);
        /**
         Repository the checkouts clone from.
         */
        const source = join(home, 'origin',);
        await mkdir(join(source, 'package', 'cargo-shadow', 'cli',), { recursive: true, },);
        await writeFile(join(source, 'chromapm.lock.json',), lockText,);
        await writeFile(join(source, 'package', 'cargo-shadow', 'cli', 'a',), 'one\n',);
        /**
         Git configuration allowing the local file transport for the shallow clone.
         */
        const gitConfig = join(home, 'gitconfig',);
        await writeFile(gitConfig, ['[protocol "file"]', '\tallow = always', '',].join('\n',),);
        /**
         Environment the fixture Git runs in.
         */
        const env = {
          ...fixtureGitEnvironment(),
          GIT_CONFIG_GLOBAL: gitConfig,
          GIT_CONFIG_NOSYSTEM: '1',
          HOME: home,
        };
        /**
         Runs one fixture Git command and answers its trimmed output.
         */
        function git(args: readonly string[],): string {
          const answer = spawnSync(standingGitProgram, args, { encoding: 'utf8', env, },);
          expect(answer.status,).toBe(0,);
          return answer.stdout.trim();
        }
        git(['init', '--quiet', '--initial-branch=main', source,],);
        git(['-C', source, 'config', 'user.email', 'test@example.invalid',],);
        git(['-C', source, 'config', 'user.name', 'Test',],);
        git(['-C', source, 'add', '--', 'chromapm.lock.json', 'package/cargo-shadow/cli/a',],);
        git(['-C', source, 'commit', '--quiet', '--message', 'cargo', '--', 'chromapm.lock.json', 'package/cargo-shadow/cli/a',],);
        /**
         Commit that touched cargo-shadow.
         */
        const cargoCommit = git(['-C', source, 'rev-parse', 'HEAD',],);
        await writeFile(join(source, 'unrelated',), 'two\n',);
        git(['-C', source, 'add', 'unrelated',],);
        git(['-C', source, 'commit', '--quiet', '--message', 'other', '--', 'unrelated',],);
        /**
         Newest commit on main, which touched no cargo-shadow folder.
         */
        const otherCommit = git(['-C', source, 'rev-parse', 'HEAD',],);
        expect(otherCommit,).not.toBe(cargoCommit,);
        /**
         Full checkout of the fixture repository.
         */
        const full = join(home, 'full',);
        /**
         Shallow checkout of the fixture repository.
         */
        const shallow = join(home, 'shallow',);
        /**
         Folder carrying the lock without any Git metadata.
         */
        const withoutGit = join(home, 'without-git',);
        git(['clone', '--quiet', source, full,],);
        git(['clone', '--quiet', '--depth', '1', `file://${source}`, shallow,],);
        await mkdir(withoutGit, { recursive: true, },);
        await writeFile(join(withoutGit, 'chromapm.lock.json',), lockText,);
        /**
         Recipe read from the full checkout.
         */
        const fullRecipe = await devToolsRecipeOf({ root: full, },);
        /**
         Recipe read from the shallow checkout.
         */
        const shallowRecipe = await devToolsRecipeOf({ root: shallow, },);
        /**
         Recipe read from the folder without Git.
         */
        const noGitRecipe = await devToolsRecipeOf({ root: withoutGit, },);
        expect(fullRecipe.script,).toContain('origin main',);
        expect(shallowRecipe.script,).toBe(fullRecipe.script,);
        expect(noGitRecipe.script,).toBe(fullRecipe.script,);
        expect(shallowRecipe.digest,).toBe(fullRecipe.digest,);
        expect(noGitRecipe.digest,).toBe(fullRecipe.digest,);
      },
    },),
    it({
      name: 'keeps its digest while main changes anywhere, cargo-shadow folders included',
      fn: async () => {
        const root = await rootWithFixedLock();
        const env = {
          ...fixtureGitEnvironment(),
          GIT_CONFIG_GLOBAL: '/dev/null',
          GIT_CONFIG_NOSYSTEM: '1',
          HOME: root,
        };
        function git(args: readonly string[],): string {
          const answer = spawnSync(standingGitProgram, args, { encoding: 'utf8', env, },);
          expect(answer.status,).toBe(0,);
          return answer.stdout.trim();
        }
        git(['init', '--quiet', '--initial-branch=main', root,],);
        git(['-C', root, 'config', 'user.email', 'test@example.invalid',],);
        git(['-C', root, 'config', 'user.name', 'Test',],);
        git(['-C', root, 'add', 'chromapm.lock.json',],);
        git(['-C', root, 'commit', '--quiet', '--message', 'lock', '--', 'chromapm.lock.json',],);
        const first = await devToolsRecipeOf({ root, },);
        await writeFile(join(root, 'unrelated',), 'two\n',);
        git(['-C', root, 'add', 'unrelated',],);
        git(['-C', root, 'commit', '--quiet', '--message', 'other', '--', 'unrelated',],);
        git(['-C', root, 'update-ref', 'refs/remotes/origin/main', git(['-C', root, 'rev-parse', 'HEAD',],),],);
        const afterUnrelated = await devToolsRecipeOf({ root, },);
        expect(afterUnrelated.digest,).toBe(first.digest,);
        await mkdir(join(root, 'package', 'cargo-shadow', 'cli',), { recursive: true, },);
        await writeFile(join(root, 'package', 'cargo-shadow', 'cli', 'a',), 'one\n',);
        git(['-C', root, 'add', 'package/cargo-shadow/cli/a',],);
        git(['-C', root, 'commit', '--quiet', '--message', 'cargo', '--', 'package/cargo-shadow/cli/a',],);
        git(['-C', root, 'update-ref', 'refs/remotes/origin/main', git(['-C', root, 'rev-parse', 'HEAD',],),],);
        const afterCargo = await devToolsRecipeOf({ root, },);
        expect(afterCargo.digest,).toBe(first.digest,);
      },
    },),
    it({
      name: 'gives the Ubuntu script and digest when no system is named',
      fn: async () => {
        /**
         Folder holding the fixed fixture lock.
         */
        const root = await rootWithFixedLock();
        /**
         Ubuntu recipe built with the default system.
         */
        const recipe = await devToolsRecipeOf({ root, },);
        /**
         Ubuntu recipe named explicitly.
         */
        const explicit = await devToolsRecipeOf({ root, system: 'ubuntu', },);
        expect(explicit,).toEqual(recipe,);
        expect(recipe.script,).toContain('apt-get',);
        expect(recipe.script,).not.toContain('pacman',);
        // Placed after podman's settings, so a later `apt-get install podman` keeps them instead of asking nobody.
        expect(recipe.script.indexOf('"--force-confold"',),).toBeGreaterThan(recipe.script.indexOf('/etc/containers/registries.conf',),);
      },
    },),
    it({
      name: 'builds the CachyOS script with pacman package names, the full upgrade install and pacman cache cleaning',
      fn: async () => {
        /**
         Folder holding the fixed fixture lock.
         */
        const root = await rootWithFixedLock();
        /**
         Ubuntu recipe for the same lock.
         */
        const ubuntu = await devToolsRecipeOf({ root, },);
        /**
         CachyOS recipe for the same lock.
         */
        const cachyos = await devToolsRecipeOf({ root, system: 'cachyos', },);
        expect(cachyos.digest,).not.toBe(ubuntu.digest,);
        expect(cachyos.script,).toContain(
          `for package in ${DEV_TOOLS_CACHYOS_PACKAGES.join(' ',)}; do`,
        );
        expect(cachyos.script,).toContain('echo "mvm dev tools: installing CachyOS packages$missing_packages"',);
        expect(cachyos.script,).toContain(
          'pacman --disable-sandbox --sync --refresh --sysupgrade --noconfirm --needed $missing_packages',
        );
        expect(cachyos.script,).toContain('rm --recursive --force /var/cache/pacman/pkg/*',);
        expect(cachyos.script,).toContain('rm --recursive --force /var/lib/pacman/sync/*',);
        expect(cachyos.script,).not.toContain('--clean',);
        expect(cachyos.script,).toContain(`'packages=${DEV_TOOLS_CACHYOS_PACKAGES.join(' ',)}:`,);
        expect(cachyos.script,).not.toContain('apt-get',);
        expect(cachyos.script,).not.toContain('dpkg-query',);
        expect(cachyos.script,).not.toContain('Ubuntu packages',);
      },
    },),
    it({
      name: 'makes /usr/bin/git the recipe Git on Ubuntu with a local diversion and leaves CachyOS alone',
      fn: async () => {
        /**
         Folder holding the fixed fixture lock.
         */
        const root = await rootWithFixedLock();
        /**
         Ubuntu recipe, whose link to the recipe Git must stand at /usr/bin/git.
         */
        const ubuntu = await devToolsRecipeOf({ root, },);
        /**
         CachyOS recipe, whose pacman Git already is at least the pinned release.
         */
        const cachyos = await devToolsRecipeOf({ root, system: 'cachyos', },);
        /**
         Ubuntu script lines.
         */
        const lines = ubuntu.script.split('\n',);
        /**
         Line that checks whether a local diversion already exists.
         */
        const check = lines.indexOf(
          'if test "$(dpkg-divert --local --listpackage /usr/bin/git)" != LOCAL; then',
        );
        expect(check,).toBeGreaterThan(-1,);
        expect(lines.slice(check, check + 4,),).toEqual([
          'if test "$(dpkg-divert --local --listpackage /usr/bin/git)" != LOCAL; then',
          '  dpkg-divert --local --rename --add /usr/bin/git',
          'fi',
          'link_tool /opt/mvm-dev-tools/git/bin/git /usr/bin/git',
        ],);
        expect(lines.indexOf('link_tool() {',),).toBeLessThan(check,);
        /**
         First line of the cleanup that restores Ubuntu's own Git.
         */
        const cleanup = lines.indexOf(
          'if test "$(dpkg-divert --local --listpackage /usr/bin/git)" = LOCAL; then',
        );
        expect(cleanup,).toBeGreaterThan(-1,);
        expect(cleanup,).toBeLessThan(check,);
        // The link goes before the diversion, whatever it points at: dpkg-divert puts nothing back over another file.
        expect(lines.slice(cleanup, cleanup + 4,),).toEqual([
          'if test "$(dpkg-divert --local --listpackage /usr/bin/git)" = LOCAL; then',
          '  if test -L /usr/bin/git; then rm --force /usr/bin/git; fi',
          '  dpkg-divert --local --rename --remove /usr/bin/git',
          'fi',
        ],);
        expect(ubuntu.script,).toContain('link_tool /opt/mvm-dev-tools/git/bin/git /usr/local/bin/git',);
        // Git reads its system settings where Ubuntu's own Git does, not in a folder of its prefix that nobody makes.
        expect(ubuntu.script,).toContain('prefix=/opt/mvm-dev-tools/git sysconfdir=/etc ',);
        expect(cachyos.script,).not.toContain('dpkg-divert',);
        expect(cachyos.script,).not.toContain('/usr/bin/git',);
      },
    },),
    it({
      name: 'never refreshes and installs a CachyOS package without upgrading the whole system',
      fn: async () => {
        /**
         CachyOS script whose pacman sync lines are checked.
         */
        const { script, } = await devToolsRecipeOf({
          root: await rootWithFixedLock(),
          system: 'cachyos',
        },);
        /**
         Lines that run a pacman sync operation.
         */
        const syncLines = script.split('\n',)
          .filter(function isSyncLine(line,) {
            return line.includes('pacman ',) && line.includes('--sync',);
          },);
        expect(syncLines.length,).toBeGreaterThan(0,);
        for (const line of syncLines) {
          if (line.includes('--clean',))
            continue;
          expect(line,).toContain('--refresh',);
          expect(line,).toContain('--sysupgrade',);
        }
      },
    },),
    it({
      name: 'keeps every lock-pinned release and shared line the same on both systems',
      fn: async () => {
        /**
         Folder holding the fixed fixture lock.
         */
        const root = await rootWithFixedLock();
        /**
         Ubuntu recipe for the fixed lock.
         */
        const ubuntu = await devToolsRecipeOf({ root, },);
        /**
         CachyOS recipe for the fixed lock.
         */
        const cachyos = await devToolsRecipeOf({ root, system: 'cachyos', },);
        /**
         Pins both recipes share from the lock and recorded releases.
         */
        const pins = await devToolsPinsOf({ root, },);
        for (const release of [pins.node, pins.pnpm, pins.pants, pins.linter, pins.gitPolicyCli, pins.nextest, pins.cargoShadow, pins.podman, pins.pwsh, pins.age, pins.fileEnforcer, pins.cargoBinstall, pins.sops, pins.ripgrep, pins.git, pins.gitManpages, pins.gitLfs, pins.rustupInit,]) {
          for (const needle of [release.url, release.sha256,]) {
            expect(ubuntu.script,).toContain(needle,);
            expect(cachyos.script,).toContain(needle,);
          }
        }
        for (const line of [
          `node=${pins.node.release}`,
          `pnpm=${pins.pnpm.release}`,
          `pants=${pins.pants.release}`,
          `monochromatic-lint=${pins.linter.release}`,
          `git-policy-cli=${pins.gitPolicyCli.release}`,
          `cargo-nextest=${pins.nextest.release}`,
          `cargo-shadow=${pins.cargoShadow.release}`,
          `rust=${pins.rust.release}`,
          `rustup-init=${pins.rustupInit.release}`,
          `podman=${pins.podman.release}`,
          `git=${pins.git.release}`,
          `git-lfs=${pins.gitLfs.release}`,
          `pwsh=${pins.pwsh.release}`,
          `age=${pins.age.release}`,
          `file-enforcer=${pins.fileEnforcer.release}`,
          `slint-viewer=${pins.slintViewer.release}`,
          `sops=${pins.sops.release}`,
          `ripgrep=${pins.ripgrep.release}`,
        ]) {
          // The digest of the install lines follows the release.
          expect(cachyos.script,).toContain(`'${line}:`,);
        }
      },
    },),
    it({
      name: 'trusts each download only when the recorded sha256 matches',
      fn: async () => {
        /**
         Recipe script whose downloads are checked.
         */
        const { script, } = await devToolsRecipeOf({ root: REPO_ROOT, },);
        /**
         Pins whose digests the script must print before checking each archive.
         */
        const pins = await devToolsPinsOf({ root: REPO_ROOT, },);
        for (const release of [pins.node, pins.pnpm, pins.pants, pins.linter, pins.gitPolicyCli, pins.nextest, pins.cargoShadow, pins.podman, pins.pwsh, pins.age, pins.fileEnforcer, pins.cargoBinstall, pins.sops, pins.ripgrep, pins.git, pins.gitLfs, pins.rustupInit,]) {
          expect(script,).toContain(`printf '%s  %s\\n' ${release.sha256} `,);
        }
      },
    },),
    it({
      name: 'installs the pinned Orca release under the install prefix only for the desktop need, after proving the Orca on PATH is older',
      fn: async () => {
        /**
         Recipe script that prepares no desktop.
         */
        const without = await devToolsRecipeOf({ root: REPO_ROOT, },);
        /**
         Recipe script that asks for the desktop need.
         */
        const withDesktop = await devToolsRecipeOf({ needs: ['desktop',], root: REPO_ROOT, },);
        expect(without.script,).not.toContain(ORCA_ARCHIVE_URL,);
        expect(without.script,).not.toContain(ORCA_ARCHIVE_SHA256,);
        expect(without.script,).not.toContain("dev_tools_has 'orca'",);
        expect(withDesktop.script,).toContain(`curl --fail --location --retry 2 --max-time 600 --output ${DEV_TOOLS_DOWNLOAD_PATH} ${ORCA_ARCHIVE_URL}`,);
        expect(withDesktop.script,).toContain(`printf '%s  %s\\n' ${ORCA_ARCHIVE_SHA256} ${DEV_TOOLS_DOWNLOAD_PATH} | sha256sum --check --strict -`,);
        expect(withDesktop.script,).toContain(`meson setup /root/orca-build /root/orca-${ORCA_RELEASE} --prefix=${ORCA_INSTALL_PREFIX} -Dmathcat=false`,);
        expect(withDesktop.script,).toContain('meson compile -C /root/orca-build',);
        expect(withDesktop.script,).toContain('meson install --no-rebuild -C /root/orca-build',);
        expect(withDesktop.script,).toContain(`dev_tools_has 'orca' '${ORCA_RELEASE}:`,);
        expect(withDesktop.script,).toContain(`'orca=${ORCA_RELEASE}:`,);
        /**
         Version check standing before the download.
         */
        const guard = String.raw`if test "$(printf '%s\n%s\n' '${ORCA_RELEASE}' "$orca_version" | sort --version-sort | head --lines=1)" != '${ORCA_RELEASE}'; then`;
        expect(withDesktop.script,).toContain(guard,);
        /**
         Where the version check standing before the download begins.
         */
        const guardAt = withDesktop.script.indexOf(guard,);
        expect(guardAt,).toBeLessThan(withDesktop.script.indexOf(ORCA_ARCHIVE_URL,),);
      },
    },),
    it({
      name: 'enters the folder each source archive unpacks into and names rustup-init as rustup reads it',
      fn: async () => {
        /**
         Recipe script whose build lines are checked.
         */
        const { script, } = await devToolsRecipeOf({ root: REPO_ROOT, },);
        /**
         Pins whose release words name the unpacked folders.
         */
        const pins = await devToolsPinsOf({ root: REPO_ROOT, },);
        expect(script,).toContain(`cd /root/git-${pins.git.release} &&`,);
        expect(script,).toContain(`install --mode=0755 /root/git-lfs-${pins.gitLfs.release}/git-lfs `,);
        expect(script,).toContain('--output /root/rustup-init ',);
        expect(script,).toContain(' /root/rustup-init --yes ',);
        expect(script,).not.toContain('/root/git/2.',);
        expect(script,).not.toContain('/root/mvm-dev-tools-rustup-init',);
      },
    },),
    it({
      name: 'lists every release, the package list and the shared folders in the manifest it writes',
      fn: async () => {
        /**
         Recipe script whose manifest and link lines are checked.
         */
        const { script, digest, } = await devToolsRecipeOf({ root: REPO_ROOT, },);
        /**
         Pins the manifest must name.
         */
        const pins = await devToolsPinsOf({ root: REPO_ROOT, },);
        for (const line of [
          `node=${pins.node.release}:`,
          `pnpm=${pins.pnpm.release}:`,
          `pants=${pins.pants.release}:`,
          `monochromatic-lint=${pins.linter.release}:`,
          `git-policy-cli=${pins.gitPolicyCli.release}:`,
          `cargo-nextest=${pins.nextest.release}:`,
          `cargo-shadow=${pins.cargoShadow.release}:`,
          `rust=${pins.rust.release}:`,
          `rustup-init=${pins.rustupInit.release}:`,
          `podman=${pins.podman.release}:`,
          `git=${pins.git.release}:`,
          `git-lfs=${pins.gitLfs.release}:`,
          `pwsh=${pins.pwsh.release}:`,
          `age=${pins.age.release}:`,
          `file-enforcer=${pins.fileEnforcer.release}:`,
          `slint-viewer=${pins.slintViewer.release}:`,
          `sops=${pins.sops.release}:`,
          `ripgrep=${pins.ripgrep.release}:`,
          `packages=${DEV_TOOLS_PACKAGES.join(' ',)}:`,
        ]) {
          expect(script,).toContain(`'${line}`,);
        }
        expect(script,).toContain(`'digest=${digest}'`,);
        for (const tool of ['node', 'npm', 'npx', 'pnpm', 'pants', 'monochromatic-lint', 'age', 'age-keygen', 'file-enforcer', 'slint-viewer', 'sops', 'rg', 'cargo-nextest', 'git', 'git-lfs', 'pwsh', 'rustup',]) {
          expect(script,).toContain(`/usr/local/bin/${tool}`,);
        }
        expect(script,).toContain('CARGO_HOME=/opt/mvm-dev-tools/rustup-cargo',);
        expect(script,).toContain('chmod --recursive a+rX /opt/mvm-dev-tools',);
      },
    },),
    it({
      name: 'guards each component install behind the manifest line of its release, so an image misses only a changed tool',
      fn: async () => {
        /**
         Recipe script whose guards and helper are checked.
         */
        const { script, } = await devToolsRecipeOf({ root: REPO_ROOT, },);
        /**
         Pins the guards must name.
         */
        const pins = await devToolsPinsOf({ root: REPO_ROOT, },);
        expect(script,).toContain('dev_tools_has() {',);
        expect(script,).toContain('grep --fixed-strings --quiet --line-regexp -- "$1=$2"',);
        for (const guard of [
          `dev_tools_has 'packages' '${DEV_TOOLS_PACKAGES.join(' ',)}:`,
          `dev_tools_has 'node' '${pins.node.release}:`,
          `dev_tools_has 'pnpm' '${pins.pnpm.release}:`,
          `dev_tools_has 'pants' '${pins.pants.release}:`,
          `dev_tools_has 'monochromatic-lint' '${pins.linter.release}:`,
          `dev_tools_has 'git-policy-cli' '${pins.gitPolicyCli.release}:`,
          `dev_tools_has 'cargo-nextest' '${pins.nextest.release}:`,
          `dev_tools_has 'cargo-shadow' '${pins.cargoShadow.release}:`,
          `dev_tools_has 'podman' '${pins.podman.release}:`,
          `dev_tools_has 'git' '${pins.git.release}:`,
          `dev_tools_has 'git-lfs' '${pins.gitLfs.release}:`,
          `dev_tools_has 'pwsh' '${pins.pwsh.release}:`,
          `dev_tools_has 'age' '${pins.age.release}:`,
          `dev_tools_has 'file-enforcer' '${pins.fileEnforcer.release}:`,
          `dev_tools_has 'slint-viewer' '${pins.slintViewer.release}:`,
          `dev_tools_has 'sops' '${pins.sops.release}:`,
          `dev_tools_has 'ripgrep' '${pins.ripgrep.release}:`,
          `dev_tools_has 'rust' '${pins.rust.release}:`,
          `dev_tools_has 'rustup-init' '${pins.rustupInit.release}:`,
        ]) {
          expect(script,).toContain(guard,);
        }
        expect(script,).not.toContain('rm --recursive --force /opt/mvm-dev-tools/node /opt/mvm-dev-tools/pnpm',);
      },
    },),
    it({
      name: 'installs a component again when its release stands but its install lines changed',
      fn: async () => {
        /**
         Recipe that builds Git from source.
         */
        const source = await devToolsRecipeOf({ root: REPO_ROOT, },);
        /**
         Recipe with the same Git release but finished archive install lines.
         */
        const compiled = await devToolsRecipeOf({
          compiledPrograms: { git: { sha256: 'a'.repeat(64,), }, },
          root: REPO_ROOT,
        },);
        /**
         Pins the Git release comes from.
         */
        const pins = await devToolsPinsOf({ root: REPO_ROOT, },);
        /**
         Git guard line of one recipe script.
         */
        function gitGuardOf(script: string,): string {
          return script.split('\n',)
            .find(function isGitGuard(line,) {
              return line.startsWith(`if ! { dev_tools_has 'git' '${pins.git.release}:`,);
            },)
            ?? '';
        }
        expect(gitGuardOf(source.script,),).not.toBe('',);
        expect(gitGuardOf(compiled.script,),).not.toBe('',);
        expect(gitGuardOf(compiled.script,),).not.toBe(gitGuardOf(source.script,),);
      },
    },),
    it({
      name: 'builds no OpenSSH and installs zstd on Ubuntu',
      fn: async () => {
        /**
         Recipe script checked for the missing OpenSSH build and the zstd package.
         */
        const { script, } = await devToolsRecipeOf({ root: REPO_ROOT, },);
        expect(DEV_TOOLS_PACKAGES,).toContain('zstd',);
        expect(script,).not.toContain('building OpenSSH',);
        expect(script,).not.toContain('/opt/mvm-dev-tools/openssh',);
        expect(script,).not.toContain('openssh=',);
      },
    },),
    it({
      name: 'installs the Ubuntu nodejs package before linking the recipe Node over /usr/bin/node',
      fn: async () => {
        /**
         Recipe script that carries the pinned tools and so links and hard-links Node.
         */
        const { script, } = await devToolsRecipeOf({ needs: ['pinned-tools',], root: REPO_ROOT, },);
        /**
         Lines of the script.
         */
        const lines = script.split('\n',);
        /**
         Line that names the Ubuntu packages to install, or nothing when nodejs is absent.
         */
        const packagesLine = lines.find(function namesNodejs(line: string,): boolean {
          return line.startsWith('for package in ',) && line.includes(' nodejs',);
        },);
        expect(packagesLine,).toBeDefined();
        /**
         Index of the package loop.
         */
        const packagesIndex = lines.indexOf(packagesLine ?? '',);
        /**
         Index of the line linking the recipe's Node at /usr/bin/node.
         */
        const nodeLinkIndex = lines.findIndex(function linksNode(line: string,): boolean {
          return line.includes('if test -d /etc/apt; then link_tool ',) && line.includes('/usr/bin/node',);
        },);
        // chromapm's Debian package list read
        // (package/chromapm/cli/src/toolchain/system_packages/linux/package_lists.rs:96-150)
        // accepts the node row only while an installed package owns /usr/bin/node;
        // the package must land first so the recipe's Node replaces the distribution's older one.
        expect(nodeLinkIndex,).toBeGreaterThan(packagesIndex,);
      },
    },),
    it({
      name: 'links Node where a PATH of the system folders alone finds it, on Ubuntu only',
      fn: async () => {
        /**
         Recipe script whose links are made.
         */
        const { script, } = await devToolsRecipeOf({ root: REPO_ROOT, },);
        /**
         Lines that link something into the system's own folder of programs.
         */
        const systemLinks = script.split('\n',).filter(function intoTheSystemFolder(line,) {
          return line.includes(' /usr/bin/node',);
        },);
        expect(systemLinks,).toHaveLength(1,);
        expect(systemLinks.join('',),).toContain('if test -d /etc/apt; then link_tool ',);
        expect(systemLinks.join('',),).toContain('/bin/node /usr/bin/node; fi',);
      },
    },),
    it({
      name: 'leaves machine identity and host keys out of the recipe so run-commit keeps them',
      fn: async () => {
        /**
         Recipe script run on a machine a job keeps using.
         */
        const { script, } = await devToolsRecipeOf({ root: REPO_ROOT, },);
        expect(script,).not.toContain('/etc/machine-id',);
        expect(script,).not.toContain('ssh_host_',);
        expect(script,).not.toContain('/var/lib/cloud/instances',);
        expect(script,).not.toContain('/root/.ssh',);
      },
    },),
  ],
},);
