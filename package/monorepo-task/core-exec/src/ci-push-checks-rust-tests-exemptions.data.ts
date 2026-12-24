/**
 The crate test tasks the Rust tests check leaves out by name, each with why.

 A crate another check's task runs is not named here: the check finds that from the `BUILD` files. An entry stands for a
 crate a hosted Linux runner cannot test, or one whose tests another check runs under another task name, which `coveredBy`
 then names. A test that only fails is no exemption: it stays in the check and reads red.

 @module
 */

import type { CrateTestExemption, } from './ci-push-checks-rust-tests-targets.ts';

/**
 Why the Windows firewall's crates are not tested on Linux.
 */
const WINDOWS_FIREWALL_REASON = 'the Windows firewall runs on Windows, and its crates are tested there by a check of their own';

/**
 The left-out tasks.
 */
export const CRATE_TEST_EXEMPTIONS: readonly CrateTestExemption[] = [
  {
    task: '//package/cargo-shadow/cli:test',
    reason: 'its test.push-check task runs the same suite',
    coveredBy: 'cargo-shadow-suite',
  },
  ...[
    'command-app',
    'pop-up-app',
    'rule-core-rust',
    'service-app',
    'service-messages-rust',
    'windows-access-rust',
  ].map(function windowsFirewallCrate(name: string,): CrateTestExemption {
    return {
      task: `//package/windows-firewall/${name}:test`,
      reason: WINDOWS_FIREWALL_REASON,
    };
  },),
];
