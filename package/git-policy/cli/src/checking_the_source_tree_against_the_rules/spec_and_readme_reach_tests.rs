//! What:
//!  The passage each piece of the ZFS route that was built ahead of the command
//!  that would reach it has in `SPEC.md` and in `README.md`,
//!  saying what is built and whether a command reaches it in this release.
//! Why:
//!  The release pass found steps 17 to 21 merged with no passage for any of
//!  them,
//!  so a reader of either document could not learn that the cancel command,
//!  the forced arm,
//!  the route's `doctor` checks,
//!  the boot units,
//!  Sanoid's coverage and the dependency repair exist,
//!  or that nothing reaches them
//!  (alpha.47's release pass,
//!  finding 8,
//!  and `doc/decision/zfs-route-later-pieces-built-ahead-unwired-and-up-to-64-rounds-at-once.md`).
//!  A later round that wires one of them must say so in both documents,
//!  and this control fails until it does.
//!  The markers are headings and whole sentences the passages carry,
//!  never a phrase a paragraph could hold by accident.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! for (const [topic, inSpec, inReadme] of reachPassages) {
//!   expect(spec).toContain(inSpec);
//!   expect(readme).toContain(inReadme);
//! }
//! ```

/// One piece built ahead of its command,
/// with the text each document carries for it.
struct ReachPassage {
    /// What the piece is,
    /// named as the release pass named it.
    topic: &'static str,
    /// The text `SPEC.md` carries for it.
    in_spec: &'static str,
    /// The text `README.md` carries for it.
    in_readme: &'static str,
}

/// The passages this release documents for the pieces built ahead of a command.
/// The cancel command's entry named its heading as one that said no command
/// reaches it;
/// the round that added the two management words edited that entry and the
/// settling command's beside it,
/// because both are reached now and the release still owes a reader a passage
/// for each.
/// The forced arm's entry is the third shape of that kind:
/// two forces reach the arm and the arm makes no ending,
/// so both documents say that rather than that no command reaches it.
/// The private-propagation step's entry is the fourth:
/// `boot-reconcile` and the default sweep call the step at their head now,
/// so both documents say which two modes reach it.
const REACH_PASSAGES: &[ReachPassage] = &[
    ReachPassage {
        topic: "the cancel command",
        in_spec: "#### The cancel command\n",
        in_readme: "run `git monochromatic-git-policy-cli cancel-worktree-removal -- topic`.",
    },
    ReachPassage {
        topic: "the settling command",
        in_spec: "#### The settling command\n",
        in_readme: "and this release's management grammar admits the command that settles it:",
    },
    ReachPassage {
        topic: "the forced arm and its never-end set",
        in_spec: "#### The forced arm, reached by two forces and ending the holders it names\n",
        in_readme: "The forced arm is built beside the cancel command and reached by `git worktree remove --force --force`.",
    },
    // What:     the route's `doctor` checks, which `doctor` reaches now.
    // Why:      The round that wired them says so in both documents, and a passage that went back to saying nothing reaches them is a finding.
    ReachPassage {
        topic: "the route's `doctor` checks",
        in_spec: "#### The ZFS route's checks\n",
        in_readme: "and `doctor` reaches them in this release:",
    },
    ReachPassage {
        topic: "the boot and shutdown units",
        in_spec: "#### The boot and shutdown units, and the one root mode that writes them",
        in_readme: "#### The boot and shutdown units, and the one root mode that writes them",
    },
    ReachPassage {
        topic: "the private-propagation step",
        in_spec: "#### The private-propagation step, reached by both sweeps",
        in_readme: "#### The private-propagation step, reached by both sweeps",
    },
    ReachPassage {
        topic: "the shutdown pass the gate's stop line runs",
        in_spec: "##### The shutdown pass the gate's stop line runs",
        in_readme: "#### The shutdown pass the gate's stop line runs",
    },
    ReachPassage {
        topic: "the doctor command's Sanoid coverage check",
        in_spec: "#### How `doctor` checks Sanoid coverage",
        in_readme: "#### How `doctor` checks Sanoid coverage",
    },
    ReachPassage {
        topic: "the clone route's repair and its watches",
        in_spec: "#### The clone route's repair and its watches, reached by the add's end",
        in_readme: "#### The clone route's repair and its watches, reached by the add's end",
    },
    ReachPassage {
        topic: "when the installed handler filters ZFS events",
        in_spec: "A skipped event exits 0 with the comparison and opens neither the ZFS device nor the run claim.",
        in_readme: "An event for another pool or a dataset outside that parent ends successfully without taking a claim.",
    },
    ReachPassage {
        topic: "the pending event sweep and boot reconciliation",
        in_spec: "An admitted pass removes the mark before enumerating.",
        in_readme: "Boot reconciliation clears the pending file and runs without waiting for the event claim.",
    },
];

/// What:
///  Both release documents say which commands reach each part of the route.
/// Why:
///  The plan's "SPEC.md passages" row asks each step for one,
///  and the release that merges a step is the one that owes it;
///  a passage deleted from one document fails here instead of being found by the
///  next pass.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// expect(missing).toEqual([]);
/// ```
#[test]
fn every_piece_built_ahead_has_its_passage_in_both_documents() {
    let spec: String = std::fs::read_to_string(concat!(env!("CARGO_MANIFEST_DIR"), "/SPEC.md"))
        .expect("the specification");
    let readme: String = std::fs::read_to_string(concat!(env!("CARGO_MANIFEST_DIR"), "/README.md"))
        .expect("the release's readme");
    for passage in REACH_PASSAGES {
        assert!(
            spec.contains(passage.in_spec),
            "SPEC.md carries no passage for {}: it needs {:?}",
            passage.topic,
            passage.in_spec
        );
        assert!(
            readme.contains(passage.in_readme),
            "README.md carries no passage for {}: it needs {:?}",
            passage.topic,
            passage.in_readme
        );
    }
}
