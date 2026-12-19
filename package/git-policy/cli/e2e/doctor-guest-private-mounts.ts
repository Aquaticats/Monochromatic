/**
 Give the doctor binary its own home, slot records and mount table in the throwaway guest.

 A stopped test can leave a private staging bind behind. An unrelated clone test can also
 leave a real slot record in the directory that the release reads. Use the real store path
 in a private namespace and keep both directories out of the guest's shared state.

 @example
 ```ts
 const command = `${inDoctorMounts} cargo nextest run --test native_binary`;
 ```
 */

import { shellQuote, } from '../bin/mvm-guest-command-line.ts';
import { storePath, } from './adoption-guest-arms/adoption-fixture.ts';

/**
 Keep the compiler and dependency cache that prepared the guest while the program reads a new home.
 The ephemeral filesystem and both bind mounts cease to exist with the test's mount namespace.
 */
const prepare = [
  'set -eu',
  'test "$(cat /proc/sys/kernel/hostname)" = "$CLI_GIT_ZFS_DOCTOR_GUEST"',
  `export CARGO_HOME="\${CARGO_HOME:-$HOME/.cargo}" RUSTUP_HOME="\${RUSTUP_HOME:-$HOME/.rustup}"`,
  'export HOME=/var/lib/zfs-doctor-account',
  `mkdir --parents "$HOME" ${shellQuote(storePath,)}`,
  'mount --types tmpfs --options mode=0700 tmpfs "$HOME"',
  'install --directory --mode=0755 "$HOME/store"',
  `mount --bind "$HOME/store" ${shellQuote(storePath,)}`,
  'exec "$@"',
]
  .join('\n',);

/**
 The shell receives the test executable and its arguments as separate words after its own name.
 */
export const inDoctorMounts: string = `unshare --mount --propagation private -- sh -c ${shellQuote(prepare,)} doctor-test`;
