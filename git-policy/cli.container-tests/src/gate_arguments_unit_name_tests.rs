//! Sidecar unit controls for the gate unit name and timestamp.

use super::{
    LocalParts,
    gate_label_on_main_tip,
    gate_label_problems,
    gate_label_stem,
    gate_unit_name,
    local_stamp,
    local_stamp_from_parts,
    local_stamp_now,
};
use std::time::UNIX_EPOCH;

/// Labels accept short kebab-case and refuse empty or foreign characters.
#[test]
fn labels_accept_kebab_case_and_refuse_other_shapes() {
    assert!(gate_label_problems("wrapper-next-alpha-on-47eb745abb").is_empty());
    assert!(gate_label_problems("").join("\n").contains("empty"));
    for bad in ["Wrapper", "a label", "a_label", "a.b"] {
        let problems: Vec<String> = gate_label_problems(bad);
        assert_eq!(problems.len(), 1, "label {bad}");
        assert!(problems[0].contains("lowercase letters, digits and hyphens"));
        assert!(problems[0].contains("parallel-rounds-rebuilt-note"));
    }
}

/// Timestamps pad every part and name the sign of west and east offsets.
#[test]
fn stamps_pad_every_part_and_spell_the_offset_sign() {
    let utc = LocalParts {
        year: 2026,
        month: 11,
        day: 10,
        hour: 18,
        minute: 2,
        second: 3,
        offset_minutes_west: 0,
    };
    assert_eq!(local_stamp_from_parts(&utc), "20261110T180203+0000");
    let west = LocalParts {
        year: 2026,
        month: 1,
        day: 2,
        hour: 3,
        minute: 4,
        second: 5,
        offset_minutes_west: 300,
    };
    assert_eq!(local_stamp_from_parts(&west), "20260102T030405-0500");
    let east = LocalParts {
        year: 2026,
        month: 7,
        day: 1,
        hour: 23,
        minute: 30,
        second: 0,
        offset_minutes_west: -330,
    };
    assert_eq!(local_stamp_from_parts(&east), "20260701T233000+0530");
}

/// Converting a moment through the system zone keeps the stamp shape.
#[test]
fn system_stamp_keeps_the_stamp_shape() {
    let shape = local_stamp_from_parts(&LocalParts {
        year: 2000,
        month: 1,
        day: 2,
        hour: 3,
        minute: 4,
        second: 5,
        offset_minutes_west: 0,
    });
    let epoch_stamp: String = match local_stamp(UNIX_EPOCH) {
        Ok(found) => found,
        Err(error) => panic!("epoch stamp failed: {}", error.message()),
    };
    assert_eq!(epoch_stamp.len(), shape.len());
    assert!(epoch_stamp.contains('T'));
    let current: String = match local_stamp_now() {
        Ok(found) => found,
        Err(error) => panic!("current stamp failed: {}", error.message()),
    };
    assert_eq!(current.len(), shape.len());
    assert!(current.contains('T'));
}

/// Unit names and main-tip labels compose the prefix,
/// label,
/// stamp and sha.
#[test]
fn names_and_labels_compose_their_parts() {
    assert_eq!(
        gate_unit_name("wrapper-next-alpha", "20261110T180203-0500"),
        "gpc-gate-wrapper-next-alpha-20261110T180203-0500"
    );
    assert_eq!(
        gate_label_stem("gate-wrapper-next-alpha"),
        "wrapper-next-alpha"
    );
    assert_eq!(gate_label_stem("wrapper-next-alpha"), "wrapper-next-alpha");
    assert_eq!(
        gate_label_stem("/repo/.claude/worktrees/gate-wrapper-next-alpha/"),
        "wrapper-next-alpha"
    );
    assert_eq!(gate_label_stem("gate-"), "");
    assert_eq!(gate_label_stem("/"), "/");
    assert_eq!(
        gate_label_on_main_tip("gate-wrapper-next-alpha", "47eb745abb"),
        "wrapper-next-alpha-on-47eb745abb"
    );
    assert!(
        gate_label_problems(&gate_label_on_main_tip(
            "gate-wrapper-next-alpha",
            "47eb745abb"
        ))
        .is_empty()
    );
}
