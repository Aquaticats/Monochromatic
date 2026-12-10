//! What:
//!  The pin that the removal's command path reads the one moment its records
//!  carry through the reader a control can call,
//!  and never through the millisecond spelling that reader replaced.
//! Why:
//!  The alpha.55 release's fix for issue 6669's first cause is one word on one
//!  line:
//!  the origin cleanup record's `startedAt` field and the plan's `started=` field
//!  must carry the whole-second offset spelling their readers accept,
//!  and the path that opens the ZFS device is the only caller
//!  (`removal_command_path.rs`).
//!  Its two controls call the reader itself,
//!  so they stay green if the command path goes back to `now_iso()`,
//!  which is exactly issue 6669's first cause,
//!  and no host control can reach the line:
//!  the caller opens `/dev/zfs` first
//!  (the alpha.55 read's M4).
//!  So the wiring is held here,
//!  over the file's own text,
//!  and the guest arm that would prove the same thing is the removal's own.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! // the file names the reader twice: its definition and its one call
//! expect(theCommandPath.match(/the_moment_the_records_carry\(\)/g)).toHaveLength(2);
//! expect(theCommandPath).not.toContain('now_iso()');
//! ```

/// The removal's command path,
/// the one release caller that turns a command's own moment into the record the
/// reader accepts.
const THE_COMMAND_PATH: &str = include_str!(
    "../removing_a_worktree_clone_and_settling_what_it_leaves/proving_a_zfs_clone_may_be_removed/removal_command_path.rs"
);

#[test]
fn the_command_path_reads_its_moment_through_the_reader_a_control_calls() {
    assert!(
        THE_COMMAND_PATH.contains("let now: String = the_moment_the_records_carry();"),
        "the command path hands the records the moment its own reader answers"
    );
    assert_eq!(
        THE_COMMAND_PATH
            .matches("the_moment_the_records_carry()")
            .count(),
        2,
        "the reader is defined once and called once in the command path"
    );
    assert!(
        !THE_COMMAND_PATH.contains("now_iso()"),
        "the millisecond spelling the record's reader refuses is named nowhere on that path"
    );
}
