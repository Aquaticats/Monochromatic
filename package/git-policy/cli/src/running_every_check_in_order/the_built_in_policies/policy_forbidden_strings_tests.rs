//! What:
//!  Controls for the forbidden-strings policy over real candidates and a real rules
//!       file:
//!  where the rules come from,
//!  which candidates are scanned,
//!  how matches are
//!       redacted,
//!  and how a scan that cannot complete fails.
//! Why:
//!  A rules file read from the wrong place,
//!  a candidate skipped,
//!  a matched string in a
//!      message or a failed matcher read as clean would each let a secret through.
//!  Every
//!      control loads rules in its own process with a disposable home and cache.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! // expect(await check(['--', 'a.txt'])).toEqual([{ code: 'forbidden-string', message: 'Forbidden string matched at line 2 (rule 0).', path: 'a.txt' }]);
//! ```
#![cfg(unix)]

/// Import the module under test.
use crate::running_every_check_in_order::the_built_in_policies::policy_forbidden_strings_scanner::{CachePublisher, ScannerSettings, ScannerState, cache_access, default_scanner_settings, unloaded_scanner};
use crate::running_every_check_in_order::the_built_in_policies::policy_forbidden_strings_scan_outcomes::{ENGINE_ERROR_MESSAGE, FORBIDDEN_STRING_CODE, LINE_BREAK_MESSAGE};
use super::{check_forbidden_strings, incomplete_scan, match_finding, service_reads_the_same_rules};
use crate::reading_what_a_commit_would_save::reading_the_bytes_a_commit_would_save::candidates_that_need_a_private_index::CandidateRequest;
use crate::reading_what_a_commit_would_save::scanning_those_bytes_for_forbidden_strings::the_forbidden_strings_scanner::{
    CandidateScanner,
    RulesSource,
    compiled_rules_artifact_exists,
};
use crate::reading_what_a_commit_would_save::scanning_those_bytes_for_forbidden_strings::which_rules_files_the_scanner_loads::rules_source;
use crate::reading_what_a_commit_would_save::scanning_those_bytes_for_forbidden_strings::scanner_test_support::{
    needle,
    run_isolated,
};
use crate::your_settings_for_this_wrapper::the_settings_file_cli_git_config_jsonc::typed_settings::RulesFileEntry;
use crate::running_every_check_in_order::waits_logs_names_and_checksums_used_everywhere::why_the_engine_failed_and_where_a_policy_runs::messages_as_json_lines::EngineFailureCode;
/// The event form of a pathname.
use crate::running_every_check_in_order::running_every_check_in_order::the_repository_facts_the_transforms_and_the_events_of_a_check::repository_path_in_an_event::EventPath;
use crate::running_every_check_in_order::running_every_check_in_order::running_the_policies_at_one_point_and_deciding_the_outcome::content_offered_to_policies::{
    ContentState,
    LifecycleContent,
};
use crate::running_every_check_in_order::running_every_check_in_order::running_the_policies_at_one_point_and_deciding_the_outcome::running_policies_in_order::{
    PolicyFinding,
    PolicyOutcome,
};
use crate::running_every_check_in_order::running_every_check_in_order::the_repository_facts_the_transforms_and_the_events_of_a_check::policy_test_support::{
    ScriptedFacts,
    main_worktree,
    scripted_facts,
};
use crate::the_real_git_and_the_stand_ins_a_control_starts::git_fixtures_shared_by_the_controls::fixture_git_commands::with_no_account_setting::git;
use crate::the_real_git_and_the_stand_ins_a_control_starts::git_fixtures_shared_by_the_controls::fixture_repository_makers::repository;
use forbidden_strings::{
    CacheAccess,
    CandidateScan,
    ScanFinding,
};
use std::ffi::{
    OsStr,
    OsString,
};
use std::os::unix::ffi::OsStrExt;
use std::path::{
    Path,
    PathBuf,
};

/// Scripted facts at the top level of `repo`,
///  preparing candidates there with real Git.
fn facts_in(repo: &Path) -> ScriptedFacts {
    let mut facts: ScriptedFacts = scripted_facts();
    facts.location = Ok(main_worktree(
        repo.to_str().expect("fixture path is UTF-8"),
        "",
    ));
    facts.candidates_repository = Some(repo.to_path_buf());
    return facts;
}

/// The candidates of `git add` with these arguments.
fn add(values: &[&str]) -> LifecycleContent {
    let mut region: Vec<OsString> = Vec::new();
    for value in values {
        region.push(OsString::from(value));
    }
    return LifecycleContent::Requested(CandidateRequest::Add(region));
}

/// Settings with these options and variable.
fn settings(
    rules_file: Option<&str>,
    variable: Option<&OsStr>,
    builtin: bool,
) -> ScannerSettings {
    let mut chosen: ScannerSettings = default_scanner_settings();
    chosen.options.builtin_rules = builtin;
    chosen.options.rules_files = rules_file.map(|name| {
        return vec![RulesFileEntry {
            path: String::from(name),
            optional: false,
        }];
    });
    chosen.rules_variable = variable.map(OsStr::to_os_string);
    return chosen;
}

/// The policy's outcome for one lifecycle in `repo`,
///  with a fresh content and scanner.
fn check(
    repo: &Path,
    lifecycle: &LifecycleContent,
    chosen: &ScannerSettings,
) -> PolicyOutcome {
    return check_forbidden_strings(
        &mut ContentState::new(),
        lifecycle,
        &mut facts_in(repo),
        chosen,
        &mut unloaded_scanner(),
    );
}

/// A content match at `line` about `path`.
fn content_match(
    path: &str,
    line: usize,
) -> PolicyFinding {
    return PolicyFinding {
        code: FORBIDDEN_STRING_CODE,
        message: format!("Forbidden string matched at line {line} (rule 0)."),
        path: Some(EventPath::display(path)),
        location: None,
        fix_available: false,
        commit_correction: None,
    };
}

/// A repository whose `a.txt` holds the needle on line 2 and whose `clean.txt` does not.
fn repository_with_needle(work: &Path) -> PathBuf {
    let repo: PathBuf = repository(work, "repo");
    std::fs::write(repo.join("a.txt"), format!("first\n{}\n", needle())).expect("needle");
    std::fs::write(repo.join("clean.txt"), b"clean\n").expect("clean");
    return repo;
}

/// Load `rules` under `access`,
///  so a control can name the write the load takes.
fn loaded_with(
    rules: &RulesSource,
    access: CacheAccess,
) -> CandidateScanner {
    return match CandidateScanner::load_writing_cache(rules, false, access) {
        Ok(scanner) => scanner,
        Err(error) => panic!("the fixture's rules must load: {error}"),
    };
}

/// The rules file is the configured one,
///  else the variable's,
///  else the default in the
/// repository's top level;
///  the rules file itself is never scanned.
#[test]
fn rules_come_from_the_configuration_the_variable_or_the_default_file() {
    run_isolated(
        "running_every_check_in_order::the_built_in_policies::policy_forbidden_strings::tests::rules_come_from_the_configuration_the_variable_or_the_default_file",
        "forbidden-rules-sources",
        rules_sources,
    );
}

/// The body of `rules_come_from_the_configuration_the_variable_or_the_default_file`.
fn rules_sources(work: &Path) {
    let repo: PathBuf = repository_with_needle(work);
    let expected: PolicyOutcome = PolicyOutcome::Findings(vec![content_match("a.txt", 2)]);
    let both: LifecycleContent = add(&["a.txt", "clean.txt"]);
    // From the variable, relative to the top level and absolute.
    std::fs::write(repo.join("rules.txt"), format!("{}\n", needle())).expect("rules");
    assert_eq!(
        check(
            repo.as_path(),
            &both,
            &settings(None, Some(OsStr::new("rules.txt")), false)
        ),
        expected
    );
    let outside: PathBuf = work.join("outside-rules.txt");
    std::fs::write(&outside, format!("{}\n", needle())).expect("outside rules");
    assert_eq!(
        check(
            repo.as_path(),
            &both,
            &settings(None, Some(outside.as_os_str()), false)
        ),
        expected
    );
    // The configured file wins over a variable that names a missing file.
    assert_eq!(
        check(
            repo.as_path(),
            &both,
            &settings(Some("rules.txt"), Some(OsStr::new("missing.txt")), false)
        ),
        expected
    );
    // The default file in the top level, when neither is set.
    std::fs::rename(
        repo.join("rules.txt"),
        repo.join("forbidden-strings.local.txt"),
    )
    .expect("default rules");
    assert_eq!(
        check(repo.as_path(), &both, &settings(None, None, false)),
        expected
    );
    // The rules file holds the needle, but is never scanned whichever source named it.
    for (configured, variable) in [
        (None, None),
        (Some("forbidden-strings.local.txt"), None),
        (None, Some(OsStr::new("forbidden-strings.local.txt"))),
        (None, Some(OsStr::new("sub/../forbidden-strings.local.txt"))),
    ] {
        assert_eq!(
            check(
                repo.as_path(),
                &add(&["forbidden-strings.local.txt"]),
                &settings(configured, variable, false)
            ),
            PolicyOutcome::Findings(Vec::new()),
            "{configured:?} {variable:?}"
        );
    }
}

/// A rules file that is named and missing fails the policy as incomplete;
///  a missing
/// default file is tolerated only beside the built-in rules;
///  nothing to scan loads nothing.
#[test]
fn missing_rules_files_fail_only_when_something_is_scanned() {
    run_isolated(
        "running_every_check_in_order::the_built_in_policies::policy_forbidden_strings::tests::missing_rules_files_fail_only_when_something_is_scanned",
        "forbidden-rules-missing",
        missing_rules,
    );
}

/// The body of `missing_rules_files_fail_only_when_something_is_scanned`.
fn missing_rules(work: &Path) {
    let repo: PathBuf = repository_with_needle(work);
    let clean: LifecycleContent = add(&["clean.txt"]);
    for chosen in [
        settings(Some("missing.txt"), None, true),
        settings(None, Some(OsStr::new("missing.txt")), true),
        settings(None, None, false),
    ] {
        match check(repo.as_path(), &clean, &chosen) {
            PolicyOutcome::Failed {
                code,
                message,
                ..
            } => {
                assert_eq!(
                    code,
                    EngineFailureCode::WhatMakesAPolicyCheckIncomplete,
                    "{chosen:?}"
                );
                assert!(
                    message.starts_with(
                        "monochromatic-git-policy-cli could not load the forbidden-strings rules, so no file was scanned:"
                    ),
                    "{message}"
                );
            }
            other => panic!("expected a failure for {chosen:?}, got {other:?}"),
        }
    }
    // The built-in rules alone, without the default file: the clean file is clean.
    assert_eq!(
        check(repo.as_path(), &clean, &settings(None, None, true)),
        PolicyOutcome::Findings(Vec::new())
    );
    // Only a deletion: nothing is scanned, so the missing file is never loaded.
    std::fs::write(repo.join("gone.txt"), b"committed\n").expect("committed");
    git(repo.as_path(), &["add", "gone.txt"]);
    git(repo.as_path(), &["commit", "--quiet", "--message=gone"]);
    std::fs::remove_file(repo.join("gone.txt")).expect("delete");
    assert_eq!(
        check(
            repo.as_path(),
            &add(&["gone.txt"]),
            &settings(Some("missing.txt"), None, false)
        ),
        PolicyOutcome::Findings(Vec::new())
    );
    // No candidates at all: nothing is prepared or loaded.
    let mut idle: ScriptedFacts = scripted_facts();
    assert_eq!(
        check_forbidden_strings(
            &mut ContentState::new(),
            &LifecycleContent::None,
            &mut idle,
            &settings(Some("missing.txt"), None, false),
            &mut unloaded_scanner(),
        ),
        PolicyOutcome::Findings(Vec::new())
    );
    assert_eq!(idle.asked, Vec::<String>::new());
}

/// Matches name the masked path and an opaque rule,
///  never the matched text;
///  the bytes are
/// what the command would stage;
///  the rules load once per invocation.
#[test]
fn matches_are_redacted_and_read_from_what_would_be_staged() {
    run_isolated(
        "running_every_check_in_order::the_built_in_policies::policy_forbidden_strings::tests::matches_are_redacted_and_read_from_what_would_be_staged",
        "forbidden-redacted",
        redacted_matches,
    );
}

/// The body of `matches_are_redacted_and_read_from_what_would_be_staged`.
fn redacted_matches(work: &Path) {
    let repo: PathBuf = repository_with_needle(work);
    let rules: PathBuf = work.join("rules.txt");
    std::fs::write(&rules, format!("{}\n", needle())).expect("rules");
    let chosen: ScannerSettings = settings(None, Some(rules.as_os_str()), false);
    // A pathname component that matches is masked in the reported path.
    let named: String = format!("dir/{}.txt", needle());
    std::fs::create_dir(repo.join("dir")).expect("dir");
    std::fs::write(repo.join(&named), b"clean content\n").expect("named file");
    let outcome: PolicyOutcome = check(repo.as_path(), &add(&["a.txt", named.as_str()]), &chosen);
    assert_eq!(
        outcome,
        PolicyOutcome::Findings(vec![
            content_match("a.txt", 2),
            PolicyFinding {
                code: FORBIDDEN_STRING_CODE,
                message: String::from("Forbidden string matched in pathname segment 2 (rule 0)."),
                path: Some(EventPath::from_git_bytes("dir/[REDACTED]".as_bytes())),
                location: None,
                fix_available: false,
                commit_correction: None,
            },
        ])
    );
    assert!(!format!("{outcome:?}").contains(needle().as_str()));
    // The staged copy holds the needle and the worktree copy is clean: `git add` would stage clean bytes.
    std::fs::write(repo.join("swap.txt"), format!("{}\n", needle())).expect("dirty");
    git(repo.as_path(), &["add", "swap.txt"]);
    std::fs::write(repo.join("swap.txt"), b"clean now\n").expect("clean");
    assert_eq!(
        check(repo.as_path(), &add(&["swap.txt"]), &chosen),
        PolicyOutcome::Findings(Vec::new())
    );
    // The reverse: staged clean, worktree dirty; the add would stage the needle.
    git(repo.as_path(), &["add", "swap.txt"]);
    std::fs::write(repo.join("swap.txt"), format!("x\n{}\n", needle())).expect("dirty");
    assert_eq!(
        check(repo.as_path(), &add(&["swap.txt"]), &chosen),
        PolicyOutcome::Findings(vec![content_match("swap.txt", 2)])
    );
    // A direct check reads the worktree copy too.
    assert_eq!(
        check(
            repo.as_path(),
            &LifecycleContent::Requested(CandidateRequest::Direct(vec![OsString::from(
                "swap.txt"
            )])),
            &chosen
        ),
        PolicyOutcome::Findings(vec![content_match("swap.txt", 2)])
    );
    // The scanner's own rule sources are not scanned.
    let source: &str = "package/forbidden-strings/cli/data/builtin-rules.txt";
    std::fs::create_dir_all(repo.join("package/forbidden-strings/cli/data")).expect("source dir");
    std::fs::write(repo.join(source), format!("{}\n", needle())).expect("rule source");
    assert_eq!(
        check(repo.as_path(), &add(&[source]), &chosen),
        PolicyOutcome::Findings(Vec::new())
    );
    // Loaded once: after the first scan the rules file is gone and a second scan still matches.
    let mut content: ContentState = ContentState::new();
    let mut facts: ScriptedFacts = facts_in(repo.as_path());
    let mut scanner: ScannerState = unloaded_scanner();
    let lifecycle: LifecycleContent = add(&["a.txt"]);
    let first: PolicyOutcome =
        check_forbidden_strings(&mut content, &lifecycle, &mut facts, &chosen, &mut scanner);
    std::fs::remove_file(&rules).expect("remove rules");
    let second: PolicyOutcome =
        check_forbidden_strings(&mut content, &lifecycle, &mut facts, &chosen, &mut scanner);
    assert_eq!(first, second);
    assert_eq!(
        second,
        PolicyOutcome::Findings(vec![content_match("a.txt", 2)])
    );
    // A load failure is remembered too: a second check reports it without loading again.
    let mut failing: ScannerState = unloaded_scanner();
    let missing: ScannerSettings = settings(Some("missing.txt"), None, false);
    let mut failing_facts: ScriptedFacts = facts_in(repo.as_path());
    let mut failing_content: ContentState = ContentState::new();
    let one: PolicyOutcome = check_forbidden_strings(
        &mut failing_content,
        &lifecycle,
        &mut failing_facts,
        &missing,
        &mut failing,
    );
    std::fs::write(repo.join("missing.txt"), format!("{}\n", needle())).expect("now present");
    let two: PolicyOutcome = check_forbidden_strings(
        &mut failing_content,
        &lifecycle,
        &mut failing_facts,
        &missing,
        &mut failing,
    );
    assert_eq!(one, two);
    assert!(matches!(one, PolicyOutcome::Failed { .. }), "{one:?}");
}

/// A pathname with a line break cannot be inspected:
///  the policy fails as incomplete and
/// names no pathname.
#[test]
fn an_uninspectable_pathname_fails_the_policy() {
    run_isolated(
        "running_every_check_in_order::the_built_in_policies::policy_forbidden_strings::tests::an_uninspectable_pathname_fails_the_policy",
        "forbidden-line-break",
        line_break,
    );
}

/// The body of `an_uninspectable_pathname_fails_the_policy`.
fn line_break(work: &Path) {
    let repo: PathBuf = repository_with_needle(work);
    let rules: PathBuf = work.join("rules.txt");
    std::fs::write(&rules, format!("{}\n", needle())).expect("rules");
    let name: &[u8] = b"line\nbreak.txt";
    std::fs::write(repo.join(OsStr::from_bytes(name)), b"clean\n").expect("odd name");
    let outcome: PolicyOutcome = check(
        repo.as_path(),
        &add(&["--all"]),
        &settings(None, Some(rules.as_os_str()), false),
    );
    assert_eq!(
        outcome,
        PolicyOutcome::Failed {
            code: EngineFailureCode::WhatMakesAPolicyCheckIncomplete,
            message: String::from(LINE_BREAK_MESSAGE),
            path: None,
        }
    );
}

/// Failure findings are found before any match is reported,
///  whatever their order;
///  matches
/// alone are reported in order.
#[test]
fn failure_findings_take_precedence_over_matches() {
    let matched: CandidateScan = CandidateScan {
        identity: 0,
        display_path: String::from("a.txt"),
        findings: vec![ScanFinding::Content {
            line: 3,
            rule: String::from("named-rule"),
        }],
        scanned_bytes: 10,
    };
    assert_eq!(incomplete_scan(&matched), None);
    for (finding, message) in [
        (ScanFinding::EngineError, ENGINE_ERROR_MESSAGE),
        (ScanFinding::PathnameLineBreak, LINE_BREAK_MESSAGE),
    ] {
        let failing: CandidateScan = CandidateScan {
            identity: 1,
            display_path: String::from("[REDACTED]"),
            findings: vec![
                ScanFinding::Name {
                    component: 1,
                    rule: String::from("0"),
                },
                finding.clone(),
            ],
            scanned_bytes: 0,
        };
        assert_eq!(
            incomplete_scan(&failing),
            Some(PolicyOutcome::Failed {
                code: EngineFailureCode::WhatMakesAPolicyCheckIncomplete,
                message: String::from(message),
                path: None,
            })
        );
        assert_eq!(match_finding(&finding, "x"), None);
    }
    assert_eq!(
        match_finding(&matched.findings[0], "a.txt"),
        Some(PolicyFinding {
            code: FORBIDDEN_STRING_CODE,
            message: String::from("Forbidden string matched at line 3 (rule named-rule)."),
            path: Some(EventPath::from_git_bytes("a.txt".as_bytes())),
            location: None,
            fix_available: false,
            commit_correction: None,
        })
    );
}

/// A repository location that cannot be read fails the policy as unavailable content.
#[test]
fn an_unknown_top_level_is_unavailable_content() {
    run_isolated(
        "running_every_check_in_order::the_built_in_policies::policy_forbidden_strings::tests::an_unknown_top_level_is_unavailable_content",
        "forbidden-no-root",
        unknown_root,
    );
}

/// The body of `an_unknown_top_level_is_unavailable_content`.
fn unknown_root(work: &Path) {
    let repo: PathBuf = repository_with_needle(work);
    let mut unanswered: ScriptedFacts = facts_in(repo.as_path());
    unanswered.location = Err(String::from("no location answer"));
    assert_eq!(
        check_forbidden_strings(
            &mut ContentState::new(),
            &add(&["a.txt"]),
            &mut unanswered,
            &settings(None, None, true),
            &mut unloaded_scanner(),
        ),
        PolicyOutcome::Failed {
            code: EngineFailureCode::ContentUnavailable,
            message: String::from("no location answer"),
            path: None,
        }
    );
    let mut outside: ScriptedFacts = facts_in(repo.as_path());
    outside.location = Ok(crate::running_every_check_in_order::running_every_check_in_order::the_repository_facts_the_transforms_and_the_events_of_a_check::policy_test_support::outside_worktree());
    match check_forbidden_strings(
        &mut ContentState::new(),
        &add(&["a.txt"]),
        &mut outside,
        &settings(None, None, true),
        &mut unloaded_scanner(),
    ) {
        PolicyOutcome::Failed {
            code,
            ..
        } => {
            assert_eq!(code, EngineFailureCode::ContentUnavailable);
        }
        other => panic!("expected a failure, got {other:?}"),
    }
}

/// Content already in a parent commit's tree is not scanned again.
#[path = "policy_forbidden_strings_known_content_tests.rs"]
mod known_content;

/// What:
///  The four answers of the cache-access rule,
///  one per question it is asked,
///  because a cache that holds the text needs no publisher,
///  and a miss needs one.
/// Why:
///   The rule is the whole decision the commit path takes about the write that held a measured commit
///   for 11.2 s of `fsync` and `rename` on this host;
///  a case read the wrong way either writes on the commit's path again or leaves the cache cold forever.
#[test]
fn a_miss_is_published_by_whoever_was_named_beside_it() {
    // A cache holding the text is read, and a read writes nothing either way.
    assert_eq!(cache_access(true, true), CacheAccess::ReadWrite);
    assert_eq!(cache_access(true, false), CacheAccess::ReadWrite);
    // A miss a service took is the service's write, never this command's.
    assert_eq!(cache_access(false, true), CacheAccess::ReadOnly);
    // A miss no service took is written here, as every command did before.
    assert_eq!(cache_access(false, false), CacheAccess::ReadWrite);
}

/// What:
///  A command with no service to ask publishes the compiled rules itself,
///  and one whose cache already holds them writes nothing.
/// Why:
///   This is the fallback that keeps a machine with no service running from compiling the rules on every
///   command;
///  the probe has to answer with a miss before it,
/// and with the artifact after it.
#[test]
fn a_command_with_no_service_publishes_the_rules_itself() {
    run_isolated(
        "running_every_check_in_order::the_built_in_policies::policy_forbidden_strings::tests::a_command_with_no_service_publishes_the_rules_itself",
        "forbidden-cache-publisher",
        publishes_itself,
    );
}

/// The body of `a_command_with_no_service_publishes_the_rules_itself`.
fn publishes_itself(work: &Path) {
    let repo: PathBuf = repository_with_needle(work);
    std::fs::write(repo.join("rules.txt"), format!("{}\n", needle())).expect("rules");
    let rules: RulesSource = match rules_source(
        Some(&[RulesFileEntry {
            path: String::from("rules.txt"),
            optional: false,
        }]),
        None,
        repo.as_path(),
    ) {
        Ok(found) => found,
        Err(error) => panic!("the fixture's rules must resolve: {error}"),
    };
    let git_dir: PathBuf = repo.join(".git");
    let publisher: CachePublisher<'_> = CachePublisher::Service {
        git_dir: git_dir.as_path(),
        repository: repo.as_path(),
    };
    assert!(
        !compiled_rules_artifact_exists(&rules),
        "the fixture's cache starts empty"
    );
    assert_eq!(
        publisher.access(&rules),
        CacheAccess::ReadWrite,
        "no service answers for this fixture, so this command publishes"
    );
    // What: this command publishes, and the next load of the same text takes the artifact.
    // Why:  The second answer must be the hit, not a second write, or every command would pay the write again.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // loadWritingCache(rules, false, CacheAccess::ReadWrite); expect(hasCompiledRules(rules)).toBe(true);
    // ```
    let writing: CandidateScanner = loaded_with(&rules, CacheAccess::ReadWrite);
    assert!(
        !writing.cache_warnings().is_empty(),
        "the first load compiles from the text"
    );
    assert!(
        compiled_rules_artifact_exists(&rules),
        "the writing load published the artifact"
    );
    assert_eq!(publisher.access(&rules), CacheAccess::ReadWrite);
}

/// What:
///  Whether the service would compile the very list a command selected,
///  for the three shapes a selection has.
/// Why:
///   The service resolves the configuration's files and its environment carries no
///   `FORBIDDEN_STRINGS_RULES`,
/// so a list the variable named is another text whose artifact never answers
///   this command's reads;
/// a repository whose configuration names files keeps the list whatever the
///   variable says,
/// and that is the usual setup here.
#[test]
fn only_a_list_the_configuration_names_is_left_to_the_service() {
    let root: PathBuf = PathBuf::from("/repo");
    // A configuration that names files wins over a variable that names another: the service compiles the same list.
    let named: ScannerSettings =
        settings(Some("rules.txt"), Some(OsStr::new("elsewhere.txt")), false);
    let configured: RulesSource = rules_source(
        Some(&[RulesFileEntry {
            path: String::from("rules.txt"),
            optional: false,
        }]),
        Some(OsStr::new("elsewhere.txt")),
        root.as_path(),
    )
    .expect("the fixture's rules must resolve");
    assert!(service_reads_the_same_rules(
        &named,
        root.as_path(),
        &configured
    ));
    // No configuration and a variable that names a list: only this command can publish that text.
    let from_variable: ScannerSettings = settings(None, Some(OsStr::new("elsewhere.txt")), false);
    assert!(!service_reads_the_same_rules(
        &from_variable,
        root.as_path(),
        &configured
    ));
    // No configuration and no variable: both read the default file.
    let default_list: RulesSource =
        rules_source(None, None, root.as_path()).expect("the default list must resolve");
    assert!(service_reads_the_same_rules(
        &settings(None, None, false),
        root.as_path(),
        &default_list
    ));
}
