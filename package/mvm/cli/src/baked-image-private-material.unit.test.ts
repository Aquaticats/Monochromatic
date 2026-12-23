/**
 Unit tests for the private-material scan of an unpacked image root: a root with
 machine identity, host keys, account SSH files, histories, credentials and
 cloud-init state reports each one, a clean root reports none, and when
 `MVM_BAKED_IMAGE_ROOT` points at a freshly baked image the scan reads that
 image and reports none.

 @module
 */

import {
  mkdir,
  mkdtemp,
  writeFile,
} from 'node:fs/promises';
import { join, } from 'node:path';
import { scratchRoot, } from '@monochromatic-dev/test-harness-core/ts/scratch-root.ts';
import {
  describe,
  expect,
  it,
} from '@monochromatic-dev/test-harness-core/ts';

import {
  privateMaterialFindingsIn,
  type PrivateMaterialFinding,
} from '../dist/final/node/index.mjs';

/**
 Writes one file inside a root, making its folders.

 @param root - image root

 @param path - absolute path inside the root

 @param content - file bytes

 @example
 ```ts
 await writeInRoot('/tmp/root', '/etc/machine-id', 'abc');
 ```
 */
async function writeInRoot(root: string, path: string, content: string,): Promise<void> {
  /**
   Host path of the file.
   */
  const hostPath = join(root, path,);
  await mkdir(join(hostPath, '..',), { recursive: true, },);
  await writeFile(hostPath, content,);
}

/**
 Kinds reported for one fixture root.

 @param findings - scan findings

 @returns sorted finding kinds

 @example
 ```ts
 kindsOf(findings);
 ```
 */
function kindsOf(findings: readonly PrivateMaterialFinding[],): readonly string[] {
  return findings.map(function kindOf(finding,) {
    return finding.kind;
  },)
    .toSorted();
}

await describe({
  name: 'private-material scan of an image root',
  children: [
    it({
      name: 'reports machine identity, host keys, account SSH, histories, credentials, cloud state and an account path',
      fn: async () => {
        /**
         Fixture root holding one file of each private kind.
         */
        const root = await mkdtemp(join(scratchRoot(), 'mvm-private-material-dirty-',),);
        await writeInRoot(root, '/etc/machine-id', '0123456789abcdef0123456789abcdef\n',);
        await writeInRoot(root, '/etc/ssh/ssh_host_ed25519_key', 'private',);
        await writeInRoot(root, '/root/.ssh/authorized_keys', 'ssh-ed25519 AAAA key\n',);
        await writeInRoot(root, '/home/builder/.bash_history', 'ls\n',);
        await writeInRoot(root, '/root/.netrc', 'machine example.invalid login me\n',);
        await writeInRoot(root, '/var/lib/cloud/instances/i-123/obj.pkl', 'state',);
        await writeInRoot(root, '/etc/ssl/private/ssl-cert-snakeoil.key', 'key',);
        /**
         Findings from the dirty root.
         */
        const findings = await privateMaterialFindingsIn({ forbidden: ['/home/builder',], root, },);
        /**
         Kinds the scan must report.
         */
        const kinds = kindsOf(findings,);
        for (const kind of [
          'account-ssh',
          'cloud-init-state',
          'credential',
          'host-key',
          'machine-identity',
          'shell-history',
          'workstation-account',
        ]) {
          expect(kinds,).toContain(kind,);
        }
        expect(findings.some(function machineId(finding,) {
          return finding.path === '/etc/machine-id';
        },),).toBe(true,);
      },
    },),
    it({
      name: 'reports nothing for a clean baked root, or for a freshly baked image named by MVM_BAKED_IMAGE_ROOT',
      fn: async () => {
        /**
         Clean fixture root with an empty machine id and only public tools.
         */
        const root = process.env.MVM_BAKED_IMAGE_ROOT
          ?? await mkdtemp(join(scratchRoot(), 'mvm-private-material-clean-',),);
        if (process.env.MVM_BAKED_IMAGE_ROOT === undefined) {
          await writeInRoot(root, '/etc/machine-id', '',);
          await writeInRoot(root, '/opt/mvm-dev-tools/manifest', 'digest=abc\n',);
          await writeInRoot(root, '/home/ubuntu/.profile', '# profile\n',);
        }
        expect(
          await privateMaterialFindingsIn({ forbidden: ['/home/builder',], root, },),
        ).toEqual([]);
      },
    },),
  ],
},);
