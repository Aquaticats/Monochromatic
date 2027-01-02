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

import { SHELL_HISTORY_LOCATIONS, } from '@monochromatic-dev/mvm-machine-traces/ts/shell-history-locations.ts';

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
 Account-relative paths of the known shell histories.
 */
const SHELL_HISTORY_ACCOUNT_PATHS: ReadonlySet<string> = new Set(SHELL_HISTORY_LOCATIONS.map(
  function accountPathOf(location,) {
    return location.accountRelativePath;
  },
),);

/**
 Sentinel returned for an image path that sits under no account home.
 */
const NO_ACCOUNT_PATH: unique symbol = Symbol('image path is not under an account home',);

/**
 Splits an image path that sits under an account home.

 @param path - absolute path inside the image root

 @returns the path relative to `/root/` or `/home/<name>/`, or {@link NO_ACCOUNT_PATH}

 @example
 ```ts
 accountTailOf('/root/.ssh'); // '.ssh'
 ```
 */
function accountTailOf(path: string,): string | typeof NO_ACCOUNT_PATH {
  if (path.startsWith('/root/',))
    return path.slice('/root/'.length,);
  if (!path.startsWith('/home/',))
    return NO_ACCOUNT_PATH;
  /**
   Everything after `/home/`.
   */
  const afterHome = path.slice('/home/'.length,);
  /**
   Index separating the account name from its own path.
   */
  const separatorAt = afterHome.indexOf('/',);
  if (separatorAt <= 0)
    return NO_ACCOUNT_PATH;
  return afterHome.slice(separatorAt + 1,);
}

/**
 Whether exactly one non-slash path segment follows a prefix.

 @param path - absolute path inside the image root

 @param prefix - text before the segment

 @returns whether the rest is one non-empty segment with no slash

 @example
 ```ts
 hasOneSegmentAfter({ path: '/etc/cloud/seed', prefix: '/etc/cloud/' }); // true
 ```
 */
function hasOneSegmentAfter({
  path,
  prefix,
}: {
  readonly path: string;
  readonly prefix: string;
},): boolean {
  if (!path.startsWith(prefix,))
    return false;
  /**
   Text after the prefix.
   */
  const rest = path.slice(prefix.length,);
  return (rest.length > 0) && (!rest.includes('/',));
}

/**
 Reads a small file's text, answering empty when it is absent or unreadable.

 @param path - file path on the host

 @returns the file text, or empty text when the read fails

 @example
 ```ts
 await readTextOrEmpty('/tmp/image-root/etc/machine-id');
 ```
 */
async function readTextOrEmpty(path: string,): Promise<string> {
  try {
    return await readFile(
      path,
      'utf8',
    );
  }
  catch (error) {
    // An absent or unreadable file holds no private material this text check reads.
    if (Error.isError(error,))
      return '';
    throw error;
  }
}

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
  if ((path === '/etc/hostname') || (path === '/etc/passwd'))
    return true;
  if (hasOneSegmentAfter({
    path,
    prefix: '/etc/cloud/',
  },))
    return true;
  /**
   Path inside an account home, relative to `/root/` or `/home/<name>/`.
   */
  const accountTail = accountTailOf(path,);
  if ((typeof accountTail) === 'symbol')
    return false;
  return accountTail.startsWith('.',)
    && (accountTail.length > 1)
    && (!accountTail.includes('/',));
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
      findings.push({
        kind: 'workstation-account',
        path,
      },);
  }
  /**
   Path on the host holding the image's file.
   */
  const hostPath = join(
    root,
    path,
  );
  if ((path === '/etc/machine-id') && ((await readTextOrEmpty(hostPath,)).trim() !== ''))
    findings.push({
      kind: 'machine-identity',
      path,
    },);
  if ([
    '/var/lib/dbus/machine-id',
    '/var/lib/systemd/credential.secret',
    '/etc/ssl/private/ssl-cert-snakeoil.key',
    '/etc/ssl/certs/ssl-cert-snakeoil.pem',
  ].includes(path,))
    findings.push({
      kind: 'machine-identity',
      path,
    },);
  if (path.startsWith('/etc/ssh/ssh_host_',)
    && (path.endsWith('_key',) || path.endsWith('_key.pub',)))
    findings.push({
      kind: 'host-key',
      path,
    },);
  /**
   Path inside an account home, relative to `/root/` or `/home/<name>/`.
   */
  const accountTail = accountTailOf(path,);
  if ((typeof accountTail) !== 'symbol') {
    if ((accountTail === '.ssh') || accountTail.startsWith('.ssh/',))
      findings.push({
        kind: 'account-ssh',
        path,
      },);
    if (
      (accountTail === '.python_history')
        || SHELL_HISTORY_ACCOUNT_PATHS.has(accountTail,)
    )
      findings.push({
        kind: 'shell-history',
        path,
      },);
    if ([
      '.netrc',
      '.git-credentials',
      '.kube/config',
    ].includes(accountTail,))
      findings.push({
        kind: 'credential',
        path,
      },);
    if ([
      '.docker/config.json',
      '.config/gh/hosts.yml',
      '.config/gcloud/application_default_credentials.json',
    ].includes(accountTail,))
      findings.push({
        kind: 'credential',
        path,
      },);
    if (accountTail.startsWith('.ssh/') && accountTail.endsWith('key',))
      findings.push({
        kind: 'private-key',
        path,
      },);
  }
  if ((path === '/etc/apt/auth.conf') || path.startsWith('/etc/apt/auth.conf.d/',))
    findings.push({
      kind: 'credential',
      path,
    },);
  if ([
    'instances',
    'data',
    'sem',
  ].some(function namesCloudState(name,) {
    return (path === `/var/lib/cloud/${name}`)
      || path.startsWith(`/var/lib/cloud/${name}/`,);
  },))
    findings.push({
      kind: 'cloud-init-state',
      path,
    },);
  if (isTextScanCandidate(path,)) {
    /**
     Small text file's content, empty when unreadable.
     */
    const text = await readTextOrEmpty(hostPath,);
    if (text.includes('PRIVATE KEY-----',))
      findings.push({
        kind: 'private-key',
        path,
      },);
    for (const word of forbidden) {
      if ((word !== '') && (text.includes(word,) || path.includes(word,)))
        findings.push({
          kind: 'workstation-account',
          path,
        },);
    }
  }
  return findings;
}

//endregion Checks

//region Scan

/**
 Removes trailing slash characters from a path.

 @param path - path text to normalize

 @returns the path with no trailing slash

 @example
 ```ts
 withoutTrailingSlashes('/tmp/root//'); // '/tmp/root'
 ```
 */
function withoutTrailingSlashes(path: string,): string {
  /**
   Path segments split on `/`.
   */
  const segments = path.split('/',);
  /**
   Index of the last segment that is not empty.
   */
  const lastKept = segments.findLastIndex(function nonEmpty(segment,) {
    return segment !== '';
  },);
  return segments.slice(
    0,
    lastKept + 1,
  )
    .join('/',);
}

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
  const base = withoutTrailingSlashes(root,);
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
    // oxlint-disable-next-line no-await-in-loop -- one directory at a time keeps the walk's open handles bounded
    const entries = await readdir(
      directory,
      { withFileTypes: true, },
    );
    for (const entry of entries) {
      /**
       Entry's path on the host.
       */
      const hostPath = join(
        directory,
        entry.name,
      );
      /**
       Entry's path inside the image root.
       */
      const guestPath = `/${hostPath.slice(base.length + 1,)
        .replaceAll(
          '\\',
          '/',
        )}`;
      if (entry.isSymbolicLink()) {
        if (forbidden.some(function namesHome(word,) {
          return guestPath.includes(word,);
        },))
          findings.push({
            kind: 'workstation-account',
            path: guestPath,
          },);
        continue;
      }
      if (entry.isDirectory()) {
        if ((guestPath === '/proc') || (guestPath === '/sys')
          || (guestPath === '/dev'))
          continue;
        stack.push(hostPath,);
        // oxlint-disable-next-line no-await-in-loop -- one entry at a time keeps the walk's open handles bounded
        findings.push(...await findingsForPath({
          forbidden,
          path: guestPath,
          root,
        },),);
        continue;
      }
      if (entry.isFile()) {
        // oxlint-disable-next-line no-await-in-loop -- one entry at a time keeps the walk's open handles bounded
        findings.push(...await findingsForPath({
          forbidden,
          path: guestPath,
          root,
        },),);
      }
    }
  }
  return findings.toSorted(function byPath(
    a,
    b,
  ) {
    return a.path
      .localeCompare(b.path,);
  },);
}

//endregion Scan
