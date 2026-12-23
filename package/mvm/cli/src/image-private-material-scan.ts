/**
 Reads an unpacked image root and reports material that belongs to one machine
 or account: machine identity, SSH host keys, account credential files, private
 keys, shell histories, cloud-init instance state and the build account's home
 path.

 @module
 */

import {
  readFile,
  readdir,
} from 'node:fs/promises';
import { join, } from 'node:path';

//region Shapes

/**
 One private-material finding in an image root.

 @example
 ```ts
 const finding = { kind: 'machine-identity', path: '/etc/machine-id' };
 ```
 */
export type PrivateMaterialFinding = {
  /**
   What kind of private material the path holds.
   */
  readonly kind: string;
  /**
   Absolute path inside the image root.
   */
  readonly path: string;
};

//endregion Shapes

//region Checks

/**
 Whether a file path is one whose text may name the build account's home.

 @param path - absolute path inside the image root

 @returns whether the scan reads this small text file

 @example
 ```ts
 isTextScanCandidate('/etc/hostname'); // true
 ```
 */
function isTextScanCandidate(path: string,): boolean {
  return /^\/(?:etc\/(?:hostname|passwd|cloud\/[^/]+)|root\/\.[^/]+|home\/[^/]+\/\.[^/]+)$/u.test(path,);
}

/**
 Gathers findings for one path inside an image root.

 @param root - unpacked image root directory

 @param path - absolute path inside the image root

 @param forbidden - build-account home paths that must not appear

 @returns findings for this path

 @example
 ```ts
 await findingsForPath({ forbidden: ['/home/alice'], path: '/etc/machine-id', root: '/tmp/root' });
 ```
 */
async function findingsForPath({
  forbidden,
  path,
  root,
}: {
  readonly forbidden: readonly string[];
  readonly path: string;
  readonly root: string;
},): Promise<readonly PrivateMaterialFinding[]> {
  /**
   Findings this path yields.
   */
  const findings: PrivateMaterialFinding[] = [];
  for (const word of forbidden) {
    if ((word !== '') && ((path === word) || path.startsWith(`${word}/`,)))
      findings.push({ kind: 'workstation-account', path, },);
  }
  /**
   Path on the host holding the image's file.
   */
  const hostPath = join(root, path,);
  if ((path === '/etc/machine-id') && (await readFile(hostPath, 'utf8',).catch(function absent() {
    return '';
  },)).trim() !== '') {
    findings.push({ kind: 'machine-identity', path, },);
  }
  if ([
    '/var/lib/dbus/machine-id',
    '/var/lib/systemd/credential.secret',
    '/etc/ssl/private/ssl-cert-snakeoil.key',
    '/etc/ssl/certs/ssl-cert-snakeoil.pem',
  ].includes(path,)) {
    findings.push({ kind: 'machine-identity', path, },);
  }
  if (/^\/etc\/ssh\/ssh_host_.*_key(?:\.pub)?$/u.test(path,)) {
    findings.push({ kind: 'host-key', path, },);
  }
  if (/^\/(?:root|home\/[^/]+)\/\.ssh(?:\/.*)?$/u.test(path,)) {
    findings.push({ kind: 'account-ssh', path, },);
  }
  if (/^\/(?:root|home\/[^/]+)\/\.(?:bash|zsh|python)_history$/u.test(path,)) {
    findings.push({ kind: 'shell-history', path, },);
  }
  if (/^\/(?:root|home\/[^/]+)\/(?:\.netrc|\.git-credentials|\.kube\/config)$/u.test(path,)) {
    findings.push({ kind: 'credential', path, },);
  }
  if (/^\/(?:root|home\/[^/]+)\/\.(?:docker\/config\.json|config\/gh\/hosts\.yml|config\/gcloud\/application_default_credentials\.json)$/u.test(path,)) {
    findings.push({ kind: 'credential', path, },);
  }
  if (/^\/etc\/apt\/auth\.conf(?:\.d\/.*)?$/u.test(path,)) {
    findings.push({ kind: 'credential', path, },);
  }
  if (/^\/var\/lib\/cloud\/(?:instances|data|sem)(?:\/.*)?$/u.test(path,)) {
    findings.push({ kind: 'cloud-init-state', path, },);
  }
  if (/^\/(?:root|home\/[^/]+)\/\.ssh\/.*key$/u.test(path,)) {
    findings.push({ kind: 'private-key', path, },);
  }
  if (isTextScanCandidate(path,)) {
    /**
     Small text file's content, empty when unreadable.
     */
    const text = await readFile(hostPath, 'utf8',).catch(function absent() {
      return '';
    },);
    if (text.includes('PRIVATE KEY-----'))
      findings.push({ kind: 'private-key', path, },);
    for (const word of forbidden) {
      if ((word !== '') && (text.includes(word,) || path.includes(word,)))
        findings.push({ kind: 'workstation-account', path, },);
    }
  }
  return findings;
}

//endregion Checks

//region Scan

/**
 Scans one unpacked image root for private material.

 The walk does not follow symbolic links and stays inside `root`.

 @param root - unpacked image root directory

 @param forbidden - build-account home paths that must not appear

 @returns findings, sorted by path

 @throws Error when the root itself cannot be read

 @example
 ```ts
 const findings = await privateMaterialFindingsIn({ root: '/tmp/baked-root', forbidden: ['/home/alice'] });
 ```
 */
export async function privateMaterialFindingsIn({
  forbidden = [],
  root,
}: {
  readonly forbidden?: readonly string[];
  readonly root: string;
},): Promise<readonly PrivateMaterialFinding[]> {
  /**
   Normalized image root without a trailing slash.
   */
  const base = root.replace(/\/+$/u, '',);
  /**
   Directories still to read, each an absolute path on the host.
   */
  const stack: string[] = [base,];
  /**
   Findings collected in walk order.
   */
  const findings: PrivateMaterialFinding[] = [];
  while (stack.length > 0) {
    /**
     Directory popped from the stack.
     */
    const directory = stack.pop();
    if (directory === undefined)
      break;
    /**
     Entries in the directory.
     */
    const entries = await readdir(directory, { withFileTypes: true, },);
    for (const entry of entries) {
      /**
       Entry's path on the host.
       */
      const hostPath = join(directory, entry.name,);
      /**
       Entry's path inside the image root.
       */
      const guestPath = `/${hostPath.slice(base.length + 1,).replaceAll('\\', '/',)}`;
      if (entry.isSymbolicLink()) {
        if (forbidden.some(function namesHome(word,) {
          return guestPath.includes(word,);
        },))
          findings.push({ kind: 'workstation-account', path: guestPath, },);
        continue;
      }
      if (entry.isDirectory()) {
        if (guestPath === '/proc' || guestPath === '/sys' || guestPath === '/dev')
          continue;
        stack.push(hostPath,);
        findings.push(...await findingsForPath({ forbidden, path: guestPath, root, },),);
        continue;
      }
      if (entry.isFile())
        findings.push(...await findingsForPath({ forbidden, path: guestPath, root, },),);
    }
  }
  return findings.toSorted(function byPath(a, b,) {
    return a.path.localeCompare(b.path,);
  },);
}

//endregion Scan
