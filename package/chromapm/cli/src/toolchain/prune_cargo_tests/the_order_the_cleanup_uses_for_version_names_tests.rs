//! What:
//! The controls of the order the cleanup uses over the version names of one tool:
//! four names that are a prefix and a whole number keep the two highest numbers whatever order the listing gave,
//! names the version order cannot tell apart are all kept,
//! and the dotted names the release read used as its control are unchanged.
//! Why:
//! The second-pass read of `0.2.7-alpha.35` met a store where the count kept an older build and deleted a newer one
//! (`doc/second-pass-read-of-0.2.7-alpha.35-of-2026-12-06.md` M2):
//! `compare_versions` answers Equal for `b1398` and `b1399`,
//! and a stable sort then keeps whichever two the file system listed first.
//! A control here states what the count must keep without any file system,
//! so the answer is the rule's own and not one machine's directory order.

/// Imports the sorted collection the removed names are compared in.
/// Why:
/// A removal list follows the listing order,
/// and what these controls state is which names go and not the order they go in.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // No import: `Set` is built in.
/// ```
use std::collections::BTreeSet;

/// Imports the rule under control,
/// the versions it is given,
/// and the two helpers the tests below state their inputs with.
use super::super::prune_cargo::PresentVersion;
use super::super::prune_cargo::plan_prune;
use super::super::prune_cargo::the_versions_the_pass_keeps::the_names_that_stay;
use super::{
    named,
    present,
};

/// What:
/// The version names `plan_prune` removes for one crate,
/// read from the removals it answers with.
/// Why:
/// Every control below asks the same question of a different listing,
/// and the set is what tells the controls apart from the order a removal list happens to hold.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function theRemovedVersions(removals: [string, string][]): Set<string> {
///   return new Set(removals.map(([, version]) => version));
/// }
/// ```
fn the_removed_versions(removals: &[(String, String)]) -> BTreeSet<String> {
    let mut versions: BTreeSet<String> = BTreeSet::new();
    for (_crate, version) in removals {
        versions.insert(version.clone());
    }
    return versions;
}

/// What:
/// The two listing orders the release read's fixture met:
/// one the file system gave for the machine-wide store,
/// and the same four names in the reverse order.
/// Why:
/// The count is the same set of names in both,
/// so an answer that depends on the order is the fault this control is about.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const THE_TWO_LISTING_ORDERS = [['b1391', 'b1398', 'b1392', 'b1399'], ['b1399', 'b1398', 'b1392', 'b1391']];
/// ```
const THE_TWO_LISTING_ORDERS: [[&str; 4]; 2] = [
    ["b1391", "b1398", "b1392", "b1399"],
    ["b1399", "b1398", "b1392", "b1391"],
];

/// What:
/// The two highest build numbers of the four stay beside the pinned one,
/// in both listing orders.
/// Why:
/// `b1398` and `b1399` are builds 1398 and 1399 of the same prefix,
/// and the two newest are those two,
/// while `b1399` is pinned as well and stays whatever the count says.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// for (const listing of THE_TWO_LISTING_ORDERS) {
///   const removed = planPrune(present([['llamacpp-rocm', listing]]), named([['llamacpp-rocm', ['b1399']]]));
///   expect(theRemovedVersions(removed)).toEqual(new Set(['b1391', 'b1392']));
/// }
/// ```
#[test]
fn the_four_build_numbered_names_keep_the_two_highest_numbers_in_both_listing_orders() {
    for listing in THE_TWO_LISTING_ORDERS {
        let found = present(&[("llamacpp-rocm", &listing)]);
        let removals = plan_prune(&found, &named(&[("llamacpp-rocm", &["b1399"])]));
        assert_eq!(
            the_removed_versions(&removals),
            BTreeSet::from(["b1391".to_string(), "b1392".to_string()]),
            "the two highest build numbers and the pinned one stay, whatever the listing order: {listing:?} \
             {removals:?}"
        );
    }
}

/// What:
/// The same four names with the oldest one pinned:
/// the two highest numbers stay beside it and only `b1392` goes,
/// in both listing orders.
/// Why:
/// This is the release read's second fixture,
/// where the pin was `b1391` and the order was `b1399 b1398 b1392 b1391`;
/// the answer then followed the order and not the numbers,
/// while a pin keeps `b1391` under either order.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// for (const listing of THE_TWO_LISTING_ORDERS) {
///   const removed = planPrune(present([['llamacpp-rocm', listing]]), named([['llamacpp-rocm', ['b1391']]]));
///   expect(theRemovedVersions(removed)).toEqual(new Set(['b1392']));
/// }
/// ```
#[test]
fn the_four_build_numbered_names_keep_the_two_highest_numbers_beside_an_older_pin() {
    for listing in THE_TWO_LISTING_ORDERS {
        let found = present(&[("llamacpp-rocm", &listing)]);
        let removals = plan_prune(&found, &named(&[("llamacpp-rocm", &["b1391"])]));
        assert_eq!(
            the_removed_versions(&removals),
            BTreeSet::from(["b1392".to_string()]),
            "the two highest build numbers stay beside the pinned oldest one, whatever the listing order: \
             {listing:?} {removals:?}"
        );
    }
}

/// What:
/// Three git revisions,
/// whose names are 40 hexadecimal digits and which the version order calls Equal,
/// are all kept.
/// Why:
/// The order cannot tell which of them is the newer,
/// so a name deleted as one of the two oldest would be a version deleted for being outside a count that never placed it;
/// one of them is pinned,
/// which keeps it whatever the count says.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const revisions = ['0123456789abcdef0123456789abcdef01234567', '89abcdef0123456789abcdef0123456789abcdef', 'fedcba9876543210fedcba9876543210fedcba98'];
/// const found = present([['slint', revisions]]); const removals = planPrune(found, named([['slint', [revisions[1]]]]));
/// expect(removals).toEqual([]);
/// ```
#[test]
fn three_names_the_version_order_cannot_sort_are_all_kept() {
    let revisions: [&str; 3] = [
        "0123456789abcdef0123456789abcdef01234567",
        "89abcdef0123456789abcdef0123456789abcdef",
        "fedcba9876543210fedcba9876543210fedcba98",
    ];
    let found = present(&[("slint", &revisions)]);
    let removals = plan_prune(&found, &named(&[("slint", &[revisions[1]])]));
    assert_eq!(
        the_removed_versions(&removals),
        BTreeSet::new(),
        "no revision is deleted for being outside a count that cannot place it: {removals:?}"
    );
}

/// What:
/// Three names of no number at all are all kept.
/// Why:
/// `alpha` and `beta` are one version to the version order,
/// and so is `gamma`,
/// and nothing in a name tells the cleanup which of them is the newer,
/// so the count cannot say that any of them is outside its two.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const removals = planPrune(present([['uv', ['alpha', 'beta', 'gamma']]]), named([]));
/// expect(removals).toEqual([]);
/// ```
#[test]
fn three_names_of_no_number_are_all_kept() {
    let found = present(&[("uv", &["alpha", "beta", "gamma"])]);
    let removals = plan_prune(&found, &named(&[]));
    assert_eq!(
        the_removed_versions(&removals),
        BTreeSet::new(),
        "no name of no number goes for being outside a count that cannot place it: {removals:?}"
    );
}

/// What:
/// The release read's own control is unchanged:
/// the dotted names `1.0.1 1.0.2 1.0.8 1.0.9` with `1.0.9` pinned keep the two newest,
/// and `1.0.1` and `1.0.2` go.
/// Why:
/// The order the version numbers give is what a person reads as "newest",
/// and the change this control sits beside must not touch a tool whose names it can already order.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// for (const listing of [['1.0.1', '1.0.2', '1.0.8', '1.0.9'], ['1.0.9', '1.0.8', '1.0.2', '1.0.1']]) {
///   const removed = planPrune(present([['uv', listing]]), named([['uv', ['1.0.9']]]));
///   expect(theRemovedVersions(removed)).toEqual(new Set(['1.0.1', '1.0.2']));
/// }
/// ```
#[test]
fn the_dotted_names_keep_the_two_newest_and_the_older_two_go() {
    for listing in [
        ["1.0.1", "1.0.2", "1.0.8", "1.0.9"],
        ["1.0.9", "1.0.8", "1.0.2", "1.0.1"],
    ] {
        let found = present(&[("uv", &listing)]);
        let removals = plan_prune(&found, &named(&[("uv", &["1.0.9"])]));
        assert_eq!(
            the_removed_versions(&removals),
            BTreeSet::from(["1.0.1".to_string(), "1.0.2".to_string()]),
            "the two newest dotted names and the pinned one stay: {listing:?} {removals:?}"
        );
    }
}

/// What:
/// The names the keep rule keeps only for want of an order are the ones a run says one line about,
/// and a pinned name is not one of them.
/// Why:
/// A name that is kept because a lock pins it has the lock for its reason,
/// so a line saying the order could not place it would name a reason that is not the one it stayed for;
/// the answer is what the walk and the `cargo` route both print their one line from.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const revisions = ['0123456789abcdef0123456789abcdef01234567', '89abcdef0123456789abcdef0123456789abcdef', 'fedcba9876543210fedcba9876543210fedcba98'];
/// const versions = revisions.map((version) => ({ version, finished: true }));
/// expect(theNamesThatStay(versions, undefined).cannotOrder).toEqual(new Set(revisions));
/// expect(theNamesThatStay(versions, new Set([revisions[1]])).cannotOrder).toEqual(new Set([revisions[0], revisions[2]]));
/// ```
#[test]
fn the_names_the_rule_keeps_for_want_of_an_order_are_the_ones_a_run_names() {
    let revisions: [&str; 3] = [
        "0123456789abcdef0123456789abcdef01234567",
        "89abcdef0123456789abcdef0123456789abcdef",
        "fedcba9876543210fedcba9876543210fedcba98",
    ];
    let mut versions: Vec<PresentVersion> = Vec::new();
    for revision in revisions {
        versions.push(PresentVersion {
            version: revision.to_string(),
            finished: true,
        });
    }
    let every_name: BTreeSet<String> = the_names_that_stay(&versions, None).cannot_order;
    assert_eq!(
        every_name,
        BTreeSet::from([
            revisions[0].to_string(),
            revisions[1].to_string(),
            revisions[2].to_string()
        ]),
        "every revision is one the order cannot place against the others"
    );
    let pinned: BTreeSet<String> = BTreeSet::from([revisions[1].to_string()]);
    let unpinned_names: BTreeSet<String> =
        the_names_that_stay(&versions, Some(&pinned)).cannot_order;
    assert_eq!(
        unpinned_names,
        BTreeSet::from([revisions[0].to_string(), revisions[2].to_string()]),
        "the pinned revision stays for the lock's reason, so no line claims the order kept it"
    );
}
