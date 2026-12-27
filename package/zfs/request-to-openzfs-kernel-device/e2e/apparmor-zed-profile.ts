// Installing and checking the AppArmor `zed` profile with the wrapper's local rules in a guest.
//
// What:  installs the packaged `zed` profile in enforce mode together with the repository's local rules (filled in
//        for the guest checkout and root), and reads the kernel log for refusals of that profile in words.
// Why:  ZFS's event program starts the root half under the `zed` profile on the workstation, so a release that needs a
//        new AppArmor right must be red in the suite before it is installed. The guest had no `zed` profile, so the
//        suite could not see the missing rights for origin snapshots (doc/troubleshooting/
//        git-worktree-add-makes-a-plain-checkout-because-apparmor-stops-the-root-helper.md).

import {
  readFileSync,
  writeFileSync,
  mkdirSync,
} from 'node:fs';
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
 The folder holding the repository's copy of the local `zed` rules and the packaged profile.
 The relative path is from this file under `package/zfs/request-to-openzfs-kernel-device/e2e`.
 */
const RULES_SOURCE = join(
  import.meta.dirname,
  '../../../git-policy/cli/asset/apparmor/zed.local',
);

/**
 The packaged `zed` profile text from the apparmor.d project, GPL-2.0-only.
 Ubuntu 24.04's `apparmor-profiles` does not ship it, so the suite carries a copy beside the rules.
 */
const ZED_PROFILE_SOURCE = join(
  import.meta.dirname,
  'zed.apparmor-profile',
);

/**
 Fill the local rules for one guest's checkout and account.

 @param rules - the repository template text with `__CHECKOUT_PATH__` and `__ACCOUNT_HOME__`
 @param checkoutPath - the checkout's absolute path in the guest
 @param accountHome - that account's home in the guest

 @returns the rules text with both placeholders filled in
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
  return rules
    .replaceAll('__CHECKOUT_PATH__', checkoutPath,)
    .replaceAll('__ACCOUNT_HOME__', accountHome,);
}

/**
 The guest shell lines that install the packaged `zed` profile with the filled-in local rules in enforce mode.
 They write only inside the guest, under `/etc/apparmor.d`, and refuse if the profile does not answer `enforce`.

 @param rulesText - the filled-in local rules

 @returns shell lines for one guest script
 */
export function installZedProfileLines(rulesText: string,): readonly string[] {
  return [
    'set -eu',
    'mkdir --parents /etc/apparmor.d/local /etc/apparmor/flags.d',
    'cat > /etc/apparmor.d/zed <<\'ZED_PROFILE_EOF\'',
    readFileSync(ZED_PROFILE_SOURCE, 'utf8',)
      .trimEnd(),
    'ZED_PROFILE_EOF',
    'cat > /etc/apparmor.d/local/zed <<\'ZED_LOCAL_EOF\'',
    rulesText.trimEnd(),
    'ZED_LOCAL_EOF',
    // The holder scan reads files of other mount namespaces; the flag file keeps that across a profile reload.
    'printf \'%s\\n\' \'zed attach_disconnected\' > /etc/apparmor/flags.d/zed.conf',
    'apparmor_parser --replace --skip-cache /etc/apparmor.d/zed',
    'grep --line-regexp \'zed (enforce)\' /sys/kernel/security/apparmor/profiles',
  ];
}

/**
 Install the rules and the profile on one guest.

 @param options - guest and backend
 @param guest - the guest runner
 @param rulesText - the filled-in local rules
 */
export async function installZedProfile({
  options,
  guest,
  rulesText,
}: {
  readonly options: Options;
  readonly guest: GuestRunner;
  readonly rulesText: string;
},): Promise<void> {
  await guest({
    options,
    script: installZedProfileLines(rulesText,)
      .join('\n',),
    log: 'guest-apparmor-zed-install.log',
    timeout: RECORD_TIMEOUT_MS,
  },);
}

/**
 The shell lines that refuse a non-empty set of kernel AppArmor refusals of the `zed` profile, naming each in words.
 A refusal is printed as "AppArmor refused <operation> on <path> for <profile>: <mask>".

 @param since - journal read bound, as `--since` takes

 @returns shell lines that exit nonzero when one refusal was logged
 */
export function refuseZedDenialsLines(since: string,): readonly string[] {
  return [
    `if journalctl --kernel --no-hostname --output=cat --since ${since} --no-pager 2>/dev/null | grep --quiet 'apparmor="DENIED".*profile="zed"'; then`,
    `  journalctl --kernel --no-hostname --output=cat --since ${since} --no-pager 2>/dev/null | grep 'apparmor="DENIED".*profile="zed"' | sed -E 's/.*operation="([^"]*)".*profile="([^"]*)".*name="([^"]*)".*denied_mask="([^"]*)".*/AppArmor refused \\1 on \\3 for \\2: \\4/' >&2`,
    '  echo "the zed profile refused access during the suite; the rules in package/git-policy/cli/asset/apparmor/zed.local are missing a right" >&2',
    '  exit 1',
    'fi',
  ];
}

//endregion The profile and its rules

/**
 Write the local rules template for the test's own inspection.

 @returns the template text
 */
export function zedLocalRulesTemplate(): string {
  return readFileSync(RULES_SOURCE, 'utf8',);
}

/**
 Write a filled-in copy beside the work folder, for a check that reads it.

 @param path - file to write
 @param text - filled rules text
 */
export function writeRulesCopy(path: string, text: string,): void {
  mkdirSync(join(path, '..',), { recursive: true, },);
  writeFileSync(path, text, { mode: 0o644, },);
}
