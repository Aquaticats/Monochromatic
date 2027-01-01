import {
  ok,
  strictEqual,
} from 'node:assert/strict';

import { join, } from 'node:path';

import {
  ZED_CONTROL_WITHOUT_ORIGIN_SNAPSHOT_RULES,
  ZED_DISKS_READ_SHA256,
  ZED_DISKS_READ_URL,
  ZED_PROFILE_SHA256,
  ZED_PROFILE_URL,
  applyZedControl,
  fillZedLocalRules,
  installZedProfileLines,
  refuseZedDenialsLines,
  zedLocalRulesTemplate,
} from './apparmor-zed-profile.ts';

/**
 Checks the zed AppArmor profile lines, its checksums and the control without the origin snapshot rules.

 @example
 ```ts
 holdsZedProfileClaims();
 ```
 */
export function holdsZedProfileClaims(): void {
  // The zed profile comes from the apparmor.d project at a pinned release with its checksum, filled with the guest's paths.
    /**
     The guest local rules filled with the fixture paths.
     */
  const rules = fillZedLocalRules({
    rules: zedLocalRulesTemplate(),
    checkoutPath: '/home/zfs-step-10-fixture/monochromatic-git-checkout',
    accountHome: '/root',
  },);
  ok(
    !rules.includes('__CHECKOUT_PATH__'),
    'the checkout placeholder is filled',
  );
  ok(
    !rules.includes('__ACCOUNT_HOME__'),
    'the account placeholder is filled',
  );
  ok(
    rules.includes('/home/zfs-step-10-fixture/monochromatic-git-checkout/.claude/worktrees/'),
    'the checkout path is the guest one',
  );
  ok(
    rules.includes('/root/.cache/monochromatic-git-policy-cli-staging-'),
    'the account home is the guest one',
  );
  ok(
    rules.includes('@{run}/git-worktree-clone-mount-sweeps/origin-snapshots/{,**} rwlk,'),
    'origin snapshots folder is allowed',
  );
  ok(
    rules.includes('@{run}/git-worktree-origin-snapshot-mount-results/{,**} rwlk,'),
    'origin snapshot results folder is allowed',
  );
  ok(
    rules.includes('mount -> @{run}/git-worktree-clone-mount-sweeps/origin-snapshots/**,'),
    'origin snapshot mounts are allowed',
  );
  ok(
    rules.includes('umount @{run}/git-worktree-clone-mount-sweeps/origin-snapshots/**,'),
    'origin snapshot unmounts are allowed',
  );
    /**
     Shell lines installing the zed profile.
     */
  const lines = installZedProfileLines(rules,);
    /**
     The profile install lines joined for substring checks.
     */
  const joined = lines.join('\n',);
  ok(
    joined.includes(ZED_PROFILE_URL),
    'the profile is fetched from the pinned apparmor.d release',
  );
  ok(
    joined.includes(ZED_PROFILE_SHA256),
    'the profile checksum is beside its address',
  );
  ok(
    joined.includes(ZED_DISKS_READ_URL),
    'the abstraction the profile includes is fetched too',
  );
  ok(
    joined.includes(ZED_DISKS_READ_SHA256),
    'the abstraction checksum is checked',
  );
  ok(
    joined.includes('apparmor_parser --replace --skip-cache /etc/apparmor.d/zed'),
    'the profile is loaded',
  );
  ok(
    joined.includes('dmesg --clear'),
    'the kernel log is cleared at the suite start',
  );
    /**
     The refusal check shell lines joined.
     */
  const check = refuseZedDenialsLines()
    .join('\n',);
  ok(
    check.includes('apparmor="DENIED".*profile="zed"'),
    'the check reads only zed refusals',
  );
  ok(
    check.includes('AppArmor refused'),
    'a refusal is printed in words',
  );
  ok(
    !check.includes('--since'),
    'the check does not read from a fixed date',
  );
    /**
     The rules with the origin snapshot rules taken out.
     */
  const minus = applyZedControl(
    rules,
    ZED_CONTROL_WITHOUT_ORIGIN_SNAPSHOT_RULES,
  );
  ok(
    !minus.includes('git-worktree-clone-mount-sweeps/origin-snapshots/{,**} rwlk,'),
    'the control takes the origin snapshots folder line out',
  );
  ok(
    !minus.includes('git-worktree-origin-snapshot-mount-results/{,**} rwlk,'),
    'the control takes the results folder line out',
  );
  ok(
    minus.includes('mount -> @{run}/git-worktree-clone-mount-sweeps/origin-snapshots/**,'),
    'the control keeps the mount line',
  );
  strictEqual(
    rules.trim(),
    applyZedControl(
      rules,
      'other',
    )
      .trim(),
    'no control leaves the rules unchanged',
  );
}
