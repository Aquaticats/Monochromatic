//! What:
//!  Controls for the propagation step parser and shared option defaults.
//! Why:
//!  The entry validates the six known words and keeps the shared flag rules.

use super::*;

#[test]
fn parse_step_accepts_every_known_word() {
    assert_eq!(
        parse_step("create").expect("create"),
        PropagationStep::Create
    );
    assert_eq!(
        parse_step("prepare").expect("prepare"),
        PropagationStep::Prepare
    );
    assert_eq!(parse_step("build").expect("build"), PropagationStep::Build);
    assert_eq!(parse_step("run").expect("run"), PropagationStep::Run);
    assert_eq!(
        parse_step("destroy").expect("destroy"),
        PropagationStep::Destroy
    );
    assert_eq!(parse_step("all").expect("all"), PropagationStep::All);
}

#[test]
fn unknown_step_is_a_plain_error_listing_every_word_in_order() {
    let refusal = parse_step("bogus").expect_err("bogus step refuses");
    assert_eq!(refusal.name(), "Error");
    assert_eq!(
        refusal.message(),
        "unknown step 'bogus'; use create, prepare, build, run, destroy or all"
    );
    assert_eq!(
        unknown_step_refusal("other").message(),
        "unknown step 'other'; use create, prepare, build, run, destroy or all"
    );
}

#[test]
fn parse_options_keeps_defaults_first_occurrence_and_keep_guest() {
    let default_argv: Vec<String> = vec![String::from("create")];
    let defaults = parse_options(default_argv.as_slice()).expect("defaults parse");
    assert_eq!(defaults.step, "create");
    assert_eq!(defaults.name, DEFAULT_GUEST_NAME);
    assert_eq!(
        defaults.log_dir,
        default_log_dir().expect("default log folder resolves")
    );
    assert!(!defaults.keep_guest);
    let argv: Vec<String> = [
        "prepare",
        "--name",
        "first",
        "--name",
        "second",
        "--log-dir",
        "/logs/first",
        "--log-dir",
        "/logs/second",
        "--keep-guest",
    ]
    .iter()
    .map(|word| return (*word).to_owned())
    .collect();
    let parsed = parse_options(argv.as_slice()).expect("options parse");
    assert_eq!(parsed.step, "prepare");
    assert_eq!(parsed.name, "first");
    assert_eq!(parsed.log_dir, "/logs/first");
    assert!(parsed.keep_guest);
}

#[test]
fn parse_options_keeps_the_default_for_a_last_word_flag() {
    let argv: Vec<String> = ["prepare", "--name"]
        .iter()
        .map(|word| return (*word).to_owned())
        .collect();
    let parsed = parse_options(argv.as_slice()).expect("options parse");
    assert_eq!(parsed.step, "prepare");
    assert_eq!(parsed.name, DEFAULT_GUEST_NAME);
}
