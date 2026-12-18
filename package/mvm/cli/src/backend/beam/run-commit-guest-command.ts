/**
 The command `run-commit` hands to a Beam machine, wrapped in the transient
 systemd scope that carries the repository's lowest disk weight.

 The default machine image is Ubuntu 24.04.5 with systemd 255 on the unified
 cgroup hierarchy. Its kernel 6.18.64 has no `CONFIG_BLK_CGROUP_IOCOST`,
 `CONFIG_IOSCHED_BFQ` or `CONFIG_BLK_CGROUP_IOPRIO`, so it exposes no
 `io.weight` file; systemd records `IOWeight=` on the transient scope unit of
 the command's cgroup, which is the weight mechanism this machine's system
 supports. The probe and the documents read for it are in
 `package/mvm/cli/doc/what-disk-weight-a-beam-machines-work-carries.md`.

 @module
 */

import { LOWEST_DISK_WEIGHT, } from '@monochromatic-dev/container-limit-core/ts';

/**
 Weight the guest command's scope unit carries, the same lowest weight the
 repository gives every run and container.
 */
export const RUN_COMMIT_IO_WEIGHT: number = LOWEST_DISK_WEIGHT;

/**
 The complete guest command words for one `run-commit` script: `systemd-run
 --scope` with `IOWeight=` set to {@link RUN_COMMIT_IO_WEIGHT}, then the
 command words unchanged.

 `--quiet` keeps systemd-run's own `Running as unit` line out of the command's
 output. `--expand-environment=no` keeps systemd from reading a variable name in
 the script, as the repository passes to its own scopes.

 @param words - command words run inside the scope, typically `sh -c script`

 @returns systemd-run and its options, then `--` and the command words

 @example
 ```ts
 const command = runCommitGuestCommandOf({ words: ['sh', '-c', 'true'] });
 ```
 */
export function runCommitGuestCommandOf({
  words,
}: {
  readonly words: readonly string[];
},): readonly string[] {
  return [
    'systemd-run',
    '--scope',
    '--quiet',
    '--expand-environment=no',
    `--property=IOWeight=${String(RUN_COMMIT_IO_WEIGHT,)}`,
    '--',
    ...words,
  ];
}
