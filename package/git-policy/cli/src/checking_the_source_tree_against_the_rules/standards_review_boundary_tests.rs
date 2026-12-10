//! The structural boundary of the standards review:
//! the gateway client (`hyper`,
//! TLS,
//! the network) is reachable only
//! from the review run that the resident service calls,
//! never from the wrapper's forwarded-command or commit-client
//! paths.
//! The test reads the crate's own source,
//! so a new `use` on a client path fails it before any binary is built.

use std::path::Path;

use crate::checking_the_source_tree_against_the_rules::source_scan_tests::declaration::module_name;
use crate::checking_the_source_tree_against_the_rules::source_scan_tests::tree::{
    CrateRoot,
    classified_sources,
};
use crate::checking_the_source_tree_against_the_rules::source_scan_tests::{
    real_roots,
    source_root,
};

/// Filesystem-backed controls of this scan on nested layouts.
#[path = "standards_review_boundary_fixture_tests.rs"]
mod fixtures;

/// The one file that may name the HTTP library.
const CLIENT_FILE: &str =
    "reviewing_landed_commits_against_standards/the_one_https_call_of_a_review.rs";

/// The paths of the HTTP libraries the client is built on;
/// only the client file may name one (`hyper_rustls` and `http_body_util`
///  come with `hyper`,
/// and `rustls` is not listed because the wrapper's other code may read certificates).
const HTTP_LIBRARY_PATHS: &[&str] = &[
    "hyper::",
    "hyper_util::",
    "hyper_rustls::",
    "http_body_util::",
];

/// Whether `text` names one of the HTTP libraries by path.
fn names_http_library(text: &str) -> bool {
    return HTTP_LIBRARY_PATHS.iter().any(|path| {
        return text.contains(path);
    });
}

/// The module names that carry the network client,
/// the run that calls it,
/// and the service handler that calls the run.
const SERVICE_ONLY_MODULES: &[&str] = &[
    "the_one_https_call_of_a_review",
    "the_one_https_call_of_a_review_name_lookup_on_the_blocking_pool",
    "running_a_review_end_to_end",
    "service_review",
];

/// The path prefixes of the files of those modules and their tests,
///  relative to the source root.
const SERVICE_ONLY_FILE_PREFIXES: &[&str] = &[
    "reviewing_landed_commits_against_standards/the_one_https_call_of_a_review",
    "reviewing_landed_commits_against_standards/running_a_review_end_to_end",
    // The client's own pieces kept their names through the move, and each is a file of the client path.
    "reviewing_landed_commits_against_standards/standards_review_client",
    "reviewing_landed_commits_against_standards/standards_review_mock",
    "reviewing_landed_commits_against_standards/standards_review_run",
    "the_background_commit_helper/after_commit_work_of_the_service/service_review",
];

/// Files outside the client path that may name the service-only modules:
/// their own files and tests,
/// the module
/// declarations,
/// the service's work consumer (which owns the handler that calls the review),
/// the pin of the release code's lint-level attributes,
/// whose list names the file of every such attribute
/// and so names the client's own file,
/// this test with its
/// fixture controls (`standards_review_boundary_*`),
/// which name the library and the modules on purpose,
/// and the rules of the scan that keeps blocked work off the runtime,
/// whose list of kept threads and pauses names the files it excuses,
/// a module of the review among them,
/// and the check that no control takes the runner the whole process shares,
/// which names the runner and the type its reader must declare and imports neither.
fn may_name_service_modules(file: &str) -> bool {
    return file == "lib.rs"
        || file == "checking_the_source_tree_against_the_rules/lint_attribute_tests.rs"
        || file
            .starts_with("checking_the_source_tree_against_the_rules/standards_review_boundary_")
        || file.starts_with(
            "checking_the_source_tree_against_the_rules/no_control_takes_the_production_runner",
        )
        || file.starts_with(
            "checking_the_source_tree_against_the_rules/blocking_code_off_the_runtime_rules_",
        )
        || file.starts_with(
            "the_background_commit_helper/after_commit_work_of_the_service/service_work",
        )
        || SERVICE_ONLY_FILE_PREFIXES
            .iter()
            .any(|prefix| return file.starts_with(prefix));
}

/// The source files of this crate that ship in the executable or its library,
/// or are compiled for its tests:
/// every
/// `.rs` file under `root` with its text,
/// keyed by its `/`-separated path relative to `root`.
/// The listing is the module
/// tree proven against a strict walk,
/// so a file in a subdirectory is read at its own path and a file the listing
/// could not account for is an error,
/// never a gap.
fn native_sources_in(
    root: &Path,
    roots: &[CrateRoot],
) -> Result<Vec<(String, String)>, String> {
    let mut sources: Vec<(String, String)> = Vec::new();
    for file in classified_sources(root, roots)? {
        let text: String = std::fs::read_to_string(root.join(file.path.as_str()))
            .map_err(|error| return format!("cannot read {}: {error}", file.path))?;
        sources.push((file.path, text));
    }
    return Ok(sources);
}

/// The sources of this crate's own native directory.
fn native_sources() -> Vec<(String, String)> {
    return native_sources_in(&source_root(), &real_roots()).expect("the crate's own sources");
}

/// The text without the bare `mod <service-only module>;` lines
/// and without the file names the top doc's file list registers:
/// a module file registers its own members,
/// which is
/// declaring them and not using them.
///  A declaration also covers a module whose name begins with a service-only module's name,
///  which is a sibling of that module's own family:
///  the file prefixes above already let such a file name the client,
///  and a folder's index has to declare it by name to let the module tree reach it.
fn without_declarations(text: &str) -> String {
    let mut kept: Vec<String> = Vec::new();
    for line in text.lines() {
        // What: `module_name(line)` reads `[visibility] mod name;` and gives the name of the declared module.
        // Why:  A register names a member without reaching it, so a declaration is not a mention.
        let declares_service_module: bool = module_name(line).is_some_and(|name| {
            return SERVICE_ONLY_MODULES
                .iter()
                .any(|module| return name.starts_with(module));
        });
        if !declares_service_module {
            kept.push(without_the_registered_file_name(line));
        }
    }
    return kept.join("\n");
}

/// What:
///  `fn without_the_registered_file_name(line: &str) -> String` gives one top-doc line
///  with the file name a file-list entry registers cut out of it,
///  and the line unchanged when it registers none.
/// Why:
///  A folder's top doc lists one ``//! - `name.rs`:`` line per file of the folder,
///  which is the register of the folder's members the layout rules read.
///  A register names a module without reaching it,
///  the way a `mod` line does,
///  so the scan reads it as a declaration;
///  what the entry says after the name stays,
///  because a description that names a service-only module is a mention like any other.
fn without_the_registered_file_name(line: &str) -> String {
    // What: `strip_prefix` takes the list bullet and the opening backtick off,
    //       giving `None` on any other line.
    // Why:  Only a file-list entry has this shape, so no other line loses text.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const afterBullet: string | undefined = line.trim().startsWith('//! - `') ? line.trim().slice(7) : undefined;
    // ```
    let Some(after_bullet): Option<&str> = line.trim().strip_prefix("//! - `") else {
        // What: `line.to_string()` copies the line into an owned `String`, its sibling being the borrowed `&str`.
        // Why:  The result list holds lines of both shapes, and the unchanged line outlives this borrow only if copied.
        return line.to_string();
    };
    // What: `split_once` cuts the entry at its closing backtick into the file name and everything after it.
    // Why:  The name is what the scan must stop reading, and the tail is what it keeps.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const [name, tail] = afterBullet.split('`');
    // ```
    let Some((name, tail)): Option<(&str, &str)> = after_bullet.split_once('`') else {
        return line.to_string();
    };
    if !name.ends_with(".rs") {
        return line.to_string();
    }
    // What: `format!` builds a fresh `String` from the bullet and the entry's tail, which begins with the closing backtick.
    // Why:  The register line survives with its description and without the module name.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // return `//! - ${tail}`;
    // ```
    return format!("//! - {tail}");
}

/// The violations in a set of sources:
/// a file that names the HTTP library but is not the client,
/// and a file that names
/// a service-only module but is not allowed to.
fn violations(sources: &[(String, String)]) -> Vec<String> {
    let mut found: Vec<String> = Vec::new();
    for (file, text) in sources {
        let client_tests: bool = file.starts_with("reviewing_landed_commits_against_standards/");
        if names_http_library(text)
            && !client_tests
            && !file.starts_with(
                "checking_the_source_tree_against_the_rules/standards_review_boundary_",
            )
        {
            found.push(format!("{file} names the HTTP library"));
        }
        // The credential type is shared with the client path on purpose; only the handler module is service-only.
        let scanned: String = without_declarations(text).replace("service_review_key", "");
        if !may_name_service_modules(file)
            && SERVICE_ONLY_MODULES
                .iter()
                .any(|module| return scanned.contains(module))
        {
            found.push(format!("{file} names a service-only module"));
        }
    }
    return found;
}

/// The crate's real sources keep the client behind the service-only modules.
#[test]
fn the_network_client_is_reachable_only_from_the_service_run() {
    let sources: Vec<(String, String)> = native_sources();
    assert_eq!(violations(sources.as_slice()), Vec::<String>::new());
}

/// The scan is able to fail:
/// a positive control on the real tree,
/// and planted violations on a synthetic one.
#[test]
fn the_scan_sees_the_client_and_flags_a_planted_import() {
    let sources: Vec<(String, String)> = native_sources();
    let client: &(String, String) = sources
        .iter()
        .find(|(file, _)| return file == CLIENT_FILE)
        .expect("the client file");
    assert!(
        names_http_library(client.1.as_str()),
        "the scan must see the library where it is used"
    );
    let client_path_files: Vec<&str> = vec![
        "main.rs",
        "what_happens_when_you_type_a_command/reading_a_typed_command_and_deciding_what_runs/deciding_what_one_git_command_does.rs",
        "running_the_real_git_program/running_a_git_command_reading_its_answers_and_naming_git_processes/starting_git_with_the_callers_arguments.rs",
        "the_commit_command/running_the_commit_command_and_saying_what_the_service_answered/commit_command.rs",
    ];
    for file in client_path_files {
        assert!(
            sources.iter().any(|(name, _)| return name == file),
            "{file} is part of the scanned tree"
        );
    }
    let mut planted: Vec<(String, String)> = sources.clone();
    planted.push((
        String::from("forwarding_extra.rs"),
        String::from("use super::the_one_https_call_of_a_review::post_decision;"),
    ));
    planted.push((
        String::from("entry_extra.rs"),
        String::from("let client = hyper_util::client::legacy::Client::builder(executor);"),
    ));
    let found: Vec<String> = violations(planted.as_slice());
    assert_eq!(found.len(), 2, "{found:?}");
    assert!(
        found
            .iter()
            .any(|line| return line.starts_with("forwarding_extra.rs"))
    );
    assert!(
        found
            .iter()
            .any(|line| return line.starts_with("entry_extra.rs"))
    );
}
