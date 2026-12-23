/**
 Unit tests for the dev-tools recipe: its digest names the pins, packages and
 script without running one; the script carries the digest in its marker and
 the archive folders its downloads unpack into; machine identity and host keys
 stay out of the recipe and in `machineTracesRemovalScript`.

 @module
 */

import { createHash, } from 'node:crypto';
import {
  mkdtemp,
  readFile,
  writeFile,
} from 'node:fs/promises';
import { join, } from 'node:path';
import { findRootCached, PNPM_WORKSPACE, } from '@monochromatic-dev/fs-path-core/ts';
import { scratchRoot, } from '@monochromatic-dev/test-harness-core/ts/scratch-root.ts';
import {
  describe,
  expect,
  it,
} from '@monochromatic-dev/test-harness-core/ts';

import {
  DEV_TOOLS_PACKAGES,
  devToolsPinsOf,
  devToolsRecipeOf,
  machineTracesRemovalScript,
} from '../dist/final/node/index.mjs';

/**
 Workspace root holding the lock the recipe is generated from.
 */
const REPO_ROOT = await findRootCached({ marker: PNPM_WORKSPACE, },);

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
        for (const release of [pins.node, pins.pnpm, pins.pants, pins.linter, pins.nextest, pins.podman, pins.git, pins.gitLfs, pins.openssh, pins.rustupInit,]) {
          expect(script,).toContain(`printf '%s  %s\\n' ${release.sha256} `,);
        }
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
        expect(script,).toContain(`cd /root/openssh-${pins.openssh.release} &&`,);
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
          `node=${pins.node.release}`,
          `pnpm=${pins.pnpm.release}`,
          `pants=${pins.pants.release}`,
          `monochromatic-lint=${pins.linter.release}`,
          `cargo-nextest=${pins.nextest.release}`,
          `rust=${pins.rust.release}`,
          `rustup-init=${pins.rustupInit.release}`,
          `podman=${pins.podman.release}`,
          `git=${pins.git.release}`,
          `git-lfs=${pins.gitLfs.release}`,
          `openssh=${pins.openssh.release}`,
          `packages=${DEV_TOOLS_PACKAGES.join(' ',)}`,
        ]) {
          expect(script,).toContain(`'${line}'`,);
        }
        expect(script,).toContain(`'digest=${digest}'`,);
        for (const tool of ['node', 'npm', 'npx', 'pnpm', 'pants', 'monochromatic-lint', 'cargo-nextest', 'git', 'git-lfs', 'rustup',]) {
          expect(script,).toContain(`/usr/local/bin/${tool}`,);
        }
        expect(script,).toContain('CARGO_HOME=/opt/mvm-dev-tools/rustup-cargo',);
        expect(script,).toContain('chmod --recursive a+rX /opt/mvm-dev-tools',);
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

await describe({
  name: machineTracesRemovalScript.name,
  children: [
    it({
      name: 'removes machine identity, host keys, account SSH folders and cloud-init state, then syncs',
      fn: async () => {
        /**
         Script image bakers run right before shutdown.
         */
        const script = machineTracesRemovalScript();
        expect(script.startsWith('#!/bin/sh\nset -eu\n',),).toBe(true,);
        expect(script,).toContain(': > /etc/machine-id',);
        expect(script,).toContain('/var/lib/dbus/machine-id',);
        expect(script,).toContain('/var/lib/systemd/credential.secret',);
        expect(script,).toContain('/etc/ssh/ssh_host_ed25519_key',);
        expect(script,).toContain('/etc/ssl/private/ssl-cert-snakeoil.key',);
        expect(script,).toContain('rm --recursive --force /root/.ssh /home/*/.ssh',);
        expect(script,).toContain('/var/lib/cloud/instances',);
        expect(script,).toContain('sync',);
      },
    },),
  ],
},);
