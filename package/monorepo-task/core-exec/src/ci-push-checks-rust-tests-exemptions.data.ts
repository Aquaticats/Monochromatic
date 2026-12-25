/**
 The crate test tasks the Rust tests check leaves out by name, each with why.

 A crate another check's task runs is not named here: the check finds that from the `BUILD` files. An entry stands for a
 crate a hosted Linux runner cannot test, or one whose tests another check runs under another task name, which `coveredBy`
 then names. A test that only fails is no exemption: it stays in the check and reads red.

 @module
 */

import type { CrateTestExemption, } from './ci-push-checks-rust-tests-targets.ts';

/**
 Why some of the Windows firewall's crates are not tested on Linux. The other crates of the firewall are: they hold tests
 or expectations compiled only for systems other than Windows, which no run on Windows can reach.
 */
const WINDOWS_FIREWALL_REASON = 'every test of it also runs on Windows, in the Windows firewall tests check';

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
    'rule-core-rust',
    'service-messages-rust',
    'windows-access-rust',
  ].map(function windowsFirewallCrate(name: string,): CrateTestExemption {
    return {
      task: `//package/windows-firewall/${name}:test`,
      reason: WINDOWS_FIREWALL_REASON,
    };
  },),
];
