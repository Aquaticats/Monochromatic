//! What:
//!  Consumer-level diagnostic stream and exit-status controls.
//! Why:
//!  Hidden findings still count,
//!  and fixed source must remain byte-identical outside its requested edits.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! // Render real findings and inspect stdout, stderr, and status independently.
//! ```

/// Import actual output routing and diagnostic construction.
use super::{
    OutputOptions,
    RunOutput,
    run_output,
};
use crate::diagnostic::{
    Diagnostic,
    Severity,
    Span,
};

/// Construct one real finding with a known source position.
fn finding(severity: Severity) -> Diagnostic {
    return Diagnostic::new(
        "rust/max-lines",
        severity,
        String::from("message"),
        String::from("input.rs"),
        Span {
            offset: 0,
            length: 1,
            line: 1,
            column: 1,
        },
    );
}

/// Clean ordinary runs emit nothing;
///  ordinary findings use only JSONL stdout.
#[test]
fn clean_and_ordinary_output_keep_the_jsonl_contract() {
    let clean: RunOutput = run_output(&[], None, OutputOptions::default()).expect("clean");
    assert_eq!(clean.stdout, "");
    assert_eq!(clean.stderr, "");
    assert_eq!(clean.exit_code, 0);
    let ordinary: RunOutput =
        run_output(&[finding(Severity::Error)], None, OutputOptions::default()).expect("finding");
    assert!(ordinary.stdout.starts_with("{"));
    assert!(ordinary.stdout.ends_with('\n'));
    assert_eq!(ordinary.stderr, "");
    assert_eq!(ordinary.exit_code, 1);
}

/// The stdin-fix exception keeps original source bytes separate from JSONL diagnostic bytes.
#[test]
fn stdin_fix_routes_source_and_findings_separately() {
    let source: &str = "\u{feff}🚀\r\n";
    let result: RunOutput = run_output(
        &[finding(Severity::Warn)],
        Some(source),
        OutputOptions::default(),
    )
    .expect("stdin fix");
    assert_eq!(result.stdout, source);
    assert!(result.stderr.starts_with("{"));
    assert_eq!(result.exit_code, 0);
    let silent: OutputOptions = OutputOptions {
        silent: true,
        ..OutputOptions::default()
    };
    let hidden: RunOutput =
        run_output(&[finding(Severity::Error)], Some(source), silent).expect("silent fix");
    assert_eq!(hidden.stdout, source);
    assert_eq!(hidden.stderr, "");
    assert_eq!(hidden.exit_code, 1);
}

/// Hidden warnings still exceed the requested warning budget.
#[test]
fn display_filtering_does_not_change_accounting() {
    let options: OutputOptions = OutputOptions {
        quiet: true,
        max_warnings: Some(0),
        silent: false,
    };
    let exceeded: RunOutput =
        run_output(&[finding(Severity::Warn)], None, options).expect("warning limit");
    assert_eq!(exceeded.stdout, "");
    assert_eq!(exceeded.exit_code, 1);
    let accepted: OutputOptions = OutputOptions {
        max_warnings: Some(1),
        ..options
    };
    assert_eq!(
        run_output(&[finding(Severity::Warn)], None, accepted)
            .expect("limit equality")
            .exit_code,
        0
    );
}

/// A clean stdin-fix run still emits its source,
///  and hidden warnings still count against their budget.
#[test]
fn clean_stdin_and_silent_warning_limits_preserve_status() {
    let source: &str = "unchanged\r\n";
    let clean: RunOutput =
        run_output(&[], Some(source), OutputOptions::default()).expect("clean stdin");
    assert_eq!(clean.stdout, source);
    assert_eq!(clean.stderr, "");
    assert_eq!(clean.exit_code, 0);
    let options: OutputOptions = OutputOptions {
        silent: true,
        max_warnings: Some(0),
        ..OutputOptions::default()
    };
    let hidden: RunOutput =
        run_output(&[finding(Severity::Warn)], None, options).expect("hidden warning");
    assert_eq!(hidden.stdout, "");
    assert_eq!(hidden.exit_code, 1);
    let mut incomplete: Diagnostic = finding(Severity::Warn);
    incomplete.processing_failure = true;
    assert_eq!(
        run_output(&[incomplete], None, options)
            .expect("incomplete warning")
            .exit_code,
        2
    );
}

/// A finding of a rule the run left out because its driver is missing ends the run with the status of its own,
///  whatever output control hides the record.
#[test]
fn a_driver_gap_ends_the_run_with_its_own_status() {
    let mut gap: Diagnostic = finding(Severity::Warn);
    gap.closure_driver_gap = true;
    let plain: RunOutput = run_output(&[gap.clone()], None, OutputOptions::default()).expect("gap");
    assert_eq!(plain.exit_code, 3);
    assert!(plain.stdout.starts_with("{"), "the record is printed whole");
    for options in [
        OutputOptions {
            quiet: true,
            ..OutputOptions::default()
        },
        OutputOptions {
            silent: true,
            ..OutputOptions::default()
        },
        OutputOptions {
            quiet: true,
            silent: true,
            max_warnings: Some(0),
        },
    ] {
        let hidden: RunOutput = run_output(&[gap.clone()], None, options).expect("hidden gap");
        assert_eq!((hidden.stdout.as_str(), hidden.exit_code), ("", 3));
    }
    // A skip of a package's own prerequisite is not a driver gap, and keeps the status it had.
    let own: RunOutput = run_output(&[finding(Severity::Warn)], None, OutputOptions::default())
        .expect("own skip");
    assert_eq!(own.exit_code, 0);
}

/// The statuses a run that meets both a driver gap and another cause ends with:
///  a processing failure outranks the gap,
///  which outranks findings,
///  which is the ladder the processing failure already had over findings.
#[test]
fn a_driver_gap_outranks_findings_and_yields_to_a_processing_failure() {
    let mut gap: Diagnostic = finding(Severity::Warn);
    gap.closure_driver_gap = true;
    let error: RunOutput = run_output(
        &[gap.clone(), finding(Severity::Error)],
        None,
        OutputOptions::default(),
    )
    .expect("gap and error");
    assert_eq!(error.exit_code, 3);
    let over_limit: RunOutput = run_output(
        &[gap.clone()],
        None,
        OutputOptions {
            max_warnings: Some(0),
            ..OutputOptions::default()
        },
    )
    .expect("gap over the warning limit");
    assert_eq!(over_limit.exit_code, 3);
    let mut incomplete: Diagnostic = finding(Severity::Error);
    incomplete.processing_failure = true;
    let refused: RunOutput = run_output(
        &[gap, incomplete],
        None,
        OutputOptions::default(),
    )
    .expect("gap and processing failure");
    assert_eq!(refused.exit_code, 2);
}

/// Unavailable semantic coverage is a processing failure even when output is silent.
#[test]
fn incomplete_processing_has_precedence_over_policy_failure() {
    let mut failure: Diagnostic = finding(Severity::Error);
    failure.processing_failure = true;
    let options: OutputOptions = OutputOptions {
        silent: true,
        max_warnings: Some(0),
        ..OutputOptions::default()
    };
    let result: RunOutput =
        run_output(&[failure, finding(Severity::Warn)], None, options).expect("processing failure");
    assert_eq!(result.stdout, "");
    assert_eq!(result.stderr, "");
    assert_eq!(result.exit_code, 2);
}
