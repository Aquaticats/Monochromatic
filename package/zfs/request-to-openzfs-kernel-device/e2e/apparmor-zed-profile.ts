// Installing and checking the AppArmor `zed` profile with the wrapper's local rules in a guest.
//
// What:  installs the packaged `zed` profile in enforce mode together with the repository's local rules (filled in
//        for the guest checkout and root), and reads the kernel log for refusals of that profile in words.
// Why:  ZFS's event program starts the root half under the `zed` profile on the workstation, so a release that needs a
//        new AppArmor right must be red in the suite before it is installed. The guest had no `zed` profile, so the
//        suite could not see the missing rights for origin snapshots (doc/troubleshooting/
//        git-worktree-add-makes-a-plain-checkout-because-apparmor-stops-the-root-helper.md).

import {
  readFile,
} from 'node:fs/promises';
import { join, } from 'node:path';

import type {
  GuestRunner,
} from './the-command-a-guest-is-sent.ts';
import {
  RECORD_TIMEOUT_MS,
} from './the-guest-and-openzfs-paths.ts';
import type {
  Options,
} from './the-options-a-guest-run-names.ts';

//region The profile and its rules

/**
 How `curl` fetches the two profile files, whose checksums are proved afterwards.

 `curl` waits one second before its first retry and twice as long before each next one, so six retries last about a
 minute. Two of them lasted three seconds, and one share of run 52380126176 ended red on a server that answered 503
 that long.
 */
const PATIENT_DOWNLOAD_WORDS = '--fail --location --retry 6 --retry-all-errors --max-time 60';

/**
 The folder holding the repository's copy of the local `zed` rules and the packaged profile.
 The relative path is from this file under `package/zfs/request-to-openzfs-kernel-device/e2e`.
 */
const RULES_SOURCE = join(
  import.meta.dirname,
  '../../../git-policy/cli/doc/apparmor-zed-local-rules',
);

/**
 The local rules template text read once at module load.
 */
const RULES_TEMPLATE: string = await readFile(
  RULES_SOURCE,
  'utf8',
);

/**
 The packaged `zed` profile from the apparmor.d project, GPL-2.0-only, at the last release whose profile
 still uses `abi <abi/4.0>`, which Ubuntu 24.04's AppArmor 4.0.1 parser reads.
 */
export const ZED_PROFILE_URL =
  'https://raw.githubusercontent.com/roddhjav/apparmor.d/v0.4909.0/apparmor.d/profiles-s-z/zed';

/**
 The sha256 of that release's `zed` profile.
 */
export const ZED_PROFILE_SHA256 =
  '831228023b6cff8ffeb98acd414cddd41930c3c331245e22d2ee301a6539972b';

/**
 The address of the same release's `abstractions/disks-read`, which the profile includes and Ubuntu's package lacks.
 */
export const ZED_DISKS_READ_URL =
  'https://raw.githubusercontent.com/roddhjav/apparmor.d/v0.4909.0/apparmor.d/abstractions/disks-read';

/**
 The sha256 of that `disks-read` abstraction.
 */
export const ZED_DISKS_READ_SHA256 =
  '349ccd5fcce0feba944422e4f2a6e4407462c5d7726152bc0cb8b5b87456773d';

/**
 The guest file recording when the profile was installed, which the refusal check reads from.
 */
export const ZED_SUITE_START_FILE = '/root/zed-apparmor-since';

/**
 The variable that selects the red control: the local rules without the two origin snapshot folder lines.
 */
export const ZED_CONTROL_VARIABLE = 'CLI_GIT_ZFS_APPARMOR_CONTROL';

/**
 The value naming the control that takes the origin snapshot folder lines out, as the incident of 2026-12-26 had them.
 */
export const ZED_CONTROL_WITHOUT_ORIGIN_SNAPSHOT_RULES = 'without-origin-snapshot-rules';

/**
 The gut checkouts the suite makes: the add suite's fixture and the origin snapshot arm's checkout.
 */
export const ZED_GUEST_CHECKOUT_PATH_PATTERN =
  '/{home/zfs-step-10-fixture/monochromatic-git-checkout,frozenlooker/Monochromatic,zfs-other-guest-modules/*,root/sweep-*,root/removal-force-arm-*/checkout,root/mount-handler-adoption-*/checkout,root/zfs-doctor-fixture/checkout}';

/**
 The account homes the suite's checkouts belong to: root, the delegated account and the origin arm's accounts.
 */
export const ZED_GUEST_ACCOUNT_HOME_PATTERN = '/{root,home/ubuntu,home/frozenlooker}';

/**
 Fill the local rules for one guest's checkout and account.

 @param rules - the repository template text with `__CHECKOUT_PATH__` and `__ACCOUNT_HOME__`

 @param checkoutPath - the checkout's absolute path in the guest

 @param accountHome - that account's home in the guest

 @returns the rules text with both placeholders filled in

 @example
 ```ts
 fillZedLocalRules({ rules: zedLocalRulesTemplate(), checkoutPath: '/a', accountHome: '/root' });
 ```
 */
export function fillZedLocalRules({
  rules,
  checkoutPath,
  accountHome,
}: {
  readonly rules: string;
  readonly checkoutPath: string;
  readonly accountHome: string;
}): string {
  /**
   The rules with the checkout path filled.
   */
  const withCheckout = rules.replaceAll(
    '__CHECKOUT_PATH__',
    checkoutPath,
  );
  return withCheckout.replaceAll(
    '__ACCOUNT_HOME__',
    accountHome,
  );
}

/**
 The zed rule control table, whose method is bound into the named export.
 */
/**
 The shape of the zed rule control table.
 */
type ZedRuleControls = {
  readonly applyZedControl: (
    rules: string,
    control?: string,
  ) => string;
};

/**
 The zed rule control table, whose method is bound into the named export.
 */
const zedRuleControls: ZedRuleControls = {
  /**
   Take the two origin snapshot folder lines out of rules text for the control that must be red without them.

   @param rules - filled local rules

   @param control - value of the control variable, or empty text

   @returns the rules with both folder lines dropped when the control names it, otherwise unchanged
   */
  applyZedControl(
    rules: string,
    control: string = process.env[ZED_CONTROL_VARIABLE] ?? '',
  ): string {
    if (control !== ZED_CONTROL_WITHOUT_ORIGIN_SNAPSHOT_RULES)
      return rules;
    /**
     Every line of the rules text.
     */
    const lines: readonly string[] = rules.split(
      '\n',
    );
    /**
     The lines the control keeps.
     */
    const kept = lines.filter(function keeps(line: string,): boolean {
      return (!line.includes('git-worktree-clone-mount-sweeps/origin-snapshots/{,**} rwlk,'))
        && (!line.includes('git-worktree-origin-snapshot-mount-results/{,**} rwlk,'));
    },);
    return kept.join(
      '\n',
    );
  },
};

/**
 Take the two origin snapshot folder lines out of rules text for the control that must be red without them.

 @example
 ```ts
 applyZedControl(rules, 'without-origin-snapshot-rules');
 ```
 */
export const applyZedControl: ZedRuleControls['applyZedControl'] = zedRuleControls
  .applyZedControl
  .bind(zedRuleControls,);

/**
 The guest shell lines that install the packaged `zed` profile with the filled-in local rules in enforce mode.
 They write only inside the guest, under `/etc/apparmor.d`, and refuse if the profile does not answer `enforce`.

 @param rulesText - the filled-in local rules

 @returns shell lines for one guest script

 @example
 ```ts
 installZedProfileLines('  /a r,');
 ```
 */
export function installZedProfileLines(rulesText: string,): readonly string[] {
  /**
   The rules with the red control applied.
   */
  const rules = applyZedControl(rulesText,);
  return [
    'set -eu',
    'mkdir --parents /etc/apparmor.d/local /etc/apparmor.d/abstractions',
    `curl ${PATIENT_DOWNLOAD_WORDS} --output /etc/apparmor.d/zed ${ZED_PROFILE_URL}`,
    `printf '%s  %s\\n' ${ZED_PROFILE_SHA256} /etc/apparmor.d/zed | sha256sum --check --strict -`,
    // The workstation's profile carries attach_disconnected for paths of other mount namespaces; the flag file is not
    // read by Ubuntu's parser, so the flag goes into the profile text after its checksum was verified.
    `sed -i 's/^profile zed @{exec_path} {$/profile zed @{exec_path} flags=(attach_disconnected) {/' /etc/apparmor.d/zed`,
    `grep --quiet 'flags=(attach_disconnected)' /etc/apparmor.d/zed`,
    `curl ${PATIENT_DOWNLOAD_WORDS} --output /etc/apparmor.d/abstractions/disks-read ${ZED_DISKS_READ_URL}`,
    `printf '%s  %s\\n' ${ZED_DISKS_READ_SHA256} /etc/apparmor.d/abstractions/disks-read | sha256sum --check --strict -`,
    // Ubuntu's AppArmor tunables lack these variables that the apparmor.d profile and its abstraction use.
    String.raw`grep --quiet "^@{bin}=" /etc/apparmor.d/tunables/multiarch.d/site.local 2>/dev/null || printf '%s\n' '@{bin}=/{,usr/}bin' '@{tmp}=/tmp/ /tmp/user/@{uid}/' '@{pci}=pci@{hex4}:@{hex2}/**/' >> /etc/apparmor.d/tunables/multiarch.d/site.local`,
    'cat > /etc/apparmor.d/local/zed <<\'ZED_LOCAL_EOF\'',
    rules.trimEnd(),
    'ZED_LOCAL_EOF',
    'apparmor_parser --replace --skip-cache /etc/apparmor.d/zed',
    'grep --line-regexp \'zed (enforce)\' /sys/kernel/security/apparmor/profiles',
    // Clear the kernel ring so every refusal the check later reads happened during this suite.
    'dmesg --clear',
  ];
}

/**
 The shell lines that refuse a non-empty set of kernel AppArmor refusals of the `zed` profile, naming each in words.
 A refusal is printed as "AppArmor refused <operation> on <path> for <profile>: <mask>".

 @returns shell lines that exit nonzero when one refusal was logged

 @example
 ```ts
 refuseZedDenialsLines().join('\n');
 ```
 */
export function refuseZedDenialsLines(): readonly string[] {
  return [
    // Ubuntu 24.04's journalctl has no --kernel option, so the kernel ring, cleared when the profile was installed, is
    // the log of this suite's refusals.
    `if dmesg --time-format=iso | grep 'apparmor="DENIED".*profile="zed"' | grep --quiet .; then`,
    `  dmesg --time-format=iso | grep 'apparmor="DENIED".*profile="zed"' | tail --lines=40 | sed -E 's/.*operation="([^"]*)".*profile="([^"]*)".*name="([^"]*)".*denied_mask="([^"]*)".*/AppArmor refused \\1 on \\3 for \\2: \\4/' >&2`,
    '  echo "the zed profile refused access during the suite; the rules in package/git-policy/cli/doc/apparmor-zed-local-rules are missing a right" >&2',
    '  exit 1',
    'fi',
  ];
}

//endregion The profile and its rules

/**
 Write the local rules template for the test's own inspection.

 @returns the template text

 @example
 ```ts
 zedLocalRulesTemplate();
 ```
 */
export function zedLocalRulesTemplate(): string {
  return RULES_TEMPLATE;
}
