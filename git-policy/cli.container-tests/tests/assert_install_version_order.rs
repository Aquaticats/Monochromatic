//! What:
//!  Rust controls for the install release floor and machine-global lock version
//!  order captured from `native-install.unit.test.ts`.
//! Why:
//!  The floor decides the root-mode check by a release's place,
//!  and equal or newer machine-global lock rows stay untouched through the installer.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! // import './native-install.unit.test.ts';
//! ```

use monochromatic_empty_home as _;

/// Import this suite's captured-case readers and checks.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import './assert_install_version_order_support/mod.ts';
/// ```
#[path = "assert_install_version_order_support/mod.rs"]
mod assert_install_version_order_support;
/// Import the disposable install fixture programs directly for the machine-global lock rows test.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { createInstallFixture } from './stand-in-install-programs-for-tests.ts';
/// ```
#[path = "install_execution_cases/install_execution_fixture_programs.rs"]
mod install_execution_fixture_programs;

/// What:
///  `the_floor_rule_is_documented_and_decides_unlisted_releases_by_their_place`
///  checks every captured root-mode floor answer and the Rust rule sentence.
/// Why:
///  The floor alone decides the root-mode check,
///  including for a release no witness-list entry names,
///  and the Rust module states that rule.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// expect(releaseAnswersTheRootModes({ version: '0.6.1-alpha.99' })).toBe(true);
/// expect(steps).toContain('The floor alone decides the skip');
/// ```
#[test]
fn the_floor_rule_is_documented_and_decides_unlisted_releases_by_their_place() {
    assert_install_version_order_support::floor_rule_cases::check_the_floor_rule_and_captured_answers();
}

/// What:
///  `machine_global_lock_equal_and_newer_rows_are_left_alone_through_the_installer`
///  replays the captured equal and newer machine-global lock rows through the installer fixture.
/// Why:
///  Both rows keep status zero,
///  leave the lock byte-identical and record no chromapm call.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// for (const globalLocked of ['0.6.1-alpha.46', '0.6.1-alpha.47'])
///   expect(await recordedCalls({ fileName: 'chromapm.jsonl' })).toEqual([]);
/// ```
#[test]
fn machine_global_lock_equal_and_newer_rows_are_left_alone_through_the_installer() {
    assert_install_version_order_support::machine_global_lock_install_cases::check_machine_global_lock_equal_and_newer_rows();
}
