//! What:
//!  The eighteen planted defects for the Git wrapper crate invariants.
//! Why:
//!  The planted table puts these entries first before the dependent-version and Markdown rows.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! // const plants: readonly Plant[] = [ ...wrapper entries..., ...dependentVersionPlants, ...markdownPlants ];
//! ```

/// What:
///  `Plant`,
///  `PlantEdit` and `WRAPPER_CRATE` are the defect record,
///  edit pair and package folder each entry uses.
/// Why:
///  Every wrapper plant edits one file of `package/git-policy/cli`.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import type { Plant } from './planted-table.ts';
/// ```
use crate::fuzz_controls_plant::{
    Plant,
    PlantEdit,
    STARTING_AND_WATCHING_PROGRAMS_CRATE,
    WRAPPER_CRATE,
};

/// What:
///  `WRAPPER_PLANTS` lists the eighteen wrapper defects in their table order.
/// Why:
///  The combined plants function keeps this order before the two extra families.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const wrapperPlants: readonly Plant[] = [ ... ];
/// ```
pub const WRAPPER_PLANTS: &[Plant] = &[
    Plant {
        name: r"PID file text keeps trailing whitespace before the pid prefix is read",
        crate_name: WRAPPER_CRATE,
        module: r"index_lock_evidence",
        edits: &[
            PlantEdit {
                from: r"let trimmed: &str = crate::waits_logs_names_and_checksums_used_everywhere::text_time_and_records_written_like_javascript::text_operations_like_javascript::trim_javascript_end(text);",
                to: r"let trimmed: &str = text;",
            },
        ],
    },
    Plant {
        name: r"start ticks past the safe integers are accepted",
        crate_name: STARTING_AND_WATCHING_PROGRAMS_CRATE,
        module: r"when_a_process_started",
        edits: &[
            PlantEdit {
                from: r"if ticks > SAFE_INTEGER_LIMIT {",
                to: r"if ticks > i64::MAX {",
            },
        ],
    },
    Plant {
        name: r"branch -d is treated as a presentation letter",
        crate_name: WRAPPER_CRATE,
        module: r"deciding_how_to_load_settings",
        edits: &[
            PlantEdit {
                from: r#"b"cCdDfmMut""#,
                to: r#"b"cCDfmMut""#,
            },
            PlantEdit {
                from: r#"b"vqrai""#,
                to: r#"b"vqraid""#,
            },
        ],
    },
    Plant {
        name: r"a bare git skips configuration",
        crate_name: WRAPPER_CRATE,
        module: r"deciding_how_to_load_settings",
        edits: &[
            PlantEdit {
                from: r"if layout.outcome == GlobalOutcome::NoCommand {
        return ConfigLoading::Required;",
                to: r"if layout.outcome == GlobalOutcome::NoCommand {
        return ConfigLoading::Skip;",
            },
        ],
    },
    Plant {
        name: r"a separated global value is not consumed",
        crate_name: WRAPPER_CRATE,
        module: r"global_arguments",
        edits: &[
            PlantEdit {
                from: r"is_value = true;
            continue;",
                to: r"is_value = false;
            continue;",
            },
        ],
    },
    Plant {
        name: r"warn is read as error",
        crate_name: WRAPPER_CRATE,
        module: r"names_of_the_built_in_policies",
        edits: &[
            PlantEdit {
                from: r#"if name == "warn" {
        return Some(Severity::Warn);"#,
                to: r#"if name == "warn" {
        return Some(Severity::Error);"#,
            },
        ],
    },
    Plant {
        name: r"the landing section is rejected as unknown",
        crate_name: WRAPPER_CRATE,
        module: r"turning_settings_text_into_typed_settings",
        edits: &[
            PlantEdit {
                from: r#"key == "hooks" || key == "indexLock" || key == "landing""#,
                to: r#"key == "hooks" || key == "indexLock""#,
            },
        ],
    },
    Plant {
        name: r"a control spelling is removed anywhere in a region read without a table",
        crate_name: WRAPPER_CRATE,
        module: r"wrapper_invocation",
        edits: &[
            PlantEdit {
                from: "control_meaning(token.as_encoded_bytes()) else {\n            break;",
                to: "control_meaning(token.as_encoded_bytes()) else {\n            continue;",
            },
        ],
    },
    Plant {
        name: r"keep-going is removed without being recorded",
        crate_name: WRAPPER_CRATE,
        module: r"control_words_for_the_wrapper",
        edits: &[
            PlantEdit {
                from: r"ControlMeaning::KeepGoing => controls.keep_going = true,",
                to: r"ControlMeaning::KeepGoing => controls.keep_going = false,",
            },
        ],
    },
    Plant {
        name: r"a publishing push skips the manual-push gate",
        crate_name: WRAPPER_CRATE,
        module: r"deciding_what_a_wrapped_command_does",
        edits: &[
            PlantEdit {
                from: r"if any_policy_applies(&gate_request, gated.as_slice()) {",
                to: r"if false {",
            },
        ],
    },
    Plant {
        name: r"object content past its declared size is accepted",
        crate_name: WRAPPER_CRATE,
        module: r"reading_a_cat_file_batch_reply",
        edits: &[
            PlantEdit {
                from: r"if terminator[0] != b'\n' {",
                to: r"if false {",
            },
        ],
    },
    Plant {
        name: r"an object reply for another object is accepted",
        crate_name: WRAPPER_CRATE,
        module: r"reading_a_cat_file_batch_reply",
        edits: &[
            PlantEdit {
                from: r"if requested.is_some() && requested.as_ref() != Some(&object) {",
                to: r"if false {",
            },
        ],
    },
    Plant {
        name: r"a path whose index records changed is left out of the staged delta",
        crate_name: WRAPPER_CRATE,
        module: r"reading_stage_records",
        edits: &[
            PlantEdit {
                from: r"if later != Some(*records) {",
                to: r"if later.is_none() {",
            },
        ],
    },
    Plant {
        name: r"a rules file named with .. is accepted",
        crate_name: WRAPPER_CRATE,
        module: r"the_rules_file_option",
        edits: &[
            PlantEdit {
                from: r#"if component == "." || component == ".." {"#,
                to: r#"if component == "." {"#,
            },
        ],
    },
    Plant {
        name: r"an owner token naming PID 0 is accepted",
        crate_name: WRAPPER_CRATE,
        module: r"worktree_copy_owner",
        edits: &[
            PlantEdit {
                from: r"if pid < 1 {",
                to: r"if false {",
            },
        ],
    },
    Plant {
        name: r"a claim naming PID 0 is accepted",
        crate_name: WRAPPER_CRATE,
        module: r"single_owner_claim_record",
        edits: &[
            PlantEdit {
                from: r"if pid <= 0 {",
                to: r"if pid < 0 {",
            },
        ],
    },
    Plant {
        name: r"the start time is read from the field before it",
        crate_name: STARTING_AND_WATCHING_PROGRAMS_CRATE,
        module: r"telling_one_process_from_a_reused_number",
        edits: &[
            PlantEdit {
                from: r"const LINUX_START_FIELD_INDEX: usize = 19;",
                to: r"const LINUX_START_FIELD_INDEX: usize = 18;",
            },
        ],
    },
    Plant {
        name: r"extra final line feeds are kept",
        crate_name: WRAPPER_CRATE,
        module: r"policy_final_newline",
        edits: &[
            PlantEdit {
                from: r"if content_end + 1 == bytes.len() {",
                to: r"if content_end < bytes.len() {",
            },
        ],
    },
];
