// The step 6 gate arms: the layout comparison against the guest's module.
//
// What:  runs the gate arm against the guest's loaded module, runs the arms that must refuse, patches the
//        module release text and swaps two same-size members to prove the gate names both offsets.

import {
  CRATE_DIR,
  OPENZFS_PATH,
  OPENZFS_PREFIX,
  OPENZFS_SOURCE,
  PREPARE_BUILD_TIMEOUT_MS,
  RECORD_TIMEOUT_MS,
  SUITE_TIMEOUT_MS,
} from './the-guest-and-openzfs-paths.ts';
import { loadTheBuiltModuleStep, } from './load-the-built-module-step.ts';
import type { GuestRunner, } from './the-command-a-guest-is-sent.ts';
import type { Options, } from './the-options-a-guest-run-names.ts';

//region The step 6 gate arms

/**
 One reboot the guest runs between a changed module's build and its load.
 */
export type RebootGuest = (options: Options) => Promise<void>;



/**
 The one live gate test the arms drive.
 */
export const GATE_ARM_FILTER = 'compatibility_check::live_gate_tests';

/**
 Run one gate arm against the guest's loaded module and fail when it skips or prints no measurement.
 The arm names its expectation in `MONOCHROMATIC_ZFS_FIXTURE_GATE_EXPECT`; a run that never reached it is
 a failure, not a green suite.

 @param options - the run's options

 @param expectation - the expectation word the arm names

 @param label - the log name of the arm

 @param guest - the guest runner the arm script is sent through

 @example
 ```ts
 gateArm({ options, expectation: 'compatible', label: 'gate-control-arm', guest, });
 ```
 */
export async function gateArm({
  options,
  expectation,
  label,
  guest
}: {
  readonly options: Options;
  readonly expectation: string;
  readonly label: string;
  readonly guest: GuestRunner;
},): Promise<void> {
  /**
   The script that runs one gate arm.
   */
  const script = [
    'set -eu',
    `cd ${CRATE_DIR}`,
    'export PATH=/root/.cargo/bin:$PATH',
    `export MONOCHROMATIC_ZFS_FIXTURE_GUEST=${options.backend
      .hostnameOf(options.name)}`,
    `export MONOCHROMATIC_ZFS_FIXTURE_GATE_EXPECT=${expectation}`,
    `if cargo test --release --locked --lib ${GATE_ARM_FILTER} -- --ignored --nocapture > /root/${label}.log 2>&1; then status=0; else status=$?; fi`,
    `tail --lines=20 /root/${label}.log`,
    'test "$status" = 0',
    `if grep --quiet '^SKIP gate_arm' /root/${label}.log; then echo 'the gate arm returned without running'; exit 1; fi`,
    `grep --quiet '^MEASUREMENT gate ' /root/${label}.log`,
  ].join('\n');
  await guest({
    options,
    script,
    log: `${label}.log`,
    timeout: SUITE_TIMEOUT_MS
  });
}

/**
 Run one gate arm that must refuse, so the arms are proved able to fail.
 The exit status must be non-zero, the measurement must name the field the arm expected, and the
 log must carry the arm's own panic naming the module that passed where it should have refused:
 a grep for the field alone is satisfied by the measurement line itself, so an arm that failed for
 another reason would pass it.

 @param options - the run's options

 @param expectation - the expectation word the arm names

 @param label - the log name of the arm

 @param field - the field the refusal must name

 @param guest - the guest runner the arm script is sent through
 */
async function gateRed({
  options,
  expectation,
  label,
  field,
  guest
}: {
  readonly options: Options;
  readonly expectation: string;
  readonly label: string;
  readonly field: string;
  readonly guest: GuestRunner;
},): Promise<void> {
  /**
   The script that runs one gate arm that must refuse.
   */
  const script = [
    'set -eu',
    `cd ${CRATE_DIR}`,
    'export PATH=/root/.cargo/bin:$PATH',
    `export MONOCHROMATIC_ZFS_FIXTURE_GUEST=${options.backend
      .hostnameOf(options.name)}`,
    `export MONOCHROMATIC_ZFS_FIXTURE_GATE_EXPECT=${expectation}`,
    `if cargo test --release --locked --lib ${GATE_ARM_FILTER} -- --ignored --nocapture > /root/${label}.log 2>&1; then status=0; else status=$?; fi`,
    `tail --lines=20 /root/${label}.log`,
    'test "$status" != 0',
    `grep --quiet '^MEASUREMENT gate ' /root/${label}.log`,
    `grep --quiet 'a module without ${field} passed the gate' /root/${label}.log`,
  ].join('\n');
  await guest({
    options,
    script,
    log: `${label}.log`,
    timeout: SUITE_TIMEOUT_MS
  });
}

/**
 Patch the built module's release text from `2.4.4-1` to `2.4.4-2` and reload it.
 The layout and every request number stay the approved module's by construction, so this arm shows only
 that no step reads the release string; it is not a second release.

 @param options - the run's options

 @param guest - the guest runner the arm scripts are sent through

 @example
 ```ts
 gateVersionArm({ options, guest, });
 ```
 */
export async function gateVersionArm({
  options,
  guest
}: {
  readonly options: Options;
  readonly guest: GuestRunner;
},): Promise<void> {
  /**
   The script that patches the module release text and reloads it.
   */
  const script = [
    'set -eu',
    'kernel="$(uname --kernel-release)"',
    'module="/lib/modules/$kernel/extra/zfs.ko"',
    'cp --archive "$module" /root/zfs.ko.approved',
    'python3 - "$module" <<\'PY\'',
    'import sys',
    'from pathlib import Path',
    'path = Path(sys.argv[1])',
    'data = path.read_bytes()',
    String.raw`old = b"2.4.4-1\x00"`,
    'if data.count(old) != 1:',
    '    raise SystemExit("the release text is not exactly once in the module")',
    String.raw`path.write_bytes(data.replace(old, b"2.4.4-2\x00"))`,
    'PY',
    'systemctl stop zfs-zed.service zfs-mount.service zfs-load-module.service 2>/dev/null || true',
    `export LD_LIBRARY_PATH=${OPENZFS_PREFIX}/lib`,
    `export PATH=${OPENZFS_PATH}`,
    // The run step leaves the delegated account's pool in place for its suite, and a loaded pool holds the module.
    'for pool in $(zpool list -H -o name 2>/dev/null); do zpool destroy -f "$pool"; done',
    ...loadTheBuiltModuleStep({ label: 'gate version arm', }),
    'test "$(cat /sys/module/zfs/version)" = 2.4.4-2',
  ].join('\n');
  await guest({
    options,
    script,
    log: 'gate-version-patch.log',
    timeout: SUITE_TIMEOUT_MS
  });
  await gateArm({
    options,
    expectation: 'compatible',
    label: 'gate-version-arm',
    guest,
  });
}

/**
 Swap `zi_iotype` and `zi_duration`, the two same-size members of `zinject_record`, rebuild the module,
 reboot, reload it, and expect the member refusal that names both offsets.
 The swap moves no total size and no other offset, which is the design's owed item 16.

 @param options - the run's options

 @param guest - the guest runner the arm scripts are sent through

 @param rebootGuest - the reboot the changed module needs

 @example
 ```ts
 gateChangeArm({ options, guest, rebootGuest, });
 ```
 */
export async function gateChangeArm({
  options,
  guest,
  rebootGuest
}: {
  readonly options: Options;
  readonly guest: GuestRunner;
  readonly rebootGuest: RebootGuest;
},): Promise<void> {
  await gateRed({
    options,
    expectation: 'member:dds_flags',
    label: 'gate-red-approved-layout',
    field: 'dds_flags',
    guest,
  });
  /**
   The script that swaps the two same-size members and rebuilds the module.
   */
  const patch = [
    'set -eu',
    `cd ${OPENZFS_SOURCE}`,
    'cp --archive include/sys/zfs_ioctl.h /root/zfs_ioctl.h.approved',
    "python3 - <<'PY'",
    'import re',
    'from pathlib import Path',
    'path = Path("include/sys/zfs_ioctl.h")',
    'text = path.read_text()',
    String.raw`pattern = re.compile(r"(?P<a>[ \t]*uint32_t[ \t]+zi_iotype;[^\n]*\n)(?P<b>[ \t]*int32_t[ \t]+zi_duration;[^\n]*\n)")`,
    'match = pattern.search(text)',
    'if match is None:',
    '    raise SystemExit("zi_iotype and zi_duration are not adjacent as expected")',
    'path.write_text(text[:match.start()] + match.group("b") + match.group("a") + text[match.end():])',
    'PY',
    'make --jobs=4 -C module > /root/zfs-module-swapped.log 2>&1',
    'make --jobs=4 -C module install >> /root/zfs-module-swapped.log 2>&1',
    'depmod --all',
  ].join('\n');
  await guest({
    options,
    script: patch,
    log: 'gate-change-patch.log',
    timeout: PREPARE_BUILD_TIMEOUT_MS
  });
  await rebootGuest(options,);
  /**
   The script that reloads the rebuilt module.
   */
  const load = [
    'set -eu',
    ...loadTheBuiltModuleStep({ label: 'gate change arm', }),
    'test -f /sys/kernel/btf/zfs',
    'cat /sys/module/zfs/version',
  ].join('\n');
  await guest({
    options,
    script: load,
    log: 'gate-change-load.log',
    timeout: RECORD_TIMEOUT_MS
  });
  await gateArm({
    options,
    expectation: 'member:zi_iotype',
    label: 'gate-change-arm',
    guest,
  });
}


//endregion The step 6 gate arms
