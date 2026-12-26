/**
 The crate test tasks the Rust tests check leaves out by name, each with why.

 A crate another check's task runs is not named here: the check finds that from the `BUILD` files. An entry stands for a
 crate a hosted Linux runner cannot test, or one whose tests another check runs under another task name, which `coveredBy`
 then names. A test that only fails is no exemption: it stays in the check and reads red.

 @module
 */

import type { CrateTestExemption, } from './ci-push-checks-rust-tests-targets.ts';

/**
 The left-out tasks. Of the Windows firewall's crates only one is here: the others hold tests or expectations compiled
 only for systems other than Windows, their speed tests among them, which no run on Windows can reach.
 */
export const CRATE_TEST_EXEMPTIONS: readonly CrateTestExemption[] = [
  {
    task: '//package/cargo-shadow/cli:test',
    reason: 'its test.push-check task runs the same suite',
    coveredBy: 'cargo-shadow-suite',
  },
  {
    task: '//package/forbidden-strings/cli:test',
    reason: 'a planted fault: no other check runs it either',
  },
  {
    task: '//package/windows-firewall/windows-access-rust:test',
    reason: 'every test of it also runs on Windows, in the Windows firewall tests check',
  },
];
