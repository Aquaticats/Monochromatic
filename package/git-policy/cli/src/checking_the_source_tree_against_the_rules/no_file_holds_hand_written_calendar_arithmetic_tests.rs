//! What:
//!  The check that neither time-stamp file holds hand-written calendar arithmetic.
//! Why:
//!  The owner's ruling puts the calendar in the jiff crate,
//!  so neither file may bring back the era's day count or the epoch shift.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! for (const file of files) expect(codeOf(file)).not.toContain('146_097');
//! ```

/// The owner's ruling of 2026-11-07 ("Time stamps:
/// jiff") replaces the hand-written calendar with the published crate,
/// so neither file that held calendar arithmetic holds its constants:
/// the days of an era (146,097) and the shift to the epoch (719,468).
#[test]
fn no_file_holds_hand_written_calendar_arithmetic() {
    let sources: [(&str, &str); 2] = [
        (
            "waits_logs_names_and_checksums_used_everywhere/text_time_and_records_written_like_javascript/utc_time_stamps_like_javascript.rs",
            include_str!(
                "../waits_logs_names_and_checksums_used_everywhere/text_time_and_records_written_like_javascript/utc_time_stamps_like_javascript.rs"
            ),
        ),
        (
            "saving_copies_of_what_a_command_would_throw_away/keeping_the_copies_and_audit_of_discarded_work/discarded_prune_stamps.rs",
            include_str!(
                "../saving_copies_of_what_a_command_would_throw_away/keeping_the_copies_and_audit_of_discarded_work/discarded_prune_stamps.rs"
            ),
        ),
    ];
    for (name, source) in sources {
        let code: String = source
            .lines()
            .filter(|line| {
                return !line.trim_start().starts_with("//");
            })
            .collect::<Vec<&str>>()
            .join("\n");
        for needle in ["146_097", "719_468", "days_from_civil", "civil_from_days"] {
            assert!(
                !code.contains(needle),
                "{name} still holds `{needle}`: the calendar comes from the jiff crate"
            );
        }
    }
}
