//! The units pass must leave an entire target with an incomplete listing alone.
//! A Dylint profile past the walk's depth in one checkout used to stop all other checkouts
//! and the shared base with a claim that time had run out.
//!
//! `units_in` runs the production dispatcher with a disposable checkout and state directory.
//! The controls distinguish a local refusal from a real cut and exercise the shared base too.

use std::{
    collections::HashSet,
    fs,
    path::{
        Path,
        PathBuf,
    },
    time::Duration,
};

use crate::lean_build_trees::PROFILE_DEPTH;
use crate::lean_identity::Deadline;
use crate::lean_progress::{
    LongPass,
    Progress,
};
use crate::lean_run::{
    Mechanism,
    MechanismReport,
    RunContext,
    RunOptions,
    run_mechanism,
};
use crate::lean_rustup_toolchains::Pins;
use crate::lean_test_support::{
    ANSWER_WITHIN,
    a_deadline_that_does_not_pass,
    make_profile,
    make_tree,
    real_environment,
};
use crate::test_scratch::scratch;

/// What:
/// Run the units pass with a known starting position and clock.
/// Why:
/// A timeout must preserve the previous position.
/// A local refusal must let the pass finish.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const unitsIn = (checkout, deadline, after) => runMechanism("units", { checkout, deadline, after });
/// ```
fn units_in(
    checkout: &Path,
    deadline: Deadline,
    after: Option<PathBuf>,
) -> MechanismReport {
    let mut progress = Progress::default();
    progress.set(LongPass::Units, after);
    let options = RunOptions {
        dry_run: true,
        only: vec![Mechanism::Units],
        deadline: ANSWER_WITHIN,
        start: checkout.to_path_buf(),
    };
    let background = crate::lean_build_folders::BackgroundRemovals::new();
    let context = RunContext {
        options: &options,
        deadline,
        environment: &real_environment(),
        checkouts: &[checkout.to_path_buf()],
        pinned: &Pins::from_names(&HashSet::new()),
        base: Some(&checkout.join("base")),
        rustup_home: checkout,
        progress: &progress,
        background: &background,
    };
    return run_mechanism(Mechanism::Units, &context);
}

/// The checkout walk has to finish a target before any profile inside it can be judged.
/// One Dylint library under a dated toolchain crossed that boundary on the workstation.
#[test]
fn a_deep_checkout_profile_keeps_only_its_target_and_reports_why() {
    let _own_state = crate::test_scratch::stated_state_directory::own();
    let root = scratch();
    let checkout = root.path();
    let target = checkout.join("target");
    let shallow = make_profile(&target, "debug");
    let mut libraries = target.clone();
    for level in 0..PROFILE_DEPTH {
        libraries = libraries.join(format!("level{level}"));
    }
    assert_eq!(
        libraries
            .strip_prefix(&target)
            .expect("inside the target")
            .components()
            .count(),
        PROFILE_DEPTH
    );
    let deep = make_profile(&libraries, "release");
    let other = make_profile(&checkout.join("package/category/name/target"), "debug");
    let shared = make_tree(&checkout.join("base"), "ab/00000000000001", None);
    let report = units_in(checkout, a_deadline_that_does_not_pass(), None);
    let lines = report.lines.join("\n");
    let reachable = [other, shared.join("debug")];
    let count = reachable.len();
    assert!(
        lines.contains(&format!("{count} of {count} profile directories read")),
        "{lines}"
    );
    assert!(lines.contains(&deep.display().to_string()), "{lines}");
    assert!(lines.contains("deeper than"), "{lines}");
    assert!(!lines.contains("deadline passed"), "{lines}");
    assert_eq!(report.resume_after, None);
    assert!(shallow.is_dir() && deep.is_dir());
    fs::rename(&deep, checkout.join("moved-library")).expect("move the cause outside target");
    let recovered = units_in(checkout, a_deadline_that_does_not_pass(), None);
    let count_with_shallow = count + usize::from(shallow.is_dir());
    let resumed = recovered.lines.join("\n");
    assert!(
        resumed.contains(&format!(
            "{count_with_shallow} of {count_with_shallow} profile directories read"
        )),
        "{resumed}"
    );
    assert!(!resumed.contains("deeper than"), "{resumed}");
}

/// The same checkout target still stops the whole listing when the clock really has expired.
#[test]
fn a_dylint_libraries_profile_four_levels_below_a_checkout_target_is_listed() {
    let _own_state = crate::test_scratch::stated_state_directory::own();
    let root = scratch();
    let checkout = root.path();
    let libraries = checkout
        .join("target")
        .join("dylint")
        .join("libraries")
        .join("monochromatic-lint-closure-0000000000000001");
    let profile = make_profile(&libraries, "release");
    assert_eq!(
        profile
            .strip_prefix(checkout.join("target"))
            .expect("inside the target")
            .components()
            .count(),
        4
    );
    let report = units_in(checkout, a_deadline_that_does_not_pass(), None);
    let lines = report.lines.join("\n");
    assert!(
        lines.contains("1 of 1 profile directories read"),
        "the dylint libraries profile was not listed: {lines}"
    );
    assert!(!lines.contains("deeper than"), "{lines}");
}

#[test]
fn a_checkout_profile_listing_cut_by_the_deadline_keeps_its_starting_position() {
    let _own_state = crate::test_scratch::stated_state_directory::own();
    let root = scratch();
    let previous = make_profile(&root.path().join("target"), "debug");
    let report = units_in(
        root.path(),
        Deadline::after(Duration::ZERO),
        Some(previous.clone()),
    );
    assert_eq!(report.resume_after, Some(previous));
    let lines = report.lines.join("\n");
    assert!(
        lines.contains("the deadline passed while listing"),
        "{lines}"
    );
    assert!(!lines.contains("profile directories read"), "{lines}");
}
