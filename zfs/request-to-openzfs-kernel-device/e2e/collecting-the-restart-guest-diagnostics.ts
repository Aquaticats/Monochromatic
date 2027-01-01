// Collecting the systemd, mount and pool answers of the restarted guest container when a phase fails.

import {
  readFile,
} from 'node:fs/promises';
import {
  join,
} from 'node:path';

import {
  guest,
} from './running-a-command-on-the-guest.ts';
import {
  GUEST_CONTAINER,
} from './the-restart-guest-setup-on-this-runner.ts';
import type {
  Options,
} from './the-options-a-guest-run-names.ts';

/**
 How many trailing lines of the diagnostic log are printed.
 */
const DIAGNOSTIC_TAIL_LINES = 160;

/**
 The diagnostic script one container answers.
 */
const DIAGNOSTIC_SCRIPT = [
  `podman exec ${GUEST_CONTAINER} sh -ec '`,
  'systemctl --no-pager --full --failed || true',
  'systemctl --no-pager --full status reconcile-git-worktree-clone-mounts.service zfs-import-cache.service zfs-mount.service zfs-key-provider-stand-in.service zfs-import.target || true',
  'journalctl --no-pager -n 150 -u reconcile-git-worktree-clone-mounts.service -u zfs-import-cache.service -u zfs-mount.service -u zfs-key-provider-stand-in.service -u zfs-import.target || true',
  'echo DIAGNOSTICS-MOUNTS',
  'findmnt --list --output TARGET,SOURCE,FSTYPE,OPTIONS || true',
  'echo DIAGNOSTICS-POOL',
  `PATH=/opt/openzfs-2.4.4/sbin:/usr/local/sbin:/usr/local/bin:/usr/sbin:/usr/bin:/sbin:/bin LD_LIBRARY_PATH=/opt/openzfs-2.4.4/lib zpool status || true`,
  `PATH=/opt/openzfs-2.4.4/sbin:/usr/local/sbin:/usr/local/bin:/usr/sbin:/usr/bin:/sbin:/bin LD_LIBRARY_PATH=/opt/openzfs-2.4.4/lib zfs list -o name,mountpoint,mounted,canmount -r zfsstep19 || true`,
  `'`,
].join('\n',);

/**
 Read one diagnostic log, or empty text when it is absent or unreadable.

 @param path - the log file's path

 @returns its text, or empty text

 @example
 ```ts
 await diagnosticLogText('/home/runner/logs/a.log');
 ```
 */
async function diagnosticLogText(path: string,): Promise<string> {
  try {
    return await readFile(
      path,
      'utf8',
    );
  }
  catch (readError) {
    console.log(`restart guest: no readable diagnostic log at ${path}: ${String(readError,)}`,);
    return '';
  }
}

/**
 Print the failed guest container's systemd, mount and pool answers beside the phase log.

 @param options - run options naming the log folder

 @param log - the phase log whose name the diagnostic log follows

 @example
 ```ts
 await printRestartGuestDiagnostics({ options, log: 'restart-phase-read-healthy-1.log' });
 ```
 */
export async function printRestartGuestDiagnostics({
  options,
  log,
}: {
  readonly options: Options;
  readonly log: string;
},): Promise<void> {
  /**
   The diagnostic log's own name.
   */
  const diagnosticLog = `${log}.diagnostics.log`;
  try {
    await guest({
      options,
      script: DIAGNOSTIC_SCRIPT,
      log: diagnosticLog,
      timeout: 180_000,
    },);
  }
  catch (diagnosticError) {
    console.log(`restart guest: diagnostics for ${log} failed: ${String(diagnosticError,)}`,);
  }
  /**
   The diagnostic log's text when it was written, or empty text when it was not.
   */
  const text = await diagnosticLogText(join(
    options.logDir,
    diagnosticLog,
  ),);
  console.log(`restart guest: diagnostics for ${log}:`,);
  console.log(text.split('\n',)
    .slice(-DIAGNOSTIC_TAIL_LINES,)
    .join('\n',),);
}
